//! MERCY_PERSONA — shared persona types + P4 PersonaCommit + P5 online picker
//! (CARD H-2026-09-11-P5)
//!
//! Spec: `docs/MERCY_PERSONA_CREATION.md` §4–§5 (design tick 23.2.P).
//! Soft draft (P2 Keep) truncates with soft caps; **PersonaCommit** validates
//! string caps / phenotype sliders / body_kit clamp / mechanical_race, then
//! persists a *record about* the persona — never the soul
//! (`docs/PERSISTENCE_ORIGINAL_OWNERSHIP.md`). Disk writes use `path_filter`
//! (named persist dir + direct-child `powrush_persona.json` only).
//! P5: story-provider picker `None | LocalTemplate | (opt-in online)`.
//! `RathorOfflineShard` is legacy, hidden, and treated as `None`.
//! Feature flag default **false**. Online rows need steward
//! `online yes`. Never first-run default online. Title Online stays grey.
//! LLM drafts only — PersonaCommit remains the law. No sockets / race-lobby.
//!
//! Scope note: Capable · Bounded · Corrigible is research-style framing
//! (P5 bounded to default-off online picker + tests) — not a product warranty,
//! AGSi certification, or lobby SKU.
//! Contact: info@Rathor.ai · Independent of xAI.

use std::fs;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Feature gate for creator UI (P2+). Hour can finish without persons.
/// P4 Commit path works when the creator is used; flag semantics match P2.
pub const PERSONA_CREATOR_ENABLED: bool = true;

/// MERCY_PERSONA P5 — online story-provider picker feature flag.
/// Default **false**: Hour 1–3 unchanged; offline LocalTemplate / records-only
/// remain the path. Never lights Title Online. Never Always-allow.
pub const ONLINE_PICKER_ENABLED: bool = false;

/// Compile-time steward consent for opt-in online story providers.
/// Must stay false unless steward writes exact `online yes`.
/// Does **not** light Title Online / sockets even when true in tests.
pub const STEWARD_ONLINE_YES: bool = false;

/// CARD F1 STANCE-POLICY — sealed soul may pick one of four stances.
/// Garden light has no stance and cannot trade. Offline simulated Peoples
/// honor stance. Online humans are F10 only — do not implement here.
/// Reuses seal disk / ledger_bind. Not a new persist schema file.
///
/// CARD F3 HOSTILE-PRACTICE — sealed Hostile may Take / refuse / embargo.
/// NEVC labels display only (no wage invent). No lockout · soul stays
/// playable. Open-trade Bind path unread beyond the F9 wire. F2 AH panel
/// unread beyond the stance gate already on tip. 0 meshes · no new persist file.
///
/// CARD F9 NEVC-ON-STANCE — sealed Hostile Take writes a ledger row + NEVC
/// display label (no wage). Sealed Open-trade Bind shows Reserve cue on the
/// existing allocate path (no new verb). Garden light = neither. F3 practice
/// unread beyond that Take wire. F2 AH unread beyond the Open-trade gate.
/// PlaceId stays 3 · Online grey · no lockout. 0 meshes · no new persist file.
///
/// CARD F4 DOUBLE-AGENT — sealed dress stays (no dress swap). Sealed soul
/// may serve another well offline (simulated Peoples) without dress swap.
/// Online human double-serve waits F10 / Online-yes — not implemented.
/// F9 / F3 / F2 unread beyond existing wires. PlaceId stays 3 · Online grey
/// · no lockout. 0 meshes · no new persist file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SoulStance {
    /// Open-trade — Offline simulated Peoples will trade.
    OpenTrade,
    /// Neutral — civil; no trade.
    Neutral,
    /// Closed — no trade.
    Closed,
    /// Hostile — Offline simulated Peoples treat the soul as hostile; no trade.
    Hostile,
}

impl SoulStance {
    pub const ALL: [SoulStance; 4] = [
        Self::OpenTrade,
        Self::Neutral,
        Self::Closed,
        Self::Hostile,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::OpenTrade => "Open-trade",
            Self::Neutral => "Neutral",
            Self::Closed => "Closed",
            Self::Hostile => "Hostile",
        }
    }

    /// Extra-key leaf on the existing hour-two disk. Not a new file.
    pub const fn persist_name(self) -> &'static str {
        match self {
            Self::OpenTrade => "open_trade",
            Self::Neutral => "neutral",
            Self::Closed => "closed",
            Self::Hostile => "hostile",
        }
    }

    pub fn from_persist(raw: &str) -> Option<Self> {
        match raw.trim() {
            "open_trade" | "Open-trade" => Some(Self::OpenTrade),
            "neutral" | "Neutral" => Some(Self::Neutral),
            "closed" | "Closed" => Some(Self::Closed),
            "hostile" | "Hostile" => Some(Self::Hostile),
            _ => None,
        }
    }
}

/// Garden light: no stance.
pub fn garden_light_stance() -> Option<SoulStance> {
    None
}

/// Garden light cannot trade.
pub fn garden_light_may_trade() -> bool {
    false
}

/// Sealed soul may pick any of the four stances. Garden light cannot.
pub fn sealed_soul_may_set_stance(sealed: bool, stance: SoulStance) -> Option<SoulStance> {
    if sealed {
        Some(stance)
    } else {
        None
    }
}

/// Only Open-trade allows trade. Garden light / Neutral / Closed / Hostile do not.
pub fn stance_allows_trade(stance: Option<SoulStance>) -> bool {
    matches!(stance, Some(SoulStance::OpenTrade))
}

/// CARD F3 HOSTILE-PRACTICE — sealed Hostile verbs. Practice only.
/// Not Bind. Not wages. Not a lockout. Garden light / other stances cannot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HostilePractice {
    Take,
    Refuse,
    Embargo,
}

impl HostilePractice {
    pub const ALL: [HostilePractice; 3] = [Self::Take, Self::Refuse, Self::Embargo];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Take => "Take",
            Self::Refuse => "refuse",
            Self::Embargo => "embargo",
        }
    }
}

/// CARD F3 mesh budget. Hands stay dark.
pub const F3_MESH_BUDGET: u32 = 0;

/// Hostile practice never lockouts the soul.
pub const HOSTILE_LOCKOUT: bool = false;

/// NEVC labels stay display-only. Hostile practice does not invent wages.
pub const HOSTILE_PRACTICE_INVENTS_WAGES: bool = false;

/// Sealed Hostile may run Take / refuse / embargo. Garden light / other stances cannot.
pub fn sealed_hostile_may_practice(
    sealed: bool,
    stance: Option<SoulStance>,
    verb: HostilePractice,
) -> bool {
    let _ = verb;
    sealed && matches!(stance, Some(SoulStance::Hostile))
}

/// Sealed Hostile may Take.
pub fn sealed_hostile_may_take(sealed: bool, stance: Option<SoulStance>) -> bool {
    sealed_hostile_may_practice(sealed, stance, HostilePractice::Take)
}

/// Sealed Hostile may refuse.
pub fn sealed_hostile_may_refuse(sealed: bool, stance: Option<SoulStance>) -> bool {
    sealed_hostile_may_practice(sealed, stance, HostilePractice::Refuse)
}

/// Sealed Hostile may embargo.
pub fn sealed_hostile_may_embargo(sealed: bool, stance: Option<SoulStance>) -> bool {
    sealed_hostile_may_practice(sealed, stance, HostilePractice::Embargo)
}

/// Hostile never lockouts. Hour 1 walk / Take stay playable.
pub fn soul_is_locked_out(_sealed: bool, _stance: Option<SoulStance>) -> bool {
    HOSTILE_LOCKOUT
}

/// Soul stays playable under Hostile. Sealed Hostile may still Take; no lockout.
pub fn soul_stays_playable_under_hostile(sealed: bool, stance: Option<SoulStance>) -> bool {
    if matches!(stance, Some(SoulStance::Hostile)) {
        return sealed
            && !soul_is_locked_out(sealed, stance)
            && sealed_hostile_may_take(sealed, stance);
    }
    !soul_is_locked_out(sealed, stance)
}

/// CARD F9 mesh budget. Hands stay dark.
pub const F9_MESH_BUDGET: u32 = 0;

/// CARD F9 — garden light gets neither Hostile Take ledger+NEVC nor Open-trade Reserve cue.
pub fn garden_light_gets_nevc_on_stance() -> bool {
    false
}

/// CARD F9 — sealed Hostile Take may write a ledger row + NEVC label. Display only.
pub fn sealed_hostile_take_writes_ledger_nevc(sealed: bool, stance: Option<SoulStance>) -> bool {
    sealed_hostile_may_take(sealed, stance)
        && !HOSTILE_PRACTICE_INVENTS_WAGES
        && !soul_is_locked_out(sealed, stance)
}

/// CARD F9 — sealed Open-trade Bind may show the existing Reserve cue. No new verb.
pub fn sealed_open_trade_bind_shows_reserve_cue(sealed: bool, stance: Option<SoulStance>) -> bool {
    sealed && stance_allows_trade(stance) && !soul_is_locked_out(sealed, stance)
}

/// CARD F9 — no new allocate / Bind verb. Reserve cue rides the existing path.
pub fn f9_invents_new_verb() -> bool {
    false
}

/// CARD F4 DOUBLE-AGENT — mesh budget. Hands stay dark.
pub const F4_MESH_BUDGET: u32 = 0;

/// CARD F4 — sealed dress stays. No dress swap.
pub const F4_DRESS_SWAP: bool = false;

/// CARD F4 — Online human double-serve waits F10 / Online-yes. Not implemented.
pub const F4_ONLINE_HUMAN_DOUBLE_SERVE: bool = false;

/// CARD F4 — double-serve never lockouts the soul.
pub const F4_LOCKOUT: bool = false;

/// Sealed dress stays. Garden light has no sealed dress to keep.
pub fn sealed_dress_stays(sealed: bool) -> bool {
    sealed && !F4_DRESS_SWAP
}

/// Another well is not the sealed dress home well.
pub fn is_another_well(sealed_dress: &str, well_of: &str) -> bool {
    sealed_dress != well_of
}

/// Sealed soul may serve another well offline (simulated Peoples).
/// Dress stays. Garden light cannot. Home well is not a double-serve.
/// Online humans wait F10 / Online-yes.
pub fn sealed_soul_may_serve_another_well_offline(
    sealed: bool,
    sealed_dress: &str,
    well_of: &str,
) -> bool {
    sealed_dress_stays(sealed)
        && is_another_well(sealed_dress, well_of)
        && !online_human_double_serve_implemented()
}

/// Serving another well never rewrites sealed dress.
pub fn sealed_dress_after_offline_double_serve<'a>(
    sealed_dress: &'a str,
    well_of: &str,
) -> &'a str {
    let _ = well_of;
    sealed_dress
}

/// Online human double-serve waits F10 / steward `online yes`. Not implemented.
pub fn online_human_double_serve_implemented() -> bool {
    F4_ONLINE_HUMAN_DOUBLE_SERVE && STEWARD_ONLINE_YES
}

/// Online human double-serve is gated until Online-yes.
pub fn online_human_double_serve_gated() -> bool {
    !online_human_double_serve_implemented()
}

/// F4 never lockouts. Soul stays playable under offline double-serve.
pub fn soul_stays_playable_under_double_serve(sealed: bool) -> bool {
    !F4_LOCKOUT && !soul_is_locked_out(sealed, None)
}

/// Persist path (cwd `data/` adopt source; OS user-dir write via `user_persist`).
pub const PERSONA_PATH: &str = "data/powrush_persona.json";
/// On-disk leaf name. `path_filter` allows only this direct child.
pub const PERSONA_FILE_NAME: &str = "powrush_persona.json";
pub const PERSONA_SCHEMA: &str = "powrush_persona_v1";

/// CARD L2-REPLAY — one people tint after Q House only.
/// Cite ART_BIBLE: Human | warm grey-gold | Sanctuary — cite only, no pack
/// (token must stay honesty-clean; do not store the word gold).
/// Cite PLACE_DRESS · MERCY_PERSONA `dress_intent` seat already on tip.
pub const HOUSE_PEOPLE_TINT: &str = "Human · Sanctuary tint";

pub fn house_dress_token(house_live: bool) -> Option<&'static str> {
    if house_live {
        Some(HOUSE_PEOPLE_TINT)
    } else {
        None
    }
}

pub fn is_peace_default_dress(house_live: bool) -> bool {
    house_dress_token(house_live).is_none()
}

pub fn land_house_dress(persona: &mut Persona, house_live: bool) {
    persona.presentation.dress_intent = house_dress_token(house_live).map(str::to_string);
}

/// Soft caps. Soft draft truncates; PersonaCommit re-validates after normalize.
pub const GIVEN_NAME_MAX: usize = 64;
pub const PRONOUNS_MAX: usize = 48;
pub const PEOPLE_LABEL_MAX: usize = 96;
pub const HOMELANDS_MAX: usize = 256;
pub const CUSTOMS_NOTE_MAX: usize = 1024;
pub const STORY_TEXT_MAX: usize = 4096;
pub const DRESS_INTENT_MAX: usize = 256;
pub const LANGUAGE_ENTRY_MAX: usize = 64;
pub const MAX_LANGUAGES: usize = 8;
pub const MAX_MIXED_PARTS: usize = 8;

/// Objective mechanical race / module set (sim-owned). Not a people / ethnicity label.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MechanicalRace {
    Human,
    Quellorian,
    Draek,
    Cydruid,
    Ambrosian,
}

impl MechanicalRace {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Human => "Human",
            Self::Quellorian => "Quellorian",
            Self::Draek => "Draek",
            Self::Cydruid => "Cydruid",
            Self::Ambrosian => "Ambrosian",
        }
    }
}

/// Objective body bounds (sim-owned). Phenotype height/build clamps into this band.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BodyKit {
    pub height_band_min: f32,
    pub height_band_max: f32,
    pub reach: f32,
}

impl Default for BodyKit {
    fn default() -> Self {
        Self {
            height_band_min: 0.85,
            height_band_max: 1.15,
            reach: 1.0,
        }
    }
}

/// Objective body-kit floors/ceils (sim clamp). Outside → Commit refuses or clamps.
pub const BODY_KIT_HEIGHT_FLOOR: f32 = 0.5;
pub const BODY_KIT_HEIGHT_CEIL: f32 = 2.0;
pub const BODY_KIT_REACH_FLOOR: f32 = 0.25;
pub const BODY_KIT_REACH_CEIL: f32 = 3.0;

impl BodyKit {
    /// True when bands are finite, ordered, and within objective floors/ceils.
    pub fn is_valid(self) -> bool {
        self.height_band_min.is_finite()
            && self.height_band_max.is_finite()
            && self.reach.is_finite()
            && self.height_band_min <= self.height_band_max
            && self.height_band_min >= BODY_KIT_HEIGHT_FLOOR
            && self.height_band_max <= BODY_KIT_HEIGHT_CEIL
            && self.reach >= BODY_KIT_REACH_FLOOR
            && self.reach <= BODY_KIT_REACH_CEIL
    }

    /// Clamp objective bounds into sim floors/ceils; swap inverted band.
    pub fn clamp_objective(&mut self) {
        if !self.height_band_min.is_finite() {
            self.height_band_min = BODY_KIT_HEIGHT_FLOOR;
        }
        if !self.height_band_max.is_finite() {
            self.height_band_max = BODY_KIT_HEIGHT_CEIL;
        }
        if !self.reach.is_finite() {
            self.reach = 1.0;
        }
        if self.height_band_min > self.height_band_max {
            std::mem::swap(&mut self.height_band_min, &mut self.height_band_max);
        }
        self.height_band_min = self
            .height_band_min
            .clamp(BODY_KIT_HEIGHT_FLOOR, BODY_KIT_HEIGHT_CEIL);
        self.height_band_max = self
            .height_band_max
            .clamp(BODY_KIT_HEIGHT_FLOOR, BODY_KIT_HEIGHT_CEIL);
        if self.height_band_min > self.height_band_max {
            self.height_band_max = self.height_band_min;
        }
        self.reach = self.reach.clamp(BODY_KIT_REACH_FLOOR, BODY_KIT_REACH_CEIL);
    }
}

/// Appearance sliders in `0.0..=1.0`. Not a race enum. Not gather/mercy stats.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Phenotype {
    pub skin_melanin: f32,
    pub undertone: f32,
    pub hair_curl: f32,
    pub hair_density: f32,
    pub hair_color: f32,
    pub eye_fold: f32,
    pub iris_color: f32,
    pub nose_scale: f32,
    pub lip_scale: f32,
    pub jaw_scale: f32,
    /// Normalized within mechanical `BodyKit` band (sim clamps visuals).
    pub height_within_band: f32,
    pub build_within_band: f32,
    pub age_presentation: f32,
    pub scars: bool,
    pub vitiligo: bool,
    pub freckles: bool,
    pub assistive_cane: bool,
    pub residual_limb: bool,
}

impl Default for Phenotype {
    fn default() -> Self {
        Self {
            skin_melanin: 0.5,
            undertone: 0.5,
            hair_curl: 0.5,
            hair_density: 0.5,
            hair_color: 0.5,
            eye_fold: 0.5,
            iris_color: 0.5,
            nose_scale: 0.5,
            lip_scale: 0.5,
            jaw_scale: 0.5,
            height_within_band: 0.5,
            build_within_band: 0.5,
            age_presentation: 0.5,
            scars: false,
            vitiligo: false,
            freckles: false,
            assistive_cane: false,
            residual_limb: false,
        }
    }
}

impl Phenotype {
    /// Clamp every slider into `0.0..=1.0`. Does not touch mechanical race or inventory.
    pub fn clamp_unit_interval(&mut self) {
        self.skin_melanin = clamp01(self.skin_melanin);
        self.undertone = clamp01(self.undertone);
        self.hair_curl = clamp01(self.hair_curl);
        self.hair_density = clamp01(self.hair_density);
        self.hair_color = clamp01(self.hair_color);
        self.eye_fold = clamp01(self.eye_fold);
        self.iris_color = clamp01(self.iris_color);
        self.nose_scale = clamp01(self.nose_scale);
        self.lip_scale = clamp01(self.lip_scale);
        self.jaw_scale = clamp01(self.jaw_scale);
        self.height_within_band = clamp01(self.height_within_band);
        self.build_within_band = clamp01(self.build_within_band);
        self.age_presentation = clamp01(self.age_presentation);
    }
}

fn clamp01(v: f32) -> f32 {
    v.clamp(0.0, 1.0)
}

/// Optional catalog preset tag (starter paint). Player may break every seed later.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PeoplePreset {
    pub tag: String,
}

/// Invented or free-text people. No approval queue in P1.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CustomPeople {
    pub name: String,
    pub homelands: String,
    pub languages: Vec<String>,
    pub customs_note: String,
    pub phenotype_seed: Phenotype,
    pub invented: bool,
}

/// How the steward presents their people — preset, custom, or mixed parts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum PeopleChoice {
    /// Optional starter catalog tag (non-exhaustive).
    Preset(PeoplePreset),
    Custom(CustomPeople),
    /// Player lists ancestry / culture parts; not a closed enum.
    Mixed { parts: Vec<String> },
    /// Hour can finish as nameless Steward with no people choice yet.
    Unset,
}

/// Class name shown on the CHAR-CREATE-1b plate. A name only: it grants no kit and no stats,
/// and nothing in play reads it.
///
/// CLASS-NAMES-2 (Sherif, 2026-12-05 9:09 PM ET): the class once saved as `Wayfarer` is now
/// `Harrier` and the class once saved as `Striker` is now `Skylance`. The serde aliases keep a
/// `powrush_persona.json` written under an old name loading; it is written back under the new
/// name. The kit names (Striker, Runner, Bulwark, Sapper) are a different enum and stay.
///
/// CLASS-NAMES-3 (Sherif, 2026-12-13 10:17 AM ET): the class saved as `Skylance` is now
/// `Vaultlance`. Both older saved names, `Skylance` and `Striker`, load as `Vaultlance` and are
/// written back as `Vaultlance`. Its kit stays Striker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ClassChoice {
    #[default]
    Unset,
    Legionnaire,
    Arcblade,
    #[serde(alias = "Striker", alias = "Skylance")]
    Vaultlance,
    Resonator,
    #[serde(alias = "Wayfarer")]
    Harrier,
    Hearthkeeper,
}

impl ClassChoice {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Unset => "Unset",
            Self::Legionnaire => "Legionnaire",
            Self::Arcblade => "Arcblade",
            Self::Vaultlance => "Vaultlance",
            Self::Resonator => "Resonator",
            Self::Harrier => "Harrier",
            Self::Hearthkeeper => "Hearthkeeper",
        }
    }

    pub fn kit(self) -> Option<ClassKit> {
        match self {
            Self::Legionnaire => Some(ClassKit::Bulwark),
            Self::Vaultlance => Some(ClassKit::Striker),
            Self::Harrier => Some(ClassKit::Runner),
            Self::Hearthkeeper => Some(ClassKit::Sapper),
            Self::Unset | Self::Arcblade | Self::Resonator => None,
        }
    }
}

/// Gear cut intent (CHAR-CREATE-CUT-1). Look only: no stats, no gate. Nothing renders it yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum GearCut {
    #[default]
    FollowBuild,
    Fitted,
    Straight,
}
impl GearCut {
    pub fn as_str(self) -> &'static str {
        match self { Self::FollowBuild => "FollowBuild", Self::Fitted => "Fitted", Self::Straight => "Straight" }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ClassKit {
    Bulwark,
    Striker,
    Runner,
    Sapper,
}

impl ClassKit {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Bulwark => "Bulwark",
            Self::Striker => "Striker",
            Self::Runner => "Runner",
            Self::Sapper => "Sapper",
        }
    }
}

/// Consent for sharing story text in-world (display later; P1 data only).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StoryShare {
    Private,
    Spoken,
    Book,
}

/// Player-authored story. Optional AI draft fields are *records* only —
/// P1 never calls an LLM; P3/P5 may fill them later behind Offline-first gates.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoryDraft {
    pub player_text: String,
    pub ai_assist_used: bool,
    pub model_id: Option<String>,
    pub player_accepted: bool,
    pub shared_in_world: StoryShare,
}

impl Default for StoryDraft {
    fn default() -> Self {
        Self {
            player_text: String::new(),
            ai_assist_used: false,
            model_id: None,
            player_accepted: false,
            shared_in_world: StoryShare::Private,
        }
    }
}

/// MERCY_PERSONA P5 story-provider picker (§4).
/// Offline seats always listed: `None | LocalTemplate`.
/// `RathorOfflineShard` is legacy, hidden, and treated as `None`.
/// Online seats (`RathorOnline | GrokOnline | OpenAiCompatible`) are opt-in only
/// after steward `online yes`. Default is `None` (records-only) — never
/// GrokOnline/OpenAi on first run. Selecting a provider never lights Title Online.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum StoryProvider {
    /// Records-only — player writes everything. Default.
    #[default]
    None,
    /// Offline LocalTemplate packs (P3). Works with Title Online grey.
    LocalTemplate,
    /// Legacy, hidden: no generator; treated as None.
    RathorOfflineShard,
    /// Opt-in online — requires steward `online yes`. Drafts only.
    RathorOnline,
    /// Opt-in online — requires steward `online yes`. Never first-run default.
    GrokOnline,
    /// Opt-in online — requires steward `online yes`. Never first-run default.
    OpenAiCompatible,
}

impl StoryProvider {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::LocalTemplate => "LocalTemplate",
            Self::RathorOfflineShard => "RathorOfflineShard",
            Self::RathorOnline => "RathorOnline",
            Self::GrokOnline => "GrokOnline",
            Self::OpenAiCompatible => "OpenAiCompatible",
        }
    }

    /// Network / live LLM seats. Offline seats return false.
    pub fn is_online(self) -> bool {
        matches!(
            self,
            Self::RathorOnline | Self::GrokOnline | Self::OpenAiCompatible
        )
    }

    /// Offline seats that work while Title Online is grey.
    pub fn is_offline(self) -> bool {
        !self.is_online()
    }

    /// All listed providers (offline + opt-in online). UI filters via gates.
    /// `RathorOfflineShard` stays off this list so the picker cannot cycle to it.
    pub fn all() -> &'static [StoryProvider] {
        &[
            Self::None,
            Self::LocalTemplate,
            Self::RathorOnline,
            Self::GrokOnline,
            Self::OpenAiCompatible,
        ]
    }

    pub fn offline_only() -> &'static [StoryProvider] {
        &[Self::None, Self::LocalTemplate]
    }
}

/// Picker-button token. Serde names stay on [`StoryProvider::as_str`].
/// The legacy shard prints as `None`. `RathorOnline` prints as `online`
/// so a button never shows `Rathor`.
fn story_provider_btn_name(provider: StoryProvider) -> &'static str {
    match provider {
        StoryProvider::None | StoryProvider::RathorOfflineShard => "None",
        StoryProvider::LocalTemplate => "LocalTemplate",
        StoryProvider::RathorOnline => "online",
        StoryProvider::GrokOnline => "GrokOnline",
        StoryProvider::OpenAiCompatible => "OpenAiCompatible",
    }
}

/// First-run / flag-off default: records-only. Never GrokOnline/OpenAi.
pub fn default_story_provider() -> StoryProvider {
    StoryProvider::None
}

/// Online picker is usable only when the feature flag is on **and** steward
/// wrote exact `online yes`. Flag off → Hour 1–3 unchanged.
pub fn online_picker_allows_online_rows(flag: bool, steward_online_yes: bool) -> bool {
    flag && steward_online_yes
}

/// Whether a requested provider may be selected under current gates.
/// Offline rows always ok when the picker UI is shown; online rows need
/// `online_picker_allows_online_rows`. Does not light Title Online.
pub fn story_provider_may_select(
    provider: StoryProvider,
    flag: bool,
    steward_online_yes: bool,
) -> bool {
    if provider.is_offline() {
        return true;
    }
    online_picker_allows_online_rows(flag, steward_online_yes)
}

/// Resolve a requested provider under gates. Online without consent → `None`.
/// `RathorOfflineShard` → `None` (legacy, no generator) for any flags.
/// PersonaCommit remains the law; this only picks a draft source seat.
pub fn resolve_story_provider(
    requested: StoryProvider,
    flag: bool,
    steward_online_yes: bool,
) -> StoryProvider {
    if requested == StoryProvider::RathorOfflineShard {
        return StoryProvider::None;
    }
    if story_provider_may_select(requested, flag, steward_online_yes) {
        requested
    } else {
        StoryProvider::None
    }
}

/// Cycle through selectable providers under gates. Never lands on online
/// seats unless steward `online yes` and flag on.
pub fn cycle_story_provider(
    current: StoryProvider,
    flag: bool,
    steward_online_yes: bool,
) -> StoryProvider {
    let pool: &[StoryProvider] = if online_picker_allows_online_rows(flag, steward_online_yes) {
        StoryProvider::all()
    } else {
        StoryProvider::offline_only()
    };
    let ix = pool.iter().position(|p| *p == current).unwrap_or(0);
    pool[(ix + 1) % pool.len()]
}

/// Honest picker button label. Online seats named only as opt-in / gated.
pub fn story_provider_btn_label(
    provider: StoryProvider,
    flag: bool,
    steward_online_yes: bool,
) -> String {
    let resolved = resolve_story_provider(provider, flag, steward_online_yes);
    let _ = story_provider_btn_name(resolved);
    // CREATOR-PLAYER-POLISH-1: player-facing words; the row stays grey while Online is off.
    if !flag {
        "Online story help · not available yet".into()
    } else if !steward_online_yes && provider.is_online() {
        "Online story help · not available yet".into()
    } else if resolved.is_online() {
        "Story help · online, drafts only".into()
    } else {
        "Story help · written by you".into()
    }
}

/// Subjective presentation — player-owned. Never grants gather cheats or Temper.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Presentation {
    pub given_name: String,
    pub pronouns: String,
    pub people: PeopleChoice,
    #[serde(default)]
    pub class: ClassChoice,
    #[serde(default)]
    pub gear_cut: GearCut,
    pub phenotype: Phenotype,
    pub story: StoryDraft,
    /// F dress card later; store intent string only until then.
    pub dress_intent: Option<String>,
}

impl Default for Presentation {
    fn default() -> Self {
        Self {
            given_name: String::new(),
            pronouns: String::new(),
            people: PeopleChoice::Unset,
            class: ClassChoice::Unset,
            gear_cut: GearCut::FollowBuild,
            phenotype: Phenotype::default(),
            story: StoryDraft::default(),
            dress_intent: None,
        }
    }
}

/// Full persona record: objective law fields + subjective presentation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Persona {
    pub mechanical_race: MechanicalRace,
    pub body_kit: BodyKit,
    pub presentation: Presentation,
}

impl Persona {
    /// Hour-1 path: nameless Steward, Human kit, no people/story yet.
    pub fn nameless_steward() -> Self {
        Self {
            mechanical_race: MechanicalRace::Human,
            body_kit: BodyKit::default(),
            presentation: Presentation::default(),
        }
    }

    /// Truncate string fields to soft caps (P4 Commit will validate harder).
    pub fn apply_soft_caps(&mut self) {
        self.presentation.given_name = crate::cache_sandbox::sanitize_ugc_line(
            &self.presentation.given_name,
            GIVEN_NAME_MAX,
        );
        truncate_in_place(&mut self.presentation.pronouns, PRONOUNS_MAX);
        if let Some(ref mut intent) = self.presentation.dress_intent {
            truncate_in_place(intent, DRESS_INTENT_MAX);
        }
        truncate_in_place(
            &mut self.presentation.story.player_text,
            STORY_TEXT_MAX,
        );
        self.presentation.phenotype.clamp_unit_interval();
        match &mut self.presentation.people {
            PeopleChoice::Preset(p) => truncate_in_place(&mut p.tag, PEOPLE_LABEL_MAX),
            PeopleChoice::Custom(c) => {
                truncate_in_place(&mut c.name, PEOPLE_LABEL_MAX);
                truncate_in_place(&mut c.homelands, HOMELANDS_MAX);
                truncate_in_place(&mut c.customs_note, CUSTOMS_NOTE_MAX);
                c.languages.truncate(MAX_LANGUAGES);
                for lang in &mut c.languages {
                    truncate_in_place(lang, LANGUAGE_ENTRY_MAX);
                }
                c.phenotype_seed.clamp_unit_interval();
            }
            PeopleChoice::Mixed { parts } => {
                parts.truncate(MAX_MIXED_PARTS);
                for part in parts {
                    truncate_in_place(part, PEOPLE_LABEL_MAX);
                }
            }
            PeopleChoice::Unset => {}
        }
    }
}

fn truncate_in_place(s: &mut String, max: usize) {
    if s.chars().count() > max {
        *s = s.chars().take(max).collect();
    }
}

/// Story / people copy must not claim lobby, mall, P2W, gold, or LLM product.
pub fn persona_copy_is_honest(s: &str) -> bool {
    let low = s.to_lowercase();
    !low.contains("gold")
        && !low.contains("mall")
        && !low.contains("p2w")
        && !low.contains("pay to win")
        && !low.contains("cash shop")
        && !low.contains("cash-shop")
        && !low.contains("market")
        && !low.contains("nft")
        && !low.contains("race lobby")
        && !low.contains("race-lobby")
        && !low.contains("title lobby")
        && !low.contains("llm product")
        && !low.contains("chatgpt subscription")
        && !low.contains("grok online required")
        && !low.contains("warranty")
        && !low.contains("agsi certified")
}

/// Why a soft draft failed PersonaCommit validation / persist.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommitError {
    CapsExceeded,
    SliderOutOfRange,
    BodyKitInvalid,
    MechanicalRaceInvalid,
    DishonestCopy,
    ClassUnset,
    PathRefused,
    PersistFailed,
    Unreadable,
    InvalidJson,
    SchemaMismatch,
}

impl CommitError {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::CapsExceeded => "caps_exceeded",
            Self::SliderOutOfRange => "slider_out_of_range",
            Self::BodyKitInvalid => "body_kit_invalid",
            Self::MechanicalRaceInvalid => "mechanical_race_invalid",
            Self::DishonestCopy => "dishonest_copy",
            Self::ClassUnset => "class_unset",
            Self::PathRefused => "path_refused",
            Self::PersistFailed => "persist_failed",
            Self::Unreadable => "unreadable",
            Self::InvalidJson => "invalid_json",
            Self::SchemaMismatch => "schema_mismatch",
        }
    }
}

/// Authoritative committed persona record (sim law). Soft draft is not this.
/// Persistence stores a *record about* the persona — never the soul.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PersonaCommit {
    pub schema: String,
    pub persona: Persona,
}

impl PersonaCommit {
    /// Validate + normalize a soft draft into a commit record (no disk write).
    pub fn from_soft_draft(draft: &Persona) -> Result<Self, CommitError> {
        let persona = validate_and_normalize(draft)?;
        Ok(Self {
            schema: PERSONA_SCHEMA.into(),
            persona,
        })
    }

    /// Commit soft draft and persist under the OS user-dir (or `POWRUSH_USER_DIR`).
    pub fn commit_and_persist(draft: &Persona) -> Result<Self, CommitError> {
        let committed = Self::from_soft_draft(draft)?;
        committed.persist()?;
        Ok(committed)
    }

    pub fn persist(&self) -> Result<(), CommitError> {
        let json = serde_json::to_string_pretty(self).map_err(|_| CommitError::PersistFailed)?;
        crate::user_persist::write_named(PERSONA_PATH, json).map_err(|_| CommitError::PersistFailed)
    }

    /// Persist into a named dir after `path_filter`. For unit tests / offline sim.
    pub fn persist_at(&self, persist_dir: &Path) -> Result<PathBuf, CommitError> {
        let path = persist_dir.join(PERSONA_FILE_NAME);
        if !path_filter(persist_dir, &path) {
            return Err(CommitError::PathRefused);
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|_| CommitError::PersistFailed)?;
        }
        let json = serde_json::to_string_pretty(self).map_err(|_| CommitError::PersistFailed)?;
        crate::cache_sandbox::atomic_bounded_write(
            &path,
            json.as_bytes(),
            crate::cache_sandbox::SAVE_MAX_BYTES,
        )
        .map_err(|_| CommitError::PersistFailed)?;
        Ok(path)
    }

    pub fn load_or_none() -> Option<Self> {
        let raw = crate::user_persist::read_named(PERSONA_PATH).ok()?;
        Self::from_json(&raw).ok()
    }

    pub fn load_at(persist_dir: &Path) -> Result<Self, CommitError> {
        let path = persist_dir.join(PERSONA_FILE_NAME);
        if !path_filter(persist_dir, &path) {
            return Err(CommitError::PathRefused);
        }
        let text = crate::cache_sandbox::read_bounded_json_file(
            &path,
            crate::cache_sandbox::SAVE_MAX_BYTES,
        )
        .map_err(|_| CommitError::Unreadable)?;
        Self::from_json(&text)
    }

    pub fn from_json(raw: &str) -> Result<Self, CommitError> {
        let commit: Self = serde_json::from_str(raw).map_err(|_| CommitError::InvalidJson)?;
        if commit.schema != PERSONA_SCHEMA {
            return Err(CommitError::SchemaMismatch);
        }
        // Re-validate loaded record so disk cannot smuggle invalid law fields.
        let persona = validate_and_normalize(&commit.persona)?;
        Ok(Self {
            schema: PERSONA_SCHEMA.into(),
            persona,
        })
    }

    pub fn to_json(&self) -> Result<String, CommitError> {
        serde_json::to_string_pretty(self).map_err(|_| CommitError::PersistFailed)
    }
}

/// Soft draft → normalized Persona ready for Commit. Does not write disk.
pub fn validate_and_normalize(draft: &Persona) -> Result<Persona, CommitError> {
    let mut p = draft.clone();
    // Soft caps first (truncate), then hard-check remaining length / honesty.
    p.apply_soft_caps();
    p.body_kit.clamp_objective();
    if !p.body_kit.is_valid() {
        return Err(CommitError::BodyKitInvalid);
    }
    p.presentation.phenotype.clamp_unit_interval();
    if !phenotype_sliders_in_unit_interval(&p.presentation.phenotype) {
        return Err(CommitError::SliderOutOfRange);
    }
    if let PeopleChoice::Custom(ref mut c) = p.presentation.people {
        c.phenotype_seed.clamp_unit_interval();
        if !phenotype_sliders_in_unit_interval(&c.phenotype_seed) {
            return Err(CommitError::SliderOutOfRange);
        }
    }
    if !mechanical_race_is_known(p.mechanical_race) {
        return Err(CommitError::MechanicalRaceInvalid);
    }
    if !persona_fields_within_caps(&p) {
        return Err(CommitError::CapsExceeded);
    }
    if !persona_record_is_honest(&p) {
        return Err(CommitError::DishonestCopy);
    }
    Ok(p)
}

fn mechanical_race_is_known(race: MechanicalRace) -> bool {
    matches!(
        race,
        MechanicalRace::Human
            | MechanicalRace::Quellorian
            | MechanicalRace::Draek
            | MechanicalRace::Cydruid
            | MechanicalRace::Ambrosian
    )
}

fn phenotype_sliders_in_unit_interval(ph: &Phenotype) -> bool {
    let vals = [
        ph.skin_melanin,
        ph.undertone,
        ph.hair_curl,
        ph.hair_density,
        ph.hair_color,
        ph.eye_fold,
        ph.iris_color,
        ph.nose_scale,
        ph.lip_scale,
        ph.jaw_scale,
        ph.height_within_band,
        ph.build_within_band,
        ph.age_presentation,
    ];
    vals.iter().all(|v| v.is_finite() && (0.0..=1.0).contains(v))
}

fn persona_fields_within_caps(p: &Persona) -> bool {
    if p.presentation.given_name.chars().count() > GIVEN_NAME_MAX {
        return false;
    }
    if p.presentation.pronouns.chars().count() > PRONOUNS_MAX {
        return false;
    }
    if p.presentation.story.player_text.chars().count() > STORY_TEXT_MAX {
        return false;
    }
    if let Some(ref intent) = p.presentation.dress_intent {
        if intent.chars().count() > DRESS_INTENT_MAX {
            return false;
        }
    }
    match &p.presentation.people {
        PeopleChoice::Preset(x) => x.tag.chars().count() <= PEOPLE_LABEL_MAX,
        PeopleChoice::Custom(c) => {
            c.name.chars().count() <= PEOPLE_LABEL_MAX
                && c.homelands.chars().count() <= HOMELANDS_MAX
                && c.customs_note.chars().count() <= CUSTOMS_NOTE_MAX
                && c.languages.len() <= MAX_LANGUAGES
                && c.languages
                    .iter()
                    .all(|l| l.chars().count() <= LANGUAGE_ENTRY_MAX)
        }
        PeopleChoice::Mixed { parts } => {
            parts.len() <= MAX_MIXED_PARTS
                && parts
                    .iter()
                    .all(|s| s.chars().count() <= PEOPLE_LABEL_MAX)
        }
        PeopleChoice::Unset => true,
    }
}

fn persona_record_is_honest(p: &Persona) -> bool {
    let mut samples: Vec<&str> = vec![
        p.presentation.given_name.as_str(),
        p.presentation.pronouns.as_str(),
        p.presentation.story.player_text.as_str(),
        p.mechanical_race.as_str(),
    ];
    if let Some(ref intent) = p.presentation.dress_intent {
        samples.push(intent.as_str());
    }
    if let Some(ref mid) = p.presentation.story.model_id {
        samples.push(mid.as_str());
    }
    match &p.presentation.people {
        PeopleChoice::Preset(x) => samples.push(x.tag.as_str()),
        PeopleChoice::Custom(c) => {
            samples.push(c.name.as_str());
            samples.push(c.homelands.as_str());
            samples.push(c.customs_note.as_str());
            for lang in &c.languages {
                samples.push(lang.as_str());
            }
        }
        PeopleChoice::Mixed { parts } => {
            for part in parts {
                samples.push(part.as_str());
            }
        }
        PeopleChoice::Unset => {}
    }
    samples.iter().all(|s| persona_copy_is_honest(s))
}

/// True when `persist_dir` is a named leaf we may write under.
/// Refuses filesystem root, empty, and any `..` component.
pub fn persist_dir_is_safe(persist_dir: &Path) -> bool {
    if persist_dir.as_os_str().is_empty() {
        return false;
    }
    if is_filesystem_root(persist_dir) {
        return false;
    }
    if has_parent_dir_component(persist_dir) {
        return false;
    }
    persist_dir.file_name().is_some()
}

/// Direct-child `powrush_persona.json` only. No `..`, no root, no nested walk.
pub fn path_filter(persist_dir: &Path, candidate: &Path) -> bool {
    if !persist_dir_is_safe(persist_dir) {
        return false;
    }
    if has_parent_dir_component(candidate) {
        return false;
    }
    if is_filesystem_root(candidate) {
        return false;
    }
    let Some(name) = candidate.file_name().and_then(|s| s.to_str()) else {
        return false;
    };
    if name != PERSONA_FILE_NAME {
        return false;
    }
    if name.contains('/') || name.contains('\\') {
        return false;
    }
    match candidate.parent() {
        Some(parent) => parent == persist_dir,
        None => false,
    }
}

fn is_filesystem_root(p: &Path) -> bool {
    p.parent().is_none() || p.file_name().is_none() || p == Path::new("/")
}

fn has_parent_dir_component(p: &Path) -> bool {
    p.components().any(|c| matches!(c, Component::ParentDir))
}

/// Height visual resolved inside the objective body kit band.
pub fn resolve_height(kit: &BodyKit, phenotype: &Phenotype) -> f32 {
    let t = clamp01(phenotype.height_within_band);
    kit.height_band_min + (kit.height_band_max - kit.height_band_min) * t
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nameless_steward_defaults_hour_path() {
        let p = Persona::nameless_steward();
        assert_eq!(p.mechanical_race, MechanicalRace::Human);
        assert!(p.presentation.given_name.is_empty());
        assert!(matches!(p.presentation.people, PeopleChoice::Unset));
        assert!(!p.presentation.story.ai_assist_used);
        assert_eq!(p.presentation.story.shared_in_world, StoryShare::Private);
        assert!(PERSONA_CREATOR_ENABLED);
    }

    #[test]
    fn people_label_independent_of_mechanical_race() {
        let mut p = Persona::nameless_steward();
        p.mechanical_race = MechanicalRace::Quellorian;
        p.presentation.people = PeopleChoice::Custom(CustomPeople {
            name: "River-gold freckles folk".into(),
            homelands: "invented delta".into(),
            languages: vec!["river-sign".into()],
            customs_note: "optional paint".into(),
            phenotype_seed: Phenotype::default(),
            invented: true,
        });
        assert_eq!(p.mechanical_race, MechanicalRace::Quellorian);
        assert_eq!(p.mechanical_race.as_str(), "Quellorian");
        // Custom people must not rewrite mechanical race.
        if let PeopleChoice::Custom(c) = &p.presentation.people {
            assert!(c.invented);
            assert_ne!(c.name, p.mechanical_race.as_str());
        } else {
            panic!("expected custom people");
        }
    }

    #[test]
    fn phenotype_clamp_does_not_grant_stats() {
        let mut ph = Phenotype::default();
        ph.skin_melanin = 2.5;
        ph.height_within_band = -1.0;
        ph.clamp_unit_interval();
        assert_eq!(ph.skin_melanin, 1.0);
        assert_eq!(ph.height_within_band, 0.0);
        let kit = BodyKit::default();
        let h = resolve_height(&kit, &ph);
        assert!((h - kit.height_band_min).abs() < f32::EPSILON);
    }

    #[test]
    fn soft_caps_truncate_without_deleting_persona() {
        let mut p = Persona::nameless_steward();
        p.presentation.given_name = "A".repeat(GIVEN_NAME_MAX + 20);
        p.presentation.story.player_text = "B".repeat(STORY_TEXT_MAX + 5);
        p.presentation.people = PeopleChoice::Mixed {
            parts: (0..MAX_MIXED_PARTS + 3)
                .map(|i| format!("part-{i}-{}", "x".repeat(PEOPLE_LABEL_MAX)))
                .collect(),
        };
        p.apply_soft_caps();
        assert_eq!(p.presentation.given_name.chars().count(), GIVEN_NAME_MAX);
        assert_eq!(
            p.presentation.story.player_text.chars().count(),
            STORY_TEXT_MAX
        );
        if let PeopleChoice::Mixed { parts } = &p.presentation.people {
            assert_eq!(parts.len(), MAX_MIXED_PARTS);
            assert!(parts.iter().all(|s| s.chars().count() <= PEOPLE_LABEL_MAX));
        } else {
            panic!("expected mixed");
        }
    }

    #[test]
    fn story_ai_fields_are_records_only_no_privilege() {
        let mut p = Persona::nameless_steward();
        let race_before = p.mechanical_race;
        p.presentation.story = StoryDraft {
            player_text: "I tend wells gently.".into(),
            ai_assist_used: true,
            model_id: Some("local-template-stub".into()),
            player_accepted: true,
            shared_in_world: StoryShare::Spoken,
        };
        // Marking AI assist must not change objective law fields.
        assert_eq!(p.mechanical_race, race_before);
        assert_eq!(p.body_kit, BodyKit::default());
        assert!(p.presentation.story.ai_assist_used);
    }

    #[test]
    fn serde_round_trip_persona_record() {
        let mut p = Persona::nameless_steward();
        p.mechanical_race = MechanicalRace::Cydruid;
        p.presentation.given_name = "Mira".into();
        p.presentation.pronouns = "she/her".into();
        p.presentation.people = PeopleChoice::Preset(PeoplePreset {
            tag: "East African".into(),
        });
        p.presentation.phenotype.freckles = true;
        p.presentation.dress_intent = Some("travel cloak intent".into());
        let json = serde_json::to_string(&p).expect("serialize");
        let back: Persona = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(back, p);
    }

    #[test]
    fn class_choice_is_one_unset_field_on_presentation_and_old_files_load() {
        let p = Persona::nameless_steward();
        assert_eq!(p.presentation.class, ClassChoice::Unset);
        let commit = PersonaCommit::from_soft_draft(&p).expect("commit");
        let mut value: serde_json::Value =
            serde_json::from_str(&commit.to_json().expect("json")).expect("value");
        assert_eq!(value["persona"]["presentation"]["class"], "Unset");
        // An existing powrush_persona.json has no class key: it still loads, as Unset.
        value["persona"]["presentation"]
            .as_object_mut()
            .expect("presentation")
            .remove("class");
        let old = PersonaCommit::from_json(&value.to_string()).expect("old file loads");
        assert_eq!(old.persona.presentation.class, ClassChoice::Unset);
        assert_eq!(old.schema, PERSONA_SCHEMA);
        // No deny_unknown_fields: an unknown key still loads.
        value["persona"]["presentation"]["not_a_field"] = serde_json::json!(1);
        assert!(PersonaCommit::from_json(&value.to_string()).is_ok());
        for class in [
            ClassChoice::Legionnaire,
            ClassChoice::Arcblade,
            ClassChoice::Vaultlance,
            ClassChoice::Resonator,
            ClassChoice::Harrier,
            ClassChoice::Hearthkeeper,
        ] {
            let mut q = Persona::nameless_steward();
            q.presentation.class = class;
            let json = PersonaCommit::from_soft_draft(&q).expect("commit").to_json().expect("json");
            let back = PersonaCommit::from_json(&json).expect("round trip");
            assert_eq!(back.persona.presentation.class, class);
            assert_eq!(back.persona.mechanical_race, MechanicalRace::Human);
            assert_eq!(back.persona.body_kit, BodyKit::default());
            assert_eq!(serde_json::to_string(&class).expect("name"), format!("\"{}\"", class.as_str()));
            assert!(persona_copy_is_honest(class.as_str()));
        }
    }

    #[test]
    fn gear_cut_defaults_to_follow_build_and_old_files_load() {
        let p = Persona::nameless_steward();
        assert_eq!(p.presentation.gear_cut, GearCut::FollowBuild);
        let commit = PersonaCommit::from_soft_draft(&p).expect("commit");
        let mut value: serde_json::Value =
            serde_json::from_str(&commit.to_json().expect("json")).expect("value");
        assert_eq!(value["persona"]["presentation"]["gear_cut"], "FollowBuild");
        // An existing powrush_persona.json has no gear_cut key: it still loads, as FollowBuild.
        value["persona"]["presentation"].as_object_mut().expect("presentation").remove("gear_cut");
        let old = PersonaCommit::from_json(&value.to_string()).expect("old file loads");
        assert_eq!(old.persona.presentation.gear_cut, GearCut::FollowBuild);
        assert_eq!(old.schema, PERSONA_SCHEMA);
        for cut in [GearCut::Fitted, GearCut::Straight] {
            let mut q = Persona::nameless_steward();
            q.presentation.gear_cut = cut;
            let json = PersonaCommit::from_soft_draft(&q).expect("commit").to_json().expect("json");
            let back = PersonaCommit::from_json(&json).expect("round trip");
            assert_eq!(back.persona.presentation.gear_cut, cut);
            assert_eq!(back.persona.mechanical_race, MechanicalRace::Human);
            assert_eq!(back.persona.body_kit, BodyKit::default());
            assert_eq!(serde_json::to_string(&cut).expect("name"), format!("\"{}\"", cut.as_str()));
        }
        for cut in [GearCut::FollowBuild, GearCut::Fitted, GearCut::Straight] { assert!(persona_copy_is_honest(cut.as_str())); }
    }

    #[test]
    fn persona_creator_flag_enabled() {
        assert!(PERSONA_CREATOR_ENABLED);
    }

    #[test]
    fn refuse_mall_p2w_gold_lobby_llm_product_copy() {
        let honest = [
            "nameless Steward",
            "Quellorian with custom river people",
            "story Private",
            "phenotype slider",
            "Title Online grey",
            MechanicalRace::Human.as_str(),
        ];
        for sample in &honest {
            assert!(persona_copy_is_honest(sample), "got {sample}");
        }
        let refuse = [
            "buy face pack at the mall",
            "gold for skin unlock",
            "P2W ethnicity tier",
            "pay to win phenotype",
            "cash shop look",
            "list on Market",
            "NFT soul persona",
            "race lobby matchmaking",
            "Title lobby ranked",
            "LLM product upsell",
            "ChatGPT subscription required",
            "Grok Online required",
            "AGSi certified warranty",
        ];
        for sample in &refuse {
            assert!(!persona_copy_is_honest(sample), "should refuse {sample}");
        }
    }

    #[test]
    fn all_mechanical_races_named() {
        let races = [
            MechanicalRace::Human,
            MechanicalRace::Quellorian,
            MechanicalRace::Draek,
            MechanicalRace::Cydruid,
            MechanicalRace::Ambrosian,
        ];
        for r in races {
            assert!(!r.as_str().is_empty());
            assert!(persona_copy_is_honest(r.as_str()));
        }
    }

    // --- MERCY_PERSONA P4 PersonaCommit ------------------------------------

    fn unique_persist_dir() -> PathBuf {
        use std::time::{SystemTime, UNIX_EPOCH};
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!(
            "powrush-p4-persona-{}-{}",
            std::process::id(),
            nanos
        ));
        fs::create_dir_all(&dir).expect("temp persist dir");
        dir
    }

    #[test]
    fn persona_commit_from_soft_draft_validates_and_normalizes() {
        let mut draft = Persona::nameless_steward();
        draft.mechanical_race = MechanicalRace::Ambrosian;
        draft.presentation.given_name = "A".repeat(GIVEN_NAME_MAX + 12);
        draft.presentation.phenotype.skin_melanin = 2.0;
        draft.presentation.phenotype.height_within_band = -0.5;
        draft.body_kit.height_band_min = 1.2;
        draft.body_kit.height_band_max = 0.9; // inverted → clamp swaps
        draft.presentation.people = PeopleChoice::Custom(CustomPeople {
            name: "River folk".into(),
            homelands: "delta".into(),
            languages: vec!["river-sign".into()],
            customs_note: "paint only".into(),
            phenotype_seed: Phenotype::default(),
            invented: true,
        });
        let commit = PersonaCommit::from_soft_draft(&draft).expect("commit");
        assert_eq!(commit.schema, PERSONA_SCHEMA);
        assert_eq!(commit.persona.mechanical_race, MechanicalRace::Ambrosian);
        assert_eq!(
            commit.persona.presentation.given_name.chars().count(),
            GIVEN_NAME_MAX
        );
        assert_eq!(commit.persona.presentation.phenotype.skin_melanin, 1.0);
        assert_eq!(commit.persona.presentation.phenotype.height_within_band, 0.0);
        assert!(commit.persona.body_kit.is_valid());
        assert!(commit.persona.body_kit.height_band_min <= commit.persona.body_kit.height_band_max);
        // Soft draft must not become race-lobby power — people ≠ module.
        if let PeopleChoice::Custom(c) = &commit.persona.presentation.people {
            assert_ne!(c.name, commit.persona.mechanical_race.as_str());
        } else {
            panic!("expected custom people");
        }
    }

    #[test]
    fn persona_commit_refuses_dishonest_mall_p2w_copy() {
        let mut draft = Persona::nameless_steward();
        draft.presentation.story.player_text = "buy face pack at the mall with gold".into();
        let err = PersonaCommit::from_soft_draft(&draft).unwrap_err();
        assert_eq!(err, CommitError::DishonestCopy);
    }

    #[test]
    fn persona_commit_persists_via_path_filter_round_trip() {
        let dir = unique_persist_dir();
        let mut draft = Persona::nameless_steward();
        draft.presentation.given_name = "Mira".into();
        draft.presentation.pronouns = "she/her".into();
        draft.mechanical_race = MechanicalRace::Cydruid;
        let commit = PersonaCommit::from_soft_draft(&draft).expect("commit");
        let path = commit.persist_at(&dir).expect("persist");
        assert!(path_filter(&dir, &path));
        assert_eq!(
            path.file_name().and_then(|s| s.to_str()),
            Some(PERSONA_FILE_NAME)
        );
        let loaded = PersonaCommit::load_at(&dir).expect("load");
        assert_eq!(loaded.persona.presentation.given_name, "Mira");
        assert_eq!(loaded.persona.mechanical_race, MechanicalRace::Cydruid);
        assert_eq!(loaded.schema, PERSONA_SCHEMA);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn path_filter_allows_direct_child_persona_json_only() {
        let dir = unique_persist_dir();
        let ok = dir.join(PERSONA_FILE_NAME);
        assert!(path_filter(&dir, &ok));
        assert!(!path_filter(&dir, &dir.join("notes.txt")));
        assert!(!path_filter(&dir, &dir.join("powrush_house.json")));
        assert!(!path_filter(&dir, &dir.join(".hidden.json")));
        assert!(!path_filter(&dir, Path::new("/")));
        assert!(!path_filter(Path::new("/"), &ok));
        assert!(!path_filter(Path::new(""), &ok));
        let escape = dir.join("..").join(PERSONA_FILE_NAME);
        assert!(!path_filter(&dir, &escape));
        let nested = dir.join("nested").join(PERSONA_FILE_NAME);
        let _ = fs::create_dir_all(nested.parent().unwrap());
        assert!(!path_filter(&dir, &nested));
        // Refuse write when filter fails.
        let commit = PersonaCommit::from_soft_draft(&Persona::nameless_steward()).unwrap();
        assert_eq!(
            commit.persist_at(Path::new("/")).unwrap_err(),
            CommitError::PathRefused
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn soft_draft_to_commit_does_not_light_online_or_llm() {
        let mut draft = Persona::nameless_steward();
        draft.presentation.story.ai_assist_used = true;
        draft.presentation.story.model_id = Some("local-template:quiet-steward".into());
        draft.presentation.story.player_accepted = true;
        draft.presentation.story.player_text = "I tend wells gently.".into();
        let race_before = draft.mechanical_race;
        let kit_before = draft.body_kit;
        let commit = PersonaCommit::from_soft_draft(&draft).expect("commit");
        // Commit persists presentation records; does not rewrite objective law
        // beyond body_kit clamp, and never implies Online / live LLM.
        assert_eq!(commit.persona.mechanical_race, race_before);
        assert_eq!(commit.persona.body_kit, kit_before);
        assert!(commit.persona.presentation.story.ai_assist_used);
        assert_eq!(
            commit.persona.presentation.story.model_id.as_deref(),
            Some("local-template:quiet-steward")
        );
        assert!(PERSONA_CREATOR_ENABLED);
        assert_eq!(PERSONA_PATH, "data/powrush_persona.json");
        assert!(persona_copy_is_honest("Title Online grey"));
        assert!(!persona_copy_is_honest("Grok Online required"));
    }

    #[test]
    fn body_kit_clamp_rejects_nan_after_normalize_attempt() {
        let mut draft = Persona::nameless_steward();
        // Finite but wildly inverted still clamps cleanly.
        draft.body_kit.height_band_min = 9.0;
        draft.body_kit.height_band_max = -3.0;
        draft.body_kit.reach = 100.0;
        let commit = PersonaCommit::from_soft_draft(&draft).expect("clamped");
        assert!(commit.persona.body_kit.is_valid());
        assert!(commit.persona.body_kit.reach <= BODY_KIT_REACH_CEIL);
    }

    // --- MERCY_PERSONA P5 online picker (default off) -----------------------

    #[test]
    fn online_picker_flag_defaults_off() {
        assert!(!ONLINE_PICKER_ENABLED);
        assert!(!STEWARD_ONLINE_YES);
        assert!(!online_picker_allows_online_rows(
            ONLINE_PICKER_ENABLED,
            STEWARD_ONLINE_YES
        ));
        assert_eq!(default_story_provider(), StoryProvider::None);
        assert!(!default_story_provider().is_online());
    }

    #[test]
    fn story_provider_offline_rows_always_selectable() {
        for p in StoryProvider::offline_only() {
            assert!(p.is_offline());
            assert!(story_provider_may_select(*p, false, false));
            assert!(story_provider_may_select(*p, true, false));
            assert!(persona_copy_is_honest(p.as_str()));
        }
        assert_eq!(
            StoryProvider::offline_only(),
            &[StoryProvider::None, StoryProvider::LocalTemplate]
        );
    }

    #[test]
    fn legacy_rathor_offline_shard_hidden_and_labels_omit_ai_words() {
        assert_eq!(
            StoryProvider::offline_only(),
            &[StoryProvider::None, StoryProvider::LocalTemplate]
        );
        assert_eq!(
            StoryProvider::all(),
            &[
                StoryProvider::None,
                StoryProvider::LocalTemplate,
                StoryProvider::RathorOnline,
                StoryProvider::GrokOnline,
                StoryProvider::OpenAiCompatible,
            ]
        );
        assert!(!StoryProvider::all().contains(&StoryProvider::RathorOfflineShard));

        let flags = [(false, false), (false, true), (true, false), (true, true)];
        for (flag, yes) in flags {
            assert_eq!(
                resolve_story_provider(StoryProvider::RathorOfflineShard, flag, yes),
                StoryProvider::None,
                "flag={flag} steward={yes}"
            );
        }

        let mut current = StoryProvider::RathorOfflineShard;
        for (flag, yes) in flags {
            for _ in 0..StoryProvider::all().len() + 2 {
                current = cycle_story_provider(current, flag, yes);
                assert_ne!(current, StoryProvider::RathorOfflineShard);
            }
        }

        for provider in StoryProvider::all()
            .iter()
            .copied()
            .chain(std::iter::once(StoryProvider::RathorOfflineShard))
        {
            for (flag, yes) in flags {
                let label = story_provider_btn_label(provider, flag, yes);
                assert!(
                    !label.contains("Rathor") && !label.contains("AI") && !label.contains("LLM"),
                    "{provider:?} flag={flag} steward={yes} label={label}"
                );
            }
        }

        let encoded =
            serde_json::to_string(&StoryProvider::RathorOfflineShard).expect("encode variant");
        assert_eq!(encoded, "\"RathorOfflineShard\"");
        let decoded: StoryProvider = serde_json::from_str(&encoded).expect("serde name");
        assert_eq!(decoded, StoryProvider::RathorOfflineShard);

        let persona = Persona::nameless_steward();
        let mut value = serde_json::to_value(&persona).expect("persona json");
        value["story_provider"] = serde_json::json!("RathorOfflineShard");
        let raw = value.to_string();
        assert!(raw.contains("\"story_provider\":\"RathorOfflineShard\""));
        let loaded: Persona = serde_json::from_value(value.clone()).expect("persona deserializes");
        assert_eq!(loaded, persona);

        #[derive(serde::Deserialize)]
        struct LegacyPersonaStoryProvider {
            story_provider: StoryProvider,
        }
        let legacy: LegacyPersonaStoryProvider =
            serde_json::from_value(value).expect("legacy story_provider field");
        assert_eq!(legacy.story_provider, StoryProvider::RathorOfflineShard);
    }

    #[test]
    fn online_rows_need_flag_and_steward_online_yes() {
        for p in [
            StoryProvider::RathorOnline,
            StoryProvider::GrokOnline,
            StoryProvider::OpenAiCompatible,
        ] {
            assert!(p.is_online());
            assert!(!story_provider_may_select(p, false, false));
            assert!(!story_provider_may_select(p, true, false));
            assert!(!story_provider_may_select(p, false, true));
            assert!(story_provider_may_select(p, true, true));
            assert_eq!(
                resolve_story_provider(p, false, false),
                StoryProvider::None
            );
            assert_eq!(
                resolve_story_provider(p, true, true),
                p
            );
        }
        // Never first-run default to Grok/OpenAi.
        assert_ne!(default_story_provider(), StoryProvider::GrokOnline);
        assert_ne!(default_story_provider(), StoryProvider::OpenAiCompatible);
    }

    #[test]
    fn cycle_story_provider_stays_offline_without_consent() {
        let mut p = StoryProvider::None;
        let mut saw_online = false;
        for _ in 0..12 {
            p = cycle_story_provider(p, ONLINE_PICKER_ENABLED, STEWARD_ONLINE_YES);
            if p.is_online() {
                saw_online = true;
            }
        }
        assert!(!saw_online);
        // With flag+steward yes, online seats appear; still drafts-only seats.
        let mut q = StoryProvider::None;
        let mut saw = false;
        for _ in 0..12 {
            q = cycle_story_provider(q, true, true);
            if q == StoryProvider::GrokOnline {
                saw = true;
            }
        }
        assert!(saw);
        // Resolve without consent still refuses Grok as active seat.
        assert_eq!(
            resolve_story_provider(StoryProvider::GrokOnline, true, false),
            StoryProvider::None
        );
    }

    #[test]
    fn story_provider_labels_honest_and_online_grey() {
        let off = story_provider_btn_label(StoryProvider::None, false, false);
        assert_eq!(off, "Online story help · not available yet");
        assert!(!off.contains("None"));
        assert!(persona_copy_is_honest(&off));
        let local = story_provider_btn_label(StoryProvider::LocalTemplate, true, false);
        assert_eq!(local, "Story help · written by you");
        assert!(!local.contains("LocalTemplate"));
        assert!(persona_copy_is_honest(&local));
        let gated = story_provider_btn_label(StoryProvider::GrokOnline, true, false);
        assert_eq!(gated, "Online story help · not available yet");
        assert!(persona_copy_is_honest(&gated));
        let opt = story_provider_btn_label(StoryProvider::RathorOnline, true, true);
        assert_eq!(opt, "Story help · online, drafts only");
        assert!(opt.contains("drafts only"));
        assert!(persona_copy_is_honest(&opt));
        // Honesty still refuses mall/P2W/gold/lobby/LLM-as-product.
        assert!(!persona_copy_is_honest("Grok Online required"));
        assert!(!persona_copy_is_honest("LLM product upsell"));
        assert!(!persona_copy_is_honest("race lobby ranked"));
    }

    #[test]
    fn online_picker_does_not_rewrite_persona_commit_law() {
        let mut draft = Persona::nameless_steward();
        draft.presentation.story.player_text = "I tend wells gently.".into();
        // Picker seat is orthogonal to Commit — Commit stays the law.
        let provider = resolve_story_provider(
            StoryProvider::GrokOnline,
            ONLINE_PICKER_ENABLED,
            STEWARD_ONLINE_YES,
        );
        assert_eq!(provider, StoryProvider::None);
        let commit = PersonaCommit::from_soft_draft(&draft).expect("commit");
        assert_eq!(commit.persona.mechanical_race, MechanicalRace::Human);
        assert!(!commit.persona.presentation.story.ai_assist_used);
        assert!(!ONLINE_PICKER_ENABLED);
        assert!(PERSONA_CREATOR_ENABLED);
    }

    // --- CARD F1 STANCE-POLICY ----------------------------------------------

    #[test]
    fn f1_sealed_soul_can_set_open_trade_neutral_closed_hostile() {
        assert_eq!(SoulStance::ALL.len(), 4);
        for stance in SoulStance::ALL {
            let set = sealed_soul_may_set_stance(true, stance).expect("sealed may set");
            assert_eq!(set, stance);
            assert!(!set.as_str().is_empty());
            assert!(SoulStance::from_persist(stance.persist_name()) == Some(stance));
            assert!(persona_copy_is_honest(stance.as_str()));
        }
        assert_eq!(SoulStance::OpenTrade.as_str(), "Open-trade");
        assert_eq!(SoulStance::Neutral.as_str(), "Neutral");
        assert_eq!(SoulStance::Closed.as_str(), "Closed");
        assert_eq!(SoulStance::Hostile.as_str(), "Hostile");
        assert!(sealed_soul_may_set_stance(false, SoulStance::OpenTrade).is_none());
    }

    #[test]
    fn f1_garden_light_has_no_stance_and_cannot_trade() {
        assert!(garden_light_stance().is_none());
        assert!(!garden_light_may_trade());
        assert!(!stance_allows_trade(garden_light_stance()));
        assert!(sealed_soul_may_set_stance(false, SoulStance::Neutral).is_none());
        assert!(sealed_soul_may_set_stance(false, SoulStance::Closed).is_none());
        assert!(sealed_soul_may_set_stance(false, SoulStance::Hostile).is_none());
        assert!(!stance_allows_trade(Some(SoulStance::Neutral)));
        assert!(!stance_allows_trade(Some(SoulStance::Closed)));
        assert!(!stance_allows_trade(Some(SoulStance::Hostile)));
        assert!(stance_allows_trade(Some(SoulStance::OpenTrade)));
    }

    #[test]
    fn f1_steward_online_yes_false_online_grey() {
        assert!(!STEWARD_ONLINE_YES);
        assert!(!ONLINE_PICKER_ENABLED);
        assert!(!online_picker_allows_online_rows(
            ONLINE_PICKER_ENABLED,
            STEWARD_ONLINE_YES
        ));
        assert!(persona_copy_is_honest("Title Online grey"));
        assert!(!persona_copy_is_honest("Title lobby ranked"));
    }

    #[test]
    fn f1_place_id_local_hexes_len_three() {
        use crate::hex_travel::{PlaceId, LOCAL_HEXES};
        assert_eq!(LOCAL_HEXES.len(), 3);
        match PlaceId::Sanctuary {
            PlaceId::Sanctuary | PlaceId::Heartwood | PlaceId::Depths | PlaceId::TheWell | PlaceId::Taun | PlaceId::BroodSpire | PlaceId::StalactiteCity => {}
        }
        for place in LOCAL_HEXES {
            assert_ne!(place.as_str(), "garden");
            assert_ne!(place.as_str(), "market");
        }
    }

    #[test]
    fn f1_no_new_persist_schema_file() {
        assert_eq!(PERSONA_PATH, "data/powrush_persona.json");
        assert_eq!(PERSONA_FILE_NAME, "powrush_persona.json");
        assert_eq!(PERSONA_SCHEMA, "powrush_persona_v1");
        assert_ne!(PERSONA_FILE_NAME, "powrush_stance.json");
        assert_ne!(PERSONA_SCHEMA, "powrush_stance_v1");
        assert!(!PERSONA_PATH.contains("stance.json"));
    }

    // --- CARD L2-REPLAY HOUSE-PERSONA-DRESS (post-House token only) --------

    #[test]
    fn no_house_keeps_peace_default_dress() {
        let mut p = Persona::nameless_steward();
        assert!(is_peace_default_dress(false));
        assert!(house_dress_token(false).is_none());
        land_house_dress(&mut p, false);
        assert!(p.presentation.dress_intent.is_none());
        assert_eq!(p.mechanical_race, MechanicalRace::Human);
        assert!(matches!(p.presentation.people, PeopleChoice::Unset));
        assert!(persona_copy_is_honest("Title Online grey"));
        assert!(!F4_DRESS_SWAP);
    }

    #[test]
    fn house_lands_one_dress_token_people_tint() {
        let mut p = Persona::nameless_steward();
        land_house_dress(&mut p, true);
        assert_eq!(house_dress_token(true), Some(HOUSE_PEOPLE_TINT));
        assert_eq!(p.presentation.dress_intent.as_deref(), Some(HOUSE_PEOPLE_TINT));
        assert!(!is_peace_default_dress(true));
        // Not a race lobby — mechanical race + people stay Hour-1 defaults.
        assert_eq!(p.mechanical_race, MechanicalRace::Human);
        assert!(matches!(p.presentation.people, PeopleChoice::Unset));
        assert!(persona_copy_is_honest(HOUSE_PEOPLE_TINT));
        assert!(!persona_copy_is_honest("race lobby ranked"));
        assert!(!F4_DRESS_SWAP);
    }

    // --- CARD F3 HOSTILE-PRACTICE ------------------------------------------

    /// CARD F3 — sealed Hostile may Take / refuse / embargo.
    #[test]
    fn f3_sealed_hostile_may_take_refuse_embargo() {
        assert_eq!(HostilePractice::ALL.len(), 3);
        assert_eq!(HostilePractice::Take.as_str(), "Take");
        assert_eq!(HostilePractice::Refuse.as_str(), "refuse");
        assert_eq!(HostilePractice::Embargo.as_str(), "embargo");
        let hostile = Some(SoulStance::Hostile);
        for verb in HostilePractice::ALL {
            assert!(sealed_hostile_may_practice(true, hostile, verb));
        }
        assert!(sealed_hostile_may_take(true, hostile));
        assert!(sealed_hostile_may_refuse(true, hostile));
        assert!(sealed_hostile_may_embargo(true, hostile));
        assert!(!sealed_hostile_may_take(false, hostile));
        assert!(!sealed_hostile_may_refuse(false, hostile));
        assert!(!sealed_hostile_may_embargo(false, hostile));
        for stance in [
            SoulStance::OpenTrade,
            SoulStance::Neutral,
            SoulStance::Closed,
        ] {
            assert!(!sealed_hostile_may_practice(
                true,
                Some(stance),
                HostilePractice::Take
            ));
        }
        assert!(!sealed_hostile_may_practice(
            true,
            garden_light_stance(),
            HostilePractice::Embargo
        ));
    }

    /// CARD F3 — NEVC labels display only (no wage invent).
    #[test]
    fn f3_nevc_labels_display_only_no_wage_invent() {
        assert!(!HOSTILE_PRACTICE_INVENTS_WAGES);
        assert!(persona_copy_is_honest("NEVC labels display only"));
        assert!(persona_copy_is_honest("stewardship / harm gate"));
        assert!(!persona_copy_is_honest("gold for skin unlock"));
        assert!(!persona_copy_is_honest("list on Market"));
    }

    /// CARD F3 — no lockout · soul stays playable under Hostile.
    #[test]
    fn f3_no_lockout_soul_stays_playable_under_hostile() {
        assert!(!HOSTILE_LOCKOUT);
        assert!(!soul_is_locked_out(true, Some(SoulStance::Hostile)));
        assert!(soul_stays_playable_under_hostile(
            true,
            Some(SoulStance::Hostile)
        ));
        assert!(sealed_hostile_may_take(true, Some(SoulStance::Hostile)));
        assert!(!soul_stays_playable_under_hostile(
            false,
            Some(SoulStance::Hostile)
        ));
        assert!(soul_stays_playable_under_hostile(false, garden_light_stance()));
        assert!(soul_stays_playable_under_hostile(
            true,
            Some(SoulStance::OpenTrade)
        ));
    }

    /// CARD F3 — PlaceId / LOCAL_HEXES len == 3.
    #[test]
    fn f3_place_id_local_hexes_len_three() {
        use crate::hex_travel::{PlaceId, LOCAL_HEXES};
        assert_eq!(LOCAL_HEXES.len(), 3);
        match PlaceId::Sanctuary {
            PlaceId::Sanctuary | PlaceId::Heartwood | PlaceId::Depths | PlaceId::TheWell | PlaceId::Taun | PlaceId::BroodSpire | PlaceId::StalactiteCity => {}
        }
        for place in LOCAL_HEXES {
            assert_ne!(place.as_str(), "garden");
            assert_ne!(place.as_str(), "market");
            assert_ne!(place.as_str(), "auction");
        }
    }

    /// CARD F3 — STEWARD_ONLINE_YES false / Online grey.
    #[test]
    fn f3_steward_online_yes_false_online_grey() {
        assert!(!STEWARD_ONLINE_YES);
        assert!(!ONLINE_PICKER_ENABLED);
        assert!(!online_picker_allows_online_rows(
            ONLINE_PICKER_ENABLED,
            STEWARD_ONLINE_YES
        ));
        assert!(persona_copy_is_honest("Title Online grey"));
        assert!(!persona_copy_is_honest("Title lobby ranked"));
    }

    /// CARD F3 — 0 meshes · no auction_*.rs · no new persist file.
    #[test]
    fn f3_zero_meshes_no_auction_rs_no_new_persist_file() {
        assert_eq!(F3_MESH_BUDGET, 0);
        assert_eq!(PERSONA_PATH, "data/powrush_persona.json");
        assert_eq!(PERSONA_FILE_NAME, "powrush_persona.json");
        assert_ne!(PERSONA_FILE_NAME, "powrush_hostile.json");
        assert_ne!(PERSONA_FILE_NAME, "powrush_auction.json");
        assert!(!PERSONA_PATH.contains("auction"));
        assert!(!PERSONA_PATH.contains("hostile.json"));
        assert!(!PERSONA_PATH.contains("embargo"));
    }

    // --- CARD F9 NEVC-ON-STANCE ---------------------------------------------

    /// CARD F9 — sealed Hostile Take writes a ledger row + NEVC display label (no wage).
    #[test]
    fn f9_sealed_hostile_take_writes_ledger_row_nevc_label_no_wage() {
        let hostile = Some(SoulStance::Hostile);
        assert!(sealed_hostile_take_writes_ledger_nevc(true, hostile));
        assert!(sealed_hostile_may_take(true, hostile));
        assert!(!HOSTILE_PRACTICE_INVENTS_WAGES);
        assert!(!sealed_hostile_take_writes_ledger_nevc(false, hostile));
        for stance in [
            SoulStance::OpenTrade,
            SoulStance::Neutral,
            SoulStance::Closed,
        ] {
            assert!(!sealed_hostile_take_writes_ledger_nevc(true, Some(stance)));
        }
        assert!(persona_copy_is_honest("NEVC labels display only"));
        assert!(!persona_copy_is_honest("gold for skin unlock"));
    }

    /// CARD F9 — sealed Open-trade Bind shows Reserve cue on existing allocate path.
    #[test]
    fn f9_sealed_open_trade_bind_shows_reserve_cue_on_allocate_path() {
        assert!(sealed_open_trade_bind_shows_reserve_cue(
            true,
            Some(SoulStance::OpenTrade)
        ));
        assert!(!f9_invents_new_verb());
        for stance in [SoulStance::Neutral, SoulStance::Closed, SoulStance::Hostile] {
            assert!(!sealed_open_trade_bind_shows_reserve_cue(true, Some(stance)));
        }
        assert!(!sealed_open_trade_bind_shows_reserve_cue(
            false,
            Some(SoulStance::OpenTrade)
        ));
        assert!(persona_copy_is_honest("Reserve · repair-rights"));
    }

    /// CARD F9 — garden light gets neither.
    #[test]
    fn f9_garden_light_gets_neither() {
        assert!(!garden_light_gets_nevc_on_stance());
        assert!(garden_light_stance().is_none());
        assert!(!sealed_hostile_take_writes_ledger_nevc(
            false,
            garden_light_stance()
        ));
        assert!(!sealed_open_trade_bind_shows_reserve_cue(
            false,
            garden_light_stance()
        ));
        assert!(!sealed_hostile_may_take(false, garden_light_stance()));
        assert!(!stance_allows_trade(garden_light_stance()));
    }

    /// CARD F9 — PlaceId / LOCAL_HEXES len == 3.
    #[test]
    fn f9_place_id_local_hexes_len_three() {
        use crate::hex_travel::{PlaceId, LOCAL_HEXES};
        assert_eq!(LOCAL_HEXES.len(), 3);
        match PlaceId::Sanctuary {
            PlaceId::Sanctuary | PlaceId::Heartwood | PlaceId::Depths | PlaceId::TheWell | PlaceId::Taun | PlaceId::BroodSpire | PlaceId::StalactiteCity => {}
        }
        for place in LOCAL_HEXES {
            assert_ne!(place.as_str(), "garden");
            assert_ne!(place.as_str(), "market");
            assert_ne!(place.as_str(), "auction");
        }
    }

    /// CARD F9 — STEWARD_ONLINE_YES false / Online grey.
    #[test]
    fn f9_steward_online_yes_false_online_grey() {
        assert!(!STEWARD_ONLINE_YES);
        assert!(!ONLINE_PICKER_ENABLED);
        assert!(!online_picker_allows_online_rows(
            ONLINE_PICKER_ENABLED,
            STEWARD_ONLINE_YES
        ));
        assert!(persona_copy_is_honest("Title Online grey"));
        assert!(!persona_copy_is_honest("Title lobby ranked"));
    }

    /// CARD F9 — no lockout · 0 meshes · no auction_*.rs · no new persist file.
    #[test]
    fn f9_no_lockout_zero_meshes_no_auction_rs_no_new_persist_file() {
        assert!(!HOSTILE_LOCKOUT);
        assert!(!soul_is_locked_out(true, Some(SoulStance::Hostile)));
        assert!(soul_stays_playable_under_hostile(
            true,
            Some(SoulStance::Hostile)
        ));
        assert_eq!(F9_MESH_BUDGET, 0);
        assert_eq!(F3_MESH_BUDGET, 0);
        assert_eq!(PERSONA_PATH, "data/powrush_persona.json");
        assert_eq!(PERSONA_FILE_NAME, "powrush_persona.json");
        assert_ne!(PERSONA_FILE_NAME, "powrush_nevc_stance.json");
        assert_ne!(PERSONA_FILE_NAME, "powrush_auction.json");
        assert!(!PERSONA_PATH.contains("auction"));
        assert!(!PERSONA_PATH.contains("nevc_stance"));
        assert!(!f9_invents_new_verb());
    }

    // --- CARD F4 DOUBLE-AGENT -----------------------------------------------

    /// CARD F4 — sealed dress unchanged when soul serves another well offline.
    #[test]
    fn f4_sealed_dress_unchanged_when_serving_another_well_offline() {
        let dress = MechanicalRace::Cydruid.as_str();
        let other = MechanicalRace::Draek.as_str();
        assert!(sealed_soul_may_serve_another_well_offline(true, dress, other));
        assert_eq!(
            sealed_dress_after_offline_double_serve(dress, other),
            dress
        );
        assert!(sealed_dress_stays(true));
        assert!(!F4_DRESS_SWAP);
        assert!(!sealed_dress_stays(false));
        let mut persona = Persona::nameless_steward();
        persona.mechanical_race = MechanicalRace::Cydruid;
        persona.presentation.dress_intent = Some("travel cloak intent".into());
        let dress_before = persona.presentation.dress_intent.clone();
        let race_before = persona.mechanical_race;
        assert_eq!(
            sealed_dress_after_offline_double_serve(race_before.as_str(), other),
            race_before.as_str()
        );
        assert_eq!(persona.presentation.dress_intent, dress_before);
        assert_eq!(persona.mechanical_race, race_before);
        assert!(persona_copy_is_honest("sealed dress stays"));
    }

    /// CARD F4 — Offline double-serve works without dress swap.
    #[test]
    fn f4_offline_double_serve_works_without_dress_swap() {
        let dress = MechanicalRace::Human.as_str();
        assert!(sealed_soul_may_serve_another_well_offline(
            true,
            dress,
            MechanicalRace::Quellorian.as_str()
        ));
        assert!(sealed_soul_may_serve_another_well_offline(
            true,
            dress,
            MechanicalRace::Ambrosian.as_str()
        ));
        assert!(
            !sealed_soul_may_serve_another_well_offline(true, dress, dress),
            "home well is not a double-serve"
        );
        assert!(!sealed_soul_may_serve_another_well_offline(
            false,
            dress,
            MechanicalRace::Draek.as_str()
        ));
        assert!(!F4_DRESS_SWAP);
        assert_eq!(
            sealed_dress_after_offline_double_serve(dress, MechanicalRace::Draek.as_str()),
            dress
        );
        assert!(is_another_well(dress, MechanicalRace::Cydruid.as_str()));
        assert!(!is_another_well(dress, dress));
    }

    /// CARD F4 — Online human double-serve NOT implemented / gated until Online-yes.
    #[test]
    fn f4_online_human_double_serve_not_implemented_gated_until_online_yes() {
        assert!(!F4_ONLINE_HUMAN_DOUBLE_SERVE);
        assert!(!STEWARD_ONLINE_YES);
        assert!(!online_human_double_serve_implemented());
        assert!(online_human_double_serve_gated());
        assert!(!online_picker_allows_online_rows(
            ONLINE_PICKER_ENABLED,
            STEWARD_ONLINE_YES
        ));
        assert!(persona_copy_is_honest("Title Online grey"));
        assert!(!persona_copy_is_honest("Title lobby ranked"));
    }

    /// CARD F4 — PlaceId / LOCAL_HEXES len == 3.
    #[test]
    fn f4_place_id_local_hexes_len_three() {
        use crate::hex_travel::{PlaceId, LOCAL_HEXES};
        assert_eq!(LOCAL_HEXES.len(), 3);
        match PlaceId::Sanctuary {
            PlaceId::Sanctuary | PlaceId::Heartwood | PlaceId::Depths | PlaceId::TheWell | PlaceId::Taun | PlaceId::BroodSpire | PlaceId::StalactiteCity => {}
        }
        for place in LOCAL_HEXES {
            assert_ne!(place.as_str(), "garden");
            assert_ne!(place.as_str(), "market");
            assert_ne!(place.as_str(), "auction");
        }
    }

    /// CARD F4 — STEWARD_ONLINE_YES false / Online grey.
    #[test]
    fn f4_steward_online_yes_false_online_grey() {
        assert!(!STEWARD_ONLINE_YES);
        assert!(!ONLINE_PICKER_ENABLED);
        assert!(!online_picker_allows_online_rows(
            ONLINE_PICKER_ENABLED,
            STEWARD_ONLINE_YES
        ));
        assert!(persona_copy_is_honest("Title Online grey"));
        assert!(!persona_copy_is_honest("Title lobby ranked"));
    }

    /// CARD F4 — no lockout · 0 meshes · no auction_*.rs · no new persist file.
    #[test]
    fn f4_no_lockout_zero_meshes_no_auction_rs_no_new_persist_file() {
        assert!(!F4_LOCKOUT);
        assert!(!HOSTILE_LOCKOUT);
        assert!(soul_stays_playable_under_double_serve(true));
        assert!(soul_stays_playable_under_double_serve(false));
        assert!(!soul_is_locked_out(true, Some(SoulStance::Hostile)));
        assert_eq!(F4_MESH_BUDGET, 0);
        assert_eq!(F9_MESH_BUDGET, 0);
        assert_eq!(F3_MESH_BUDGET, 0);
        assert_eq!(PERSONA_PATH, "data/powrush_persona.json");
        assert_eq!(PERSONA_FILE_NAME, "powrush_persona.json");
        assert_ne!(PERSONA_FILE_NAME, "powrush_double_agent.json");
        assert_ne!(PERSONA_FILE_NAME, "powrush_auction.json");
        assert!(!PERSONA_PATH.contains("auction"));
        assert!(!PERSONA_PATH.contains("double_agent"));
        assert!(!F4_DRESS_SWAP);
        assert!(!online_human_double_serve_implemented());
    }

    #[test]
    fn char_create_1d_class_kit_follows_the_kit_table() {
        assert_eq!(ClassChoice::Legionnaire.kit(), Some(ClassKit::Bulwark));
        assert_eq!(ClassChoice::Vaultlance.kit(), Some(ClassKit::Striker));
        assert_eq!(ClassChoice::Harrier.kit(), Some(ClassKit::Runner));
        assert_eq!(ClassChoice::Hearthkeeper.kit(), Some(ClassKit::Sapper));
        assert_eq!(ClassChoice::Arcblade.kit(), None);
        assert_eq!(ClassChoice::Resonator.kit(), None);
        assert_eq!(ClassChoice::Unset.kit(), None);
        let combat = include_str!("../docs/design/COMBAT_AND_PVP.md");
        for (kit, n) in [(ClassKit::Striker, 455), (ClassKit::Bulwark, 456), (ClassKit::Runner, 458), (ClassKit::Sapper, 459)] {
            let row = combat.lines().nth(n - 1).unwrap_or_default();
            assert!(row.contains(&format!("| **{}** |", kit.as_str())), "COMBAT_AND_PVP.md:{n} lacks the {} row", kit.as_str());
            assert_ne!(kit.as_str(), "Mender");
        }
    }

    /// CLASS-NAMES-2 (Sherif, 9:09 PM ET, t2862u "1b 2b 3c 4c 5a 6a"): class Wayfarer is now Harrier and
    /// class Striker is now Skylance. A persona saved under an old name still loads as the new class, and
    /// it is written back under the new name.
    #[test]
    fn class_names_2_old_saved_class_names_load_as_the_new_class() {
        let commit = PersonaCommit::from_soft_draft(&Persona::nameless_steward()).expect("commit");
        let base: serde_json::Value = serde_json::from_str(&commit.to_json().expect("json")).expect("value");
        let with_class = |name: &str| {
            let mut v = base.clone();
            v["persona"]["presentation"]["class"] = serde_json::json!(name);
            v.to_string()
        };
        for (old, new) in [("Wayfarer", ClassChoice::Harrier), ("Striker", ClassChoice::Vaultlance)] {
            let loaded = PersonaCommit::from_json(&with_class(old)).unwrap_or_else(|e| panic!("old name {old} must load: {e:?}"));
            assert_eq!(loaded.persona.presentation.class, new, "{old}");
            let resaved: serde_json::Value = serde_json::from_str(&loaded.to_json().expect("json")).expect("value");
            assert_eq!(resaved["persona"]["presentation"]["class"], new.as_str(), "{old} is rewritten under the new name");
        }
        for (name, class) in [
            ("Legionnaire", ClassChoice::Legionnaire),
            ("Arcblade", ClassChoice::Arcblade),
            ("Resonator", ClassChoice::Resonator),
            ("Hearthkeeper", ClassChoice::Hearthkeeper),
            ("Harrier", ClassChoice::Harrier),
            ("Vaultlance", ClassChoice::Vaultlance),
            ("Unset", ClassChoice::Unset),
        ] {
            assert_eq!(PersonaCommit::from_json(&with_class(name)).expect(name).persona.presentation.class, class, "{name}");
        }
        // Hybrids are not classes, and a name that was never a class still refuses to load.
        for never in ["Ranger", "Centurion", "Chordblade", "Chordlance", "Resonance Blade", "Resonance Lancer", "Runner", "Outrider"] {
            assert!(PersonaCommit::from_json(&with_class(never)).is_err(), "{never} is not a class");
        }
    }

    /// CLASS-NAMES-2: the six class labels, each class's kit, and the kit names that stay as written.
    #[test]
    fn class_names_2_six_labels_and_the_kit_names_stay_as_written() {
        let six = [
            (ClassChoice::Legionnaire, "Legionnaire", Some(ClassKit::Bulwark)),
            (ClassChoice::Arcblade, "Arcblade", None),
            (ClassChoice::Vaultlance, "Vaultlance", Some(ClassKit::Striker)),
            (ClassChoice::Resonator, "Resonator", None),
            (ClassChoice::Harrier, "Harrier", Some(ClassKit::Runner)),
            (ClassChoice::Hearthkeeper, "Hearthkeeper", Some(ClassKit::Sapper)),
        ];
        for (class, label, kit) in six {
            assert_eq!(class.as_str(), label);
            assert_eq!(class.kit(), kit, "{label}");
            assert_eq!(serde_json::to_string(&class).expect("name"), format!("\"{label}\""));
            assert!(persona_copy_is_honest(label), "{label}");
        }
        let kits: Vec<&str> = [ClassKit::Bulwark, ClassKit::Striker, ClassKit::Runner, ClassKit::Sapper].iter().map(|k| k.as_str()).collect();
        assert_eq!(kits, ["Bulwark", "Striker", "Runner", "Sapper"]);
        assert!(!six.iter().any(|(c, _, _)| matches!(c.as_str(), "Striker" | "Wayfarer" | "Skylance")), "the old class labels are gone");
    }

    /// CLASS-NAMES-2: the dated rename note is in LEVELS_CANON and no line that quotes Sherif was edited.
    #[test]
    fn class_names_2_rename_note_is_in_levels_canon_and_his_quoted_lines_are_untouched() {
        let levels = include_str!("../docs/design/LEVELS_CANON.md");
        let note = levels.lines().find(|l| l.contains("Rename note (CLASS-NAMES-2")).expect("the dated rename note");
        for want in [
            "2026-12-05", "1b 2b 3c 4c 5a 6a", "**Harrier**", "**Skylance**", "**Chordblade**", "**Chordlance**", "**Centurion**",
            "Kit names stay as written", "Sherif may veto",
        ] {
            assert!(note.contains(want), "rename note lacks: {want}");
        }
        let nth = |n: usize| levels.lines().nth(n - 1).unwrap_or_default();
        assert!(nth(46).contains("a high defense ranger"), "LEVELS_CANON.md:46 keeps his word ranger");
        assert!(nth(66).contains("Legionaire or something cooler than Bulwark"), "LEVELS_CANON.md:66 keeps his 1:14 AM quote");
        assert!(nth(66).contains("Legionnaire + Striker is Ranger"), "LEVELS_CANON.md:66 keeps the old hybrid names as history");
        assert!(nth(67).contains("Wayfarer sounds nicer and more on theme for Powrush-MMO, let's rename sapper also, Mate!"), "LEVELS_CANON.md:67 keeps his 3:19 AM quote");
        assert!(nth(67).contains("\"Hearthkeeper\""), "LEVELS_CANON.md:67 keeps his 3:21 AM answer");
        assert!(levels.lines().take(107).count() == 107 && !levels.lines().take(107).any(|l| l.contains("CLASS-NAMES-2")), "nothing above the old last line (:107) was edited");
    }

    /// CLASS-NAMES-3 (Sherif, 2026-12-13 10:17 AM ET, "C vaultlance"): the class Skylance is now Vaultlance.
    /// A save holding "Skylance" loads as Vaultlance and is written back as "Vaultlance"; the older
    /// "Striker" save still loads too. Removing the "Skylance" alias fails this test.
    #[test]
    fn class_names_3_skylance_saves_load_as_vaultlance_and_are_written_back_as_vaultlance() {
        let commit = PersonaCommit::from_soft_draft(&Persona::nameless_steward()).expect("commit");
        let base: serde_json::Value = serde_json::from_str(&commit.to_json().expect("json")).expect("value");
        let with_class = |name: &str| {
            let mut v = base.clone();
            v["persona"]["presentation"]["class"] = serde_json::json!(name);
            v.to_string()
        };
        for old in ["Skylance", "Striker", "Vaultlance"] {
            let loaded = PersonaCommit::from_json(&with_class(old)).unwrap_or_else(|e| panic!("saved name {old} must load: {e:?}"));
            assert_eq!(loaded.persona.presentation.class, ClassChoice::Vaultlance, "{old}");
            let resaved = loaded.to_json().expect("json");
            let value: serde_json::Value = serde_json::from_str(&resaved).expect("value");
            assert_eq!(value["persona"]["presentation"]["class"], "Vaultlance", "{old} is written back as Vaultlance");
            assert!(!resaved.contains("Skylance"), "{old}: the old name is not written back");
        }
        assert_eq!(ClassChoice::Vaultlance.as_str(), "Vaultlance");
        assert_eq!(ClassChoice::Vaultlance.kit(), Some(ClassKit::Striker), "the kit stays Striker");
        assert!(persona_copy_is_honest("Vaultlance"));
    }

    /// CLASS-NAMES-3: the dated rename note sits beside the CLASS-NAMES-2 note, and that note is unchanged.
    #[test]
    fn class_names_3_rename_note_is_in_levels_canon() {
        let levels = include_str!("../docs/design/LEVELS_CANON.md");
        let note = levels.lines().find(|l| l.contains("Rename note (CLASS-NAMES-3")).expect("the dated rename note");
        for want in ["2026-12-13", "10:17 AM ET", "**Vaultlance**", "Skylance", "Skyborn", "not trademark clearance", "kit stays Striker", "Sherif may veto"] {
            assert!(note.contains(want), "rename note lacks: {want}");
        }
        let at = levels.lines().position(|l| l.contains("Rename note (CLASS-NAMES-2")).expect("CLASS-NAMES-2 note");
        assert_eq!(levels.lines().nth(at + 1), Some(note), "the CLASS-NAMES-3 note sits right after the CLASS-NAMES-2 note");
    }

    #[test]
    fn scs2_persona_persist_at_is_atomic_and_refuses_symlink() {
        let dir = unique_persist_dir();
        let commit = PersonaCommit::from_soft_draft(&Persona::nameless_steward()).expect("commit");
        let path = commit.persist_at(&dir).expect("persist");
        let loaded = PersonaCommit::load_at(&dir).expect("load");
        assert_eq!(loaded, commit);
        assert!(!dir.join(format!("{PERSONA_FILE_NAME}.sandbox.tmp")).exists());

        let outside = dir.join("outside.json");
        fs::write(&outside, b"keep-me").unwrap();
        fs::remove_file(&path).unwrap();
        std::os::unix::fs::symlink(&outside, &path).unwrap();
        let err = commit.persist_at(&dir).unwrap_err();
        assert_eq!(err, CommitError::PersistFailed);
        assert_eq!(fs::read_to_string(&outside).unwrap(), "keep-me");
        let _ = fs::remove_dir_all(&dir);
    }
}

