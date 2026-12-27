//! CODEX-BESTIARY-1 — regal Codex & Bestiary panel (Merge 89, Phase B Card 6).
//!
//! `X` opens and closes the panel. X has no live keyboard reader in `client/src/**`, and like the
//! World Map's `Y` (map_minimap.rs) the panel yields X when a listed Keybinds action is rebound
//! onto it. Two tabs: **Bestiary** (the real in-game foes and creatures: Prowler, Heartwood
//! Prowler, Threshold Sentry, Heartwood Grazer) and **Lore Codex** (Peoples, Places and
//! Factions & Leaders, grounded in docs/PLAYABLE_RACES.md, docs/design/FACTION_LEADERS.md,
//! docs/WORLD_BIBLE.md and docs/design/STARTING_AREAS_GDD.md). Defeating a foe unlocks its
//! Bestiary entry and adds one to its kill count. Visiting a place, talking to the quest-giver
//! or starting as your people unlocks Codex entries; your starting people and Sanctuary Prime
//! are open from the start. Discoveries persist in `powrush_codex_bestiary.json`.

use bevy::prelude::*;
use bevy::ui::Pressed;
use serde::{Deserialize, Serialize};
use shared::hex_travel::PlaceId;

use crate::combat_core::CombatState;
use crate::droid::DroidState;
use crate::fight_end::just_defeated;
use crate::grazer::Grazer;
use crate::hex_travel::HexTravelState;
use crate::human_presence::SoftPresence;
use crate::keybind_remap::KeybindPanel;
use crate::player_lineage::PlayerLineage;
use crate::racial_starters::RacialIntroState;
use crate::starting_quests::{PeoplesId, StartingQuestState};
use crate::title_screen::{HouseLabel, LaunchDoor};
use crate::ui_above_world::LIVED_UI_Z_LEDGER;
use crate::ui_kit;

// --- Regal palette (matches map_minimap.rs and npc_dialogue_portrait.rs) -------------------------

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

/// Hotkey that opens and closes the Codex. X had no live keyboard reader in client/src.
pub const CODEX_KEY: KeyCode = KeyCode::KeyX;
/// Codex file in the user dir.
pub const CODEX_FILE: &str = "powrush_codex_bestiary.json";
/// Save schema version.
pub const CODEX_V: u16 = 1;
/// Seconds the first-discovery toast stays up.
pub const TOAST_SECS: f32 = 4.0;
/// Metres within which the Heartwood Grazer counts as sighted.
pub const SIGHT_RADIUS: f32 = 14.0;
/// Panel title.
pub const PANEL_TITLE: &str = "Codex & Bestiary";
/// Shown for an entry that is not discovered yet.
pub const UNDISCOVERED_NAME: &str = "Undiscovered";

// --- Bestiary ------------------------------------------------------------------------------------

/// Real in-game foes and creatures already present in `client/src/**`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FoeId {
    Prowler,
    HeartwoodProwler,
    ThresholdSentry,
    HeartwoodGrazer,
}

impl FoeId {
    pub const ALL: [Self; 4] = [
        Self::Prowler,
        Self::HeartwoodProwler,
        Self::ThresholdSentry,
        Self::HeartwoodGrazer,
    ];

    pub const fn index(self) -> usize {
        match self {
            Self::Prowler => 0,
            Self::HeartwoodProwler => 1,
            Self::ThresholdSentry => 2,
            Self::HeartwoodGrazer => 3,
        }
    }

    /// The in-game name (`combat_core::YARD_FOE_NAME`, `PREDATOR_NAME`, `droid::DROID_NAME`).
    pub const fn name(self) -> &'static str {
        match self {
            Self::Prowler => crate::combat_core::YARD_FOE_NAME,
            Self::HeartwoodProwler | Self::HeartwoodGrazer => {
                if matches!(self, Self::HeartwoodGrazer) {
                    "Heartwood Grazer"
                } else {
                    crate::combat_core::PREDATOR_NAME
                }
            }
            Self::ThresholdSentry => crate::droid::DROID_NAME,
        }
    }

    pub const fn kind(self) -> &'static str {
        match self {
            Self::Prowler | Self::HeartwoodProwler => "Beast",
            Self::ThresholdSentry => "Hostile droid",
            Self::HeartwoodGrazer => "Grazing beast",
        }
    }

    pub const fn habitat(self) -> &'static str {
        match self {
            Self::Prowler => "Sanctuary Prime, the Reach edge beyond the Stavehold gate",
            Self::HeartwoodProwler => "Verdant Heartwood, the old forest",
            Self::ThresholdSentry => "Verdant Heartwood, toward the Threshold shelf",
            Self::HeartwoodGrazer => "Verdant Heartwood, the Teeth band of the forest",
        }
    }

    pub const fn drops(self) -> &'static str {
        match self {
            Self::Prowler | Self::HeartwoodProwler => {
                "Hide (skin the fallen body), gear drops of +1 or +2"
            }
            Self::ThresholdSentry => "Scrap, gear drops of +1 or +2",
            Self::HeartwoodGrazer => "None: it flees and never fights",
        }
    }

    pub const fn tactics(self) -> &'static str {
        match self {
            Self::Prowler => {
                "Walk into reach and strike with left click or 1. It lunges back on a steady beat, so step aside or raise Plate before the lunge lands."
            }
            Self::HeartwoodProwler => {
                "Tougher than the yard Prowler on the harder tiers. Watch the lunge tell, and use Plate or Wall from Level 3."
            }
            Self::ThresholdSentry => {
                "A ranged droid: its shot tell appears before it fires. Close to strike reach, or raise Wall to shelter from the shot."
            }
            Self::HeartwoodGrazer => {
                "It runs when you come near and cannot be struck. Leave it be, and keep an eye on the Prowler that hunts nearby."
            }
        }
    }

    /// True for foes that can be defeated (the Grazer never fights).
    pub const fn fightable(self) -> bool {
        !matches!(self, Self::HeartwoodGrazer)
    }
}

/// The predator of a place: the yard Prowler in Sanctuary, the Heartwood Prowler elsewhere.
pub fn predator_foe(place: PlaceId) -> FoeId {
    if crate::combat_core::foe_name(place) == crate::combat_core::YARD_FOE_NAME {
        FoeId::Prowler
    } else {
        FoeId::HeartwoodProwler
    }
}

// --- Lore Codex ----------------------------------------------------------------------------------

/// Lore Codex sections.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CodexCategory {
    Peoples,
    Places,
    Factions,
}

impl CodexCategory {
    pub const ALL: [Self; 3] = [Self::Peoples, Self::Places, Self::Factions];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Peoples => "Peoples",
            Self::Places => "Places",
            Self::Factions => "Factions",
        }
    }
}

/// Lore Codex entries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CodexId {
    Human,
    Cydruid,
    Quellorian,
    Draek,
    Ambrosian,
    SanctuaryPrime,
    VerdantHeartwood,
    Threshold,
    AbyssalDepths,
    Coalition,
    OrinHollowell,
    Taun,
    PrismChoir,
    DraekDominion,
}

impl CodexId {
    pub const ALL: [Self; 14] = [
        Self::Human,
        Self::Cydruid,
        Self::Quellorian,
        Self::Draek,
        Self::Ambrosian,
        Self::SanctuaryPrime,
        Self::VerdantHeartwood,
        Self::Threshold,
        Self::AbyssalDepths,
        Self::Coalition,
        Self::OrinHollowell,
        Self::Taun,
        Self::PrismChoir,
        Self::DraekDominion,
    ];

    pub const fn index(self) -> usize {
        match self {
            Self::Human => 0,
            Self::Cydruid => 1,
            Self::Quellorian => 2,
            Self::Draek => 3,
            Self::Ambrosian => 4,
            Self::SanctuaryPrime => 5,
            Self::VerdantHeartwood => 6,
            Self::Threshold => 7,
            Self::AbyssalDepths => 8,
            Self::Coalition => 9,
            Self::OrinHollowell => 10,
            Self::Taun => 11,
            Self::PrismChoir => 12,
            Self::DraekDominion => 13,
        }
    }

    pub const fn category(self) -> CodexCategory {
        match self {
            Self::Human | Self::Cydruid | Self::Quellorian | Self::Draek | Self::Ambrosian => {
                CodexCategory::Peoples
            }
            Self::SanctuaryPrime
            | Self::VerdantHeartwood
            | Self::Threshold
            | Self::AbyssalDepths => CodexCategory::Places,
            _ => CodexCategory::Factions,
        }
    }

    /// The people an entry describes, for Peoples entries.
    pub const fn peoples(self) -> Option<PeoplesId> {
        match self {
            Self::Human => Some(PeoplesId::Human),
            Self::Cydruid => Some(PeoplesId::Cydruid),
            Self::Quellorian => Some(PeoplesId::Quellorian),
            Self::Draek => Some(PeoplesId::Draek),
            Self::Ambrosian => Some(PeoplesId::Ambrosian),
            _ => None,
        }
    }

    pub const fn title(self) -> &'static str {
        match self {
            Self::Human => "Human",
            Self::Cydruid => "Cydruid",
            Self::Quellorian => "Quellorian",
            Self::Draek => "Draek",
            Self::Ambrosian => "Ambrosian",
            Self::SanctuaryPrime => "Sanctuary Prime",
            Self::VerdantHeartwood => "Verdant Heartwood",
            Self::Threshold => "The Threshold",
            Self::AbyssalDepths => "Abyssal Depths",
            Self::Coalition => "Independent Earth Coalition",
            Self::OrinHollowell => "Orin Hollowell",
            Self::Taun => "TAUN",
            Self::PrismChoir => "Prism Choir",
            Self::DraekDominion => "Draek Dominion & Unbound",
        }
    }

    /// Subtitle: the verbatim motto for a people, the canon office or seat otherwise.
    pub fn subtitle(self) -> &'static str {
        match self.peoples() {
            Some(p) => crate::racial_starters::profile_for(p).motto,
            None => match self {
                Self::SanctuaryPrime => "Coalition Reach, a temperate valley",
                Self::VerdantHeartwood => "Old forest, the Cydruid approach",
                Self::Threshold => "Crystal Spires highlands, mountain shelf",
                Self::AbyssalDepths => "The Depths landing, teal way-home",
                Self::Coalition => "Earth's surviving cities",
                Self::OrinHollowell => "Archdruid, Keeper of the stalactite city",
                Self::Taun => "The Auroral Unification Nexus",
                Self::PrismChoir => "The Ambrosian choir",
                _ => "The Dominion and the breakaway Unbound",
            },
        }
    }

    pub const fn body(self) -> &'static str {
        match self {
            Self::Human => {
                "Adaptable, resilient survivors caught between two powers. Humans of the Independent Earth Coalition hold Sanctuary Prime and stand with the Quellorians and Cydruids against the Draek Dominion."
            }
            Self::Cydruid => {
                "Humans housed in cyborg frames, from a single crafted limb to a wholly machine body. The Cydruids lived in Earth's hollows for over five thousand years. Nature is their practice, and the person remains."
            }
            Self::Quellorian => {
                "The Aetherion Luminari, tall and graceful masters of resonance technology. Their homeworld, lit by two suns, is lost, and they came to defend Earth from the Draek Dominion."
            }
            Self::Draek => {
                "A hivemind empire of biomechanical might, armoured in obsidian and violet chitin plates. A playable Draek may serve the Dominion or walk a rogue-brood path."
            }
            Self::Ambrosian => {
                "Crystalline-organic artisans and wardens of the Prism Choir, allied with the Quellorian Alliance. They arrive at Sanctuary's well from above and share Sanctuary Prime with the Humans."
            }
            Self::SanctuaryPrime => {
                "The Coalition's sheltered yard in a temperate valley, with the Stavehold gate. Home start of Humans and Ambrosians. Ore lies at the rocky hill-foot outcrops, timber in the yard trees, and Prowlers hunt the forest belt."
            }
            Self::VerdantHeartwood => {
                "The Heartwood surface approach, the Cydruid Hour-1 landing. Herbs, mushrooms and timber grow on the forest floor, and ore and crystal sit on the rocky slopes and cave mouths that lead down to the hollows."
            }
            Self::Threshold => {
                "The Quellorian ground post on the mountain shelf of the Crystal Spires highlands, with TAUN above in orbit. Rocky slopes carry ore and crystal veins, and Threshold Sentry droids patrol the shelf."
            }
            Self::AbyssalDepths => {
                "The Draek landing in the hollows below: volcanic subterranean bastions, strip-mine caverns and slag forges. Past the landing gate lies the deep."
            }
            Self::Coalition => {
                "Humanity's surviving cities, led in story by Warden Ronan Ashcroft. The Coalition holds Sanctuary Prime under Warden Vance, the Sanctuary Marshal, and allies with the Quellorians and Cydruids by need."
            }
            Self::OrinHollowell => {
                "Archdruid of the Cydruids and Keeper of the upside-down stalactite city in Earth's hollows. His officers are the Frame Steward, Hollow Cartographer, Harvest Assayer and Lake Keeper."
            }
            Self::Taun => {
                "The Auroral Unification Nexus, seat of High Luminar Solmaris Orynthe and of the Quellorian Alliance in orbit above Earth. Relay Captains keep its ground posts."
            }
            Self::PrismChoir => {
                "The Ambrosian choir, led by Lyrisse, Voice of the Prism Choir, and attuned to TAUN when the choir links. A Prism Choir Liaison speaks for it at Sanctuary Prime."
            }
            Self::DraekDominion => {
                "The Draek Dominion is a hivemind empire under the Hivelord and the Crownstone. Vrendak the Unbound leads the Unbound, the hopeful breakaway camped on the fractured Earth fringe."
            }
        }
    }

    /// How the entry is found, shown while it is locked.
    pub const fn unlock_hint(self) -> &'static str {
        match self.category() {
            CodexCategory::Peoples => "Start as this people, or speak with the quest-giver.",
            CodexCategory::Places => "Travel to this place.",
            CodexCategory::Factions => "Speak with the quest-giver, or learn of them in play.",
        }
    }
}

/// Peoples entry for one people.
pub const fn peoples_entry(p: PeoplesId) -> CodexId {
    match p {
        PeoplesId::Human => CodexId::Human,
        PeoplesId::Cydruid => CodexId::Cydruid,
        PeoplesId::Quellorian => CodexId::Quellorian,
        PeoplesId::Draek => CodexId::Draek,
        PeoplesId::Ambrosian => CodexId::Ambrosian,
    }
}

/// Entries a people starts with: its own page, its home place and its faction.
pub fn starting_entries(p: PeoplesId) -> Vec<CodexId> {
    let mut out = vec![peoples_entry(p), CodexId::SanctuaryPrime];
    match p {
        PeoplesId::Human => out.push(CodexId::Coalition),
        PeoplesId::Cydruid => out.extend([CodexId::VerdantHeartwood, CodexId::OrinHollowell]),
        PeoplesId::Quellorian => out.extend([CodexId::Threshold, CodexId::Taun]),
        PeoplesId::Draek => out.extend([CodexId::AbyssalDepths, CodexId::DraekDominion]),
        PeoplesId::Ambrosian => out.push(CodexId::PrismChoir),
    }
    out
}

/// Entries unlocked by standing in a place. The Threshold shelf rides the Heartwood hex.
pub fn place_entries(place: PlaceId, p: PeoplesId) -> Vec<CodexId> {
    match place {
        PlaceId::Sanctuary => vec![CodexId::SanctuaryPrime],
        PlaceId::Heartwood => {
            if p == PeoplesId::Quellorian {
                vec![CodexId::VerdantHeartwood, CodexId::Threshold]
            } else {
                vec![CodexId::VerdantHeartwood]
            }
        }
        PlaceId::Depths => vec![CodexId::AbyssalDepths],
        PlaceId::TheWell | PlaceId::Taun | PlaceId::BroodSpire | PlaceId::StalactiteCity => Vec::new(),
    }
}

/// Entries unlocked by talking to this people's quest-giver.
pub fn talk_entries(p: PeoplesId) -> Vec<CodexId> {
    let mut out = vec![peoples_entry(p)];
    out.extend(match p {
        PeoplesId::Human => vec![CodexId::Coalition],
        PeoplesId::Cydruid => vec![CodexId::OrinHollowell],
        PeoplesId::Quellorian => vec![CodexId::Taun],
        PeoplesId::Draek => vec![CodexId::DraekDominion],
        PeoplesId::Ambrosian => vec![CodexId::PrismChoir, CodexId::Coalition],
    });
    out
}

// --- State ---------------------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CodexTab {
    #[default]
    Bestiary,
    Lore,
}

impl CodexTab {
    pub const fn other(self) -> Self {
        match self {
            Self::Bestiary => Self::Lore,
            Self::Lore => Self::Bestiary,
        }
    }
}

/// Category filter on the Lore Codex tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CodexFilter {
    #[default]
    All,
    Only(CodexCategory),
}

impl CodexFilter {
    pub const fn next(self) -> Self {
        match self {
            Self::All => Self::Only(CodexCategory::Peoples),
            Self::Only(CodexCategory::Peoples) => Self::Only(CodexCategory::Places),
            Self::Only(CodexCategory::Places) => Self::Only(CodexCategory::Factions),
            Self::Only(CodexCategory::Factions) => Self::All,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Only(c) => c.label(),
        }
    }

    pub const fn keeps(self, c: CodexCategory) -> bool {
        match self {
            Self::All => true,
            Self::Only(k) => matches!(
                (k, c),
                (CodexCategory::Peoples, CodexCategory::Peoples)
                    | (CodexCategory::Places, CodexCategory::Places)
                    | (CodexCategory::Factions, CodexCategory::Factions)
            ),
        }
    }
}

/// Saved discoveries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CodexSave {
    pub v: u16,
    #[serde(default)]
    pub foes: Vec<FoeId>,
    #[serde(default)]
    pub kills: Vec<(FoeId, u32)>,
    #[serde(default)]
    pub lore: Vec<CodexId>,
}

/// First-discovery toast.
#[derive(Debug, Clone, PartialEq)]
pub struct CodexToast {
    pub line: String,
    pub left: f32,
}

#[derive(Resource, Debug, Clone, PartialEq)]
pub struct CodexState {
    pub open: bool,
    pub tab: CodexTab,
    pub filter: CodexFilter,
    pub beast_sel: usize,
    pub lore_sel: usize,
    pub foes: [bool; 4],
    pub kills: [u32; 4],
    pub lore: [bool; 14],
    pub peoples: PeoplesId,
    pub toast: Option<CodexToast>,
    pub loaded: bool,
    pub dirty: bool,
    /// Close click seen; applied by the key system on the next frame.
    pub close_request: bool,
}

impl Default for CodexState {
    fn default() -> Self {
        Self {
            open: false,
            tab: CodexTab::Bestiary,
            filter: CodexFilter::All,
            beast_sel: 0,
            lore_sel: 0,
            foes: [false; 4],
            kills: [0; 4],
            lore: [false; 14],
            peoples: PeoplesId::Human,
            toast: None,
            loaded: false,
            dirty: false,
            close_request: false,
        }
    }
}

impl CodexState {
    pub fn foe_found(&self, f: FoeId) -> bool {
        self.foes[f.index()]
    }

    pub fn kills_of(&self, f: FoeId) -> u32 {
        self.kills[f.index()]
    }

    pub fn lore_found(&self, c: CodexId) -> bool {
        self.lore[c.index()]
    }

    fn toast(&mut self, line: String) {
        self.toast = Some(CodexToast {
            line,
            left: TOAST_SECS,
        });
    }

    /// Unlock a Bestiary entry without a kill (a sighting). True on first discovery.
    pub fn discover_foe(&mut self, f: FoeId) -> bool {
        if self.foes[f.index()] {
            return false;
        }
        self.foes[f.index()] = true;
        self.dirty = true;
        self.toast(format!("Bestiary: {} discovered", f.name()));
        true
    }

    /// Record one defeat: unlocks the entry and adds one kill.
    pub fn record_kill(&mut self, f: FoeId) {
        self.discover_foe(f);
        self.kills[f.index()] = self.kills[f.index()].saturating_add(1);
        self.dirty = true;
    }

    /// Unlock a Lore Codex entry. True on first discovery.
    pub fn discover_lore(&mut self, c: CodexId) -> bool {
        if self.lore[c.index()] {
            return false;
        }
        self.lore[c.index()] = true;
        self.dirty = true;
        self.toast(format!("Lore Codex: {} unlocked", c.title()));
        true
    }

    pub fn bestiary_progress(&self) -> (usize, usize) {
        (self.foes.iter().filter(|f| **f).count(), FoeId::ALL.len())
    }

    pub fn lore_progress(&self) -> (usize, usize) {
        (self.lore.iter().filter(|f| **f).count(), CodexId::ALL.len())
    }

    pub fn progress_line(&self) -> String {
        let (b, bn) = self.bestiary_progress();
        let (l, ln) = self.lore_progress();
        format!("Bestiary {b}/{bn}  ·  Codex {l}/{ln}")
    }

    /// Lore entries shown under the current filter.
    pub fn visible_lore(&self) -> Vec<CodexId> {
        CodexId::ALL
            .iter()
            .copied()
            .filter(|c| self.filter.keeps(c.category()))
            .collect()
    }

    /// Rows on the current tab.
    pub fn row_count(&self) -> usize {
        match self.tab {
            CodexTab::Bestiary => FoeId::ALL.len(),
            CodexTab::Lore => self.visible_lore().len(),
        }
    }

    pub fn selected(&self) -> usize {
        match self.tab {
            CodexTab::Bestiary => self.beast_sel,
            CodexTab::Lore => self.lore_sel,
        }
    }

    pub fn select(&mut self, row: usize) {
        let n = self.row_count();
        if n == 0 {
            return;
        }
        let row = row.min(n - 1);
        match self.tab {
            CodexTab::Bestiary => self.beast_sel = row,
            CodexTab::Lore => self.lore_sel = row,
        }
    }

    pub fn move_selection(&mut self, delta: i32) {
        let n = self.row_count();
        if n == 0 {
            return;
        }
        let cur = self.selected().min(n - 1) as i32;
        let next = (cur + delta).rem_euclid(n as i32) as usize;
        self.select(next);
    }

    pub fn switch_tab(&mut self) {
        self.tab = self.tab.other();
    }

    pub fn cycle_filter(&mut self) {
        self.filter = self.filter.next();
        self.lore_sel = 0;
    }

    pub fn to_save(&self) -> CodexSave {
        CodexSave {
            v: CODEX_V,
            foes: FoeId::ALL
                .iter()
                .copied()
                .filter(|f| self.foe_found(*f))
                .collect(),
            kills: FoeId::ALL
                .iter()
                .copied()
                .filter(|f| self.kills_of(*f) > 0)
                .map(|f| (f, self.kills_of(f)))
                .collect(),
            lore: CodexId::ALL
                .iter()
                .copied()
                .filter(|c| self.lore_found(*c))
                .collect(),
        }
    }

    /// Merge a save in (never removes a discovery already made this session).
    pub fn apply_save(&mut self, s: &CodexSave) {
        for f in &s.foes {
            self.foes[f.index()] = true;
        }
        for (f, n) in &s.kills {
            self.kills[f.index()] = self.kills[f.index()].max(*n);
            if *n > 0 && f.fightable() {
                self.foes[f.index()] = true;
            }
        }
        for c in &s.lore {
            self.lore[c.index()] = true;
        }
    }

    /// Every player-facing string this module can show (for the canon-copy guard).
    pub fn all_copy() -> Vec<String> {
        let mut out: Vec<String> = vec![
            PANEL_TITLE.to_string(),
            UNDISCOVERED_NAME.to_string(),
            "Bestiary".to_string(),
            "Lore Codex".to_string(),
            "Kills".to_string(),
            "Habitat".to_string(),
            "Known drops".to_string(),
            "Tactics".to_string(),
            "Filter".to_string(),
            footer_hint(),
        ];
        for f in [CodexFilter::All, CodexFilter::Only(CodexCategory::Factions)] {
            out.push(f.label().to_string());
        }
        for c in CodexCategory::ALL {
            out.push(c.label().to_string());
        }
        for f in FoeId::ALL {
            out.extend(
                [f.name(), f.kind(), f.habitat(), f.drops(), f.tactics()].map(str::to_string),
            );
            out.push(format!("Bestiary: {} discovered", f.name()));
        }
        for c in CodexId::ALL {
            out.extend([c.title(), c.subtitle(), c.body(), c.unlock_hint()].map(str::to_string));
            out.push(format!("Lore Codex: {} unlocked", c.title()));
        }
        out
    }
}

/// Footer control hint.
pub fn footer_hint() -> String {
    "[X] Close   [Tab] Switch tab   [Up/Down] Select   [F] Filter   [Esc] Close".to_string()
}

/// Forbidden drift and woo-woo terms (lowercase), rejected by the canon-copy guard.
pub const FORBIDDEN_COPY: [&str; 12] = [
    "candle",
    "tend three glows",
    "lights of sanctuary",
    "harmonic well",
    "cydruid conclave",
    "artificer kael",
    "aether-seer solen",
    "overseer vex",
    concat!("sat", "chel"),
    "bark-skin",
    "tree people",
    "tolc",
];

// --- Persistence ---------------------------------------------------------------------------------

/// Unit-test builds default to Disabled, so no test reads or writes $HOME.
#[derive(Resource, Debug, Clone, PartialEq, Eq)]
pub struct CodexStore(pub CodexStoreTarget);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CodexStoreTarget {
    UserDir,
    File(std::path::PathBuf),
    Disabled,
}

impl Default for CodexStore {
    fn default() -> Self {
        if cfg!(test) {
            Self(CodexStoreTarget::Disabled)
        } else {
            Self(CodexStoreTarget::UserDir)
        }
    }
}

impl CodexStore {
    fn read_raw(&self) -> Option<String> {
        match &self.0 {
            CodexStoreTarget::UserDir => shared::user_persist::read_named(CODEX_FILE).ok(),
            CodexStoreTarget::File(path) => std::fs::read_to_string(path).ok(),
            CodexStoreTarget::Disabled => None,
        }
    }

    fn write_raw(&self, raw: String) -> std::io::Result<()> {
        match &self.0 {
            CodexStoreTarget::UserDir => shared::user_persist::write_named(CODEX_FILE, raw),
            CodexStoreTarget::File(path) => std::fs::write(path, raw),
            CodexStoreTarget::Disabled => Ok(()),
        }
    }

    pub fn load(&self) -> Option<CodexSave> {
        self.read_raw()
            .and_then(|raw| serde_json::from_str::<CodexSave>(&raw).ok())
    }

    pub fn save(&self, s: &CodexSave) -> std::io::Result<()> {
        let raw = serde_json::to_string(s).map_err(std::io::Error::other)?;
        self.write_raw(raw)
    }
}

/// True when a listed Keybinds action currently holds the Codex key.
pub fn codex_key_claimed(map: &crate::keybind_remap::KeybindMap) -> bool {
    crate::keybind_remap::KeybindAction::ALL
        .iter()
        .any(|a| map.key(*a) == CODEX_KEY)
}

// --- UI markers ----------------------------------------------------------------------------------

#[derive(Component)]
pub struct CodexRoot;
#[derive(Component)]
pub struct CodexHint;
#[derive(Component)]
pub struct CodexToastRoot;
#[derive(Component)]
pub struct CodexToastText;
#[derive(Component)]
pub struct CodexProgressText;
#[derive(Component)]
pub struct CodexTabBtn(pub CodexTab);
#[derive(Component)]
pub struct CodexFilterBtn;
#[derive(Component)]
pub struct CodexFilterText;
#[derive(Component)]
pub struct CodexCloseBtn;
#[derive(Component)]
pub struct CodexListPane;
#[derive(Component)]
pub struct CodexRow(pub usize);
#[derive(Component)]
pub struct CodexRowText(pub usize);
#[derive(Component)]
pub struct CodexRowTag(pub usize);
#[derive(Component)]
pub struct CodexDetailTitle;
#[derive(Component)]
pub struct CodexDetailSub;
#[derive(Component)]
pub struct CodexDetailBody;
#[derive(Component)]
pub struct CodexStatLabel(pub usize);
#[derive(Component)]
pub struct CodexStatValue(pub usize);

const MAX_ROWS: usize = 14;

fn spawn_codex_ui(mut commands: Commands) {
    // Small corner hint, so the key is discoverable.
    commands
        .spawn((
            CodexHint,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(262.0),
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
                Text::new("[X] Codex"),
                ui_kit::font(13.0),
                TextColor(GOLD_SOFT),
            ));
        });

    // Discovery toast.
    commands
        .spawn((
            CodexToastRoot,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(96.0),
                left: Val::Percent(50.0),
                margin: UiRect::left(Val::Px(-190.0)),
                width: Val::Px(380.0),
                padding: UiRect::axes(Val::Px(14.0), Val::Px(7.0)),
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(8.0)),
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(PANEL_BG),
            BorderColor::all(GOLD),
            GlobalZIndex(LIVED_UI_Z_LEDGER + 3),
            Visibility::Hidden,
        ))
        .with_children(|t| {
            t.spawn((
                CodexToastText,
                Text::new(""),
                ui_kit::font(15.0),
                TextColor(GOLD_SOFT),
            ));
        });

    // The panel.
    commands
        .spawn((
            CodexRoot,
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
                        width: Val::Px(980.0),
                        height: Val::Px(620.0),
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::all(Val::Px(18.0)),
                        border: UiRect::all(Val::Px(2.0)),
                        border_radius: BorderRadius::all(Val::Px(12.0)),
                        row_gap: Val::Px(12.0),
                        ..default()
                    },
                    BackgroundColor(PANEL_BG),
                    BorderColor::all(GOLD),
                ))
                .with_children(|p| {
                    // Header.
                    p.spawn((Node {
                        width: Val::Percent(100.0),
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        ..default()
                    },))
                        .with_children(|h| {
                            h.spawn((
                                Text::new(PANEL_TITLE),
                                ui_kit::font(28.0),
                                TextColor(GOLD_SOFT),
                            ));
                            h.spawn((Node {
                                column_gap: Val::Px(14.0),
                                align_items: AlignItems::Center,
                                ..default()
                            },))
                                .with_children(|r| {
                                    r.spawn((
                                        CodexProgressText,
                                        Text::new(""),
                                        ui_kit::font(16.0),
                                        TextColor(TEXT_MAIN),
                                    ));
                                    r.spawn((
                                        CodexCloseBtn,
                                        bevy::ui_widgets::Button,
                                        Node {
                                            width: Val::Px(30.0),
                                            height: Val::Px(28.0),
                                            border: UiRect::all(Val::Px(1.5)),
                                            border_radius: BorderRadius::all(Val::Px(5.0)),
                                            justify_content: JustifyContent::Center,
                                            align_items: AlignItems::Center,
                                            ..default()
                                        },
                                        BackgroundColor(PURPLE_BTN),
                                        BorderColor::all(GOLD),
                                    ))
                                    .with_children(|b| {
                                        b.spawn((
                                            Text::new("X"),
                                            ui_kit::font(15.0),
                                            TextColor(GOLD_SOFT),
                                        ));
                                    });
                                });
                        });
                    // Tabs and filter.
                    p.spawn((Node {
                        width: Val::Percent(100.0),
                        column_gap: Val::Px(10.0),
                        align_items: AlignItems::Center,
                        ..default()
                    },))
                        .with_children(|t| {
                            for (tab, label) in [
                                (CodexTab::Bestiary, "Bestiary"),
                                (CodexTab::Lore, "Lore Codex"),
                            ] {
                                t.spawn((
                                    CodexTabBtn(tab),
                                    bevy::ui_widgets::Button,
                                    Node {
                                        width: Val::Px(170.0),
                                        height: Val::Px(34.0),
                                        border: UiRect::all(Val::Px(1.5)),
                                        border_radius: BorderRadius::all(Val::Px(6.0)),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        ..default()
                                    },
                                    BackgroundColor(PURPLE_BTN),
                                    BorderColor::all(PURPLE),
                                ))
                                .with_children(|b| {
                                    b.spawn((
                                        Text::new(label),
                                        ui_kit::font(17.0),
                                        TextColor(TEXT_MAIN),
                                    ));
                                });
                            }
                            t.spawn((Node {
                                flex_grow: 1.0,
                                ..default()
                            },));
                            t.spawn((
                                CodexFilterBtn,
                                bevy::ui_widgets::Button,
                                Node {
                                    height: Val::Px(32.0),
                                    padding: UiRect::horizontal(Val::Px(12.0)),
                                    border: UiRect::all(Val::Px(1.5)),
                                    border_radius: BorderRadius::all(Val::Px(6.0)),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                BackgroundColor(PURPLE_BTN),
                                BorderColor::all(GOLD),
                            ))
                            .with_children(|b| {
                                b.spawn((
                                    CodexFilterText,
                                    Text::new("Filter: All"),
                                    ui_kit::font(15.0),
                                    TextColor(GOLD_SOFT),
                                ));
                            });
                        });
                    // Body: list + detail.
                    p.spawn((Node {
                        width: Val::Percent(100.0),
                        flex_grow: 1.0,
                        flex_basis: Val::Px(0.0),
                        min_height: Val::Px(0.0),
                        column_gap: Val::Px(14.0),
                        ..default()
                    },))
                        .with_children(|body| {
                            body.spawn((
                                CodexListPane,
                                Node {
                                    width: Val::Px(380.0),
                                    flex_direction: FlexDirection::Column,
                                    padding: UiRect::all(Val::Px(8.0)),
                                    row_gap: Val::Px(3.0),
                                    border: UiRect::all(Val::Px(1.5)),
                                    border_radius: BorderRadius::all(Val::Px(8.0)),
                                    overflow: Overflow::clip(),
                                    ..default()
                                },
                                BackgroundColor(INSET_BG),
                                BorderColor::all(PURPLE),
                            ))
                            .with_children(|list| {
                                for i in 0..MAX_ROWS {
                                    list.spawn((
                                        CodexRow(i),
                                        bevy::ui_widgets::Button,
                                        Node {
                                            width: Val::Percent(100.0),
                                            min_height: Val::Px(27.0),
                                            padding: UiRect::axes(Val::Px(10.0), Val::Px(2.0)),
                                            column_gap: Val::Px(8.0),
                                            justify_content: JustifyContent::SpaceBetween,
                                            align_items: AlignItems::Center,
                                            border: UiRect::all(Val::Px(1.0)),
                                            border_radius: BorderRadius::all(Val::Px(5.0)),
                                            ..default()
                                        },
                                        BackgroundColor(ROW_BG),
                                        BorderColor::all(ROW_BG),
                                        Visibility::Inherited,
                                    ))
                                    .with_children(|r| {
                                        r.spawn((
                                            CodexRowText(i),
                                            Node {
                                                flex_grow: 1.0,
                                                flex_shrink: 1.0,
                                                ..default()
                                            },
                                            Text::new(""),
                                            ui_kit::font(15.0),
                                            TextColor(TEXT_MAIN),
                                        ));
                                        r.spawn((
                                            CodexRowTag(i),
                                            Node {
                                                flex_shrink: 0.0,
                                                ..default()
                                            },
                                            Text::new(""),
                                            ui_kit::font(13.0),
                                            TextColor(TEXT_DIM),
                                        ));
                                    });
                                }
                            });
                            body.spawn((
                                Node {
                                    flex_grow: 1.0,
                                    flex_direction: FlexDirection::Column,
                                    padding: UiRect::all(Val::Px(18.0)),
                                    row_gap: Val::Px(10.0),
                                    border: UiRect::all(Val::Px(1.5)),
                                    border_radius: BorderRadius::all(Val::Px(8.0)),
                                    overflow: Overflow::clip(),
                                    ..default()
                                },
                                BackgroundColor(INSET_BG),
                                BorderColor::all(GOLD),
                            ))
                            .with_children(|d| {
                                d.spawn((
                                    CodexDetailTitle,
                                    Text::new(""),
                                    ui_kit::font(26.0),
                                    TextColor(GOLD_SOFT),
                                ));
                                d.spawn((
                                    CodexDetailSub,
                                    Text::new(""),
                                    ui_kit::font(16.0),
                                    TextColor(PURPLE),
                                ));
                                for i in 0..4 {
                                    d.spawn((Node {
                                        width: Val::Percent(100.0),
                                        column_gap: Val::Px(10.0),
                                        align_items: AlignItems::FlexStart,
                                        ..default()
                                    },))
                                        .with_children(|s| {
                                            s.spawn((
                                                CodexStatLabel(i),
                                                Node {
                                                    width: Val::Px(120.0),
                                                    ..default()
                                                },
                                                Text::new(""),
                                                ui_kit::font(15.0),
                                                TextColor(GOLD),
                                            ));
                                            s.spawn((
                                                CodexStatValue(i),
                                                Node {
                                                    flex_grow: 1.0,
                                                    ..default()
                                                },
                                                Text::new(""),
                                                ui_kit::font(15.0),
                                                TextColor(TEXT_MAIN),
                                            ));
                                        });
                                }
                                d.spawn((
                                    CodexDetailBody,
                                    Text::new(""),
                                    ui_kit::font(16.0),
                                    TextColor(TEXT_MAIN),
                                ));
                            });
                        });
                    // Footer.
                    p.spawn((
                        Text::new(footer_hint()),
                        ui_kit::font(13.0),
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
    }
}

/// Keys: toggle, Esc close (consumed so pause does not also open), Tab, arrows, filter.
fn codex_keys(
    gates: Gates,
    kb: Option<ResMut<ButtonInput<KeyCode>>>,
    binds: Option<Res<crate::keybind_remap::KeybindMap>>,
    mut state: ResMut<CodexState>,
    mut map: Option<ResMut<crate::map_minimap::MapState>>,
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
    if state.open {
        if kb.just_pressed(KeyCode::Escape) {
            state.open = false;
            kb.reset(KeyCode::Escape);
            return;
        }
        if kb.just_pressed(KeyCode::Tab) {
            state.switch_tab();
            kb.clear_just_pressed(KeyCode::Tab);
        }
        if kb.just_pressed(KeyCode::ArrowUp) {
            state.move_selection(-1);
        }
        if kb.just_pressed(KeyCode::ArrowDown) {
            state.move_selection(1);
        }
        // Browsing the Codex must not walk the player.
        for k in [
            KeyCode::ArrowUp,
            KeyCode::ArrowDown,
            KeyCode::ArrowLeft,
            KeyCode::ArrowRight,
        ] {
            kb.reset(k);
        }
        if kb.just_pressed(KeyCode::KeyF) && state.tab == CodexTab::Lore {
            state.cycle_filter();
        }
    }
    let claimed = binds.as_deref().is_some_and(codex_key_claimed);
    if kb.just_pressed(CODEX_KEY) && !claimed && (!gates.blocked() || state.open) {
        state.open = !state.open;
        if state.open {
            if let Some(m) = map.as_deref_mut() {
                m.world_open = false;
            }
        }
    }
}

/// Discoveries: starting entries, places visited, quest-giver talks, kills and Grazer sightings.
#[derive(bevy::ecs::system::SystemParam)]
struct CodexWorld<'w, 's> {
    lineage: Option<Res<'w, PlayerLineage>>,
    travel: Option<Res<'w, HexTravelState>>,
    door: Option<Res<'w, LaunchDoor>>,
    quests: Option<Res<'w, StartingQuestState>>,
    combat: Option<Res<'w, CombatState>>,
    droid: Option<Res<'w, DroidState>>,
    presence: Option<Res<'w, SoftPresence>>,
    grazers: Query<'w, 's, &'static Transform, With<Grazer>>,
}

fn codex_track(
    mut state: ResMut<CodexState>,
    store: Res<CodexStore>,
    world: CodexWorld,
    mut last: Local<(u32, u32, bool)>,
) {
    if !state.loaded {
        state.loaded = true;
        if let Some(s) = store.load() {
            state.apply_save(&s);
        }
    }
    let peoples = world
        .lineage
        .as_deref()
        .map(|l| PeoplesId::from_lineage(l.current))
        .unwrap_or(PeoplesId::Human);
    state.peoples = peoples;
    for c in starting_entries(peoples) {
        if !state.lore_found(c) {
            state.lore[c.index()] = true;
            state.dirty = true;
        }
    }
    let in_yard = world
        .door
        .as_deref()
        .is_none_or(|d| *d == LaunchDoor::InYard);
    let place = world.travel.as_deref().map(|t| t.current);
    if in_yard {
        if let Some(place) = place {
            for c in place_entries(place, peoples) {
                if !state.lore_found(c) {
                    state.discover_lore(c);
                }
            }
        }
    }
    if world.quests.as_deref().is_some_and(|q| q.dialogue_open) {
        for c in talk_entries(peoples) {
            if !state.lore_found(c) {
                state.discover_lore(c);
            }
        }
    }
    if let Some(c) = world.combat.as_deref() {
        let before = std::mem::replace(&mut last.0, c.predator_taken);
        if last.2 && just_defeated(before, c.predator_taken) {
            state.record_kill(predator_foe(place.unwrap_or(PlaceId::Sanctuary)));
        }
    }
    if let Some(d) = world.droid.as_deref() {
        let before = std::mem::replace(&mut last.1, d.taken);
        if last.2 && just_defeated(before, d.taken) {
            state.record_kill(FoeId::ThresholdSentry);
        }
    }
    last.2 = true;
    if in_yard && place == Some(PlaceId::Heartwood) && !state.foe_found(FoeId::HeartwoodGrazer) {
        if let Some(p) = world.presence.as_deref() {
            let near = world
                .grazers
                .iter()
                .any(|g| g.translation.xz().distance(p.position.xz()) <= SIGHT_RADIUS);
            if near {
                state.discover_foe(FoeId::HeartwoodGrazer);
            }
        }
    }
}

fn codex_toast_tick(time: Res<Time>, mut state: ResMut<CodexState>) {
    if let Some(t) = state.toast.as_mut() {
        t.left -= time.delta_secs();
        if t.left <= 0.0 {
            state.toast = None;
        }
    }
}

fn codex_clicks(
    mut state: ResMut<CodexState>,
    tabs: Query<(&CodexTabBtn, &Pressed), Added<Pressed>>,
    rows: Query<(&CodexRow, &Pressed), Added<Pressed>>,
    filter: Query<(), (Added<Pressed>, With<CodexFilterBtn>)>,
    close: Query<(), (Added<Pressed>, With<CodexCloseBtn>)>,
) {
    if !state.open {
        return;
    }
    for (t, _) in &tabs {
        state.tab = t.0;
    }
    for (r, _) in &rows {
        state.select(r.0);
    }
    if !filter.is_empty() && state.tab == CodexTab::Lore {
        state.cycle_filter();
    }
    if !close.is_empty() {
        state.open = false;
    }
}

fn codex_persist(mut state: ResMut<CodexState>, store: Res<CodexStore>) {
    if state.dirty && state.loaded {
        state.dirty = false;
        let _ = store.save(&state.to_save());
    }
}

fn codex_save_on_exit(
    mut exits: MessageReader<AppExit>,
    state: Res<CodexState>,
    store: Res<CodexStore>,
) {
    if exits.read().next().is_some() && state.loaded {
        let _ = store.save(&state.to_save());
    }
}

/// Detail text for the selected row.
pub fn detail_for(state: &CodexState) -> (String, String, [(String, String); 4], String) {
    let empty = || [const { (String::new(), String::new()) }; 4];
    match state.tab {
        CodexTab::Bestiary => {
            let f = FoeId::ALL[state.beast_sel.min(FoeId::ALL.len() - 1)];
            if !state.foe_found(f) {
                let hint = if f.fightable() {
                    "Defeat this foe to record it in the Bestiary."
                } else {
                    "Come near this creature in the Heartwood to record it."
                };
                return (
                    UNDISCOVERED_NAME.to_string(),
                    "Bestiary".to_string(),
                    empty(),
                    hint.to_string(),
                );
            }
            let kills = if f.fightable() {
                state.kills_of(f).to_string()
            } else {
                "Not hunted".to_string()
            };
            (
                f.name().to_string(),
                f.kind().to_string(),
                [
                    ("Kills".to_string(), kills),
                    ("Habitat".to_string(), f.habitat().to_string()),
                    ("Known drops".to_string(), f.drops().to_string()),
                    ("Tactics".to_string(), f.tactics().to_string()),
                ],
                String::new(),
            )
        }
        CodexTab::Lore => {
            let vis = state.visible_lore();
            let Some(c) = vis
                .get(state.lore_sel.min(vis.len().saturating_sub(1)))
                .copied()
            else {
                return (String::new(), String::new(), empty(), String::new());
            };
            if !state.lore_found(c) {
                return (
                    UNDISCOVERED_NAME.to_string(),
                    c.category().label().to_string(),
                    empty(),
                    c.unlock_hint().to_string(),
                );
            }
            let mut stats = empty();
            stats[0] = ("Section".to_string(), c.category().label().to_string());
            (
                c.title().to_string(),
                c.subtitle().to_string(),
                stats,
                c.body().to_string(),
            )
        }
    }
}

/// Row label and tag for row `i` on the current tab.
pub fn row_for(state: &CodexState, i: usize) -> Option<(String, String, bool, bool)> {
    match state.tab {
        CodexTab::Bestiary => {
            let f = *FoeId::ALL.get(i)?;
            let found = state.foe_found(f);
            let tag = if !found {
                String::new()
            } else if f.fightable() {
                format!("Kills {}", state.kills_of(f))
            } else {
                "Sighted".to_string()
            };
            Some((
                if found {
                    f.name().to_string()
                } else {
                    UNDISCOVERED_NAME.to_string()
                },
                tag,
                found,
                state.beast_sel == i,
            ))
        }
        CodexTab::Lore => {
            let vis = state.visible_lore();
            let c = *vis.get(i)?;
            let found = state.lore_found(c);
            Some((
                if found {
                    c.title().to_string()
                } else {
                    UNDISCOVERED_NAME.to_string()
                },
                c.category().label().to_string(),
                found,
                state.lore_sel == i,
            ))
        }
    }
}

fn set_text(t: &mut Text, s: &str) {
    if t.0 != s {
        t.0 = s.to_string();
    }
}

type VisQ<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Visibility,
        Has<CodexRoot>,
        Has<CodexHint>,
        Has<CodexToastRoot>,
    ),
    (
        Or<(With<CodexRoot>, With<CodexHint>, With<CodexToastRoot>)>,
        Without<CodexRow>,
    ),
>;

type TextsQ<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Text,
        Option<&'static mut TextColor>,
        Option<&'static CodexRowText>,
        Option<&'static CodexRowTag>,
        Has<CodexProgressText>,
        Has<CodexFilterText>,
        Has<CodexDetailTitle>,
        Has<CodexDetailSub>,
        Has<CodexDetailBody>,
        Option<&'static CodexStatLabel>,
        Option<&'static CodexStatValue>,
        Has<CodexToastText>,
    ),
>;

fn sync_codex_ui(
    state: Res<CodexState>,
    gates: Gates,
    mut vis: VisQ,
    mut rows: Query<
        (
            &'static CodexRow,
            &'static mut Visibility,
            &'static mut BackgroundColor,
            &'static mut BorderColor,
        ),
        Without<CodexRoot>,
    >,
    mut tabs: Query<
        (
            &'static CodexTabBtn,
            &'static mut BackgroundColor,
            &'static mut BorderColor,
        ),
        Without<CodexRow>,
    >,
    mut texts: TextsQ,
) {
    let hint_on = !state.open && gates.in_yard() && !gates.blocked();
    for (mut v, root, hint, toast) in &mut vis {
        let on = if root {
            state.open
        } else if hint {
            hint_on
        } else if toast {
            state.toast.is_some() && !state.open
        } else {
            false
        };
        v.set_if_neq(if on {
            Visibility::Visible
        } else {
            Visibility::Hidden
        });
    }
    let (title, sub, stats, body) = detail_for(&state);
    for (
        mut t,
        color,
        row_text,
        row_tag,
        progress,
        filter,
        d_title,
        d_sub,
        d_body,
        sl,
        sv,
        toast,
    ) in &mut texts
    {
        if toast {
            if let Some(tt) = state.toast.as_ref() {
                set_text(&mut t, &tt.line);
            }
            continue;
        }
        if !state.open {
            continue;
        }
        if let Some(r) = row_text {
            if let Some((label, _, found, selected)) = row_for(&state, r.0) {
                set_text(&mut t, &label);
                if let Some(mut c) = color {
                    *c = TextColor(if !found {
                        TEXT_DIM
                    } else if selected {
                        GOLD_SOFT
                    } else {
                        TEXT_MAIN
                    });
                }
            }
        } else if let Some(r) = row_tag {
            if let Some((_, tag, _, _)) = row_for(&state, r.0) {
                set_text(&mut t, &tag);
            }
        } else if progress {
            set_text(&mut t, &state.progress_line());
        } else if filter {
            let line = if state.tab == CodexTab::Lore {
                format!("Filter: {}", state.filter.label())
            } else {
                "Filter: All foes".to_string()
            };
            set_text(&mut t, &line);
        } else if d_title {
            set_text(&mut t, &title);
        } else if d_sub {
            set_text(&mut t, &sub);
        } else if d_body {
            set_text(&mut t, &body);
        } else if let Some(l) = sl {
            set_text(&mut t, &stats[l.0.min(3)].0);
        } else if let Some(l) = sv {
            set_text(&mut t, &stats[l.0.min(3)].1);
        }
    }
    if !state.open {
        return;
    }
    for (b, mut bg, mut bc) in &mut tabs {
        let active = b.0 == state.tab;
        *bg = BackgroundColor(if active { PURPLE_DEEP } else { PURPLE_BTN });
        *bc = BorderColor::all(if active { GOLD } else { PURPLE });
    }
    for (row, mut v, mut bg, mut bc) in &mut rows {
        match row_for(&state, row.0) {
            Some((_, _, _, selected)) => {
                v.set_if_neq(Visibility::Inherited);
                *bg = BackgroundColor(if selected { PURPLE_DEEP } else { ROW_BG });
                *bc = BorderColor::all(if selected { GOLD } else { ROW_BG });
            }
            None => {
                v.set_if_neq(Visibility::Hidden);
            }
        }
    }
}

pub struct CodexBestiaryPlugin;

impl Plugin for CodexBestiaryPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CodexState>()
            .init_resource::<CodexStore>()
            .add_systems(Startup, spawn_codex_ui)
            .add_systems(PreUpdate, codex_keys.after(bevy::input::InputSystems))
            .add_systems(
                Update,
                (
                    codex_track,
                    codex_clicks,
                    codex_toast_tick,
                    sync_codex_ui,
                    codex_persist,
                )
                    .chain(),
            )
            .add_systems(Last, codex_save_on_exit);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player_lineage::Lineage;
    use bevy::input::keyboard::{Key, KeyboardInput};
    use bevy::input::ButtonState;

    fn harness() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins((bevy::input::InputPlugin, crate::input::InputPlugin))
            .add_plugins((
                crate::keybind_remap::KeybindRemapPlugin,
                crate::map_minimap::MapMinimapPlugin,
                CodexBestiaryPlugin,
            ))
            .insert_resource(crate::local_settings::LocalSettingsState {
                inner: shared::local_settings::LocalSettings::peace_defaults(),
                dirty: false,
            })
            .init_resource::<PlayerLineage>()
            .init_resource::<HexTravelState>()
            .init_resource::<CombatState>()
            .init_resource::<DroidState>()
            .init_resource::<StartingQuestState>()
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

    fn st(app: &App) -> CodexState {
        app.world().resource::<CodexState>().clone()
    }

    fn set_people(app: &mut App, l: Lineage) {
        app.world_mut().resource_mut::<PlayerLineage>().current = l;
        app.update();
    }

    fn temp_file(tag: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!(
            "cb1-{tag}-{}-{}.json",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or_default()
        ))
    }

    fn root_vis(app: &mut App) -> Visibility {
        *app.world_mut()
            .query_filtered::<&Visibility, With<CodexRoot>>()
            .single(app.world())
            .unwrap()
    }

    fn texts_with<M: Component>(app: &mut App) -> Vec<String> {
        app.world_mut()
            .query_filtered::<&Text, With<M>>()
            .iter(app.world())
            .map(|t| t.0.clone())
            .collect()
    }

    #[test]
    fn cb1_canon_copy_guard_rejects_drift() {
        let copy = CodexState::all_copy();
        assert!(copy.len() > 40, "guard must scan the real copy");
        for line in &copy {
            let low = line.to_lowercase();
            for bad in FORBIDDEN_COPY {
                assert!(!low.contains(bad), "forbidden term {bad:?} in {line:?}");
            }
            assert!(
                !low.contains("rootbound"),
                "Rootbound is reserved: {line:?}"
            );
        }
        // The guard itself catches drift.
        let drift = "Tend three glows at the Harmonic Well".to_lowercase();
        assert!(FORBIDDEN_COPY.iter().any(|b| drift.contains(b)));
        assert!(copy.iter().any(|c| c == "Through harmony, we transcend."));
    }

    #[test]
    fn cb1_peoples_entries_carry_verbatim_canon_mottos() {
        let want = [
            (CodexId::Human, "We endure. We choose. We become."),
            (
                CodexId::Cydruid,
                "The frame is worn. The grove is practiced. The person remains.",
            ),
            (CodexId::Quellorian, "Through harmony, we transcend."),
            (CodexId::Draek, "All will be one in the Brood."),
            (
                CodexId::Ambrosian,
                "We are the note. We are the chord. We are the song.",
            ),
        ];
        for (c, motto) in want {
            assert_eq!(c.subtitle(), motto);
            assert_eq!(c.category(), CodexCategory::Peoples);
        }
        let gdd = include_str!("../../docs/design/STARTING_AREAS_GDD.md");
        for (_, motto) in want {
            assert!(
                gdd.contains(motto),
                "{motto} missing from the starting-areas GDD"
            );
        }
    }

    #[test]
    fn cb1_bestiary_names_match_live_foe_names() {
        assert_eq!(FoeId::Prowler.name(), "Prowler");
        assert_eq!(FoeId::HeartwoodProwler.name(), "Heartwood Prowler");
        assert_eq!(FoeId::ThresholdSentry.name(), "Threshold Sentry");
        assert_eq!(FoeId::HeartwoodGrazer.name(), "Heartwood Grazer");
        assert_eq!(predator_foe(PlaceId::Sanctuary), FoeId::Prowler);
        assert_eq!(predator_foe(PlaceId::Heartwood), FoeId::HeartwoodProwler);
        assert!(!FoeId::HeartwoodGrazer.fightable());
        assert!(FoeId::ThresholdSentry.drops().contains("Scrap"));
        assert!(FoeId::Prowler.drops().contains("Hide"));
    }

    #[test]
    fn cb1_codex_key_x_has_no_collision() {
        assert_eq!(CODEX_KEY, KeyCode::KeyX);
        assert_ne!(CODEX_KEY, crate::map_minimap::MAP_KEY);
        let binds = crate::keybind_remap::KeybindMap::default();
        assert!(!codex_key_claimed(&binds));
        assert!(crate::keybind_remap::reserved_live_reason(CODEX_KEY).is_none());
        assert!(!crate::keybind_remap::FIXED_KEYS.contains(&CODEX_KEY));
        for a in crate::keybind_remap::KeybindAction::ALL {
            assert_ne!(a.default_key(), CODEX_KEY, "{a:?} defaults to X");
        }
        // No other live keyboard reader in client/src reads X.
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut readers = Vec::new();
        for e in std::fs::read_dir(&dir).unwrap().flatten() {
            let p = e.path();
            if p.extension().is_some_and(|x| x == "rs") {
                let src = std::fs::read_to_string(&p).unwrap();
                let name = p.file_name().unwrap().to_string_lossy().to_string();
                if name == "codex_bestiary.rs" || name == "keybind_remap.rs" {
                    continue;
                }
                for (i, line) in src.lines().enumerate() {
                    if line.contains("KeyCode::KeyX")
                        && (line.contains("pressed")
                            || line.contains("Input") && line.contains("just"))
                    {
                        readers.push(format!("{name}:{}", i + 1));
                    }
                }
            }
        }
        assert!(readers.is_empty(), "X already read by {readers:?}");
    }

    #[test]
    fn cb1_x_toggles_panel_and_yields_to_a_rebound_action() {
        let mut app = harness();
        assert!(!st(&app).open);
        assert_eq!(root_vis(&mut app), Visibility::Hidden);
        tap(&mut app, CODEX_KEY);
        assert!(st(&app).open);
        assert_eq!(root_vis(&mut app), Visibility::Visible);
        tap(&mut app, CODEX_KEY);
        assert!(!st(&app).open, "X toggles closed");
        assert_eq!(root_vis(&mut app), Visibility::Hidden);
        assert_eq!(
            app.world_mut()
                .resource_mut::<crate::keybind_remap::KeybindMap>()
                .rebind(crate::keybind_remap::KeybindAction::Bandage, KeyCode::KeyX),
            crate::keybind_remap::RebindOutcome::Bound
        );
        tap(&mut app, CODEX_KEY);
        assert!(!st(&app).open, "a rebound X keeps its action");
    }

    #[test]
    fn cb1_esc_closes_codex_before_pause_and_is_consumed() {
        let mut app = harness();
        tap(&mut app, CODEX_KEY);
        assert!(st(&app).open);
        tap(&mut app, KeyCode::Escape);
        assert!(!st(&app).open, "Esc closes the Codex");
        let kb = app.world().resource::<ButtonInput<KeyCode>>();
        assert!(
            !kb.just_pressed(KeyCode::Escape) && !kb.pressed(KeyCode::Escape),
            "Esc is consumed so pause does not open"
        );
        assert_eq!(root_vis(&mut app), Visibility::Hidden);
        // Esc with the Codex closed is left alone for pause.
        tap(&mut app, KeyCode::Escape);
        assert!(!st(&app).open);
    }

    #[test]
    fn cb1_tab_switches_tabs_and_arrows_select_entries() {
        let mut app = harness();
        tap(&mut app, CODEX_KEY);
        assert_eq!(st(&app).tab, CodexTab::Bestiary);
        tap(&mut app, KeyCode::Tab);
        assert_eq!(st(&app).tab, CodexTab::Lore);
        tap(&mut app, KeyCode::ArrowDown);
        assert_eq!(st(&app).lore_sel, 1);
        tap(&mut app, KeyCode::ArrowUp);
        assert_eq!(st(&app).lore_sel, 0);
        tap(&mut app, KeyCode::ArrowUp);
        assert_eq!(st(&app).lore_sel, CodexId::ALL.len() - 1, "wraps");
        tap(&mut app, KeyCode::Tab);
        assert_eq!(st(&app).tab, CodexTab::Bestiary);
        tap(&mut app, KeyCode::ArrowDown);
        assert_eq!(st(&app).beast_sel, 1);
        assert_eq!(
            st(&app).lore_sel,
            CodexId::ALL.len() - 1,
            "tabs keep their own selection"
        );
        // Tab with the Codex closed does not switch tabs.
        tap(&mut app, CODEX_KEY);
        tap(&mut app, KeyCode::Tab);
        assert_eq!(st(&app).tab, CodexTab::Bestiary);
    }

    #[test]
    fn cb1_category_filter_narrows_lore_rows() {
        let mut s = CodexState {
            tab: CodexTab::Lore,
            ..Default::default()
        };
        assert_eq!(s.row_count(), 14);
        s.cycle_filter();
        assert_eq!(s.filter.label(), "Peoples");
        assert_eq!(s.visible_lore().len(), 5);
        s.cycle_filter();
        assert_eq!(s.visible_lore().len(), 4);
        assert!(s
            .visible_lore()
            .iter()
            .all(|c| c.category() == CodexCategory::Places));
        s.cycle_filter();
        assert_eq!(s.visible_lore().len(), 5);
        assert!(s.visible_lore().contains(&CodexId::OrinHollowell));
        s.cycle_filter();
        assert_eq!(s.filter, CodexFilter::All);
        assert_eq!(s.row_count(), 14);

        let mut app = harness();
        tap(&mut app, CODEX_KEY);
        tap(&mut app, KeyCode::Tab);
        tap(&mut app, KeyCode::KeyF);
        assert_eq!(st(&app).filter.label(), "Peoples");
        let btn = app
            .world_mut()
            .query_filtered::<Entity, With<CodexFilterBtn>>()
            .single(app.world())
            .unwrap();
        app.world_mut().entity_mut(btn).insert(Pressed);
        app.update();
        assert_eq!(st(&app).filter.label(), "Places", "clicking Filter cycles");
    }

    #[test]
    fn cb1_starting_people_and_sanctuary_prime_open_from_the_start() {
        let app = harness();
        let s = st(&app);
        assert!(s.lore_found(CodexId::Human));
        assert!(s.lore_found(CodexId::SanctuaryPrime));
        assert!(s.lore_found(CodexId::Coalition));
        assert!(!s.lore_found(CodexId::Draek));
        assert!(!s.lore_found(CodexId::AbyssalDepths));
        assert_eq!(s.bestiary_progress(), (0, 4));
        assert!(s.lore_progress().0 >= 3);
        assert!(s.progress_line().starts_with("Bestiary 0/4  ·  Codex "));

        let mut app = harness();
        set_people(&mut app, Lineage::Cydruid);
        let s = st(&app);
        assert!(s.lore_found(CodexId::Cydruid));
        assert!(s.lore_found(CodexId::VerdantHeartwood));
        assert!(s.lore_found(CodexId::OrinHollowell));
        assert!(s.lore_found(CodexId::SanctuaryPrime));
    }

    #[test]
    fn cb1_visiting_places_unlocks_place_entries() {
        let mut app = harness();
        assert!(!st(&app).lore_found(CodexId::VerdantHeartwood));
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Heartwood;
        app.update();
        assert!(st(&app).lore_found(CodexId::VerdantHeartwood));
        assert!(
            !st(&app).lore_found(CodexId::Threshold),
            "Threshold is the Quellorian post"
        );
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Depths;
        app.update();
        assert!(st(&app).lore_found(CodexId::AbyssalDepths));
        assert_eq!(
            place_entries(PlaceId::Heartwood, PeoplesId::Quellorian),
            vec![CodexId::VerdantHeartwood, CodexId::Threshold]
        );
    }

    #[test]
    fn cb1_talking_to_the_quest_giver_unlocks_lore() {
        let mut app = harness();
        set_people(&mut app, Lineage::Ambrosian);
        app.world_mut().resource_mut::<CodexState>().lore[CodexId::Ambrosian.index()] = false;
        app.world_mut()
            .resource_mut::<StartingQuestState>()
            .dialogue_open = true;
        app.update();
        let s = st(&app);
        assert!(s.lore_found(CodexId::Ambrosian));
        assert!(s.lore_found(CodexId::PrismChoir));
        assert_eq!(
            talk_entries(PeoplesId::Draek),
            vec![CodexId::Draek, CodexId::DraekDominion]
        );
    }

    #[test]
    fn cb1_defeating_a_foe_unlocks_entry_and_counts_kills() {
        let mut app = harness();
        app.world_mut().resource_mut::<CombatState>().predator_taken = HEALTH_FOR_TEST;
        app.update();
        let s = st(&app);
        assert!(
            s.foe_found(FoeId::Prowler),
            "Sanctuary predator is the Prowler"
        );
        assert_eq!(s.kills_of(FoeId::Prowler), 1);
        assert!(!s.foe_found(FoeId::HeartwoodProwler));
        let toast = s.toast.clone().expect("first discovery toast");
        assert_eq!(toast.line, "Bestiary: Prowler discovered");
        // Still down: no double count.
        app.update();
        app.update();
        assert_eq!(st(&app).kills_of(FoeId::Prowler), 1);
        // Respawns, then dies again in Heartwood.
        app.world_mut().resource_mut::<CombatState>().predator_taken = 0;
        app.update();
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Heartwood;
        app.world_mut().resource_mut::<CombatState>().predator_taken = HEALTH_FOR_TEST;
        app.update();
        let s = st(&app);
        assert_eq!(s.kills_of(FoeId::Prowler), 1);
        assert_eq!(s.kills_of(FoeId::HeartwoodProwler), 1);
        assert!(s.foe_found(FoeId::HeartwoodProwler));
    }

    const HEALTH_FOR_TEST: u32 = crate::combat_core::HEALTH;

    #[test]
    fn cb1_sentry_kills_count_and_already_down_foes_do_not() {
        let mut app = harness();
        // A Sentry already down when tracking starts is not a new kill.
        let mut app2 = App::new();
        app2.add_plugins(MinimalPlugins)
            .add_plugins(CodexBestiaryPlugin)
            .insert_resource(DroidState {
                taken: crate::combat_core::HEALTH,
                ..Default::default()
            })
            .insert_resource(LaunchDoor::InYard);
        app2.update();
        app2.update();
        assert_eq!(st(&app2).kills_of(FoeId::ThresholdSentry), 0);

        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Heartwood;
        app.update();
        app.world_mut().resource_mut::<DroidState>().taken = crate::combat_core::HEALTH;
        app.update();
        let s = st(&app);
        assert!(s.foe_found(FoeId::ThresholdSentry));
        assert_eq!(s.kills_of(FoeId::ThresholdSentry), 1);
        app.world_mut().resource_mut::<DroidState>().taken = 0;
        app.update();
        app.world_mut().resource_mut::<DroidState>().taken = crate::combat_core::HEALTH;
        app.update();
        assert_eq!(st(&app).kills_of(FoeId::ThresholdSentry), 2);
    }

    #[test]
    fn cb1_heartwood_grazer_unlocks_by_sight() {
        let mut app = harness();
        app.insert_resource(SoftPresence {
            position: Vec3::new(-12.0, 0.9, 10.0),
            ..Default::default()
        });
        app.world_mut()
            .spawn((Grazer, Transform::from_xyz(-12.0, 0.5, 14.0)));
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Sanctuary;
        app.update();
        assert!(
            !st(&app).foe_found(FoeId::HeartwoodGrazer),
            "Grazer lives in Heartwood"
        );
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Heartwood;
        app.update();
        let s = st(&app);
        assert!(s.foe_found(FoeId::HeartwoodGrazer));
        assert_eq!(s.kills_of(FoeId::HeartwoodGrazer), 0);
    }

    #[test]
    fn cb1_persistence_round_trips_through_isolated_file() {
        assert_eq!(
            CodexStore::default(),
            CodexStore(CodexStoreTarget::Disabled),
            "tests never touch the real user dir"
        );
        let path = temp_file("persist");
        let mut s = CodexState::default();
        s.record_kill(FoeId::ThresholdSentry);
        s.record_kill(FoeId::ThresholdSentry);
        s.discover_lore(CodexId::Taun);
        let store = CodexStore(CodexStoreTarget::File(path.clone()));
        store.save(&s.to_save()).unwrap();
        let loaded = store.load().expect("saved file loads");
        let mut back = CodexState::default();
        back.apply_save(&loaded);
        assert_eq!(back.kills_of(FoeId::ThresholdSentry), 2);
        assert!(back.foe_found(FoeId::ThresholdSentry));
        assert!(back.lore_found(CodexId::Taun));
        assert!(!back.lore_found(CodexId::Draek));

        // Through the plugin: boot loads, a new kill is written back.
        let mut app = harness();
        app.insert_resource(CodexStore(CodexStoreTarget::File(path.clone())));
        app.world_mut().resource_mut::<CodexState>().loaded = false;
        app.update();
        assert_eq!(st(&app).kills_of(FoeId::ThresholdSentry), 2);
        app.world_mut().resource_mut::<DroidState>().taken = crate::combat_core::HEALTH;
        app.update();
        let again = store.load().unwrap();
        assert!(again.kills.contains(&(FoeId::ThresholdSentry, 3)));
        let _ = std::fs::remove_file(&path);
        // Corrupt files are ignored, not fatal.
        let bad = temp_file("bad");
        std::fs::write(&bad, "{not json").unwrap();
        assert!(CodexStore(CodexStoreTarget::File(bad.clone()))
            .load()
            .is_none());
        let _ = std::fs::remove_file(&bad);
    }

    #[test]
    fn cb1_panel_shows_discovered_foe_detail_and_hides_locked_entries() {
        let mut app = harness();
        tap(&mut app, CODEX_KEY);
        let titles = texts_with::<CodexDetailTitle>(&mut app);
        assert_eq!(titles, vec![UNDISCOVERED_NAME.to_string()]);
        app.world_mut().resource_mut::<CombatState>().predator_taken = crate::combat_core::HEALTH;
        app.update();
        app.world_mut().resource_mut::<CombatState>().predator_taken = crate::combat_core::HEALTH;
        let titles = texts_with::<CodexDetailTitle>(&mut app);
        assert_eq!(titles, vec!["Prowler".to_string()]);
        let labels: Vec<String> = app
            .world_mut()
            .query::<(&CodexStatLabel, &Text)>()
            .iter(app.world())
            .map(|(l, t)| format!("{}={}", l.0, t.0))
            .collect();
        for want in ["0=Kills", "1=Habitat", "2=Known drops", "3=Tactics"] {
            assert!(
                labels.iter().any(|l| l == want),
                "{want} missing in {labels:?}"
            );
        }
        let values: Vec<String> = app
            .world_mut()
            .query::<(&CodexStatValue, &Text)>()
            .iter(app.world())
            .map(|(l, t)| format!("{}={}", l.0, t.0))
            .collect();
        assert!(values.iter().any(|v| v == "0=1"), "{values:?}");
        assert_eq!(
            texts_with::<CodexProgressText>(&mut app),
            vec![st(&app).progress_line()]
        );
        // Lore tab shows the Human page with its verbatim motto.
        tap(&mut app, KeyCode::Tab);
        assert_eq!(
            texts_with::<CodexDetailTitle>(&mut app),
            vec!["Human".to_string()]
        );
        assert_eq!(
            texts_with::<CodexDetailSub>(&mut app),
            vec!["We endure. We choose. We become.".to_string()]
        );
        assert!(texts_with::<CodexDetailBody>(&mut app)[0].contains("Independent Earth Coalition"));
    }

    #[test]
    fn cb1_mouse_clicks_select_rows_switch_tabs_and_close() {
        let mut app = harness();
        tap(&mut app, CODEX_KEY);
        let row = app
            .world_mut()
            .query::<(Entity, &CodexRow)>()
            .iter(app.world())
            .find(|(_, r)| r.0 == 2)
            .map(|(e, _)| e)
            .unwrap();
        app.world_mut().entity_mut(row).insert(Pressed);
        app.update();
        assert_eq!(st(&app).beast_sel, 2);
        app.world_mut().entity_mut(row).remove::<Pressed>();
        let tab = app
            .world_mut()
            .query::<(Entity, &CodexTabBtn)>()
            .iter(app.world())
            .find(|(_, t)| t.0 == CodexTab::Lore)
            .map(|(e, _)| e)
            .unwrap();
        app.world_mut().entity_mut(tab).insert(Pressed);
        app.update();
        assert_eq!(st(&app).tab, CodexTab::Lore);
        let close = app
            .world_mut()
            .query_filtered::<Entity, With<CodexCloseBtn>>()
            .single(app.world())
            .unwrap();
        app.world_mut().entity_mut(close).insert(Pressed);
        app.update();
        assert!(!st(&app).open, "close button closes");
        assert_eq!(root_vis(&mut app), Visibility::Hidden);
    }

    #[test]
    fn cb1_opening_codex_closes_world_map_and_respects_menus() {
        let mut app = harness();
        tap(&mut app, crate::map_minimap::MAP_KEY);
        assert!(
            app.world()
                .resource::<crate::map_minimap::MapState>()
                .world_open
        );
        tap(&mut app, CODEX_KEY);
        assert!(st(&app).open);
        assert!(
            !app.world()
                .resource::<crate::map_minimap::MapState>()
                .world_open,
            "opening the Codex closes the World Map"
        );
        tap(&mut app, CODEX_KEY);
        *app.world_mut().resource_mut::<LaunchDoor>() = LaunchDoor::Title;
        tap(&mut app, CODEX_KEY);
        assert!(!st(&app).open, "X does nothing outside the yard");
    }

    #[test]
    fn cb1_toast_fades_and_locked_rows_read_undiscovered() {
        let mut s = CodexState::default();
        assert!(s.discover_foe(FoeId::Prowler));
        assert!(!s.discover_foe(FoeId::Prowler), "no second toast");
        let (label, tag, found, _) = row_for(&s, 0).unwrap();
        assert_eq!(
            (label.as_str(), tag.as_str(), found),
            ("Prowler", "Kills 0", true)
        );
        let (label, _, found, _) = row_for(&s, 1).unwrap();
        assert_eq!((label.as_str(), found), (UNDISCOVERED_NAME, false));
        let (title, _, _, hint) = detail_for(&CodexState {
            beast_sel: 3,
            ..s.clone()
        });
        assert_eq!(title, UNDISCOVERED_NAME);
        assert!(hint.contains("Heartwood"));

        let mut app = harness();
        app.world_mut().resource_mut::<CodexState>().toast = Some(CodexToast {
            line: "Bestiary: Prowler discovered".to_string(),
            left: 0.01,
        });
        for _ in 0..5 {
            app.update();
        }
        assert!(st(&app).toast.is_none(), "toast expires");
    }
}

