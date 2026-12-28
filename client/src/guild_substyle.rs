//! GUILD-SUBSTYLE-1: racial sub-faction and group style for the unified Group panel.
//!
//! Sherif ruled on 2026-12-27 (t3681u, t3682u) that each playable race keeps its own style and
//! that sub-sections of each race get minor styles which players control and manage for their
//! own guilds, clans, gangs and corporations. This module holds the curated canon sub-styles
//! (three per playable people, fifteen in all), the heraldry choices a group may set on top
//! (emblem, division, accent trim, from docs/FACTION_HERALDRY.md section 3), and the banner
//! crest drawing used by the Style tab and the Group panel header.
//!
//! Every choice here is cosmetic. A group style never changes a stat, a yield or a permission
//! (docs/FACTION_HERALDRY.md Law 1). Everything is local and offline, so Online stays grey.

use bevy::prelude::*;
use bevy::ui::UiTransform;
use serde::{Deserialize, Serialize};

use crate::starting_quests::PeoplesId;

// --- Tinctures -----------------------------------------------------------------------------------

/// True for the heraldic metals (gold, silver, ivory, pearl) or the colours.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TinctureKind {
    Metal,
    Colour,
}

/// One curated tincture. Every value passes the no-brown/beige law.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tincture {
    pub name: &'static str,
    pub rgb: [f32; 3],
    pub kind: TinctureKind,
}

const fn metal(name: &'static str, rgb: [f32; 3]) -> Tincture {
    Tincture {
        name,
        rgb,
        kind: TinctureKind::Metal,
    }
}

const fn colour(name: &'static str, rgb: [f32; 3]) -> Tincture {
    Tincture {
        name,
        rgb,
        kind: TinctureKind::Colour,
    }
}

pub const GOLD: Tincture = metal("Gold", [0.90, 0.76, 0.36]);
pub const SILVER: Tincture = metal("Silver", [0.80, 0.84, 0.90]);
pub const IVORY: Tincture = metal("Ivory", [0.94, 0.93, 0.98]);
pub const NAVY: Tincture = colour("Navy", [0.10, 0.16, 0.36]);
pub const COALITION_BLUE: Tincture = colour("Coalition Blue", [0.20, 0.36, 0.66]);
pub const SLATE: Tincture = colour("Slate", [0.30, 0.33, 0.42]);
pub const GUNMETAL: Tincture = colour("Gunmetal", [0.21, 0.23, 0.30]);
pub const OBSIDIAN: Tincture = colour("Obsidian", [0.07, 0.06, 0.10]);
pub const CRIMSON: Tincture = colour("Crimson", [0.72, 0.10, 0.20]);
pub const BLOOD_RED: Tincture = colour("Blood Red", [0.50, 0.05, 0.12]);
pub const ROYAL_PURPLE: Tincture = colour("Royal Purple", [0.42, 0.20, 0.70]);
pub const VIOLET: Tincture = colour("Violet", [0.55, 0.36, 0.86]);
pub const INDIGO: Tincture = colour("Indigo", [0.22, 0.20, 0.48]);
pub const TEAL: Tincture = colour("Teal", [0.10, 0.52, 0.56]);
pub const CYAN: Tincture = colour("Cyan", [0.30, 0.80, 0.88]);
pub const PEARL: Tincture = metal("Pearl", [0.90, 0.86, 0.94]);
pub const BLUSH: Tincture = colour("Blush", [0.96, 0.66, 0.80]);

/// Every tincture a sub-style or accent trim may use.
pub const ALL_TINCTURES: [Tincture; 17] = [
    GOLD,
    SILVER,
    IVORY,
    NAVY,
    COALITION_BLUE,
    SLATE,
    GUNMETAL,
    OBSIDIAN,
    CRIMSON,
    BLOOD_RED,
    ROYAL_PURPLE,
    VIOLET,
    INDIGO,
    TEAL,
    CYAN,
    PEARL,
    BLUSH,
];

impl Tincture {
    pub fn color(self) -> Color {
        Color::srgb(self.rgb[0], self.rgb[1], self.rgb[2])
    }
}

fn linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// WCAG relative luminance of an sRGB triple.
pub fn luminance(rgb: [f32; 3]) -> f32 {
    0.2126 * linear(rgb[0]) + 0.7152 * linear(rgb[1]) + 0.0722 * linear(rgb[2])
}

/// WCAG contrast ratio between two sRGB triples.
pub fn contrast_ratio(a: [f32; 3], b: [f32; 3]) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

/// Rule of tincture: a metal sits on a colour and a colour sits on a metal.
pub fn honours_rule_of_tincture(a: Tincture, b: Tincture) -> bool {
    a.kind != b.kind
}

// --- Accent trim ---------------------------------------------------------------------------------

/// Accent trim choices for the banner border and crest edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccentTrim {
    #[default]
    Gold,
    Silver,
    Ivory,
    Cyan,
    Teal,
    Crimson,
    Violet,
    Blush,
}

impl AccentTrim {
    pub const ALL: [Self; 8] = [
        Self::Gold,
        Self::Silver,
        Self::Ivory,
        Self::Cyan,
        Self::Teal,
        Self::Crimson,
        Self::Violet,
        Self::Blush,
    ];

    pub const fn tincture(self) -> Tincture {
        match self {
            Self::Gold => GOLD,
            Self::Silver => SILVER,
            Self::Ivory => IVORY,
            Self::Cyan => CYAN,
            Self::Teal => TEAL,
            Self::Crimson => CRIMSON,
            Self::Violet => VIOLET,
            Self::Blush => BLUSH,
        }
    }

    pub const fn label(self) -> &'static str {
        self.tincture().name
    }
}

// --- Division ------------------------------------------------------------------------------------

/// Field divisions (docs/FACTION_HERALDRY.md section 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Division {
    #[default]
    None,
    PerPale,
    PerFess,
    Chevron,
    Quarterly,
}

impl Division {
    pub const ALL: [Self; 5] = [
        Self::None,
        Self::PerPale,
        Self::PerFess,
        Self::Chevron,
        Self::Quarterly,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::PerPale => "Per Pale",
            Self::PerFess => "Per Fess",
            Self::Chevron => "Chevron",
            Self::Quarterly => "Quarterly",
        }
    }
}

// --- Emblem --------------------------------------------------------------------------------------

/// Curated charges: the three shipped House seals (Well, Grove, Ember) plus one charge drawn
/// from each people's canon.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Emblem {
    #[default]
    Well,
    Grove,
    Ember,
    /// Human: the Stavehold gate of Sanctuary Prime.
    Stavehold,
    /// Ambrosian: the Prism Choir.
    Prism,
    /// Cydruid: the cyborg frame.
    Frame,
    /// Quellorian: the Threshold Relay.
    Relay,
    /// Draek: The Brood Spire.
    Spire,
}

impl Emblem {
    pub const ALL: [Self; 8] = [
        Self::Well,
        Self::Grove,
        Self::Ember,
        Self::Stavehold,
        Self::Prism,
        Self::Frame,
        Self::Relay,
        Self::Spire,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Well => "Well",
            Self::Grove => "Grove",
            Self::Ember => "Ember",
            Self::Stavehold => "Stavehold",
            Self::Prism => "Prism",
            Self::Frame => "Frame",
            Self::Relay => "Relay",
            Self::Spire => "Spire",
        }
    }
}

// --- Sub-styles ----------------------------------------------------------------------------------

/// One curated racial sub-faction style.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SubStyle {
    SanctuaryMarshal,
    CoalitionScavengers,
    FrontierCharter,
    PrismChoir,
    WellWardens,
    LatticeArtisans,
    StalactiteFoundry,
    FrameStewards,
    HollowCartographers,
    AetherionLuminari,
    TaunRelay,
    ResonanceDeck,
    BroodSpire,
    DominionVanguard,
    TheUnbound,
}

/// Display data and default heraldry of one sub-style.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SubStyleDef {
    pub id: SubStyle,
    pub peoples: PeoplesId,
    pub name: &'static str,
    pub meaning: &'static str,
    pub field: Tincture,
    pub division_tincture: Tincture,
    pub charge: Tincture,
    pub emblem: Emblem,
    pub division: Division,
    pub accent: AccentTrim,
}

/// Fifteen curated sub-styles, three per playable people, grounded in canon places and offices.
pub const SUB_STYLES: [SubStyleDef; 15] = [
    SubStyleDef {
        id: SubStyle::SanctuaryMarshal,
        peoples: PeoplesId::Human,
        name: "Sanctuary Marshal",
        meaning: "Civic watch of Sanctuary Prime and the Stavehold gate.",
        field: NAVY,
        division_tincture: SILVER,
        charge: GOLD,
        emblem: Emblem::Stavehold,
        division: Division::PerPale,
        accent: AccentTrim::Gold,
    },
    SubStyleDef {
        id: SubStyle::CoalitionScavengers,
        peoples: PeoplesId::Human,
        name: "Coalition Scavengers",
        meaning: "Independent Earth Coalition crews rebuilding from salvaged parts.",
        field: SLATE,
        division_tincture: SILVER,
        charge: SILVER,
        emblem: Emblem::Ember,
        division: Division::Quarterly,
        accent: AccentTrim::Silver,
    },
    SubStyleDef {
        id: SubStyle::FrontierCharter,
        peoples: PeoplesId::Human,
        name: "Frontier Charter",
        meaning: "Charter holders of the second-hour Frontier.",
        field: COALITION_BLUE,
        division_tincture: GOLD,
        charge: IVORY,
        emblem: Emblem::Stavehold,
        division: Division::PerFess,
        accent: AccentTrim::Silver,
    },
    SubStyleDef {
        id: SubStyle::PrismChoir,
        peoples: PeoplesId::Ambrosian,
        name: "Prism Choir",
        meaning: "The Ambrosian Prism Choir, voiced by Lyrisse.",
        field: ROYAL_PURPLE,
        division_tincture: PEARL,
        charge: PEARL,
        emblem: Emblem::Prism,
        division: Division::Chevron,
        accent: AccentTrim::Ivory,
    },
    SubStyleDef {
        id: SubStyle::WellWardens,
        peoples: PeoplesId::Ambrosian,
        name: "Well Wardens",
        meaning: "Wardens of The Well, the Ambrosian capital.",
        field: TEAL,
        division_tincture: PEARL,
        charge: PEARL,
        emblem: Emblem::Well,
        division: Division::None,
        accent: AccentTrim::Ivory,
    },
    SubStyleDef {
        id: SubStyle::LatticeArtisans,
        peoples: PeoplesId::Ambrosian,
        name: "Lattice Artisans",
        meaning: "Crystalline-organic artisans who keep the lattices whole.",
        field: PEARL,
        division_tincture: ROYAL_PURPLE,
        charge: ROYAL_PURPLE,
        emblem: Emblem::Prism,
        division: Division::Quarterly,
        accent: AccentTrim::Violet,
    },
    SubStyleDef {
        id: SubStyle::StalactiteFoundry,
        peoples: PeoplesId::Cydruid,
        name: "Stalactite Foundry",
        meaning: "Frame-wrights of the upside-down stalactite city.",
        field: GUNMETAL,
        division_tincture: SILVER,
        charge: SILVER,
        emblem: Emblem::Frame,
        division: Division::PerPale,
        accent: AccentTrim::Cyan,
    },
    SubStyleDef {
        id: SubStyle::FrameStewards,
        peoples: PeoplesId::Cydruid,
        name: "Frame Stewards",
        meaning: "The Frame Steward office of Verdant Heartwood.",
        field: SLATE,
        division_tincture: SILVER,
        charge: GOLD,
        emblem: Emblem::Frame,
        division: Division::PerFess,
        accent: AccentTrim::Cyan,
    },
    SubStyleDef {
        id: SubStyle::HollowCartographers,
        peoples: PeoplesId::Cydruid,
        name: "Hollow Cartographers",
        meaning: "Mappers of Earth's hollows and the careful harvest.",
        field: OBSIDIAN,
        division_tincture: SILVER,
        charge: GOLD,
        emblem: Emblem::Grove,
        division: Division::Chevron,
        accent: AccentTrim::Cyan,
    },
    SubStyleDef {
        id: SubStyle::AetherionLuminari,
        peoples: PeoplesId::Quellorian,
        name: "Aetherion Luminari",
        meaning: "The Quellorian / Aetherion Luminari Alliance.",
        field: INDIGO,
        division_tincture: IVORY,
        charge: GOLD,
        emblem: Emblem::Relay,
        division: Division::Chevron,
        accent: AccentTrim::Ivory,
    },
    SubStyleDef {
        id: SubStyle::TaunRelay,
        peoples: PeoplesId::Quellorian,
        name: "TAUN Relay",
        meaning: "Relay crews of the Auroral Unification Nexus.",
        field: COALITION_BLUE,
        division_tincture: IVORY,
        charge: SILVER,
        emblem: Emblem::Relay,
        division: Division::PerPale,
        accent: AccentTrim::Silver,
    },
    SubStyleDef {
        id: SubStyle::ResonanceDeck,
        peoples: PeoplesId::Quellorian,
        name: "Resonance Deck",
        meaning: "Deck crews of the Alliance Resonance Network.",
        field: VIOLET,
        division_tincture: IVORY,
        charge: IVORY,
        emblem: Emblem::Well,
        division: Division::Quarterly,
        accent: AccentTrim::Ivory,
    },
    SubStyleDef {
        id: SubStyle::BroodSpire,
        peoples: PeoplesId::Draek,
        name: "Brood Spire",
        meaning: "The Draek Dominion seat on The Brood Spire.",
        field: SILVER,
        division_tincture: CRIMSON,
        charge: OBSIDIAN,
        emblem: Emblem::Spire,
        division: Division::Chevron,
        accent: AccentTrim::Crimson,
    },
    SubStyleDef {
        id: SubStyle::DominionVanguard,
        peoples: PeoplesId::Draek,
        name: "Dominion Vanguard",
        meaning: "Ordered Dominion ranks under the Dominion Commander.",
        field: CRIMSON,
        division_tincture: SILVER,
        charge: SILVER,
        emblem: Emblem::Spire,
        division: Division::PerFess,
        accent: AccentTrim::Silver,
    },
    SubStyleDef {
        id: SubStyle::TheUnbound,
        peoples: PeoplesId::Draek,
        name: "The Unbound",
        meaning: "Redeemed Draeks who left the hivemind, led by Vrendak.",
        field: SILVER,
        division_tincture: TEAL,
        charge: OBSIDIAN,
        emblem: Emblem::Ember,
        division: Division::PerPale,
        accent: AccentTrim::Teal,
    },
];

impl SubStyle {
    pub const ALL: [Self; 15] = [
        Self::SanctuaryMarshal,
        Self::CoalitionScavengers,
        Self::FrontierCharter,
        Self::PrismChoir,
        Self::WellWardens,
        Self::LatticeArtisans,
        Self::StalactiteFoundry,
        Self::FrameStewards,
        Self::HollowCartographers,
        Self::AetherionLuminari,
        Self::TaunRelay,
        Self::ResonanceDeck,
        Self::BroodSpire,
        Self::DominionVanguard,
        Self::TheUnbound,
    ];

    pub fn def(self) -> &'static SubStyleDef {
        SUB_STYLES
            .iter()
            .find(|d| d.id == self)
            .unwrap_or(&SUB_STYLES[0])
    }

    /// The three sub-styles of one people, in table order.
    pub fn for_peoples(p: PeoplesId) -> [Self; 3] {
        let mut out = [Self::SanctuaryMarshal; 3];
        let mut n = 0;
        for d in SUB_STYLES.iter().filter(|d| d.peoples == p) {
            if n < 3 {
                out[n] = d.id;
                n += 1;
            }
        }
        out
    }

    /// The default sub-style of a founding people.
    pub fn default_for(p: PeoplesId) -> Self {
        Self::for_peoples(p)[0]
    }
}

/// Player-facing people name.
pub const fn peoples_label(p: PeoplesId) -> &'static str {
    match p {
        PeoplesId::Human => "Human",
        PeoplesId::Ambrosian => "Ambrosian",
        PeoplesId::Cydruid => "Cydruid",
        PeoplesId::Quellorian => "Quellorian",
        PeoplesId::Draek => "Draek",
    }
}

// --- Group style ---------------------------------------------------------------------------------

/// The look of a group. Cosmetic only.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct GroupStyle {
    #[serde(default = "default_sub")]
    pub sub: SubStyle,
    #[serde(default)]
    pub emblem: Emblem,
    #[serde(default)]
    pub division: Division,
    #[serde(default)]
    pub accent: AccentTrim,
}

fn default_sub() -> SubStyle {
    SubStyle::SanctuaryMarshal
}

impl Default for GroupStyle {
    fn default() -> Self {
        Self::of(SubStyle::SanctuaryMarshal)
    }
}

impl GroupStyle {
    /// The default heraldry of a sub-style.
    pub fn of(sub: SubStyle) -> Self {
        let d = sub.def();
        Self {
            sub,
            emblem: d.emblem,
            division: d.division,
            accent: d.accent,
        }
    }

    pub fn default_for(p: PeoplesId) -> Self {
        Self::of(SubStyle::default_for(p))
    }

    pub fn to_save(self) -> GroupStyleSave {
        GroupStyleSave {
            sub: key_of(&self.sub),
            emblem: key_of(&self.emblem),
            division: key_of(&self.division),
            accent: key_of(&self.accent),
        }
    }

    /// Reads a saved style. Unknown parts fall back to the sub-style default, and an unknown
    /// sub-style falls back to the founding people's default.
    pub fn from_save(s: &GroupStyleSave, peoples: PeoplesId) -> Self {
        let sub = from_key::<SubStyle>(&s.sub).unwrap_or_else(|| SubStyle::default_for(peoples));
        let base = Self::of(sub);
        Self {
            sub,
            emblem: from_key(&s.emblem).unwrap_or(base.emblem),
            division: from_key(&s.division).unwrap_or(base.division),
            accent: from_key(&s.accent).unwrap_or(base.accent),
        }
    }
}

/// Saved form. Plain strings, so an unknown or damaged value falls back instead of failing the
/// whole group save.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct GroupStyleSave {
    #[serde(default)]
    pub sub: String,
    #[serde(default)]
    pub emblem: String,
    #[serde(default)]
    pub division: String,
    #[serde(default)]
    pub accent: String,
}

fn key_of<T: Serialize>(v: &T) -> String {
    serde_json::to_value(v)
        .ok()
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default()
}

fn from_key<T: serde::de::DeserializeOwned>(k: &str) -> Option<T> {
    serde_json::from_value(serde_json::Value::String(k.to_string())).ok()
}

// --- Copy ----------------------------------------------------------------------------------------

pub const STYLE_TAB_LABEL: &str = "Style";
pub const STYLE_INTRO: &str =
    "Group style is cosmetic: a banner, crest and trim for your group. It never changes stats.";
pub const STYLE_RANK_LINE: &str =
    "The Leader, Deputies and Lieutenants change the group style. Members may preview.";
pub const PREVIEW_LABEL: &str = "Live preview";
pub const BROWSE_LABEL: &str = "Browse by people";
pub const SUB_STYLE_LABEL: &str = "Sub-style";
pub const EMBLEM_LABEL: &str = "Emblem";
pub const DIVISION_LABEL: &str = "Division";
pub const ACCENT_LABEL: &str = "Accent trim";

pub fn denied_notice(rank: &str) -> String {
    format!("{rank}: only the Leader, a Deputy or a Lieutenant changes the group style")
}

pub fn saved_notice(style: GroupStyle, kind: &str) -> String {
    format!(
        "{kind} style saved: {} with {} emblem",
        style.sub.def().name,
        style.emblem.label()
    )
}

/// Every player-facing string this module owns.
pub fn all_copy() -> Vec<String> {
    let mut out = vec![
        STYLE_TAB_LABEL.to_string(),
        STYLE_INTRO.to_string(),
        STYLE_RANK_LINE.to_string(),
        PREVIEW_LABEL.to_string(),
        BROWSE_LABEL.to_string(),
        SUB_STYLE_LABEL.to_string(),
        EMBLEM_LABEL.to_string(),
        DIVISION_LABEL.to_string(),
        ACCENT_LABEL.to_string(),
        denied_notice("Member"),
        saved_notice(GroupStyle::default(), "Guild"),
    ];
    for d in SUB_STYLES {
        out.push(d.name.to_string());
        out.push(d.meaning.to_string());
    }
    out.extend(Emblem::ALL.map(|e| e.label().to_string()));
    out.extend(Division::ALL.map(|d| d.label().to_string()));
    out.extend(AccentTrim::ALL.map(|a| a.label().to_string()));
    out.extend(PeoplesId::ALL.map(|p| peoples_label(p).to_string()));
    out
}

// --- Crest drawing -------------------------------------------------------------------------------

/// Which crest a drawn banner belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CrestSlot {
    /// Large live preview on the Style tab.
    Preview,
    /// Small crest in the Group panel header (saved style).
    Header,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct CrestFrame(pub CrestSlot);
#[derive(Component, Debug, Clone, Copy)]
pub struct CrestField(pub CrestSlot);
/// Division overlay pieces: 0 pale right, 1 fess bottom, 2 quarterly top-right,
/// 3 quarterly bottom-left, 4 chevron left arm, 5 chevron right arm, 6 chevron band.
#[derive(Component, Debug, Clone, Copy)]
pub struct CrestDivision(pub CrestSlot, pub u8);
/// One emblem drawing; only the chosen emblem is shown.
#[derive(Component, Debug, Clone, Copy)]
pub struct CrestEmblem(pub CrestSlot, pub Emblem);
/// A painted part of an emblem.
/// `cut`: false = charge tincture, true = field tincture (cut-outs).
/// `outline`: true = the part is drawn by its border, false = by its background.
/// Bevy 0.20 puts a BorderColor on every Node, so outline vs filled is stored here.
#[derive(Component, Debug, Clone, Copy)]
pub struct CrestEmblemPart {
    pub slot: CrestSlot,
    pub cut: bool,
    pub outline: bool,
}

fn abs(left: f32, top: f32, w: f32, h: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(left),
        top: Val::Px(top),
        width: Val::Px(w),
        height: Val::Px(h),
        ..default()
    }
}

fn pct(left: f32, top: f32, w: f32, h: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Percent(left),
        top: Val::Percent(top),
        width: Val::Percent(w),
        height: Val::Percent(h),
        ..default()
    }
}

fn turned(rot: f32) -> UiTransform {
    UiTransform {
        rotation: Rot2::radians(rot),
        ..UiTransform::IDENTITY
    }
}

/// Spawns one banner crest of the given size (px square) for a slot.
pub fn spawn_crest(p: &mut ChildSpawnerCommands, slot: CrestSlot, size: f32) {
    let trim = (size * 0.06).max(2.0);
    let inner = size - 2.0 * trim - 2.0 * (size * 0.025).max(1.0);
    p.spawn((
        CrestFrame(slot),
        Node {
            width: Val::Px(size),
            height: Val::Px(size),
            padding: UiRect::all(Val::Px(trim)),
            border: UiRect::all(Val::Px((size * 0.025).max(1.0))),
            border_radius: BorderRadius::all(Val::Px(size * 0.08)),
            flex_shrink: 0.0,
            ..default()
        },
        BackgroundColor(GOLD.color()),
        BorderColor::all(GOLD.color()),
    ))
    .with_children(|f| {
        f.spawn((
            CrestField(slot),
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                overflow: Overflow::clip(),
                border_radius: BorderRadius {
                    top_left: Val::Px(size * 0.04).into(),
                    top_right: Val::Px(size * 0.04).into(),
                    bottom_left: Val::Px(size * 0.30).into(),
                    bottom_right: Val::Px(size * 0.30).into(),
                },
                ..default()
            },
            BackgroundColor(NAVY.color()),
        ))
        .with_children(|c| {
            let mut div = |i: u8, node: Node, rot: f32| {
                c.spawn((
                    CrestDivision(slot, i),
                    node,
                    turned(rot),
                    BackgroundColor(SILVER.color()),
                    Visibility::Hidden,
                ));
            };
            div(0, pct(50.0, 0.0, 50.0, 100.0), 0.0);
            div(1, pct(0.0, 50.0, 100.0, 50.0), 0.0);
            div(2, pct(50.0, 0.0, 50.0, 50.0), 0.0);
            div(3, pct(0.0, 50.0, 50.0, 50.0), 0.0);
            // Chevron: two arms rising to a point, plus a band under them.
            let arm_w = inner * 0.17;
            let arm_h = inner * 0.80;
            div(
                4,
                abs(inner * 0.27 - arm_w * 0.5, inner * 0.26, arm_w, arm_h),
                -0.62,
            );
            div(
                5,
                abs(inner * 0.73 - arm_w * 0.5, inner * 0.26, arm_w, arm_h),
                0.62,
            );
            div(6, abs(-inner * 0.1, inner * 0.80, inner * 1.2, inner * 0.30), 0.0);
            spawn_emblems(c, slot, inner);
        });
    });
}

fn part(
    e: &mut ChildSpawnerCommands,
    slot: CrestSlot,
    cut: bool,
    mut node: Node,
    radius: BorderRadius,
    rot: f32,
    outline: Option<f32>,
) {
    node.border_radius = radius;
    if let Some(o) = outline {
        node.border = UiRect::all(Val::Px(o));
        e.spawn((
            CrestEmblemPart {
                slot,
                cut,
                outline: true,
            },
            node,
            turned(rot),
            BackgroundColor(Color::NONE),
            BorderColor::all(GOLD.color()),
        ));
    } else {
        e.spawn((
            CrestEmblemPart {
                slot,
                cut,
                outline: false,
            },
            node,
            turned(rot),
            BackgroundColor(GOLD.color()),
            BorderColor::all(Color::NONE),
        ));
    }
}

const PI4: f32 = std::f32::consts::FRAC_PI_4;

fn spawn_emblems(c: &mut ChildSpawnerCommands, slot: CrestSlot, s: f32) {
    let o = (s * 0.045).max(1.5);
    let circle = BorderRadius::all(Val::Percent(50.0));
    let none = BorderRadius::ZERO;
    for emblem in Emblem::ALL {
        c.spawn((
            CrestEmblem(slot, emblem),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            Visibility::Hidden,
        ))
        .with_children(|e| match emblem {
            // Well: a round stone ring with a dark shaft.
            Emblem::Well => {
                part(e, slot, false, abs(s * 0.22, s * 0.22, s * 0.56, s * 0.56), circle, 0.0, None);
                part(e, slot, true, abs(s * 0.36, s * 0.36, s * 0.28, s * 0.28), circle, 0.0, None);
            }
            // Grove: a seal ring holding three round nodes on a stem and bar.
            Emblem::Grove => {
                part(e, slot, false, abs(s * 0.20, s * 0.20, s * 0.60, s * 0.60), circle, 0.0, Some(o));
                part(e, slot, false, abs(s * 0.465, s * 0.40, s * 0.07, s * 0.34), none, 0.0, None);
                part(e, slot, false, abs(s * 0.32, s * 0.50, s * 0.36, s * 0.06), none, 0.0, None);
                part(e, slot, false, abs(s * 0.42, s * 0.27, s * 0.16, s * 0.16), circle, 0.0, None);
                part(e, slot, false, abs(s * 0.25, s * 0.44, s * 0.14, s * 0.14), circle, 0.0, None);
                part(e, slot, false, abs(s * 0.61, s * 0.44, s * 0.14, s * 0.14), circle, 0.0, None);
            }
            // Ember: an upright diamond over a short base bar.
            Emblem::Ember => {
                let d = s * 0.34;
                part(
                    e,
                    slot,
                    false,
                    abs(s * 0.5 - d * 0.5, s * 0.40 - d * 0.5, d, d),
                    BorderRadius::all(Val::Px(s * 0.03)),
                    PI4,
                    None,
                );
                part(e, slot, false, abs(s * 0.30, s * 0.72, s * 0.40, s * 0.07), none, 0.0, None);
            }
            // Stavehold: a gate with two side posts, a tall centre tower and a lintel.
            Emblem::Stavehold => {
                part(e, slot, false, abs(s * 0.20, s * 0.28, s * 0.12, s * 0.50), none, 0.0, None);
                part(e, slot, false, abs(s * 0.68, s * 0.28, s * 0.12, s * 0.50), none, 0.0, None);
                part(e, slot, false, abs(s * 0.40, s * 0.20, s * 0.20, s * 0.58), none, 0.0, None);
                part(e, slot, false, abs(s * 0.16, s * 0.37, s * 0.68, s * 0.08), none, 0.0, None);
                part(e, slot, true, abs(s * 0.465, s * 0.56, s * 0.07, s * 0.22), none, 0.0, None);
            }
            // Prism: a triangle outline built from three bars, with a centre ray.
            Emblem::Prism => {
                let t = s * 0.07;
                part(e, slot, false, abs(s * 0.20, s * 0.66, s * 0.60, t), none, 0.0, None);
                part(e, slot, false, abs(s * 0.30, s * 0.25, t, s * 0.48), none, -0.52, None);
                part(e, slot, false, abs(s * 0.63, s * 0.25, t, s * 0.48), none, 0.52, None);
                part(e, slot, false, abs(s * 0.47, s * 0.42, s * 0.06, s * 0.20), none, 0.0, None);
            }
            // Frame: a machined square chassis with a core plate and corner bolts.
            Emblem::Frame => {
                part(
                    e,
                    slot,
                    false,
                    abs(s * 0.23, s * 0.23, s * 0.54, s * 0.54),
                    BorderRadius::all(Val::Px(s * 0.04)),
                    0.0,
                    Some(o * 1.5),
                );
                part(e, slot, false, abs(s * 0.42, s * 0.42, s * 0.16, s * 0.16), none, 0.0, None);
                for (x, y) in [(0.27, 0.27), (0.65, 0.27), (0.27, 0.65), (0.65, 0.65)] {
                    part(e, slot, true, abs(s * x, s * y, s * 0.08, s * 0.08), circle, 0.0, None);
                }
            }
            // Relay: a mast with a round dish ring and two signal bars.
            Emblem::Relay => {
                part(e, slot, false, abs(s * 0.47, s * 0.42, s * 0.06, s * 0.36), none, 0.0, None);
                part(e, slot, false, abs(s * 0.34, s * 0.76, s * 0.32, s * 0.06), none, 0.0, None);
                part(e, slot, false, abs(s * 0.38, s * 0.22, s * 0.24, s * 0.24), circle, 0.0, Some(o));
                part(e, slot, false, abs(s * 0.22, s * 0.26, s * 0.06, s * 0.18), none, 0.35, None);
                part(e, slot, false, abs(s * 0.72, s * 0.26, s * 0.06, s * 0.18), none, -0.35, None);
            }
            // Spire: a tall jagged spike with two side shards on a base bar.
            Emblem::Spire => {
                let d = s * 0.26;
                part(e, slot, false, abs(s * 0.5 - d * 0.5, s * 0.46 - d * 0.5, d, d * 1.6), none, PI4, None);
                part(e, slot, false, abs(s * 0.22, s * 0.48, s * 0.09, s * 0.28), none, -0.25, None);
                part(e, slot, false, abs(s * 0.69, s * 0.48, s * 0.09, s * 0.28), none, 0.25, None);
                part(e, slot, false, abs(s * 0.26, s * 0.78, s * 0.48, s * 0.06), none, 0.0, None);
            }
        });
    }
}

type FramePaintQ<'w, 's> = Query<
    'w,
    's,
    (
        &'static CrestFrame,
        &'static mut BackgroundColor,
        &'static mut BorderColor,
    ),
    (
        Without<CrestField>,
        Without<CrestDivision>,
        Without<CrestEmblemPart>,
        Without<crate::guild_group::GroupPanelFrame>,
        Without<crate::guild_group::StylePreviewKind>,
        Without<crate::guild_group::GroupBadge>,
        Without<crate::guild_group::StyleAccentBtn>,
        Without<crate::guild_group::StyleRaceBtn>,
        Without<crate::guild_group::StyleSubBtn>,
        Without<crate::guild_group::StyleEmblemBtn>,
        Without<crate::guild_group::StyleDivisionBtn>,
    ),
>;
type FieldPaintQ<'w, 's> = Query<
    'w,
    's,
    (&'static CrestField, &'static mut BackgroundColor),
    (Without<CrestDivision>, Without<CrestEmblemPart>),
>;
type DivPaintQ<'w, 's> = Query<
    'w,
    's,
    (
        &'static CrestDivision,
        &'static mut BackgroundColor,
        &'static mut Visibility,
    ),
    (Without<CrestEmblem>, Without<CrestEmblemPart>),
>;
type EmblemVisQ<'w, 's> =
    Query<'w, 's, (&'static CrestEmblem, &'static mut Visibility), Without<CrestDivision>>;
type PartBgQ<'w, 's> = Query<
    'w,
    's,
    (
        &'static CrestEmblemPart,
        &'static mut BackgroundColor,
        &'static mut BorderColor,
    ),
    (
        Without<CrestDivision>,
        Without<CrestField>,
        Without<CrestFrame>,
        Without<crate::guild_group::StyleAccentBtn>,
        Without<crate::guild_group::StyleRaceBtn>,
        Without<crate::guild_group::StyleSubBtn>,
        Without<crate::guild_group::StyleEmblemBtn>,
        Without<crate::guild_group::StyleDivisionBtn>,
    ),
>;

/// Queries that paint the crests.
#[derive(bevy::ecs::system::SystemParam)]
pub struct CrestPaint<'w, 's> {
    frames: FramePaintQ<'w, 's>,
    fields: FieldPaintQ<'w, 's>,
    divs: DivPaintQ<'w, 's>,
    emblems: EmblemVisQ<'w, 's>,
    parts: PartBgQ<'w, 's>,
}

impl CrestPaint<'_, '_> {
    /// Paints every crest in a slot with a style.
    pub fn paint(&mut self, slot: CrestSlot, style: GroupStyle) {
        let d = style.sub.def();
        let accent = style.accent.tincture().color();
        let field = d.field.color();
        let div = d.division_tincture.color();
        let charge = d.charge.color();
        for (f, mut bg, mut bc) in self.frames.iter_mut() {
            if f.0 == slot {
                *bg = BackgroundColor(accent);
                *bc = BorderColor::all(accent);
            }
        }
        for (f, mut bg) in self.fields.iter_mut() {
            if f.0 == slot {
                *bg = BackgroundColor(field);
            }
        }
        for (cd, mut bg, mut vis) in self.divs.iter_mut() {
            if cd.0 != slot {
                continue;
            }
            *bg = BackgroundColor(div);
            let on = match style.division {
                Division::None => false,
                Division::PerPale => cd.1 == 0,
                Division::PerFess => cd.1 == 1,
                Division::Quarterly => cd.1 == 2 || cd.1 == 3,
                Division::Chevron => cd.1 >= 4,
            };
            vis.set_if_neq(if on {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
        }
        for (em, mut vis) in self.emblems.iter_mut() {
            if em.0 == slot {
                vis.set_if_neq(if em.1 == style.emblem {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                });
            }
        }
        for (p, mut bg, mut bc) in self.parts.iter_mut() {
            if p.slot != slot {
                continue;
            }
            let col = if p.cut { field } else { charge };
            if p.outline {
                *bc = BorderColor::all(col);
                *bg = BackgroundColor(Color::NONE);
            } else {
                *bg = BackgroundColor(col);
                *bc = BorderColor::all(Color::NONE);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guild_substyle_fifteen_styles_three_per_people() {
        assert_eq!(SUB_STYLES.len(), 15);
        for p in PeoplesId::ALL {
            let subs = SubStyle::for_peoples(p);
            for s in subs {
                assert_eq!(s.def().peoples, p);
            }
            assert_ne!(subs[0], subs[1]);
            assert_ne!(subs[1], subs[2]);
            assert_ne!(subs[0], subs[2]);
        }
        let mut names: Vec<&str> = SUB_STYLES.iter().map(|d| d.name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), 15);
    }

    #[test]
    fn guild_substyle_no_brown_beige_in_any_tincture() {
        for t in ALL_TINCTURES {
            assert!(
                !crate::climate_plane::is_brown_beige_family(t.color()),
                "{} is brown/beige",
                t.name
            );
        }
        for a in AccentTrim::ALL {
            assert!(!crate::climate_plane::is_brown_beige_family(
                a.tincture().color()
            ));
        }
        for d in SUB_STYLES {
            for t in [d.field, d.division_tincture, d.charge, d.accent.tincture()] {
                assert!(
                    !crate::climate_plane::is_brown_beige_family(t.color()),
                    "{} uses brown/beige {}",
                    d.name,
                    t.name
                );
            }
        }
    }

    #[test]
    fn guild_substyle_defaults_honour_rule_of_tincture_and_contrast() {
        for d in SUB_STYLES {
            assert!(
                honours_rule_of_tincture(d.field, d.charge),
                "{}: charge on field breaks the rule of tincture",
                d.name
            );
            assert!(
                contrast_ratio(d.field.rgb, d.charge.rgb) >= 3.0,
                "{}: charge contrast {:.2}",
                d.name,
                contrast_ratio(d.field.rgb, d.charge.rgb)
            );
            if d.division != Division::None {
                assert!(
                    honours_rule_of_tincture(d.field, d.division_tincture),
                    "{}: division breaks the rule of tincture",
                    d.name
                );
                assert!(
                    contrast_ratio(d.field.rgb, d.division_tincture.rgb) >= 3.0,
                    "{}: division contrast {:.2}",
                    d.name,
                    contrast_ratio(d.field.rgb, d.division_tincture.rgb)
                );
            }
            assert!(
                contrast_ratio(d.field.rgb, d.accent.tincture().rgb) >= 3.0,
                "{}: accent contrast {:.2}",
                d.name,
                contrast_ratio(d.field.rgb, d.accent.tincture().rgb)
            );
        }
    }

    #[test]
    fn guild_substyle_racial_defaults_are_distinct() {
        let looks: Vec<_> = SUB_STYLES
            .iter()
            .map(|d| {
                (
                    d.field.name,
                    d.division_tincture.name,
                    d.emblem,
                    d.division,
                    d.accent,
                )
            })
            .collect();
        for i in 0..looks.len() {
            for j in (i + 1)..looks.len() {
                assert_ne!(looks[i], looks[j], "{} and {}", SUB_STYLES[i].name, SUB_STYLES[j].name);
            }
        }
    }

    #[test]
    fn guild_substyle_save_round_trip_and_lenient_fallback() {
        for s in SubStyle::ALL {
            let style = GroupStyle::of(s);
            let back = GroupStyle::from_save(&style.to_save(), PeoplesId::Human);
            assert_eq!(style, back);
        }
        let bad = GroupStyleSave {
            sub: "not_a_style".into(),
            emblem: "nope".into(),
            division: String::new(),
            accent: "??".into(),
        };
        assert_eq!(
            GroupStyle::from_save(&bad, PeoplesId::Draek),
            GroupStyle::default_for(PeoplesId::Draek)
        );
        assert_eq!(SubStyle::default_for(PeoplesId::Cydruid), SubStyle::StalactiteFoundry);
        assert_eq!(SubStyle::default_for(PeoplesId::Ambrosian), SubStyle::PrismChoir);
    }

    #[test]
    fn guild_substyle_copy_is_ascii_canon_and_single_line() {
        let banned = [
            "harmonic",
            "cydruid conclave",
            "candle",
            "bark",
            "vine",
            "treant",
        ];
        for c in all_copy() {
            assert!(c.is_ascii(), "{c}");
            assert!(!c.contains('\n'), "{c}");
            let low = c.to_lowercase();
            for b in banned {
                assert!(!low.contains(b), "{c} contains {b}");
            }
        }
    }

    #[test]
    fn guild_substyle_emblems_seed_from_house_seals() {
        assert_eq!(Emblem::Well.label(), shared::house_name::HouseName::seal_label(shared::house_name::SEAL_WELL));
        assert_eq!(Emblem::Grove.label(), shared::house_name::HouseName::seal_label(shared::house_name::SEAL_GROVE));
        assert_eq!(Emblem::Ember.label(), shared::house_name::HouseName::seal_label(shared::house_name::SEAL_EMBER));
    }
}
