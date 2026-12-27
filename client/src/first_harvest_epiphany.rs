/*!
 * First Harvest Epiphany — lived first-hour loop (v22.2.0)
 *
 * Tap E / pad West = take. Hold E ~0.42s = tend (node recovers).
 *
 * H-2026-09-16-HOLD-E-TEND: after tap-E take, hold-E lands breathe/harmony
 * (prompt still tap vs hold) before any Care-cycle Temper/Ward card.
 *
 * PATSAGi + TOLC 8 | Contact: info@Rathor.ai | Yoi ⚡
 *
 * CARD FLESH-EPIPHANY-PLACE — one existing tend-success pulse may name the
 * Place the player stands in (Sanctuary / Heartwood / Threshold-near / Depths).
 * Threshold-near is Heartwood plus existing shelf reach (`threshold_near` or
 * shelf). Wards stay Heartwood. No new PlaceId. Same tend words. No second HUD.
 * First tend still advances guidance. No Title chrome. Online grey.
 */

use bevy::ecs::system::SystemParam;
use bevy::input::gamepad::GamepadRumbleRequest;
use bevy::prelude::*;

use crate::abundance_journey_echo::{AbundanceJourneyEcho, JourneyKind};
use crate::title_screen::{TITLE_BORDER, TITLE_PLATE_BG, TITLE_TEXT_PRIMARY};
use crate::first_session_guidance::{credit_epiphany, credit_harvest, FirstSessionGuidance, GuidanceObjective};
use crate::hud_anchor_registry::{
    action_bar_prompts_showing, HudSlab, ACTION_BAR, ID_CARE_PROMPT, PULSE, WELCOME,
};
use crate::lived_hour_bind::LivedHourBind;
use crate::hex_travel::HexTravelState;
use crate::human_presence::SoftPresence;
use shared::hex_travel::PlaceId;
use crate::harvest_feel::{credit_soft_and_global, rumble_harvest, rumble_mercy_harvest, SoftRbePool};
use crate::hour_sacred::HourSacred;
use crate::input::PlayerInput;
use crate::mercy_harvest_nodes::{
    apply_node_harvest, apply_node_tend, CareCycleOffer, MercyHarvestNode, NearbyMercyNode, STRESSED_VITALITY,
};
use crate::lived_hour_support::RbeGlobalState;
use crate::lived_hour_support::RbeUiSync;
use crate::soft_play_bindings;
use crate::thriving_moments::{fire_thriving, ThrivingKind, ThrivingMoments};
use crate::ui_above_world::LivedUiPlate;
use crate::world_answer::{fire_world_answer, AnswerKind, WorldAnswer};

const PROMPT_LINGER: f64 = 2.4;
/// TEND-FEEL-2 — how long the tend and take line lingers (was 4.2 s): about the level-up toast's 2.6 s, so it is read and gone before the next tend.
const PULSE_SECS: f64 = 2.6;
const WELCOME_SECS: f64 = 6.0;
const REPEAT_COOLDOWN: f64 = 1.2;
/// TEND-FEEL-2 — where the player stands and the fight state, read together to know whether a foe is in strike reach.
type FoeReach<'w> = (Option<Res<'w, HexTravelState>>, Option<Res<'w, SoftPresence>>, Option<Res<'w, crate::combat_core::CombatState>>, Option<Res<'w, crate::droid::DroidState>>);
/// TEND-FEEL-2 — the care prompt's last params, grouped (the close-up offer and gate, pads, settings, and the foe reach).
type CareExtras<'w, 's> = (Option<Res<'w, crate::human_presence::CloseUpOffer>>, crate::human_presence::CloseUpGate<'w>, Query<'w, 's, (), With<Gamepad>>, Option<Res<'w, crate::local_settings::LocalSettingsState>>, FoeReach<'w>, Option<Res<'w, crate::starting_quests::StartingQuestState>>);
/// UI-CALM-1 — first-harvest holds, one panel at a time (council defaults, Sherif may veto).
pub const CALM_WHISPER_SECS: f64 = 4.2;
pub const CALM_THRIVING_SECS: f64 = 4.0;
pub const CALM_PULSE_SECS: f64 = 3.4;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalmStep { Whisper, Thriving, Pulse, Done }
const CALM_ENDS: [f64; 3] = [CALM_WHISPER_SECS, CALM_WHISPER_SECS + CALM_THRIVING_SECS, CALM_WHISPER_SECS + CALM_THRIVING_SECS + CALM_PULSE_SECS];
pub fn calm_step(t: f64) -> CalmStep { [CalmStep::Whisper, CalmStep::Thriving, CalmStep::Pulse][..].get(CALM_ENDS.iter().filter(|e| t >= **e).count()).copied().unwrap_or(CalmStep::Done) }
#[derive(Resource, Debug, Default, Clone)]
pub struct CalmQueue { pub start: Option<f64>, pub paused: f64, pub holding: bool, pub last_now: f64, pub last_place: Option<PlaceId>, pub place_hold_until: f64, pub held_line: String }
impl CalmQueue {
    pub fn seed(&mut self, now: f64, place: Option<PlaceId>, line: String) { *self = CalmQueue { start: Some(now), last_now: now, last_place: place, held_line: line, ..Default::default() }; }
    pub fn advance(&mut self, now: f64, place: Option<PlaceId>, tell: bool) {
        if place.is_some() && place != self.last_place { (self.last_place, self.place_hold_until) = (place, now + crate::first_whisper::HOLD_SECS); }
        if self.holding { self.paused += now - self.last_now; }
        (self.holding, self.last_now) = (tell || now < self.place_hold_until, now);
    }
    fn t(&self, now: f64) -> f64 { self.start.map_or(f64::INFINITY, |s| now - s - self.paused) }
    pub fn done(&self, now: f64) -> bool { calm_step(self.t(now)) == CalmStep::Done }
    pub fn live(&self, step: CalmStep, now: f64) -> bool { !self.holding && calm_step(self.t(now)) == step }
    pub fn left(&self, now: f64) -> f64 { let t = self.t(now); CALM_ENDS.into_iter().find(|e| t < *e).map_or(0.0, |e| e - t) }
}
/// Hold duration that distinguishes tap-E take from hold-E tend.
pub const TEND_HOLD: f64 = 0.42;

#[derive(Resource, Debug)]
pub struct FirstHarvestEpiphany {
    pub first_harvest_lived: bool,
    pub first_epiphany_lived: bool,
    pub welcome_shown: bool,
    /// Soft border breath on Hour-two welcome-back only. Rest at 0 on first Play
    /// (no XP sparkle) and after well/bench decay.
    pub welcome_glow: f32,
    pub prompt_until: f64,
    pub pulse_until: f64,
    pub pulse_line: String,
    pub last_interact_at: f64,
    /// CARD WELCOME-FIELD-1 — welcome-back plate deadline. `Some` only when
    /// `maybe_welcome_back` actually wrote a line; `None` until then.
    pub welcome_until: Option<f64>,
    pub harvests_this_session: u32,
    pub tends_this_session: u32,
    /// Frontier+ hex, no charter_id. E must not harvest.
    pub peace_visitor: bool,
    /// Voice sash open with a live card. E votes; do not harvest.
    pub beacon_voice: bool,
    /// Ledger sash open. E Bind/Escort; do not harvest.
    pub ledger_bind: bool,
    /// Embassy lamp live, not yet seated. E Request seat; do not harvest.
    pub embassy_lamp: bool,
    /// Crownstone live, not yet witnessed. E Witness; do not harvest.
    pub crownstone_near: bool,
    /// Sylvaris grove live, tend not yet offered. E Offer a tend; do not harvest.
    pub redemption_near: bool,
    /// Hybrid live, not yet attuned. E Attune; do not harvest.
    pub hybrid_near: bool,
    /// At the first well, traveler holds or dawn. E Contest / Rise; do not harvest.
    pub well_near: bool,
    /// CARD WELL-BEFORE-WARDS-1 — body is inside the skirmish well reach
    /// (`near_first_well`). Wards may claim Use only while this is false.
    pub well_in_reach: bool,
    /// At the Heartwood Threshold pipe. E Tends the node; do not harvest.
    pub threshold_near: bool,
    /// FIND-PICKUP-1: E belongs to the find gem (fight_end writes it each frame): it can be taken and no glow is in reach. The glow-take
    /// and tend below stay out of the way while it is up.
    pub find_claims_e: bool,
    /// FIND-PICKUP-1: the E tap that takes the gem, set here and spent by fight_end the next frame.
    pub find_take: bool,
    /// HUNT-SKIN-1 — E belongs to a fallen body or a Sentry's scrap this frame (hunt_skin.rs writes it before this system runs).
    pub hunt_claims_e: bool,
    /// HUNT-SKIN-1 — an E tap on the claimed scrap, spent by hunt_skin.rs next frame.
    pub hunt_take: bool,
    /// At the Heartwood Wards posts. E tends session dress; do not harvest.
    pub wards_near: bool,
    /// At the Depths Peace node. E restores that hex file; do not harvest.
    pub depths_near: bool,
    /// STORY-TEXT-1 — at the Heartwood plaque. E reads; do not harvest.
    pub plaque_near: bool,
    pub wellsworn_near: bool,
    /// CARD FLESH-EPIPHANY-PLACE — stood Place for the tend pulse. None until travel exists.
    pub stood_place: Option<&'static str>,
}

impl Default for FirstHarvestEpiphany {
    fn default() -> Self {
        Self {
            first_harvest_lived: false,
            first_epiphany_lived: false,
            welcome_shown: false,
            welcome_glow: 0.0,
            prompt_until: 9999.0,
            pulse_until: 0.0,
            pulse_line: String::new(),
            last_interact_at: -999.0,
            welcome_until: None,
            harvests_this_session: 0,
            tends_this_session: 0,
            peace_visitor: false,
            beacon_voice: false,
            ledger_bind: false,
            embassy_lamp: false,
            crownstone_near: false,
            redemption_near: false,
            hybrid_near: false,
            well_near: false,
            well_in_reach: false,
            threshold_near: false,
            find_claims_e: false,
            find_take: false,
            hunt_claims_e: false,
            hunt_take: false,
            wards_near: false,
            depths_near: false,
            plaque_near: false,
            wellsworn_near: false,
            stood_place: None,
        }
    }
}

/// CARD WELL-BEFORE-WARDS-1 — Wards claim Use only when no well is in reach.
/// `well_in_reach` is the skirmish well reach (`near_first_well`), not a new radius.
pub(crate) fn wards_may_claim_use(wards_near: bool, well_in_reach: bool) -> bool {
    wards_near && !well_in_reach
}

impl FirstHarvestEpiphany {
    /// FIND-PICKUP-1: another Use already owns E here (a visitor, voice, ledger, embassy, crownstone, grove, hybrid, well, or a door), so a find
    /// gem in reach does not take it: the gem keeps walk-over, and its label does not promise "E Take". These are the states
    /// handle_interact_harvest answers before it reaches the gem.
    pub fn use_owned_elsewhere(&self) -> bool {
        self.peace_visitor
            || self.beacon_voice
            || self.ledger_bind
            || self.embassy_lamp
            || self.crownstone_near
            || self.redemption_near
            || self.hybrid_near
            || self.well_near
            || self.harvest_use_is_claimed()
    }

    /// A door already owns this Use edge, so nothing may speak or credit a
    /// harvest from it — not the harvest tap, not the practice strip, not the
    /// climate ledger. The Threshold pipe and the Depths Peace node are those
    /// doors. Wards posts are too, but only when no well is in the reach
    /// `near_first_well` already uses. Take stays the choice everywhere else.
    pub fn harvest_use_is_claimed(&self) -> bool {
        self.threshold_near
            || self.depths_near
            || self.plaque_near
            || self.wellsworn_near
            || wards_may_claim_use(self.wards_near, self.well_in_reach)
    }

    /// QUEST-DEPTHS-1: same as use_owned_elsewhere, but the hex-wide Depths
    /// Peace flag does not count. The Dominion Commander can still take E.
    pub fn use_owned_elsewhere_except_depths_hex(&self) -> bool {
        self.peace_visitor
            || self.beacon_voice
            || self.ledger_bind
            || self.embassy_lamp
            || self.redemption_near
            || self.hybrid_near
            || self.well_near
            || self.threshold_near
            || self.plaque_near
            || self.wellsworn_near
            || wards_may_claim_use(self.wards_near, self.well_in_reach)
    }

    pub fn prompt_visible(&self, now: f64, guidance: &FirstSessionGuidance) -> bool {
        if self.first_harvest_lived && now > self.prompt_until {
            return false;
        }
        matches!(
            guidance.objective,
            GuidanceObjective::ApproachGlowingNode
                | GuidanceObjective::HarvestWithInteract
                | GuidanceObjective::MoveAround
        ) || !self.first_harvest_lived
            || now < self.prompt_until
    }
}

/// Hold-E (not a second tap) after the ~0.42s threshold.
pub fn is_hold_e_tend(hold_secs: f64) -> bool {
    hold_secs >= TEND_HOLD
}

/// World-care line while in range. Hour 1 must keep tap vs hold readable.
pub fn tap_vs_hold_prompt() -> &'static str {
    "tap E take  ·  hold E tend"
}

/// CARD CAMERA-UX-1b — close-up offer suffix on the in-range care line (copy ruling 7051808825).
pub const CLOSE_UP_JOINER: &'static str = "  ·  ";
pub const CLOSE_UP_OFFER_LINE: &'static str = "{key} look closer";
const CLOSE_UP_OFFER_SECS: f64 = 6.0;
const CLOSE_UP_REARM_PAD: f32 = 0.5;

/// The one `{key}` substitution: the close-up key's label.
fn close_up_offer_suffix() -> String {
    let key = shared::local_settings::PeaceKey::K.display_label();
    format!("{CLOSE_UP_JOINER}{}", CLOSE_UP_OFFER_LINE.replace("{key}", key))
}

/// Arm, latch and expiry for one visit. Re-arms past `HARVEST_REACH + CLOSE_UP_REARM_PAD`.
#[derive(Default)]
pub(crate) struct CloseUpOfferArm {
    latched: bool,
    until: f64,
}

pub fn tend_breathe_answer() -> &'static str {
    "tended — the node breathes"
}

pub fn tend_harmony_pulse_line(node_name: &str, credited: f32) -> String {
    format!("Tended {node_name} · +{credited:.1} harmony")
}

/// TEND-FEEL-1 — UI-DOCTRINE-1's per-line budget, in characters.
pub const LINE_BUDGET: usize = 44;

/// TEND-FEEL-1 — how a pulse line names the node in reach: the player's one name with its article
/// ("the glow" for "Sanctuary ember"), or the node's own name when that is already the player's word.
pub fn spoken_node(name: &str) -> String {
    let word = crate::player_words::player_name(name);
    if word == name { name.to_string() } else { format!("the {word}") }
}

/// The same name at the start of a sentence.
fn spoken_node_cap(name: &str) -> String {
    let s = spoken_node(name);
    let mut c = s.chars();
    c.next().map_or(s.clone(), |f| f.to_uppercase().chain(c).collect())
}

/// CARD FLESH-EPIPHANY-PLACE — spoken room while standing.
/// Threshold-near is Heartwood plus existing shelf reach, not a PlaceId.
/// Wards posts stay Heartwood.
fn epiphany_stood_place_name(place: PlaceId, threshold_near: bool) -> &'static str {
    match place {
        PlaceId::Sanctuary => "Sanctuary",
        PlaceId::Depths => "Depths",
        PlaceId::Heartwood if threshold_near => "Threshold-near",
        PlaceId::Heartwood => "Heartwood",
        PlaceId::TheWell => "The Well",
        PlaceId::Taun => "TAUN",
        PlaceId::BroodSpire => "The Brood Spire",
        PlaceId::StalactiteCity => "Stalactite City",
    }
}

/// Place label when travel is already in the world. None until that state exists.
/// `threshold_near` or shelf reach names Threshold-near. `_wards_near` does not.
fn epiphany_stood_place_label(
    travel: Option<&HexTravelState>,
    presence: Option<&SoftPresence>,
    threshold_near: bool,
    _wards_near: bool,
) -> Option<&'static str> {
    let travel = travel?;
    let shelf = presence.is_some_and(|body| {
        shared::threshold_shelf::threshold_use_in_reach(
            travel.current,
            body.position.x,
            body.position.z,
        )
    });
    let near = threshold_near || shelf;
    Some(epiphany_stood_place_name(travel.current, near))
}

/// CARD FLESH-EPIPHANY-PLACE — the existing tend-success pulse may prefix Place.
/// No place → the same sentence as before. TEND-FEEL-1: the Place prefix shows only when the line
/// still fits LINE_BUDGET; otherwise the bare tend line shows.
pub fn tend_pulse_at_place(node_name: &str, credited: f32, place: Option<&str>) -> String {
    let line = tend_harmony_pulse_line(node_name, credited);
    match place.map(|place| format!("{place} · {line}")) {
        Some(placed) if placed.chars().count() <= LINE_BUDGET => placed,
        _ => line,
    }
}

/// CARD TAKE-TEND-VISIBLE-1 — the two pulse lines `resolve_take` writes. Same words as before.
/// First take of the session names the tend hold; later takes name the pool.
pub fn take_pulse_line(first: bool, node_name: &str, credited: f32, use_label: &str, pool_line: &str) -> String {
    if first {
        format!("Taken · +{credited:.1} vitality · hold {use_label} to tend")
    } else {
        format!("Take at {node_name} · +{credited:.1} · {pool_line}")
    }
}

/// CARD TAKE-TEND-SENSE-1 — the line a later take writes when this take crosses into tired.
/// Council words, flagged for Sherif's veto. He has not approved them.
pub fn take_tired_line(node_name: &str) -> String {
    format!("{} is tired · tend it for more", spoken_node_cap(node_name))
}

/// True on the take that crosses below `STRESSED_VITALITY`. Depends on state, not on a count.
/// The node was at or above the line, and this take left it below.
/// The crossing is one take. A later take below the line stays an ordinary take.
/// Nothing here is saved. No timer and no count.
pub fn take_tires_node(before: f32, after: f32) -> bool {
    before >= STRESSED_VITALITY && after < STRESSED_VITALITY
}

/// True when a tend still has vitality to give back.
/// Matches the 1.0 cap in `apply_node_tend`.
pub fn tend_restores(before: f32) -> bool {
    before < 1.0
}

/// CARD TAKE-TEND-VISIBLE-1 — true for the pulse lines a take or a tend writes: the first-take line,
/// the tired line, and the tend line with or without its Place prefix. Shape only; no count, no state.
/// The clean-yard hide lets exactly these through (#1061 and #1062 did the same for finds and tells).
pub fn pulse_line_is_take_or_tend(line: &str) -> bool {
    let first_take = line.starts_with("Taken · +") && line.contains(" vitality · hold ") && line.ends_with(" to tend");
    let tired = line.split_once(" is tired · tend it for more").is_some_and(|(name, rest)| !name.is_empty() && rest.is_empty());
    let tend = line.ends_with(" harmony") && line.contains(" · +") && (line.starts_with("Tended ") || line.contains(" · Tended "));
    first_take || tired || tend
}

pub fn world_care_prompt_line(
    in_range: bool,
    nodes_exist: bool,
    first_harvest_lived: bool,
) -> &'static str {
    if nodes_exist && in_range {
        tap_vs_hold_prompt()
    } else if nodes_exist {
        "Walk to a glow"
    } else if first_harvest_lived {
        "The node remembers your care"
    } else {
        tap_vs_hold_prompt()
    }
}

/// After tap-E take, in-range still names tap vs hold (FIRST_HOUR line 4).
pub fn world_care_prompt_visible(
    in_range: bool,
    nodes_exist: bool,
    first_harvest_lived: bool,
    dismissed: bool,
    prompt_visible: bool,
) -> bool {
    if dismissed {
        return false;
    }
    if nodes_exist && in_range {
        return true;
    }
    prompt_visible || (nodes_exist && !first_harvest_lived)
}

/// After tap-E take, hold-E tend is a different verb — take cooldown must not eat it.
pub fn hold_e_tend_blocked(
    harvests_this_session: u32,
    tends_this_session: u32,
    last_interact_at: f64,
    now: f64,
) -> bool {
    if harvests_this_session > tends_this_session {
        return false;
    }
    last_interact_at > 0.0 && now - last_interact_at.abs() < REPEAT_COOLDOWN
}

#[derive(Default)]
pub(crate) struct InteractHold {
    holding: bool,
    started: f64,
    tended: bool,
    /// Previous frame's Use held level. Release is the falling edge.
    was_down: bool,
}

#[derive(Component)]
pub struct WorldCarePromptRoot;
#[derive(Component)]
pub struct WorldCarePromptText;
#[derive(Component)]
pub struct HarvestPulseRoot;
#[derive(Component)]
pub struct HarvestPulseText;
#[derive(Component)]
pub struct WelcomeBackRoot;
#[derive(Component)]
pub struct WelcomeBackText;

pub struct FirstHarvestEpiphanyPlugin;

impl Plugin for FirstHarvestEpiphanyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FirstHarvestEpiphany>()
            .init_resource::<CalmQueue>()
            .add_systems(Startup, spawn_lived_surfaces)
            .add_systems(
                Update,
                (
                    mark_peace_visitor,
                    maybe_welcome_back,
                    mark_epiphany_place,
                    handle_interact_harvest
                        .after(crate::first_session_guidance::track_simple_progress_signals)
                        .after(crate::input::InputMapSet),
                    update_world_care_prompt,
                    advance_calm,
                    update_harvest_pulse,
                    update_welcome_back,
                ).chain(),
            );
    }
}

fn spawn_lived_surfaces(mut commands: Commands) {
    commands
        .spawn((
            (
                Node {
                    position_type: PositionType::Absolute,
                    bottom: ACTION_BAR.bottom(),
                    right: ACTION_BAR.right(),
                    width: Val::Px(460.0),
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(TITLE_PLATE_BG),
                crate::ui_frame::plate_frame(),
                BorderColor::all(TITLE_BORDER),
                Visibility::Visible,
            ),
            WorldCarePromptRoot,
            HudSlab(ID_CARE_PROMPT),
        ))
        .with_children(|p| {
            p.spawn((
                (
Text::new("Walk to a glow"),
TextFont { font_size: FontSize::Px(16.0 / 1.2), ..default() },
TextColor(TITLE_TEXT_PRIMARY),
),
                WorldCarePromptText,
            ));
        });

    commands
        .spawn((
            (
                Node {
                    position_type: PositionType::Absolute,
                    top: PULSE.top(),
                    left: PULSE.left(),
                    width: Val::Px(560.0),
                    margin: PULSE.margin(),
                    padding: UiRect::axes(Val::Px(16.0), Val::Px(10.0)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::all(Val::Px(1.2)),
                    ..default()
                },
                BackgroundColor(TITLE_PLATE_BG),
                BorderColor::all(TITLE_BORDER),
                Visibility::Hidden,
            ),
            HarvestPulseRoot,
            HudSlab(PULSE.id),
        ))
        .with_children(|p| {
            p.spawn((
                (
Text::new(""),
TextFont { font_size: FontSize::Px(16.0 / 1.2), ..default() },
TextColor(TITLE_TEXT_PRIMARY),
),
                HarvestPulseText,
            ));
        });

    commands
        .spawn((
            (
                Node {
                    position_type: PositionType::Absolute,
                    top: WELCOME.top(),
                    left: WELCOME.left(),
                    width: Val::Px(380.0),
                    padding: UiRect::all(Val::Px(12.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(TITLE_PLATE_BG),
                BorderColor::all(TITLE_BORDER.with_alpha(0.40)),
                Visibility::Hidden,
            ),
            WelcomeBackRoot,
            HudSlab(WELCOME.id),
            LivedUiPlate,
        ))
        .with_children(|p| {
            p.spawn((
                (
Text::new(""),
TextFont { font_size: FontSize::Px(13.5 / 1.2), ..default() },
TextColor(TITLE_TEXT_PRIMARY),
),
                WelcomeBackText,
            ));
        });
}

fn maybe_welcome_back(
    echo: Res<AbundanceJourneyEcho>,
    hour: Option<Res<HourSacred>>,
    mut state: ResMut<FirstHarvestEpiphany>,
    time: Res<Time>,
    mut text_q: Query<&mut Text, With<WelcomeBackText>>,
) {
    if state.welcome_shown {
        return;
    }
    let held = hour.as_ref().map(|h| h.complete).unwrap_or(false);
    let hour_three = hour.as_ref().map(|h| h.hour_three_complete).unwrap_or(false);
    if !held && !echo.loaded {
        return;
    }
    let last = echo.lines.last().map(|l| l.text.as_str());
    let Some(line) = apply_resume_welcome(
        &mut state,
        hour_three,
        held,
        echo.last_practice_sealed,
        last,
    ) else {
        if echo.loaded {
            state.welcome_shown = true;
        }
        return;
    };
    let now = time.elapsed_secs_f64();
    for mut text in &mut text_q {
        **text = line.clone();
    }
    state.welcome_until = Some(now + WELCOME_SECS);
}

/// Quit/rerun welcome. First Play stays quiet (glow 0). Held pack names the yard.
pub fn apply_resume_welcome(
    state: &mut FirstHarvestEpiphany,
    hour_three_held: bool,
    hour_two_held: bool,
    sealed: bool,
    last_echo: Option<&str>,
) -> Option<String> {
    let line = crate::hour_two_resume::welcome_line(
        hour_three_held,
        hour_two_held,
        sealed,
        last_echo,
    )?;
    state.welcome_shown = true;
    state.welcome_glow =
        crate::hour_two_resume::welcome_glow_from_line(Some(line.as_str()));
    Some(line)
}

fn welcome_visible(state: &FirstHarvestEpiphany, now: f64) -> bool {
    // CARD WELCOME-FIELD-1 — the deadline lives in `welcome_until`, set only
    // when maybe_welcome_back wrote a line. An E interact after the write
    // (`last_interact_at` later than the write time) hides it.
    let Some(until) = state.welcome_until else {
        return false;
    };
    // Not just `> 0.0`: with no negative write any more, a positive cooldown
    // stamp from an E press before the write survives and must not hide it.
    let interacted_since = state.last_interact_at > until - WELCOME_SECS;
    state.welcome_shown && now < until && !interacted_since
}

pub(crate) fn mark_peace_visitor(hour: Res<HourSacred>, mut state: ResMut<FirstHarvestEpiphany>) {
    state.peace_visitor = hour.session.peace_visitor_on_frontier();
}

/// CARD FLESH-EPIPHANY-PLACE — refresh the stood Place before the tend pulse.
pub(crate) fn mark_epiphany_place(
    travel: Option<Res<HexTravelState>>,
    presence: Option<Res<SoftPresence>>,
    mut state: ResMut<FirstHarvestEpiphany>,
) {
    state.stood_place = epiphany_stood_place_label(
        travel.as_deref(),
        presence.as_deref(),
        state.threshold_near,
        state.wards_near,
    );
}

#[derive(SystemParam)]
pub(crate) struct HarvestClock<'w> {
    time: Res<'w, Time>,
    wood: Option<Res<'w, crate::wood_expedition::WoodClaim>>,
    settings: Option<Res<'w, crate::local_settings::LocalSettingsState>>,
    ctx: (
        Option<Res<'w, crate::title_screen::LaunchDoor>>,
        Option<Res<'w, crate::title_screen::HouseLabel>>,
        Option<Res<'w, crate::licences_screen::LicencesScreen>>,
        Option<Res<'w, crate::hex_travel::PlacesPlate>>,
    ),
    travel: Option<Res<'w, HexTravelState>>,
}

pub(crate) fn connected_use_label(connected: bool, settings: Option<&crate::local_settings::LocalSettingsState>) -> Option<&'static str> {
    let fallback = shared::local_settings::LocalSettings::default();
    connected.then(|| crate::input::pad_hint(crate::input::PadVerb::Use, settings.map(|s| &s.inner).unwrap_or(&fallback))).flatten()
}

pub(crate) fn handle_interact_harvest(
    keyboard: Option<Res<ButtonInput<KeyCode>>>,
    player_input: Res<PlayerInput>,
    mut hold: Local<InteractHold>,
    mut state: ResMut<FirstHarvestEpiphany>,
    mut guidance: ResMut<FirstSessionGuidance>,
    mut moments: ResMut<ThrivingMoments>,
    mut echo: ResMut<AbundanceJourneyEcho>,
    mut nearby: ResMut<NearbyMercyNode>,
    mut nodes: Query<&mut MercyHarvestNode>,
    mut pool: ResMut<SoftRbePool>,
    mut global: Option<ResMut<RbeGlobalState>>,
    mut rumble: MessageWriter<GamepadRumbleRequest>,
    gamepads: Query<Entity, With<Gamepad>>,
    mut rbe_ui: Option<ResMut<RbeUiSync>>,
    mut answer: ResMut<WorldAnswer>,
    clock: HarvestClock,
) {
    let now = clock.time.elapsed_secs_f64();
    // Hold and release read PlayerInput. `e_down` is the held level.
    // `e_up` is the falling edge (held last frame, not this frame).
    // Record it before any return so a press-frame take still arms the edge.
    let e_down = player_input.interact_held;
    let e_up = hold.was_down && !e_down;
    let e_press = e_down && !hold.was_down; // FIND-PICKUP-1: the press edge
    hold.was_down = e_down;
    if crate::title_screen::keys_captured(clock.ctx.0.as_deref(), clock.ctx.1.as_deref(), clock.ctx.2.as_deref(), clock.ctx.3.as_deref()) {
        hold.holding = false;
        hold.tended = false;
        return;
    }
    let pad_tap = player_input.interact;
    if clock.wood.as_ref().is_some_and(|claim| claim.blocks()) {
        return;
    }

    if state.peace_visitor {
        let key_edge = keyboard
            .as_ref()
            .is_some_and(|keys| keys.just_pressed(soft_play_bindings::INTERACT));
        if pad_tap || key_edge || e_up {
            state.pulse_until = now + 2.4;
            state.pulse_line = "Not your charter / Peace visitor".into();
        }
        return;
    }

    if state.beacon_voice {
        return;
    }

    if state.ledger_bind {
        return;
    }

    if state.embassy_lamp {
        return;
    }

    if state.crownstone_near {
        return;
    }

    if state.redemption_near {
        return;
    }

    if state.hybrid_near {
        return;
    }

    if state.well_near {
        return;
    }

    // U10: at the Threshold pipe the Use is a Tend. The harvest tap must not
    // swallow it, so no Take, no thriving-moment harvest line, no stock drop.
    if state.harvest_use_is_claimed() {
        return;
    }

    // FIND-PICKUP-1: with a find gem in reach and no glow in reach, E takes the gem (fight_end picks it up next frame). The press is spent
    // here: no glow-take or tend fires, and a key still held after the pickup stays inert until it is let go (holding and tended are set).
    // HUNT-SKIN-1: a body or scrap that owns E takes the press the same way (a body is skinned by the hold, in hunt_skin.rs).
    if (state.find_claims_e || state.hunt_claims_e) && !nearby.in_range {
        if e_press || pad_tap { if state.find_claims_e { state.find_take = true; } else { state.hunt_take = true; } }
        if e_down { hold.holding = true; hold.tended = true; hold.started = now; }
        if e_up { hold.holding = false; hold.tended = false; }
        return;
    }
    // HUB-SANCTUARY-TEND-GUARD-1: in the capital hubs the hidden Sanctuary nodes
    // are cleared from nearby tracking, which sets nodes_exist false. The take
    // below reads "no nodes exist" as a free take, so a tap or a released hold
    // there still counted a harvest, showed the Taken line and synced
    // "tended node". Refuse the harvest Use in those hubs. A find or hunt that
    // claims E was already answered above. Heartwood and Depths keep their
    // realm-native node use.
    if clock.travel.as_deref().is_some_and(|t| {
        matches!(
            t.current,
            PlaceId::TheWell | PlaceId::Taun | PlaceId::BroodSpire | PlaceId::StalactiteCity
        )
    }) {
        hold.holding = false;
        hold.tended = false;
        return;
    }
    let use_label = connected_use_label(!gamepads.is_empty(), clock.settings.as_deref()).unwrap_or("E");
    if pad_tap {
        resolve_take(
            now, &mut state, &mut guidance, &mut moments, &mut echo,
            &mut nearby, &mut nodes, &mut pool, global.as_deref_mut(),
            &mut rumble, gamepads.iter(), rbe_ui.as_deref_mut(), &mut answer, use_label,
        );
        return;
    }

    if e_down && !hold.holding {
        hold.holding = true;
        hold.started = now;
        hold.tended = false;
        if nearby.nodes_exist && !nearby.in_range && !(state.pulse_line == crate::hunt_skin::INVENTORY_FULL && now < state.pulse_until) {
            state.pulse_until = now + 2.0;
            let name = spoken_node(nearby.name.unwrap_or("the glow"));
            state.pulse_line = format!("Step closer to {name} · then {use_label}");
        }
    }

    if hold.holding && e_down && !hold.tended && nearby.in_range && now - hold.started >= TEND_HOLD {
        let place = state.stood_place;
        if resolve_tend(
            now, &mut state, &mut guidance, &mut nearby, &mut nodes, &mut pool,
            &mut rumble, gamepads.iter(), &mut answer, place,
        ) {
            hold.tended = true;
        }
    }

    if e_up {
        if hold.holding && !hold.tended {
            resolve_take(
                now, &mut state, &mut guidance, &mut moments, &mut echo,
                &mut nearby, &mut nodes, &mut pool, global.as_deref_mut(),
                &mut rumble, gamepads.iter(), rbe_ui.as_deref_mut(), &mut answer, use_label,
            );
        }
        hold.holding = false;
        hold.tended = false;
    }
}

fn resolve_take(
    now: f64,
    state: &mut FirstHarvestEpiphany,
    guidance: &mut FirstSessionGuidance,
    moments: &mut ThrivingMoments,
    echo: &mut AbundanceJourneyEcho,
    nearby: &mut NearbyMercyNode,
    nodes: &mut Query<&mut MercyHarvestNode>,
    pool: &mut SoftRbePool,
    global: Option<&mut RbeGlobalState>,
    rumble: &mut MessageWriter<GamepadRumbleRequest>,
    gamepads: impl IntoIterator<Item = Entity>,
    rbe_ui: Option<&mut RbeUiSync>,
    answer: &mut WorldAnswer,
    use_label: &str,
) {
    if now - state.last_interact_at.abs() < REPEAT_COOLDOWN && state.last_interact_at > 0.0 {
        return;
    }
    if nearby.nodes_exist && !nearby.in_range {
        if !(state.pulse_line == crate::hunt_skin::INVENTORY_FULL && now < state.pulse_until) {
            state.pulse_until = now + 2.2;
            let name = spoken_node(nearby.name.unwrap_or("the glow"));
            state.pulse_line = format!("Step closer to {name} · then {use_label}");
        }
        return;
    }

    state.last_interact_at = now;
    state.harvests_this_session = state.harvests_this_session.saturating_add(1);

    let mut node_vitality = 1.0;
    let mut tired = false;
    if let Some(entity) = nearby.entity {
        if let Ok(mut node) = nodes.get_mut(entity) {
            let before = node.vitality;
            node_vitality = before;
            apply_node_harvest(&mut node);
            tired = take_tires_node(before, node.vitality);
            nearby.last_harvested = Some(entity);
        }
    }

    let credited = credit_soft_and_global(pool, global, node_vitality);
    let first = !state.first_harvest_lived;
    rumble_harvest(rumble, gamepads, first);
    pool.punch(first);
    credit_harvest(guidance);
    if first {
        credit_epiphany(guidance);
        state.first_epiphany_lived = true;
    }
    fire_thriving(moments, ThrivingKind::FirstMercyHarvest, now);
    fire_world_answer(answer, AnswerKind::Take, now, "taken with mercy");

    state.first_harvest_lived = true;
    state.prompt_until = now + PROMPT_LINGER;
    state.pulse_until = now + PULSE_SECS;
    let node_name = &spoken_node(nearby.name.unwrap_or("the node"));
    state.pulse_line = if !first && tired {
        take_tired_line(node_name)
    } else {
        take_pulse_line(first, node_name, credited, use_label, &pool.line())
    };

    if first {
        echo.push(
            JourneyKind::Note,
            format!("First mercy harvest at {node_name} (+{credited:.1})"),
        );
    }
    if let Some(ui) = rbe_ui {
        ui.last_harvest_feedback = Some(format!("Sustainable +{credited:.1} at {node_name}"));
    }
}

fn resolve_tend(
    now: f64,
    state: &mut FirstHarvestEpiphany,
    guidance: &mut FirstSessionGuidance,
    nearby: &mut NearbyMercyNode,
    nodes: &mut Query<&mut MercyHarvestNode>,
    pool: &mut SoftRbePool,
    rumble: &mut MessageWriter<GamepadRumbleRequest>,
    gamepads: impl IntoIterator<Item = Entity>,
    answer: &mut WorldAnswer,
    place: Option<&str>,
) -> bool {
    if hold_e_tend_blocked(
        state.harvests_this_session,
        state.tends_this_session,
        state.last_interact_at,
        now,
    ) {
        return false;
    }
    if !nearby.in_range {
        return false;
    }
    state.last_interact_at = now;
    state.tends_this_session = state.tends_this_session.saturating_add(1);

    let mut node_vitality = 1.0;
    if let Some(entity) = nearby.entity {
        if let Ok(mut node) = nodes.get_mut(entity) {
            node_vitality = node.vitality;
            apply_node_tend(&mut node);
        }
    }
    let restored = tend_restores(node_vitality);
    let credited = pool.credit_tend(node_vitality);
    credit_harvest(guidance);
    rumble_mercy_harvest(rumble, gamepads);
    fire_world_answer(answer, AnswerKind::Tend, now, tend_breathe_answer());

    let node_name = &spoken_node(nearby.name.unwrap_or("the node"));
    if restored {
        state.pulse_until = now + PULSE_SECS;
        state.pulse_line = tend_pulse_at_place(node_name, credited, place);
    }
    info!(target: "powrush::epiphany", node = node_name, "hold-E tend");
    true
}

pub(crate) fn update_world_care_prompt(
    state: Res<FirstHarvestEpiphany>,
    guidance: Res<FirstSessionGuidance>,
    nearby: Res<NearbyMercyNode>,
    time: Res<Time>,
    care: Option<Res<CareCycleOffer>>,
    bind: Option<Res<LivedHourBind>>,
    mut root: Query<&mut Visibility, With<WorldCarePromptRoot>>,
    mut text_q: Query<&mut Text, With<WorldCarePromptText>>,
    (offer, gate, pads, settings, foe, quests): CareExtras,
    mut arm: Local<CloseUpOfferArm>, travel: Option<Res<HexTravelState>>,
) {
    let now = time.elapsed_secs_f64();
    let foe_in_reach = matches!(&foe, (Some(t), Some(p), Some(c), d) if crate::droid::any_foe_in_reach(t.current, c, d.as_deref(), p.position.x, p.position.z)); // SENTRY-FIGHT-1: the Sentry's reach too
    let guidance_hidden = bind.as_ref().is_some_and(|bind| bind.guidance_hidden);
    // TIPS-OPT-IN-1: the bottom-right care tip stays off until gameplay tips are opted in.
    let tips_off = settings.as_ref().is_some_and(|s| !s.inner.gameplay_tips_enabled());
    let (_care_strip, mut show) = action_bar_prompts_showing(
        care.as_deref(),
        Some(state.as_ref()),
        Some(nearby.as_ref()),
        guidance.as_ref(),
        now,
        guidance_hidden,
        foe_in_reach,
    );
    if crate::hud_anchor_registry::sanctuary_quest_hides_care_prompt(
        quests.as_deref(),
        foe.0.as_deref(),
        Some(nearby.as_ref()),
    ) {
        show = false;
    }
    if tips_off {
        show = false;
    }
    // HUB-STALACTITE-1: the Sanctuary care prompt never shows on non-Sanctuary capital hubs.
    if travel.as_deref().is_some_and(|t| {
        matches!(
            t.current,
            PlaceId::TheWell | PlaceId::Taun | PlaceId::BroodSpire | PlaceId::StalactiteCity
        )
    }) {
        show = false;
    }
    for mut vis in &mut root {
        vis.set_if_neq(if show { Visibility::Visible } else { Visibility::Hidden });
    }
    let line = world_care_prompt_line(
        nearby.in_range,
        nearby.nodes_exist,
        state.first_harvest_lived,
    );
    let line = if line == tap_vs_hold_prompt() { connected_use_label(!pads.is_empty(), settings.as_deref()).map(|u| line.replace("E ", &format!("{u} "))).unwrap_or_else(|| line.to_string()) } else { line.to_string() };
    if nearby.distance > crate::mercy_harvest_nodes::HARVEST_REACH + CLOSE_UP_REARM_PAD {
        arm.latched = false;
    }
    let k_bound = !gate.k_toggles();
    // The window only spends on frames the tail could be seen; hidden or K-blocked frames freeze it.
    if nearby.in_range && (!show || k_bound) && now < arm.until {
        arm.until += time.delta_secs_f64();
    }
    if nearby.in_range && !arm.latched {
        // A gated visit latches with no window, so the offer never flashes over the epiphany.
        (arm.latched, arm.until) = (true, if state.first_harvest_lived { now + CLOSE_UP_OFFER_SECS } else { 0.0 });
    }
    let live = show && nearby.in_range && nearby.nodes_exist && state.first_harvest_lived && now < arm.until && !k_bound && !offer.is_some_and(|o| o.spent);
    let line = if live { format!("{line}{}", close_up_offer_suffix()) } else { line.to_string() };
    for mut text in &mut text_q {
        if text.as_str() != line {
            **text = line.clone();
        }
    }
}

/// UI-CALM-1 — seeds on the first take of this session's first harvest; danger read is read-only.
fn advance_calm(
    (time, state): (Res<Time>, Res<FirstHarvestEpiphany>),
    (mut calm, mut lived): (ResMut<CalmQueue>, Local<Option<bool>>),
    travel: Option<Res<HexTravelState>>,
    (combat, presence): (Option<Res<crate::combat_core::CombatState>>, Option<Res<SoftPresence>>),
) {
    let (now, place) = (time.elapsed_secs_f64(), travel.as_deref().map(|t| t.current));
    if lived.replace(state.first_harvest_lived) == Some(false) && state.first_harvest_lived && state.harvests_this_session > 0 {
        calm.seed(now, place, state.pulse_line.clone()); // CL-U2: the mirror seeds to the current place
    }
    if calm.start.is_none() || calm.done(now) { return; }
    let tell = matches!((combat.as_deref(), presence.as_deref(), place), (Some(c), Some(p), Some(pl)) if crate::combat_core::tell_visible(c.lunge_timer, crate::combat_core::in_reach(pl, c, p.position.x, p.position.z)));
    calm.advance(now, place, tell);
}

fn update_harvest_pulse(
    state: Res<FirstHarvestEpiphany>,
    time: Res<Time>,
    mut root: Query<&mut Visibility, With<HarvestPulseRoot>>,
    mut text_q: Query<&mut Text, With<HarvestPulseText>>,
    calm: Option<Res<CalmQueue>>,
) {
    let now = time.elapsed_secs_f64();
    let held = calm.as_deref().filter(|c| !c.done(now) && c.held_line == state.pulse_line); // UI-CALM-1: combat cues never wait
    let show = held.map_or(now < state.pulse_until, |c| c.live(CalmStep::Pulse, now)) && !state.pulse_line.is_empty();
    for mut vis in &mut root {
        vis.set_if_neq(if show { Visibility::Visible } else { Visibility::Hidden });
    }
    if show {
        for mut text in &mut text_q {
            if text.as_str() != state.pulse_line {
            **text = state.pulse_line.clone();
        }
        }
    }
}

fn update_welcome_back(
    mut state: ResMut<FirstHarvestEpiphany>,
    time: Res<Time>,
    mut root: Query<
        (&mut Visibility, &mut BorderColor, &mut BackgroundColor),
        With<WelcomeBackRoot>,
    >,
) {
    // Same decay as well_glow / bench_glow — one breath, then rest.
    if state.welcome_glow > 0.0 {
        state.welcome_glow = (state.welcome_glow - time.delta_secs() * 0.55).max(0.0);
    }
    let show = welcome_visible(&state, time.elapsed_secs_f64());
    let glow = state.welcome_glow;
    for (mut vis, mut border, mut bg) in &mut root {
        vis.set_if_neq(if show { Visibility::Visible } else { Visibility::Hidden });
        if show {
            // Rest colors stay the existing welcome card; lift matches well_glow.
            let a = 0.40 + glow * 0.40;
            // state: welcome-back pulse — palette rest base + the existing glow lift.
            let rim = TITLE_BORDER.to_srgba();
            let plate = TITLE_PLATE_BG.to_srgba();
            border.set_if_neq(Color::srgba(
                (rim.red + glow * 0.20).min(1.0),
                (rim.green + glow * 0.16).min(1.0),
                (rim.blue + glow * 0.04).min(1.0),
                a,
            )
            .into());
            bg.set_if_neq(Color::srgba(
                plate.red + glow * 0.08,
                plate.green + glow * 0.10,
                plate.blue + glow * 0.06,
                1.0,
            )
            .into());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hour_sacred::HourSacred;
    use shared::space_law::HexFlag;

    #[test]
    fn prompt_shows_before_first_harvest() {
        let state = FirstHarvestEpiphany::default();
        let g = FirstSessionGuidance::default();
        assert!(state.prompt_visible(0.5, &g));
    }

    #[test]
    fn prompt_hides_after_linger() {
        let mut state = FirstHarvestEpiphany::default();
        state.first_harvest_lived = true;
        state.prompt_until = 2.0;
        let mut g = FirstSessionGuidance::default();
        g.objective = GuidanceObjective::FreeExploration;
        assert!(!state.prompt_visible(5.0, &g));
    }

    #[test]
    fn peace_hour_is_not_a_visitor() {
        let h = HourSacred::default();
        assert!(!h.session.peace_visitor_on_frontier());
        let s = FirstHarvestEpiphany::default();
        assert!(!s.peace_visitor);
    }

    #[test]
    fn frontier_without_charter_is_a_visitor() {
        let mut h = HourSacred::default();
        h.session.hex = HexFlag::Frontier;
        assert!(h.session.peace_visitor_on_frontier());
        h.session.charter_id = Some("iec-1".into());
        assert!(!h.session.peace_visitor_on_frontier());
    }

    #[test]
    fn welcome_held_yard() {
        let _env = crate::test_env::lock();
        let line = crate::hour_two_resume::welcome_line(false, true, false, None).unwrap();
        assert!(line.contains("yard remembers"));
        assert!(line.contains("climate"));
        assert!(!line.to_lowercase().contains("lethal"));
        assert!(crate::hour_two_resume::hour_two_welcome_reward(Some(
            line.as_str()
        )));
        assert_eq!(
            crate::hour_two_resume::welcome_glow_from_line(Some(line.as_str())),
            1.0
        );
    }

    #[test]
    fn first_boot_welcome_glow_stays_quiet() {
        // First Play boot: default state + no held pack → glow stays 0 (no XP sparkle).
        let s = FirstHarvestEpiphany::default();
        assert!(!s.welcome_shown);
        assert_eq!(s.welcome_glow, 0.0);
        assert!(!crate::hour_two_resume::hour_two_welcome_reward(None));
        assert_eq!(crate::hour_two_resume::welcome_glow_from_line(None), 0.0);
        assert_eq!(
            crate::hour_two_resume::welcome_line(false, false, false, None),
            None
        );
    }

    #[test]
    fn welcome_glow_only_lights_for_hour_two_held() {
        let _env = crate::test_env::lock();
        // Mirrors maybe_welcome_back's glow assignment without Bevy.
        let mut lit = FirstHarvestEpiphany::default();
        let hour_two = crate::hour_two_resume::welcome_line(false, true, false, None).unwrap();
        lit.welcome_glow =
            crate::hour_two_resume::welcome_glow_from_line(Some(hour_two.as_str()));
        assert_eq!(lit.welcome_glow, 1.0);

        let mut quiet = FirstHarvestEpiphany::default();
        for (h3, h2, sealed, echo) in [
            (true, true, false, None),
            (false, false, true, None),
            (false, false, false, Some("tend")),
        ] {
            let line = crate::hour_two_resume::welcome_line(h3, h2, sealed, echo).unwrap();
            quiet.welcome_glow =
                crate::hour_two_resume::welcome_glow_from_line(Some(line.as_str()));
            assert_eq!(
                quiet.welcome_glow, 0.0,
                "non-hour-two welcome must not light glow: {line}"
            );
        }
    }

    /// CARD WELCOME-FIELD-1 — Default keeps the -999.0 last_interact_at and
    /// starts with no welcome deadline.
    #[test]
    fn hud_top_welcome_default_has_no_deadline() {
        let s = FirstHarvestEpiphany::default();
        assert_eq!(s.last_interact_at, -999.0);
        assert_eq!(s.welcome_until, None);
        assert!(!welcome_visible(&s, 0.0));
    }

    /// CARD VP-HUD-TOP-1 / WELCOME-FIELD-1 — welcome_shown with no line written
    /// (first Play, echo loaded) keeps the plate hidden: no empty top-left bar.
    #[test]
    fn hud_top_welcome_shown_without_line_is_not_visible() {
        let mut s = FirstHarvestEpiphany::default();
        s.welcome_shown = true;
        assert_eq!(s.welcome_until, None);
        for now in [0.0, 1.0, 5.9, 30.0, 500.0, 993.0, 995.0, 998.9, 1200.0] {
            assert!(!welcome_visible(&s, now), "no line, now={now}");
        }
    }

    /// Mirrors maybe_welcome_back's write at `t`.
    fn hud_top_write_welcome_at(t: f64) -> FirstHarvestEpiphany {
        let _env = crate::test_env::lock();
        let mut s = FirstHarvestEpiphany::default();
        let line = apply_resume_welcome(&mut s, false, true, false, None);
        assert!(line.is_some());
        s.welcome_until = Some(t + WELCOME_SECS);
        s
    }

    /// CARD VP-HUD-TOP-1 / WELCOME-FIELD-1 — once a line is written at `t`,
    /// the plate shows until t + WELCOME_SECS, then hides; an E interact after
    /// the write hides it. last_interact_at keeps its -999.0 default.
    #[test]
    fn hud_top_welcome_with_line_visible_until_welcome_secs() {
        for t in [0.0, 2.5, 40.0, 993.25, 2000.0] {
            let mut s = hud_top_write_welcome_at(t);
            assert_eq!(s.last_interact_at, -999.0, "write leaves last_interact_at");
            assert!(welcome_visible(&s, t), "at write t={t}");
            assert!(welcome_visible(&s, t + WELCOME_SECS - 0.01), "just before end t={t}");
            assert!(!welcome_visible(&s, t + WELCOME_SECS), "at end t={t}");
            assert!(!welcome_visible(&s, t + WELCOME_SECS + 10.0), "after end t={t}");
            s.last_interact_at = t + 1.0;
            assert!(!welcome_visible(&s, t + 1.5), "after E t={t}");
        }
    }

    /// CARD WELCOME-FIELD-1 — the t = 993.0 write that collided with the old
    /// -999.0 sentinel on #644 now shows for the full WELCOME_SECS.
    #[test]
    fn welcome_field_line_written_at_993_stays_visible() {
        let t = 993.0;
        let s = hud_top_write_welcome_at(t);
        assert_eq!(s.welcome_until, Some(999.0));
        for dt in [0.0, 0.5, 3.0, 5.99] {
            assert!(welcome_visible(&s, t + dt), "t=993 + {dt}");
        }
        assert!(!welcome_visible(&s, t + WELCOME_SECS), "ends at 999");
    }

    /// CARD WELCOME-FIELD-1 (Core ruling) — E pressed before the welcome line
    /// is written leaves a positive last_interact_at that now survives the
    /// write; the welcome must still show. An E after the write still hides it.
    #[test]
    fn welcome_field_e_before_write_still_shows_welcome() {
        let _env = crate::test_env::lock();
        let mut s = FirstHarvestEpiphany::default();
        s.last_interact_at = 38.5; // E at t = 38.5, before the write
        assert!(apply_resume_welcome(&mut s, false, true, false, None).is_some());
        s.welcome_until = Some(40.0 + WELCOME_SECS); // written at t = 40
        assert_eq!(s.last_interact_at, 38.5, "write keeps the earlier stamp");
        assert!(welcome_visible(&s, 40.0));
        assert!(welcome_visible(&s, 45.9));
        assert!(!welcome_visible(&s, 46.0));
        s.last_interact_at = 41.0; // E after the write
        assert!(!welcome_visible(&s, 41.5));
    }

    /// CARD WELCOME-FIELD-1 — the cooldown readers (hold_e_tend_blocked, the
    /// L604 gate) still only act on a positive last_interact_at.
    #[test]
    fn welcome_field_cooldown_reads_positive_only() {
        assert!(!hold_e_tend_blocked(0, 0, -999.0, 1.0));
        assert!(hold_e_tend_blocked(0, 0, 10.0, 10.5));
        assert!(!hold_e_tend_blocked(0, 0, 10.0, 11.5));
    }

    /// Playtest H2-RESUME: quit/rerun names the yard, skips WASD, First Play glow 0.
    #[test]
    fn h2_resume_welcome_skips_wasd_and_pack_survives() {
        let _env = crate::test_env::lock();
        let mut first_play = FirstHarvestEpiphany::default();
        assert!(apply_resume_welcome(&mut first_play, false, false, false, None).is_none());
        assert!(!first_play.welcome_shown);
        assert_eq!(first_play.welcome_glow, 0.0);

        let mut held = FirstHarvestEpiphany::default();
        let line = apply_resume_welcome(&mut held, false, true, false, None).unwrap();
        assert!(line.contains("Welcome back"));
        assert!(line.contains("Hour two held"));
        assert!(line.contains("the yard remembers"));
        assert!(held.welcome_shown);
        assert_eq!(held.welcome_glow, 1.0);

        let mut g = FirstSessionGuidance::default();
        assert_eq!(g.objective, GuidanceObjective::MoveAround);
        g.hour_two_held = true;
        g.resume_from_pack();
        assert_ne!(g.objective, GuidanceObjective::MoveAround);
        assert_eq!(g.objective, GuidanceObjective::PlantFabricator);

        let pack = shared::stranger_loop_proof::hour_two_held_fixture();
        let json = serde_json::to_string(&pack).expect("pack");
        let loaded = shared::hour_two::HourTwoPack::from_json(&json);
        assert!(loaded.complete);
        assert!(loaded.ledger_settled());
        assert!(loaded.session.charter_skin_live());
        assert_eq!(crate::hour_sacred::HOUR_TWO_PATH, "data/powrush_hour_two.json");
    }

    #[test]
    fn wards_claim_use_as_dress_not_take() {
        let mut s = FirstHarvestEpiphany::default();
        s.wards_near = true;
        assert!(!s.well_in_reach);
        assert!(s.harvest_use_is_claimed());
        assert!(!s.threshold_near);
    }

    /// CARD WELL-BEFORE-WARDS-1 — Ward post and skirmish well both in reach.
    /// E tends the well. Wards do not claim Use. The climate slab line is untouched.
    #[test]
    fn both_near_e_tends_the_well() {
        use bevy::input::gamepad::GamepadRumbleRequest;
        use bevy::prelude::*;
        use shared::ledger_bind::LedgerBoard;
        use shared::skirmish_well::{WellHold, WELL_ANCHORS};

        use crate::coop_voice::VoiceYard;
        use crate::harvest_feel::SoftRbePool;
        use crate::heartwood_wards::{claim_ward_use, WardSession};
        use crate::human_presence::SoftPresence;
        use crate::ledger_bind::LedgerYard;
        use crate::skirmish_well::{
            handle_well, mark_well_near, near_first_well, skirmish_well_word, WellYard,
        };
        use crate::soft_play_bindings;
        use crate::thriving_moments::ThrivingMoments;

        let (x, y, z) = WELL_ANCHORS[0];
        let presence = SoftPresence {
            position: Vec3::new(x, y, z),
            ..Default::default()
        };
        assert!(near_first_well(&presence));

        let mut app = App::new();
        app.add_plugins(bevy::MinimalPlugins)
            .insert_resource(presence)
            .init_resource::<WellYard>()
            .init_resource::<VoiceYard>()
            .insert_resource(LedgerYard {
                board: LedgerBoard::default(),
                sash_open: false,
            })
            .init_resource::<FirstHarvestEpiphany>()
            .init_resource::<ThrivingMoments>()
            .init_resource::<SoftRbePool>()
            .init_resource::<ButtonInput<KeyCode>>()
            .add_message::<GamepadRumbleRequest>()
            .add_systems(PreUpdate, mark_well_near)
            .add_systems(Update, handle_well);

        app.world_mut()
            .resource_mut::<FirstHarvestEpiphany>()
            .wards_near = true;
        app.world_mut()
            .resource_mut::<FirstHarvestEpiphany>()
            .first_harvest_lived = true;
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(soft_play_bindings::INTERACT);
        app.update();

        let well_in_reach = {
            let epi = app.world().resource::<FirstHarvestEpiphany>();
            assert!(epi.wards_near, "ward post still in reach");
            assert!(epi.well_in_reach, "skirmish well reach");
            assert!(
                !epi.harvest_use_is_claimed(),
                "wards must not claim Use while a well is in reach"
            );
            assert!(!wards_may_claim_use(epi.wards_near, epi.well_in_reach));
            epi.well_in_reach
        };

        let yard = app.world().resource::<WellYard>();
        assert_eq!(yard.well.wins, 1);
        assert_eq!(yard.well.hold, WellHold::Human);
        assert_eq!(
            skirmish_well_word(yard.well.hold, 0.0, yard.well.losses),
            "Tended",
            "rested well word after E"
        );
        assert!(yard.well.last_line.contains("The well is yours"));

        let mut wards = WardSession::default();
        assert!(!claim_ward_use(true, well_in_reach, true, &mut wards));
        assert_eq!(wards.dress.tends, 0);
    }

    fn well_e_press(app: &mut App) {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(soft_play_bindings::INTERACT);
        let mut input = app.world_mut().resource_mut::<PlayerInput>();
        input.interact = true;
        input.interact_held = true;
    }

    fn well_e_release(app: &mut App) {
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.release(soft_play_bindings::INTERACT);
        keys.clear();
        let mut input = app.world_mut().resource_mut::<PlayerInput>();
        input.interact = false;
        input.interact_held = false;
    }

    /// CARD WELL-E-AFTER-TAKE-1 — Sanctuary ember is also the first well.
    /// From a fresh epiphany the first in-range E takes and does not contest.
    /// The next E, after the PreUpdate latch, contests and does not take.
    #[test]
    fn well_e_after_take_first_e_takes_next_e_contests() {
        use bevy::input::gamepad::GamepadRumbleRequest;
        use shared::ledger_bind::LedgerBoard;
        use shared::skirmish_well::{WellHold, WELL_ANCHORS};

        use crate::coop_voice::VoiceYard;
        use crate::human_presence::SoftPresence;
        use crate::ledger_bind::LedgerYard;
        use crate::mercy_harvest_nodes::MercyHarvestNode;
        use crate::skirmish_well::{handle_well, mark_well_near, WellYard};
        use crate::thriving_moments::{ThrivingKind, ThrivingMoments};

        let (x, y, z) = WELL_ANCHORS[0];
        let mut app = App::new();
        app.add_plugins(bevy::MinimalPlugins)
            .insert_resource(SoftPresence {
                position: Vec3::new(x, y, z),
                ..Default::default()
            })
            .init_resource::<WellYard>()
            .init_resource::<VoiceYard>()
            .insert_resource(LedgerYard {
                board: LedgerBoard::default(),
                sash_open: false,
            })
            .init_resource::<FirstHarvestEpiphany>()
            .init_resource::<FirstSessionGuidance>()
            .init_resource::<ThrivingMoments>()
            .init_resource::<AbundanceJourneyEcho>()
            .init_resource::<NearbyMercyNode>()
            .init_resource::<SoftRbePool>()
            .init_resource::<WorldAnswer>()
            .init_resource::<PlayerInput>()
            .init_resource::<ButtonInput<KeyCode>>()
            .add_message::<GamepadRumbleRequest>()
            .add_systems(PreUpdate, mark_well_near)
            .add_systems(Update, (handle_interact_harvest, handle_well).chain());

        let node = app
            .world_mut()
            .spawn(MercyHarvestNode {
                name: "Sanctuary ember",
                climate_id: 1,
                vitality: 1.0,
                harvests: 0,
                pulse: 0.0,
            })
            .id();
        {
            let mut nearby = app.world_mut().resource_mut::<NearbyMercyNode>();
            nearby.entity = Some(node);
            nearby.name = Some("Sanctuary ember");
            nearby.distance = 0.0;
            nearby.in_range = true;
            nearby.nodes_exist = true;
        }

        assert!(
            !app.world()
                .resource::<FirstHarvestEpiphany>()
                .first_harvest_lived
        );
        assert!(!app.world().resource::<WellYard>().first_harvest_lived);

        well_e_press(&mut app);
        app.update();

        {
            let epi = app.world().resource::<FirstHarvestEpiphany>();
            assert!(epi.first_harvest_lived, "first E takes");
            assert_eq!(epi.harvests_this_session, 1);
            assert!(!epi.well_near, "take frame does not yield the well");
            assert_eq!(epi.pulse_line, "Taken · +1.2 vitality · hold E to tend", "TEND-FEEL-1: one name, under 44");
            assert!(crate::player_words::retired_in(&epi.pulse_line).is_none());
        }
        {
            let yard = app.world().resource::<WellYard>();
            assert!(
                !yard.first_harvest_lived,
                "latch waits for the next PreUpdate"
            );
            assert_eq!(yard.well.wins, 0, "first E does not contest");
            assert_eq!(yard.well.hold, WellHold::Traveler);
        }
        assert_eq!(
            app.world().get::<MercyHarvestNode>(node).unwrap().harvests,
            1
        );
        assert!(app
            .world()
            .resource::<ThrivingMoments>()
            .fired
            .contains(&ThrivingKind::FirstMercyHarvest));
        assert!(!app
            .world()
            .resource::<ThrivingMoments>()
            .fired
            .contains(&ThrivingKind::FirstWell));
        assert_eq!(app.world().resource::<WorldAnswer>().kind, AnswerKind::Take);

        well_e_release(&mut app);
        app.update();

        {
            let yard = app.world().resource::<WellYard>();
            assert!(
                yard.first_harvest_lived,
                "quiet frame latches the lived take"
            );
            assert_eq!(yard.well.wins, 0, "no E, no contest");
            assert_eq!(yard.well.hold, WellHold::Traveler);
        }
        {
            let epi = app.world().resource::<FirstHarvestEpiphany>();
            assert!(epi.well_near);
            assert_eq!(epi.harvests_this_session, 1);
        }

        well_e_press(&mut app);
        app.update();

        {
            let epi = app.world().resource::<FirstHarvestEpiphany>();
            assert_eq!(epi.harvests_this_session, 1, "second E does not take");
            assert!(epi.well_near);
        }
        {
            let yard = app.world().resource::<WellYard>();
            assert!(yard.first_harvest_lived);
            assert_eq!(yard.well.wins, 1, "next E contests");
            assert_eq!(yard.well.hold, WellHold::Human);
            assert!(yard.well.last_line.contains("The well is yours"));
        }
        assert_eq!(
            app.world().get::<MercyHarvestNode>(node).unwrap().harvests,
            1
        );
        assert!(app
            .world()
            .resource::<ThrivingMoments>()
            .fired
            .contains(&ThrivingKind::FirstWell));
    }

    #[test]
    fn depths_claims_use_as_restore_not_take() {
        let mut s = FirstHarvestEpiphany::default();
        s.depths_near = true;
        assert!(s.harvest_use_is_claimed());
        assert!(!s.threshold_near);
        assert!(!s.wards_near);
    }

    #[test]
    fn tap_e_and_hold_e_stay_distinct() {
        assert!(!is_hold_e_tend(0.20));
        assert!(!is_hold_e_tend(0.39));
        assert!(is_hold_e_tend(TEND_HOLD));
        assert!(is_hold_e_tend(0.50));
        assert_eq!(tap_vs_hold_prompt(), "tap E take  ·  hold E tend");
        assert_ne!(tap_vs_hold_prompt(), "E tend the glow");
    }

    /// PLAYTEST-1 line 4 / CARD H-2026-09-16-HOLD-E-TEND:
    /// after tap-E take, hold-E tend yields breathe/harmony before Care cycle.
    #[test]
    fn after_take_hold_e_tend_lands_breathe_harmony_before_care_cycle() {
        let harvests = 1u32;
        let tends = 0u32;
        let take_at = 10.0;
        let hold_at = take_at + TEND_HOLD;
        assert!(
            !hold_e_tend_blocked(harvests, tends, take_at, hold_at),
            "take cooldown must not eat hold-E tend"
        );
        assert!(is_hold_e_tend(TEND_HOLD));

        let pulse = tend_harmony_pulse_line("Sanctuary ember", 0.4);
        assert!(pulse.contains("harmony"));
        assert!(pulse.contains("Tended"));
        assert!(!pulse.contains("Care cycle"));
        assert!(!pulse.contains("Temper"));
        assert!(!pulse.contains("Distill Ward"));
        assert_eq!(tend_breathe_answer(), "tended — the node breathes");
        assert_eq!(
            world_care_prompt_line(true, true, true),
            tap_vs_hold_prompt()
        );
        assert!(world_care_prompt_visible(true, true, true, false, false));

        let card = crate::mercy_harvest_nodes::care_cycle_card_line(false);
        assert!(card.contains("Care cycle"));
        assert!(card.contains("Temper"));
        let breathe_until = hold_at + PULSE_SECS;
        assert!(!crate::mercy_harvest_nodes::care_cycle_may_raise(
            1,
            hold_at + 0.5,
            breathe_until,
            &pulse,
            true
        ));
        assert!(crate::mercy_harvest_nodes::care_cycle_may_raise(
            1,
            breathe_until + 0.1,
            breathe_until,
            &pulse,
            true
        ));
    }

    /// CARD CARE-PROMPT-YIELD-1 — an active care strip hides the world-care
    /// prompt that would otherwise share the centred bottom-128 anchor.
    /// `active: false` keeps the pre-gate Visible result.
    #[test]
    fn care_prompt_yield_1_hides_when_care_cycle_active() {
        let mut app = App::new();
        app.add_plugins(bevy::MinimalPlugins)
            .init_resource::<FirstHarvestEpiphany>()
            .init_resource::<FirstSessionGuidance>()
            .init_resource::<NearbyMercyNode>()
            .add_systems(Update, update_world_care_prompt);
        app.world_mut().spawn((WorldCarePromptRoot, Visibility::Hidden));
        {
            let mut nearby = app.world_mut().resource_mut::<NearbyMercyNode>();
            nearby.in_range = true;
            nearby.nodes_exist = true;
        }

        let mut active = CareCycleOffer::default();
        active.active = true;
        app.insert_resource(active);
        app.update();
        assert_eq!(
            world_care_prompt_vis(&mut app),
            Visibility::Hidden,
            "active care strip yields the world-care prompt"
        );

        let mut quiet = CareCycleOffer::default();
        quiet.active = false;
        app.insert_resource(quiet);
        app.update();
        assert_eq!(
            world_care_prompt_vis(&mut app),
            Visibility::Visible,
            "inactive care strip leaves the in-range prompt visible"
        );
    }

    /// TEND-FEEL-2 P3 — the tend and take line lingers 2.6 s, not 4.2 s: no longer than the level-up toast, and shorter than the calm pulse hold.
    #[test]
    fn tf2_p3_the_tend_line_lingers_a_short_while() {
        const { assert!(PULSE_SECS <= crate::level_up::TOAST_SECS as f64 + 0.05 && PULSE_SECS >= 2.0) };
        const { assert!(PULSE_SECS < CALM_PULSE_SECS) };
    }

    /// TEND-FEEL-2 P2 — the real world-care prompt follows the situation. With a glow in the yard but none in reach: it shows on its own, steps
    /// aside at the Threshold orb (the Now card says the tend there), steps aside with a foe in strike reach, and with a glow in reach it stays.
    #[test]
    fn tf2_p2_the_care_prompt_steps_aside_at_the_orb_and_in_a_fight() {
        let mut app = App::new();
        app.add_plugins(bevy::MinimalPlugins)
            .init_resource::<FirstHarvestEpiphany>()
            .init_resource::<FirstSessionGuidance>()
            .init_resource::<NearbyMercyNode>()
            .insert_resource(crate::hex_travel::HexTravelState { current: shared::hex_travel::PlaceId::Heartwood })
            .init_resource::<crate::combat_core::CombatState>()
            .add_systems(Update, update_world_care_prompt);
        app.insert_resource(SoftPresence { position: Vec3::new(40.0, 0.0, 40.0), ..Default::default() });
        app.world_mut().spawn((WorldCarePromptRoot, Visibility::Hidden));
        app.world_mut().spawn((WorldCarePromptText, Text::new("")));
        {
            let mut guidance = app.world_mut().resource_mut::<FirstSessionGuidance>();
            guidance.objective = GuidanceObjective::HarvestWithInteract;
            let mut nearby = app.world_mut().resource_mut::<NearbyMercyNode>();
            nearby.nodes_exist = true;
        }
        let text = |app: &mut App| { let mut q = app.world_mut().query_filtered::<&Text, With<WorldCarePromptText>>(); q.single(app.world()).unwrap().as_str().to_string() };
        app.update();
        assert_eq!((world_care_prompt_vis(&mut app), text(&mut app).as_str()), (Visibility::Visible, "Walk to a glow"), "a glow somewhere, none in reach: the walk line shows");
        app.world_mut().resource_mut::<FirstHarvestEpiphany>().threshold_near = true;
        app.update();
        assert_eq!(world_care_prompt_vis(&mut app), Visibility::Hidden, "at the orb the walk line is gone, so it never sits beside the orb's tend line");
        app.world_mut().resource_mut::<NearbyMercyNode>().in_range = true;
        app.update();
        assert_eq!((world_care_prompt_vis(&mut app), text(&mut app).as_str()), (Visibility::Visible, tap_vs_hold_prompt()), "a glow in reach keeps its own line");
        {
            app.world_mut().resource_mut::<FirstHarvestEpiphany>().threshold_near = false;
            app.world_mut().resource_mut::<NearbyMercyNode>().in_range = false;
            let home = crate::combat_core::fight_home(shared::hex_travel::PlaceId::Heartwood);
            app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(home[0], 0.0, home[1]);
        }
        app.update();
        assert_eq!(world_care_prompt_vis(&mut app), Visibility::Hidden, "with the foe in strike reach the walk line is gone");
        assert!(crate::combat_core::STRIKE_OVER_PROMPT && !crate::combat_core::prompts_block(true, true), "and a showing prompt still never stops a strike in reach");
    }

    /// FIND-PICKUP-1 FP1-C1 — the care prompt no longer calls the player to a find: a gem on the ground (E belongs to it) changes nothing on the
    /// prompt. After the first harvest, with the walk line timed out, it stays hidden; with a glow somewhere it says the walk line as before; it never
    /// reads "Walk to the find".
    #[test]
    fn fp1_c1_the_care_prompt_no_longer_calls_the_player_to_a_find() {
        let mut app = App::new();
        app.add_plugins(bevy::MinimalPlugins)
            .init_resource::<FirstHarvestEpiphany>()
            .init_resource::<FirstSessionGuidance>()
            .init_resource::<NearbyMercyNode>()
            .insert_resource(crate::hex_travel::HexTravelState { current: shared::hex_travel::PlaceId::Sanctuary })
            .init_resource::<crate::combat_core::CombatState>()
            .add_systems(Update, update_world_care_prompt);
        app.insert_resource(SoftPresence { position: Vec3::new(40.0, 0.0, 40.0), ..Default::default() });
        app.world_mut().spawn((WorldCarePromptRoot, Visibility::Hidden));
        app.world_mut().spawn((WorldCarePromptText, Text::new("")));
        {
            let mut epi = app.world_mut().resource_mut::<FirstHarvestEpiphany>();
            epi.first_harvest_lived = true;
            epi.prompt_until = -1.0;
            app.world_mut().resource_mut::<FirstSessionGuidance>().objective = GuidanceObjective::OpenInventory;
            app.world_mut().resource_mut::<NearbyMercyNode>().nodes_exist = true;
        }
        let text = |app: &mut App| { let mut q = app.world_mut().query_filtered::<&Text, With<WorldCarePromptText>>(); q.single(app.world()).unwrap().as_str().to_string() };
        app.update();
        assert_eq!(world_care_prompt_vis(&mut app), Visibility::Hidden, "no gem: the timed-out walk line stays hidden");
        app.world_mut().resource_mut::<FirstHarvestEpiphany>().find_claims_e = true;
        app.update();
        assert_eq!(world_care_prompt_vis(&mut app), Visibility::Hidden, "a gem is in E reach: the prompt does not call the player to it");
        app.world_mut().resource_mut::<FirstHarvestEpiphany>().first_harvest_lived = false;
        app.update();
        assert_eq!((world_care_prompt_vis(&mut app), text(&mut app).as_str()), (Visibility::Visible, "Walk to a glow"), "the walk line is as before");
        assert!(!text(&mut app).contains("find"), "no find call: {}", text(&mut app));
        app.world_mut().resource_mut::<NearbyMercyNode>().in_range = true;
        app.update();
        assert!(text(&mut app).starts_with(tap_vs_hold_prompt()), "a glow in reach keeps its tend line: {}", text(&mut app));
        assert!(crate::combat_core::STRIKE_OVER_PROMPT && !crate::combat_core::prompts_block(true, true), "a showing prompt never stops a strike in reach");
    }

    /// SENTRY-FIGHT-1 SF1-P1 — the real care prompt steps aside in the Threshold Sentry's reach as it does in the Prowler's (TEND-FEEL-2): with a
    /// glow somewhere and none in reach it shows away from the Sentry, is gone in its reach, comes back when the Sentry is down, and a glow in
    /// reach keeps it. (GEM-CALL-1's find call is retired by FIND-PICKUP-1.)
    #[test]
    fn sf1_p1_the_care_prompt_steps_aside_in_the_sentrys_reach() {
        use crate::droid::{DroidState, DROID_HOME};
        let mut app = App::new();
        app.add_plugins(bevy::MinimalPlugins)
            .init_resource::<FirstHarvestEpiphany>()
            .init_resource::<FirstSessionGuidance>()
            .init_resource::<NearbyMercyNode>()
            .insert_resource(crate::hex_travel::HexTravelState { current: shared::hex_travel::PlaceId::Heartwood })
            .init_resource::<crate::combat_core::CombatState>()
            .init_resource::<DroidState>()
            .add_systems(Update, update_world_care_prompt);
        app.insert_resource(SoftPresence { position: Vec3::new(40.0, 0.0, 40.0), ..Default::default() });
        app.world_mut().spawn((WorldCarePromptRoot, Visibility::Hidden));
        app.world_mut().spawn((WorldCarePromptText, Text::new("")));
        app.world_mut().resource_mut::<FirstSessionGuidance>().objective = GuidanceObjective::HarvestWithInteract;
        app.world_mut().resource_mut::<NearbyMercyNode>().nodes_exist = true;
        let at = |app: &mut App, x: f32, z: f32| app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(x, 0.0, z);
        app.update();
        assert_eq!(world_care_prompt_vis(&mut app), Visibility::Visible, "away from both foes: the walk line shows");
        at(&mut app, DROID_HOME[0], DROID_HOME[1]);
        app.update();
        assert_eq!(world_care_prompt_vis(&mut app), Visibility::Hidden, "in the Sentry's reach the walk line is gone");
        app.world_mut().resource_mut::<FirstHarvestEpiphany>().find_claims_e = true;
        app.update();
        assert_eq!(world_care_prompt_vis(&mut app), Visibility::Hidden, "a gem claiming E changes nothing there");
        app.world_mut().resource_mut::<FirstHarvestEpiphany>().find_claims_e = false;
        app.world_mut().resource_mut::<NearbyMercyNode>().in_range = true;
        app.update();
        assert_eq!(world_care_prompt_vis(&mut app), Visibility::Visible, "a glow in reach keeps its tend line");
        app.world_mut().resource_mut::<NearbyMercyNode>().in_range = false;
        at(&mut app, DROID_HOME[0] + crate::droid::DROID_REACH + 0.5, DROID_HOME[1]);
        app.update();
        assert_eq!(world_care_prompt_vis(&mut app), Visibility::Visible, "just outside its reach the line is back");
        at(&mut app, DROID_HOME[0], DROID_HOME[1]);
        app.world_mut().resource_mut::<DroidState>().taken = crate::combat_core::HEALTH;
        app.update();
        assert_eq!(world_care_prompt_vis(&mut app), Visibility::Visible, "a down Sentry no longer holds the prompt aside");
        assert!(crate::combat_core::STRIKE_OVER_PROMPT && !crate::combat_core::prompts_block(true, true), "a showing prompt still never stops a strike in reach");
    }

    /// FIND-PICKUP-1 FP1-E1 — E on the real interact system. With a gem in reach and no glow in reach, a press is the gem's take (find_take) and
    /// no glow-take or tend fires, the release after it is inert, and a key still held after the gem is gone stays inert too; with a glow in reach
    /// the press is the glow's tap-take as before, and the claim does nothing; the next press after a claimed one works normally.
    #[test]
    fn fp1_e1_e_takes_the_gem_and_a_glow_keeps_its_take() {
        let hold = |app: &mut App, secs: f64| { set_use_level(app, true, true); advance_secs(app, 0.05); set_use_level(app, false, true); advance_secs(app, secs); };
        let release = |app: &mut App| { set_use_level(app, false, false); advance_secs(app, 0.05); };
        let mut app = player_input_tend_app();
        { let mut n = app.world_mut().resource_mut::<NearbyMercyNode>(); n.in_range = false; n.nodes_exist = false; }
        app.world_mut().resource_mut::<FirstHarvestEpiphany>().find_claims_e = true;
        hold(&mut app, 0.1);
        assert!(app.world().resource::<FirstHarvestEpiphany>().find_take, "the press is the gem's take");
        assert_eq!(session_counts(&app), (0, 0), "no glow-take or tend");
        app.world_mut().resource_mut::<FirstHarvestEpiphany>().find_take = false; // the tap was spent (fight_end does this)
        advance_secs(&mut app, 0.3);
        assert!(!app.world().resource::<FirstHarvestEpiphany>().find_take, "a key held down is one take, not one per frame");
        app.world_mut().resource_mut::<FirstHarvestEpiphany>().find_claims_e = false; // the gem is gone, E is still down
        app.world_mut().resource_mut::<FirstHarvestEpiphany>().find_take = false;
        advance_secs(&mut app, 0.6); // no new press: the key is simply still down
        release(&mut app);
        assert_eq!(session_counts(&app), (0, 0), "a key held past the pickup does not take or tend a glow when let go");
        { let mut n = app.world_mut().resource_mut::<NearbyMercyNode>(); n.in_range = true; n.nodes_exist = true; }
        set_use_level(&mut app, true, true); advance_secs(&mut app, 0.05); release(&mut app);
        assert_eq!(session_counts(&app).0, 1, "the next press works: a glow in reach takes as before");
        // A glow in reach beats a stale claim.
        let mut app = player_input_tend_app();
        app.world_mut().resource_mut::<FirstHarvestEpiphany>().find_claims_e = true;
        set_use_level(&mut app, true, true); advance_secs(&mut app, 0.05); release(&mut app);
        assert_eq!((session_counts(&app).0, app.world().resource::<FirstHarvestEpiphany>().find_take), (1, false), "glow in reach: E takes the glow, not the gem");
    }

    /// HUNT-SKIN-1 HS1-E1 — with a body or scrap claiming E (no gem, no glow in reach), a press is the hunt's take (hunt_take), never the
    /// gem's (find_take) and never a glow-take or tend; with a glow in reach the glow keeps E and the claim does nothing.
    #[test]
    fn hs1_e1_e_on_a_body_or_scrap_is_the_hunts_and_a_glow_keeps_its_take() {
        let release = |app: &mut App| { set_use_level(app, false, false); advance_secs(app, 0.05); };
        let mut app = player_input_tend_app();
        { let mut n = app.world_mut().resource_mut::<NearbyMercyNode>(); n.in_range = false; n.nodes_exist = false; }
        app.world_mut().resource_mut::<FirstHarvestEpiphany>().hunt_claims_e = true;
        set_use_level(&mut app, true, true); advance_secs(&mut app, 0.05); set_use_level(&mut app, false, true); advance_secs(&mut app, 0.1);
        let e = app.world().resource::<FirstHarvestEpiphany>();
        assert_eq!((e.hunt_take, e.find_take), (true, false), "the press is the hunt's take, not the gem's");
        assert_eq!(session_counts(&app), (0, 0), "no glow-take or tend");
        release(&mut app);
        assert_eq!(session_counts(&app), (0, 0), "letting go after the take does not tend");
        // A glow in reach beats a stale hunt claim.
        let mut app = player_input_tend_app();
        app.world_mut().resource_mut::<FirstHarvestEpiphany>().hunt_claims_e = true;
        set_use_level(&mut app, true, true); advance_secs(&mut app, 0.05); release(&mut app);
        assert_eq!((session_counts(&app).0, app.world().resource::<FirstHarvestEpiphany>().hunt_take), (1, false), "glow in reach: E takes the glow");
    }

    fn world_care_prompt_vis(app: &mut App) -> Visibility {
        let mut q = app
            .world_mut()
            .query_filtered::<&Visibility, With<WorldCarePromptRoot>>();
        *q.iter(app.world())
            .next()
            .expect("world-care prompt root")
    }

    /// CARD HUD-ANCHOR-REGISTRY-1B — on MoveAround, with nodes and none in
    /// range, Guidance shows and CarePrompt hides so the WASD line is on
    /// screen. In range, or after MoveAround advances, R2 applies. Exactly
    /// one of the two is visible. Visibility only.
    #[test]
    fn hour1_move_around_guidance_outranks_care_prompt() {
        use crate::first_session_guidance::{
            update_guidance_visibility, FirstSessionGuidanceStrip,
        };
        use crate::title_screen::LaunchDoor;

        let mut app = App::new();
        app.add_plugins(bevy::MinimalPlugins)
            .init_resource::<FirstHarvestEpiphany>()
            .init_resource::<FirstSessionGuidance>()
            .init_resource::<NearbyMercyNode>()
            .insert_resource(LaunchDoor::InYard)
            .add_systems(
                Update,
                (update_world_care_prompt, update_guidance_visibility),
            );
        app.world_mut()
            .spawn((WorldCarePromptRoot, Visibility::Hidden));
        app.world_mut()
            .spawn((FirstSessionGuidanceStrip, Visibility::Hidden));
        {
            let mut nearby = app.world_mut().resource_mut::<NearbyMercyNode>();
            nearby.nodes_exist = true;
            nearby.in_range = false;
        }

        let stamp = hour1_order_stamp(&app);
        app.update();
        assert_eq!(
            guidance_strip_vis(&mut app),
            Visibility::Visible,
            "MoveAround with no node in range shows Guidance"
        );
        assert_eq!(
            world_care_prompt_vis(&mut app),
            Visibility::Hidden,
            "CarePrompt hides so the WASD line can show"
        );
        assert!(
            exactly_one_action_bar_line(&mut app),
            "exactly one of Guidance or CarePrompt"
        );
        assert_eq!(hour1_order_stamp(&app), stamp);

        app.world_mut().resource_mut::<NearbyMercyNode>().in_range = true;
        app.update();
        assert_eq!(
            world_care_prompt_vis(&mut app),
            Visibility::Visible,
            "a node in range returns the CarePrompt under R2"
        );
        assert_eq!(guidance_strip_vis(&mut app), Visibility::Hidden);
        assert!(exactly_one_action_bar_line(&mut app));
        assert_eq!(
            app.world().resource::<FirstSessionGuidance>().objective,
            GuidanceObjective::MoveAround
        );
        assert!(!app.world().resource::<FirstHarvestEpiphany>().first_harvest_lived);

        app.world_mut().resource_mut::<NearbyMercyNode>().in_range = false;
        app.world_mut().resource_mut::<FirstSessionGuidance>().objective =
            GuidanceObjective::ApproachGlowingNode;
        let advanced = hour1_order_stamp(&app);
        app.update();
        assert_eq!(
            world_care_prompt_vis(&mut app),
            Visibility::Visible,
            "after MoveAround advances, R2 lets the CarePrompt show"
        );
        assert_eq!(guidance_strip_vis(&mut app), Visibility::Hidden);
        assert!(exactly_one_action_bar_line(&mut app));
        assert_eq!(hour1_order_stamp(&app), advanced);
    }

    fn hour1_order_stamp(app: &App) -> (GuidanceObjective, bool, bool, f64, bool, f64) {
        let guidance = app.world().resource::<FirstSessionGuidance>();
        let epi = app.world().resource::<FirstHarvestEpiphany>();
        (
            guidance.objective.clone(),
            guidance.active,
            guidance.dismissed,
            guidance.shown_at_seconds,
            epi.first_harvest_lived,
            epi.prompt_until,
        )
    }

    fn guidance_strip_vis(app: &mut App) -> Visibility {
        use crate::first_session_guidance::FirstSessionGuidanceStrip;
        let mut q = app
            .world_mut()
            .query_filtered::<&Visibility, With<FirstSessionGuidanceStrip>>();
        *q.iter(app.world())
            .next()
            .expect("guidance strip")
    }

    fn exactly_one_action_bar_line(app: &mut App) -> bool {
        let guidance_on = guidance_strip_vis(app) == Visibility::Visible;
        let prompt_on = world_care_prompt_vis(app) == Visibility::Visible;
        guidance_on ^ prompt_on
    }

    #[test]
    fn unmatched_take_does_not_block_hold_e_tend() {
        assert!(!hold_e_tend_blocked(1, 0, 10.0, 10.1));
        assert!(hold_e_tend_blocked(1, 1, 10.0, 10.5));
        assert!(!hold_e_tend_blocked(1, 1, 10.0, 11.3));
    }

    /// CARD FLESH-EPIPHANY-PLACE — tend pulse may name the Place stood in.
    /// Tend words, breathe answer, and guidance advance stay. No new PlaceId.
    #[test]
    fn flesh_epiphany_place_names_stood_place_tend_line_stays() {
        use crate::hex_travel::HexTravelState;
        use crate::human_presence::SoftPresence;
        use crate::title_screen::TITLE_CHROME_CONTINUE;
        use shared::hex_travel::PlaceId;
        use shared::persona::STEWARD_ONLINE_YES;

        let bare = tend_harmony_pulse_line("Sanctuary ember", 0.4);
        assert_eq!(bare, "Tended Sanctuary ember · +0.4 harmony");
        assert_eq!(tend_pulse_at_place("Sanctuary ember", 0.4, None), bare);
        assert!(bare.contains("Tended"));
        assert!(bare.contains("harmony"));
        assert!(!bare.contains("Care cycle"));

        assert_eq!(epiphany_stood_place_name(PlaceId::Sanctuary, false), "Sanctuary");
        assert_eq!(epiphany_stood_place_name(PlaceId::Heartwood, false), "Heartwood");
        assert_eq!(
            epiphany_stood_place_name(PlaceId::Heartwood, true),
            "Threshold-near"
        );
        assert_eq!(epiphany_stood_place_name(PlaceId::Depths, false), "Depths");
        assert_eq!(epiphany_stood_place_name(PlaceId::Depths, true), "Depths");
        assert_eq!(
            epiphany_stood_place_name(PlaceId::Sanctuary, true),
            "Sanctuary"
        );

        let node_bare = tend_harmony_pulse_line("the node", 0.4);
        for place in ["Sanctuary", "Heartwood", "Threshold-near", "Depths"] {
            let line = tend_pulse_at_place("the node", 0.4, Some(place));
            let placed = format!("{place} · {node_bare}");
            let want = if placed.chars().count() <= LINE_BUDGET { placed } else { node_bare.clone() }; // TEND-FEEL-1: the prefix only when it fits
            assert_eq!(line, want);
            assert!(line.contains("harmony") && line.chars().count() <= LINE_BUDGET);
            assert!(line.contains("Tended"));
        }

        let near = tend_pulse_at_place(
            "the node",
            0.4,
            Some(epiphany_stood_place_name(PlaceId::Heartwood, true)),
        );
        assert_eq!(near, node_bare, "TEND-FEEL-1: 'Threshold-near · ' would pass 44, so the bare line shows");
        assert!(near.contains("harmony"));
        assert_eq!(tend_pulse_at_place("the glow", 0.4, Some(epiphany_stood_place_name(PlaceId::Heartwood, true))), "Tended the glow · +0.4 harmony");

        assert_eq!(tend_breathe_answer(), "tended — the node breathes");
        assert_eq!(tap_vs_hold_prompt(), "tap E take  ·  hold E tend");
        assert_eq!(TITLE_CHROME_CONTINUE, "Continue");
        assert!(!STEWARD_ONLINE_YES);

        let mut g = FirstSessionGuidance::default();
        g.objective = GuidanceObjective::HarvestWithInteract;
        crate::first_session_guidance::credit_harvest(&mut g);
        assert_eq!(g.objective, GuidanceObjective::OpenInventory);
        assert!(GuidanceObjective::HarvestWithInteract
            .prompt()
            .contains("tend"));

        let heart = HexTravelState {
            current: PlaceId::Heartwood,
        };
        let mut body = SoftPresence::default();
        assert_eq!(
            epiphany_stood_place_label(Some(&heart), Some(&body), false, false),
            Some("Heartwood")
        );
        assert_eq!(
            epiphany_stood_place_label(Some(&heart), Some(&body), false, true),
            Some("Heartwood"),
            "wards stay Heartwood"
        );
        assert_eq!(
            epiphany_stood_place_label(Some(&heart), Some(&body), true, false),
            Some("Threshold-near")
        );
        let shelf = shared::threshold_shelf::THRESHOLD_SHELF_CENTER;
        body.position.x = shelf[0];
        body.position.z = shelf[2];
        assert_eq!(
            epiphany_stood_place_label(Some(&heart), Some(&body), false, false),
            Some("Threshold-near")
        );
        assert_eq!(
            epiphany_stood_place_label(Some(&heart), Some(&body), false, true),
            Some("Threshold-near")
        );

        let sanctuary = HexTravelState {
            current: PlaceId::Sanctuary,
        };
        assert_eq!(
            epiphany_stood_place_label(Some(&sanctuary), Some(&body), false, false),
            Some("Sanctuary")
        );
        let depths = HexTravelState {
            current: PlaceId::Depths,
        };
        assert_eq!(
            epiphany_stood_place_label(Some(&depths), Some(&body), true, false),
            Some("Depths")
        );
        assert!(epiphany_stood_place_label(None, Some(&body), true, true).is_none());

        let week = GuidanceObjective::HourTwoHeld.prompt();
        assert!(week.contains("week"));
        assert!(week.contains("tons"));
    }

    /// CARD HUD-ANCHOR-REGISTRY-1 — CarePrompt sits on ACTION_BAR.
    /// CARD HUD-ANCHOR-REGISTRY-2B — Pulse and Welcome read the registry and
    /// stay on the coded anchors.
    #[test]
    fn care_prompt_lands_on_action_bar_pulse_and_welcome_stay() {
        use crate::hud_anchor_registry::{ACTION_BAR, ID_CARE_PROMPT};

        let mut app = App::new();
        app.add_plugins(bevy::MinimalPlugins)
            .add_systems(Startup, spawn_lived_surfaces);
        app.update();

        let mut prompt = app
            .world_mut()
            .query_filtered::<&Node, With<WorldCarePromptRoot>>();
        let prompt = prompt.single(app.world()).unwrap().clone();
        assert_eq!(prompt.bottom, ACTION_BAR.bottom());
        assert_eq!(prompt.right, ACTION_BAR.right());
        assert_eq!(prompt.left, Val::Auto);
        assert_eq!(prompt.width, Val::Px(ACTION_BAR.occupant(ID_CARE_PROMPT).width));
        assert_eq!(prompt.margin, UiRect::default());
        assert_eq!(prompt.padding, UiRect::axes(Val::Px(14.0), Val::Px(8.0)));
        assert_eq!(prompt.border, UiRect::all(Val::Px(1.0)));

        let mut pulse = app
            .world_mut()
            .query_filtered::<&Node, With<HarvestPulseRoot>>();
        let pulse = pulse.single(app.world()).unwrap().clone();
        assert_eq!(pulse.top, Val::Px(118.0));
        assert_eq!(pulse.left, Val::Percent(50.0));
        assert_eq!(pulse.width, Val::Px(560.0));
        assert_eq!(pulse.margin.left, Val::Px(-280.0));
        assert_eq!(pulse.top, PULSE.top());
        assert_eq!(pulse.left, PULSE.left());
        assert_eq!(pulse.margin, PULSE.margin());
        assert_eq!(pulse.width, Val::Px(PULSE.width));
        let pulse_coded = Node {
            position_type: PositionType::Absolute,
            top: Val::Px(118.0),
            left: Val::Percent(50.0),
            width: Val::Px(560.0),
            margin: UiRect::left(Val::Px(-280.0)),
            padding: UiRect::axes(Val::Px(16.0), Val::Px(10.0)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect::all(Val::Px(1.2)),
            ..default()
        };
        assert_eq!(pulse, pulse_coded);

        let mut welcome = app
            .world_mut()
            .query_filtered::<&Node, With<WelcomeBackRoot>>();
        let welcome = welcome.single(app.world()).unwrap().clone();
        assert_eq!(welcome.top, Val::Px(16.0));
        assert_eq!(welcome.left, Val::Px(16.0));
        assert_eq!(welcome.width, Val::Px(380.0));
        assert_eq!(welcome.top, WELCOME.top());
        assert_eq!(welcome.left, WELCOME.left());
        assert_eq!(welcome.margin, UiRect::default());
        assert_eq!(welcome.width, Val::Px(WELCOME.width));
        let welcome_coded = Node {
            position_type: PositionType::Absolute,
            top: Val::Px(16.0),
            left: Val::Px(16.0),
            width: Val::Px(380.0),
            padding: UiRect::all(Val::Px(12.0)),
            border: UiRect::all(Val::Px(1.0)),
            ..default()
        };
        assert_eq!(welcome, welcome_coded);

        let mut prompt_text = app
            .world_mut()
            .query_filtered::<&TextFont, With<WorldCarePromptText>>();
        assert_eq!(prompt_text.single(app.world()).unwrap().font_size, FontSize::Px(16.0 / 1.2));
        let mut pulse_text = app
            .world_mut()
            .query_filtered::<&TextFont, With<HarvestPulseText>>();
        assert_eq!(pulse_text.single(app.world()).unwrap().font_size, FontSize::Px(16.0 / 1.2));
        let mut welcome_text = app
            .world_mut()
            .query_filtered::<&TextFont, With<WelcomeBackText>>();
        assert_eq!(welcome_text.single(app.world()).unwrap().font_size, FontSize::Px(13.5 / 1.2));
    }

    /// InputMapSet fills PlayerInput before hold-to-tend reads it.
    #[test]
    fn hold_tend_is_ordered_after_input_map() {
        use bevy::ecs::system::{IntoSystem, System};
        use std::any::TypeId;

        fn update_order(with_feel: bool) -> Vec<TypeId> {
            let mut app = App::new();
            app.add_plugins(bevy::MinimalPlugins);
            app.add_plugins(crate::input::InputPlugin);
            app.add_plugins(crate::first_session_guidance::FirstSessionGuidancePlugin);
            if with_feel {
                app.add_plugins(crate::feel_move::FeelMovePlugin);
            }
            app.add_plugins(FirstHarvestEpiphanyPlugin);
            let mut schedules = app
                .world_mut()
                .remove_resource::<bevy::ecs::schedule::Schedules>()
                .unwrap();
            let schedule = schedules.get_mut(Update).unwrap();
            schedule.initialize(app.world_mut()).unwrap();
            schedule
                .systems()
                .unwrap()
                .map(|(_, system)| System::system_type(&**system))
                .collect()
        }

        let with_feel = update_order(true);
        let without_feel = update_order(false);
        let feel_ids: Vec<TypeId> = with_feel
            .iter()
            .copied()
            .filter(|id| !without_feel.contains(id))
            .collect();
        let want_input = IntoSystem::system_type_id(&crate::input::handle_player_input);
        let want_tend = IntoSystem::system_type_id(&handle_interact_harvest);
        let input_at = with_feel.iter().position(|id| *id == want_input).unwrap();
        let tend_at = with_feel.iter().position(|id| *id == want_tend).unwrap();
        assert!(
            !feel_ids.is_empty(),
            "FeelMovePlugin stays registered; this card does not reorder it"
        );
        assert!(
            input_at < tend_at,
            "input fill {input_at} runs before tend {tend_at}"
        );
    }

    /// CARD SCRIPT-HOLD-TEND-1 — held level alone, for TEND_HOLD or longer, tends.
    /// No keyboard and no gamepad on this path.
    #[test]
    fn player_input_held_for_tend_hold_tends() {
        assert!((TEND_HOLD - 0.42).abs() < 1e-9);
        let mut app = player_input_tend_app();
        set_use_level(&mut app, false, true);
        advance_secs(&mut app, 0.0);
        let started = app.world().resource::<Time>().elapsed_secs_f64();
        assert_eq!(session_counts(&app), (0, 0), "hold starts before 0.42");

        set_use_level(&mut app, false, true);
        advance_secs(&mut app, 0.5);
        let now = app.world().resource::<Time>().elapsed_secs_f64();
        assert!(
            now - started >= TEND_HOLD,
            "held span {started} -> {now} must reach TEND_HOLD"
        );
        assert_eq!(
            session_counts(&app),
            (0, 1),
            "held level tends without a take"
        );
        assert_eq!(app.world().resource::<WorldAnswer>().kind, AnswerKind::Tend);
    }

    /// CARD SCRIPT-HOLD-TEND-1 — falling edge before 0.42 takes.
    /// No keyboard and no gamepad on this path.
    #[test]
    fn player_input_release_before_tend_hold_takes() {
        let mut app = player_input_tend_app();
        set_use_level(&mut app, false, true);
        advance_secs(&mut app, 0.0);
        let started = app.world().resource::<Time>().elapsed_secs_f64();

        set_use_level(&mut app, false, true);
        advance_secs(&mut app, 0.2);
        let now = app.world().resource::<Time>().elapsed_secs_f64();
        assert!(now - started < TEND_HOLD, "0.2s is still a take");
        assert_eq!(session_counts(&app), (0, 0));

        set_use_level(&mut app, false, false);
        advance_secs(&mut app, 0.0);
        assert_eq!(session_counts(&app), (1, 0), "release before 0.42 takes");
        assert_eq!(app.world().resource::<WorldAnswer>().kind, AnswerKind::Take);
    }

    /// Same press timing through the keyboard fill and through PlayerInput directly.
    /// The press frame is a take (`pad_tap`); a later hold of 0.5s tends; a release
    /// at 0.2s does not tend. Counts include that press-frame take.
    #[test]
    fn player_input_hold_counts_match_keyboard_path() {
        let direct_hold = run_use_script(UseDrive::PlayerInput, UseScript::Hold);
        let keyboard_hold = run_use_script(UseDrive::Keyboard, UseScript::Hold);
        assert_eq!(
            direct_hold, keyboard_hold,
            "hold counts must match the keyboard path"
        );
        assert_eq!(
            direct_hold,
            (1, 1),
            "press-frame take plus a hold of 0.42s or more tends"
        );

        let direct_release = run_use_script(UseDrive::PlayerInput, UseScript::Release);
        let keyboard_release = run_use_script(UseDrive::Keyboard, UseScript::Release);
        assert_eq!(
            direct_release, keyboard_release,
            "release counts must match the keyboard path"
        );
        assert_eq!(
            direct_release,
            (1, 0),
            "press-frame take, release at about 0.2s does not tend"
        );
    }

    fn session_counts(app: &App) -> (u32, u32) {
        let state = app.world().resource::<FirstHarvestEpiphany>();
        (state.harvests_this_session, state.tends_this_session)
    }

    fn advance_secs(app: &mut App, secs: f64) {
        *app.world_mut()
            .resource_mut::<bevy::time::TimeUpdateStrategy>() =
            bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f64(
                secs,
            ));
        app.update();
    }

    fn set_use_level(app: &mut App, edge: bool, held: bool) {
        let mut input = app.world_mut().resource_mut::<PlayerInput>();
        input.interact = edge;
        input.interact_held = held;
    }

    fn player_input_tend_app() -> App {
        let mut app = App::new();
        app.add_plugins(bevy::MinimalPlugins)
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::ZERO,
            ))
            .init_resource::<PlayerInput>()
            .init_resource::<FirstHarvestEpiphany>()
            .init_resource::<FirstSessionGuidance>()
            .init_resource::<ThrivingMoments>()
            .init_resource::<AbundanceJourneyEcho>()
            .init_resource::<NearbyMercyNode>()
            .init_resource::<SoftRbePool>()
            .init_resource::<WorldAnswer>()
            .add_message::<bevy::input::gamepad::GamepadRumbleRequest>()
            .add_systems(Update, handle_interact_harvest);
        widen_virtual_clock(&mut app);
        {
            let mut nearby = app.world_mut().resource_mut::<NearbyMercyNode>();
            nearby.in_range = true;
            nearby.nodes_exist = true;
            nearby.name = Some("Sanctuary ember");
        }
        app
    }

    fn widen_virtual_clock(app: &mut App) {
        app.world_mut()
            .resource_mut::<Time<bevy::time::Virtual>>()
            .set_max_delta(std::time::Duration::from_secs(2));
    }

    #[derive(Clone, Copy)]
    enum UseDrive {
        PlayerInput,
        Keyboard,
    }

    #[derive(Clone, Copy)]
    enum UseScript {
        Hold,
        Release,
    }

    #[derive(Clone, Copy)]
    enum UsePhase {
        Press,
        Hold,
        Release,
    }

    fn run_use_script(drive: UseDrive, script: UseScript) -> (u32, u32) {
        let mut app = match drive {
            UseDrive::PlayerInput => player_input_tend_app(),
            UseDrive::Keyboard => keyboard_tend_app(),
        };
        // Bevy's first clock update records the instant and does not advance.
        // Land at t = 1.0 before the press so the take arms the existing cooldown.
        advance_secs(&mut app, 0.0);
        advance_secs(&mut app, 1.0);
        apply_phase(&mut app, drive, UsePhase::Press);
        advance_secs(&mut app, 0.0);
        apply_phase(&mut app, drive, UsePhase::Hold);
        advance_secs(&mut app, 0.0);
        match script {
            UseScript::Hold => {
                apply_phase(&mut app, drive, UsePhase::Hold);
                advance_secs(&mut app, 0.5);
            }
            UseScript::Release => {
                apply_phase(&mut app, drive, UsePhase::Release);
                advance_secs(&mut app, 0.2);
            }
        }
        session_counts(&app)
    }

    fn apply_phase(app: &mut App, drive: UseDrive, phase: UsePhase) {
        match drive {
            UseDrive::PlayerInput => match phase {
                UsePhase::Press => set_use_level(app, true, true),
                UsePhase::Hold => set_use_level(app, false, true),
                UsePhase::Release => set_use_level(app, false, false),
            },
            UseDrive::Keyboard => {
                let mut keys = app
                    .world_mut()
                    .resource_mut::<ButtonInput<bevy::input::keyboard::KeyCode>>();
                match phase {
                    UsePhase::Press => keys.press(bevy::input::keyboard::KeyCode::KeyE),
                    UsePhase::Hold => {
                        keys.press(bevy::input::keyboard::KeyCode::KeyE);
                        keys.clear();
                    }
                    UsePhase::Release => keys.release(bevy::input::keyboard::KeyCode::KeyE),
                }
            }
        }
    }

    fn keyboard_tend_app() -> App {
        let mut app = player_input_tend_app();
        app.init_resource::<ButtonInput<bevy::input::keyboard::KeyCode>>()
            .insert_resource(crate::local_settings::LocalSettingsState {
                inner: shared::local_settings::LocalSettings::peace_defaults(),
                dirty: false,
            })
            .add_systems(
                Update,
                crate::input::handle_player_input
                    .in_set(crate::input::InputMapSet)
                    .before(handle_interact_harvest),
            );
        app
    }

    fn calm_at(now: f64) -> CalmQueue { let mut c = CalmQueue::default(); c.seed(0.0, Some(PlaceId::Sanctuary), "held".into()); c.advance(now, Some(PlaceId::Sanctuary), false); c }
    #[test]
    fn calm_one_visible_at_a_time() {
        for now in (0..=130).map(|i| i as f64 * 0.1) {
            let (c, steps) = (calm_at(now), [CalmStep::Whisper, CalmStep::Thriving, CalmStep::Pulse]);
            assert_eq!(steps.iter().filter(|s| c.live(**s, now)).count(), usize::from(!c.done(now)), "t={now}");
        }
    }
    #[test]
    fn calm_order_and_first_pickup_skip() {
        assert_eq!([0.0, CALM_ENDS[0], CALM_ENDS[1], CALM_ENDS[2]].map(calm_step), [CalmStep::Whisper, CalmStep::Thriving, CalmStep::Pulse, CalmStep::Done]);
        assert!(include_str!("human_inventory.rs").contains(concat!("if pool.harvests == 1 {", " return; }")), "first-harvest pickup skip");
    }
    #[test]
    fn calm_holds_fit_the_cap() {
        assert!(CALM_ENDS[2] <= 12.0 && [CALM_WHISPER_SECS, CALM_THRIVING_SECS, CALM_PULSE_SECS].iter().all(|h| *h >= 3.0));
    }
    #[test]
    fn calm_danger_pauses_then_resumes() {
        for (step, at, start, hold) in [(CalmStep::Whisper, 1.0, 0.0, CALM_WHISPER_SECS), (CalmStep::Thriving, 5.0, 4.2, CALM_THRIVING_SECS), (CalmStep::Pulse, 9.0, 8.2, CALM_PULSE_SECS)] {
            let mut c = calm_at(at);
            c.advance(at + 0.1, Some(PlaceId::Sanctuary), true);
            assert!(!c.live(step, at + 0.1) && !c.done(at + 0.1), "a tell pauses {step:?}");
            c.advance(at + 6.1, Some(PlaceId::Sanctuary), false);
            assert!(c.live(step, at + 6.1) && ((at + 0.1 - start) + c.left(at + 6.1) - hold).abs() < 1e-6, "{step:?} keeps its full hold");
        }
        let (mut c, back) = (calm_at(1.5), 2.0 + crate::first_whisper::HOLD_SECS);
        assert!(c.live(CalmStep::Whisper, 1.5), "the seed place is no change (CL-U2)");
        c.advance(2.0, Some(PlaceId::Heartwood), false);
        assert!(!c.live(CalmStep::Whisper, 2.0), "a real place change pauses");
        c.advance(back, Some(PlaceId::Heartwood), false); assert!(c.live(CalmStep::Whisper, back));
    }
    #[test]
    fn calm_defers_watch_and_allocate_not_drops() {
        assert!(!calm_at(11.5).done(11.5) && calm_at(CALM_ENDS[2]).done(CALM_ENDS[2]) && CalmQueue::default().done(0.0));
        let src = include_str!("rbe_allocate_choice.rs");
        assert!(src.find(concat!("c.done(", "time")).unwrap() < src.find(concat!("if last.as_ref() ", "== Some(fb)")).unwrap(), "defers before the dedupe");
    }

    #[test]
    fn wood_claim_consumes_the_press_without_a_take_or_a_held_release() {
        use bevy::time::TimeUpdateStrategy;
        use std::time::Duration;
        let mut app = App::new();
        app.add_plugins(bevy::MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs(2)))
            .init_resource::<FirstHarvestEpiphany>()
            .init_resource::<FirstSessionGuidance>()
            .init_resource::<ThrivingMoments>()
            .init_resource::<AbundanceJourneyEcho>()
            .init_resource::<NearbyMercyNode>()
            .init_resource::<SoftRbePool>()
            .init_resource::<WorldAnswer>()
            .init_resource::<PlayerInput>()
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(crate::wood_expedition::WoodClaim::default())
            .add_message::<GamepadRumbleRequest>()
            .add_systems(Update, handle_interact_harvest);
        let press = |app: &mut App, edge: bool, held: bool| {
            let mut input = app.world_mut().resource_mut::<PlayerInput>();
            input.interact = edge;
            input.interact_held = held;
        };
        app.world_mut().resource_mut::<crate::wood_expedition::WoodClaim>().set_held(true);
        press(&mut app, true, true);
        app.update();
        let epi = app.world().resource::<FirstHarvestEpiphany>();
        assert_eq!(epi.harvests_this_session, 0);
        assert_eq!(epi.tends_this_session, 0);
        assert_eq!(epi.last_interact_at, -999.0);
        app.world_mut().resource_mut::<crate::wood_expedition::WoodClaim>().set_held(false);
        press(&mut app, false, false);
        app.update();
        assert_eq!(app.world().resource::<FirstHarvestEpiphany>().harvests_this_session, 0);
        press(&mut app, true, true);
        app.update();
        assert_eq!(app.world().resource::<FirstHarvestEpiphany>().harvests_this_session, 1);
    }
    fn hp2_ui(w: u32, h: u32, s: f32) -> App {
        let mut app = App::new(); app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default(), bevy::input::InputPlugin, bevy::text::TextPlugin, bevy::ui::UiPlugin, crate::ui_font::UiFontPlugin)).init_asset::<Image>().init_asset::<TextureAtlasLayout>().add_message::<bevy::picking::pointer::PointerInput>().add_message::<bevy::picking::backend::PointerHits>().init_resource::<bevy::picking::hover::HoverMap>().init_resource::<bevy::picking::events::PointerState>().add_systems(Startup, spawn_lived_surfaces);
        app.world_mut().spawn((Camera2d, bevy::ui::IsDefaultUiCamera, Camera { computed: bevy::camera::ComputedCameraValues { target_info: Some(bevy::camera::RenderTargetInfo { physical_size: UVec2::new(w, h), scale_factor: s }), ..default() }, ..default() })); app
    }
    fn hp2_root(app: &mut App) -> Entity { let w = app.world_mut(); w.query_filtered::<Entity, With<WorldCarePromptRoot>>().single(w).unwrap() }
    #[test] fn hud_plate_hp2_a_care_prompt_carries_sliced_frame() {
        let mut app = App::new(); app.add_plugins(MinimalPlugins).add_systems(Startup, spawn_lived_surfaces).update(); let root = hp2_root(&mut app);
        assert_eq!(app.world().get::<ImageNode>(root).cloned().map(|i| (i.image.id(), i.visual_box, i.image_mode)), Some((crate::ui_frame::FRAME_IMAGE.id(), VisualBox::PaddingBox, NodeImageMode::Sliced(crate::ui_frame::frame_slicer()))), "HP2-a care_prompt frame missing");
    }
    #[test] fn hud_plate_hp2_b_care_prompt_text_has_no_image() {
        let mut app = App::new(); app.add_plugins(MinimalPlugins).add_systems(Startup, spawn_lived_surfaces).update(); let w = app.world_mut();
        assert_eq!(w.query_filtered::<Option<&ImageNode>, With<WorldCarePromptText>>().iter(w).map(|i| i.is_some()).collect::<Vec<_>>(), vec![false], "HP2-b care_prompt");
    }
    #[test] fn hud_plate_hp2_c_care_prompt_layout_matches_without_image() {
        for (w, h, s) in [(1280u32, 720u32, 1f32), (2560, 1440, 2.)] {
            let mut app = hp2_ui(w, h, s); (app.update(), app.update()); let root = hp2_root(&mut app);
            let at = |app: &App| (app.world().get::<ComputedNode>(root).unwrap().size(), app.world().get::<bevy::ui::UiGlobalTransform>(root).unwrap().translation); let framed = at(&app);
            app.world_mut().entity_mut(root).remove::<ImageNode>(); app.update(); assert_eq!(at(&app), framed, "HP2-c care_prompt {w}x{h}");
        }
    }
    #[test] fn hud_plate_hp2_d_care_prompt_corner_is_one_at_spawned_font() { let mut app = hp2_ui(1280, 720, 1.); (app.update(), app.update()); let root = hp2_root(&mut app); let n = app.world().get::<ComputedNode>(root).unwrap(); let pad = n.padding_box().size() * n.inverse_scale_factor;
        assert!(pad.x >= 24. && pad.y >= 24. && (pad / crate::ui_frame::FRAME_PX as f32).min_element().min(crate::ui_frame::frame_slicer().max_corner_scale) == 1., "HP2-d care_prompt {pad}");
    }

    /// FIRST-HARVEST-SLAB-NEQ-1 FH1–FH11. Last tapes of (value, is_changed) on the care, pulse and welcome roots plus Welcome's (BorderColor, changed, BackgroundColor, changed); 100 ms manual steps.
    type FhVis = Vec<(Visibility, bool)>;
    #[derive(Resource, Default)] struct FhTape(FhVis, FhVis, FhVis, Vec<(BorderColor, bool, BackgroundColor, bool)>);
    fn fh_tape(c: Query<Ref<Visibility>, With<WorldCarePromptRoot>>, p: Query<Ref<Visibility>, With<HarvestPulseRoot>>, w: Query<(Ref<Visibility>, Ref<BorderColor>, Ref<BackgroundColor>), With<WelcomeBackRoot>>, mut t: ResMut<FhTape>) {
        t.0.extend(c.iter().map(|v| (*v, v.is_changed()))); t.1.extend(p.iter().map(|v| (*v, v.is_changed())));
        for (v, b, g) in &w { t.2.push((*v, v.is_changed())); t.3.push((*b, b.is_changed(), *g, g.is_changed())); }
    }
    /// (A) care_prompt_yield_1's resources (in range, care strip inactive) on (B) spawn_lived_surfaces with the three systems chained; `hud` adds (C) HudLayoutPlugin, Classic, InYard.
    fn fh_app(hud: bool) -> App {
        let mut app = App::new();
        app.add_plugins(bevy::MinimalPlugins).init_resource::<FirstHarvestEpiphany>().init_resource::<FirstSessionGuidance>().insert_resource(NearbyMercyNode { in_range: true, nodes_exist: true, ..default() }).insert_resource(CareCycleOffer::default()).init_resource::<FhTape>()
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_millis(100))).add_systems(Startup, spawn_lived_surfaces).add_systems(Update, (update_world_care_prompt, update_harvest_pulse, update_welcome_back).chain()).add_systems(Last, fh_tape);
        if hud { app.add_plugins(crate::hud_presets::HudLayoutPlugin).insert_resource(crate::hud_presets::ActiveHudPreset { id: Some(crate::hud_presets::HudPresetId::Classic) }).insert_resource(crate::title_screen::LaunchDoor::InYard); }
        crate::test_env::single_thread(&mut app);
        app.update(); app.update(); app.world_mut().insert_resource(FhTape::default()); app
    }
    fn fh_run(app: &mut App, n: usize) -> FhTape { for _ in 0..n { app.update(); } std::mem::take(&mut *app.world_mut().resource_mut::<FhTape>()) }
    fn fh_now(app: &App) -> f64 { app.world().resource::<Time>().elapsed_secs_f64() }
    fn fh_hide<R: Component>(app: &mut App) { let e = app.world_mut().query_filtered::<Entity, With<R>>().single(app.world()).unwrap(); *app.world_mut().get_mut::<Visibility>(e).unwrap() = Visibility::Hidden; }
    /// Welcome rest is its spawn pair: BorderColor::all(TITLE_BORDER.with_alpha(0.40)), BackgroundColor(TITLE_PLATE_BG).
    fn fh_rest() -> (BorderColor, bool, BackgroundColor, bool) { (BorderColor::all(TITLE_BORDER.with_alpha(0.40)), false, BackgroundColor(TITLE_PLATE_BG), false) }
    fn fh_pulse(app: &mut App) { let until = fh_now(app) + PULSE_SECS; let mut e = app.world_mut().resource_mut::<FirstHarvestEpiphany>(); (e.pulse_line, e.pulse_until) = ("x".into(), until); }
    fn fh_welcome(app: &mut App, glow: f32) { let until = fh_now(app) + WELCOME_SECS; let mut e = app.world_mut().resource_mut::<FirstHarvestEpiphany>(); (e.welcome_shown, e.welcome_until, e.welcome_glow) = (true, Some(until), glow); }
    const FV: Visibility = Visibility::Visible;
    const FH: Visibility = Visibility::Hidden;
    #[test] fn first_harvest_slab_neq_1_fh1_care_steady_unmarked() { let mut app = fh_app(false); assert_eq!(fh_run(&mut app, 3).0, vec![(FV, false); 3], "FH1 care steady: Visible, unchanged"); }
    #[test] fn first_harvest_slab_neq_1_fh2_care_flip_marks_once_each_way() {
        let mut app = fh_app(false); app.world_mut().resource_mut::<CareCycleOffer>().active = true;
        assert_eq!(fh_run(&mut app, 2).0, vec![(FH, true), (FH, false)], "FH2 care strip active: Hidden once, then quiet");
        app.world_mut().resource_mut::<CareCycleOffer>().active = false;
        assert_eq!(fh_run(&mut app, 2).0, vec![(FV, true), (FV, false)], "FH2 care strip inactive: Visible once, then quiet");
    }
    #[test] fn first_harvest_slab_neq_1_fh3_care_direct_hidden_restored_once() { let mut app = fh_app(false); fh_hide::<WorldCarePromptRoot>(&mut app); assert_eq!(fh_run(&mut app, 2).0, vec![(FV, true), (FV, false)], "FH3 care direct Hidden write: restored once, then quiet"); }
    #[test] fn first_harvest_slab_neq_1_fh4_pulse_steady_hidden_unmarked() { let mut app = fh_app(false); assert_eq!(fh_run(&mut app, 3).1, vec![(FH, false); 3], "FH4 pulse steady: Hidden, unchanged"); }
    #[test] fn first_harvest_slab_neq_1_fh5_pulse_live_then_expiry_marks_once_each() {
        let mut app = fh_app(false); fh_pulse(&mut app);
        assert_eq!(fh_run(&mut app, 2).1, vec![(FV, true), (FV, false)], "FH5 pulse live: Visible once, then quiet");
        let t = fh_run(&mut app, 45).1; let k = t.iter().position(|r| r.0 == FH).expect("FH5 pulse expires");
        assert_eq!(t, [vec![(FV, false); k], vec![(FH, true)], vec![(FH, false); 44 - k]].concat(), "FH5 pulse expiry: Hidden once, then quiet");
    }
    #[test] fn first_harvest_slab_neq_1_fh6_pulse_direct_hidden_restored_once() { let mut app = fh_app(false); fh_pulse(&mut app); fh_run(&mut app, 2); fh_hide::<HarvestPulseRoot>(&mut app); assert_eq!(fh_run(&mut app, 2).1, vec![(FV, true), (FV, false)], "FH6 pulse direct Hidden write: restored once, then quiet"); }
    #[test] fn first_harvest_slab_neq_1_fh7_welcome_steady_hidden_unmarked() { let mut app = fh_app(false); let t = fh_run(&mut app, 3); assert_eq!((t.2, t.3), (vec![(FH, false); 3], vec![fh_rest(); 3]), "FH7 welcome steady hidden: Visibility quiet, no colour write"); }
    #[test] fn first_harvest_slab_neq_1_fh8_welcome_shown_at_rest_quiet() {
        let mut app = fh_app(false); fh_welcome(&mut app, 0.0);
        assert_eq!(fh_run(&mut app, 1).2, vec![(FV, true)], "FH8 welcome show edge");
        let t = fh_run(&mut app, 3); assert_eq!((t.2, t.3), (vec![(FV, false); 3], vec![fh_rest(); 3]), "FH8 welcome shown at rest: Visibility and both colours quiet, rest equals spawn");
    }
    #[test] fn first_harvest_slab_neq_1_fh9_welcome_glow_changes_each_frame_then_quiet() {
        let mut app = fh_app(false); fh_welcome(&mut app, 1.0); let t = fh_run(&mut app, 30);
        let k = t.3.iter().position(|r| !r.1 && !r.3).expect("FH9 glow settles to quiet rest");
        assert!(k > 1 && t.3[..k].iter().all(|r| r.1 && r.3) && t.3[k..] == vec![fh_rest(); 30 - k][..], "FH9 colours change every breath frame, then rest quiet");
        assert_eq!(t.2, [vec![(FV, true)], vec![(FV, false); 29]].concat(), "FH9 Visibility quiet after the show edge");
    }
    #[test] fn first_harvest_slab_neq_1_fh10_welcome_direct_hidden_restored_once() {
        let mut app = fh_app(false); fh_welcome(&mut app, 0.0); fh_run(&mut app, 2); fh_hide::<WelcomeBackRoot>(&mut app);
        let t = fh_run(&mut app, 2); assert_eq!((t.2, t.3), (vec![(FV, true), (FV, false)], vec![fh_rest(); 2]), "FH10 welcome direct Hidden write: restored once, then quiet; colours at rest");
    }
    #[test] fn first_harvest_slab_neq_1_fh11_real_hud_layout_classic_in_yard() {
        let mut app = fh_app(true);
        assert_eq!(fh_run(&mut app, 2).0, vec![(FV, false); 2], "FH11 care steady under Classic InYard");
        fh_pulse(&mut app); fh_welcome(&mut app, 0.0);
        let t = fh_run(&mut app, 2); assert_eq!((t.0, t.1, t.2), (vec![(FV, false); 2], vec![(FH, true); 2], vec![(FH, true); 2]), "FH11 pulse and welcome clean-hidden, changed every frame on main and branch alike");
        app.insert_resource(crate::title_screen::HouseLabel { settings_open: true, ..default() });
        let t = fh_run(&mut app, 2); assert!(t.0 == vec![(FH, true); 2] && t.1.iter().chain(&t.2).all(|r| r.0 == FH), "FH11 settings open hides all three");
        app.world_mut().resource_mut::<crate::title_screen::HouseLabel>().settings_open = false;
        assert_eq!(fh_run(&mut app, 2).0, vec![(FV, true), (FV, false)], "FH11 settings close: care restored once, then quiet");
        app.world_mut().resource_mut::<crate::hud_presets::ActiveHudPreset>().id = Some(crate::hud_presets::HudPresetId::Management);
        let t = fh_run(&mut app, 2); let yielded = app.world().resource::<crate::hud_presets::HudYielded>().0.contains(&WELCOME.id);
        assert_eq!((t.1.last().unwrap().0, t.2.last().unwrap().0, yielded), (FV, FH, true), "FH11 Management: Welcome yields by R2 into HudYielded, Pulse Visible");
    }

    /// PAD-PROMPTS-2a — real connection event, then one `Update` so the `Gamepad` exists before the writer.
    fn pad_connect(app: &mut App) -> Entity {
        use bevy::input::gamepad::{GamepadConnection, GamepadConnectionEvent};
        let id = app.world_mut().spawn_empty().id();
        app.world_mut().write_message(GamepadConnectionEvent::new(id, GamepadConnection::Connected { name: "pad".into(), vendor_id: None, product_id: None }));
        app.update(); id
    }
    fn care_text(app: &mut App) -> String { app.world_mut().query_filtered::<&Text, With<WorldCarePromptText>>().single(app.world()).unwrap().as_str().to_string() }
    fn care_app() -> App {
        let mut app = App::new();
        app.add_plugins((bevy::MinimalPlugins, bevy::input::InputPlugin)).init_resource::<FirstHarvestEpiphany>().init_resource::<FirstSessionGuidance>().insert_resource(NearbyMercyNode { in_range: true, nodes_exist: true, distance: 0.0, ..default() }).insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_millis(100))).add_systems(Startup, spawn_lived_surfaces).add_systems(Update, update_world_care_prompt);
        crate::test_env::single_thread(&mut app); app
    }
    /// PAD-PROMPTS-2a F6. In range with a pad, both E tokens are the literal `A`. A live close-up tail stays the K suffix.
    #[test]
    fn pad_prompts_2a_f6_care_prompt() {
        let s = shared::local_settings::LocalSettings::default();
        assert_eq!(crate::input::pad_hint(crate::input::PadVerb::Use, &s), Some("A"));
        let mut app = care_app(); pad_connect(&mut app);
        let text = care_text(&mut app);
        assert_eq!(text, "tap A take  ·  hold A tend");
        assert_eq!(tap_vs_hold_prompt(), "tap E take  ·  hold E tend");
        { let mut n = app.world_mut().resource_mut::<NearbyMercyNode>(); n.in_range = false; n.distance = f32::MAX; }
        app.update();
        app.world_mut().resource_mut::<FirstHarvestEpiphany>().first_harvest_lived = true;
        { let mut n = app.world_mut().resource_mut::<NearbyMercyNode>(); n.in_range = true; n.distance = 0.0; }
        app.update();
        let live = care_text(&mut app); let suffix = close_up_offer_suffix();
        assert_eq!(suffix, format!("{CLOSE_UP_JOINER}{}", CLOSE_UP_OFFER_LINE.replace("{key}", "K")));
        assert_eq!(live, format!("tap A take  ·  hold A tend{suffix}"));
    }
    fn pulse_of(app: &App) -> String { app.world().resource::<FirstHarvestEpiphany>().pulse_line.clone() }
    fn south(app: &mut App, id: Entity, value: f32) {
        app.world_mut().write_message(bevy::input::gamepad::RawGamepadEvent::Button(bevy::input::gamepad::RawGamepadButtonChangedEvent::new(id, GamepadButton::South, value)));
        app.update();
    }
    fn pulse_app() -> App {
        let mut app = App::new();
        app.add_plugins((bevy::MinimalPlugins, bevy::input::InputPlugin, crate::input::InputPlugin)).insert_resource(crate::local_settings::LocalSettingsState { inner: shared::local_settings::LocalSettings::default(), dirty: false }).init_resource::<FirstHarvestEpiphany>().init_resource::<FirstSessionGuidance>().init_resource::<ThrivingMoments>().init_resource::<AbundanceJourneyEcho>().init_resource::<NearbyMercyNode>().init_resource::<SoftRbePool>().init_resource::<WorldAnswer>().add_systems(Update, handle_interact_harvest.after(crate::input::InputMapSet));
        crate::test_env::single_thread(&mut app);
        { let mut n = app.world_mut().resource_mut::<NearbyMercyNode>(); n.nodes_exist = true; n.in_range = false; n.name = Some("North Well"); }
        app
    }
    /// PAD-PROMPTS-2a F7. Real South out of range writes `then A`, then the held tap/hold line. In range, the first take ends `hold A to tend`.
    #[test]
    fn pad_prompts_2a_f7_pulses_via_real_south() {
        let mut app = pulse_app(); let id = pad_connect(&mut app);
        south(&mut app, id, 1.0); let then_line = pulse_of(&app); app.update(); let hold_line = pulse_of(&app);
        assert_eq!(then_line, "Step closer to North Well · then A");
        assert_eq!(hold_line, "Step closer to North Well · then A");
        south(&mut app, id, 0.0);
        { let mut n = app.world_mut().resource_mut::<NearbyMercyNode>(); n.in_range = true; n.nodes_exist = true; n.name = Some("North Well"); }
        let node = app.world_mut().spawn(MercyHarvestNode { name: "North Well", climate_id: 1, vitality: 1.0, harvests: 0, pulse: 0.0 }).id();
        app.world_mut().resource_mut::<NearbyMercyNode>().entity = Some(node);
        south(&mut app, id, 1.0); let take = pulse_of(&app); south(&mut app, id, 0.0);
        assert_eq!(take, "Taken · +1.2 vitality · hold A to tend", "F7 {take}");
    }
    /// TEND-FEEL-1 — out of reach, both "step closer" lines (held and tapped) say "the glow" for a yard glow and stay under 44.
    #[test]
    fn tf9_step_closer_says_the_glow_for_a_yard_glow() {
        let mut app = player_input_tend_app(); crate::test_env::single_thread(&mut app);
        { let mut n = app.world_mut().resource_mut::<NearbyMercyNode>(); n.in_range = false; n.nodes_exist = true; n.name = Some("Sanctuary ember"); }
        set_use_level(&mut app, false, true); advance_secs(&mut app, 0.0);
        let held = app.world().resource::<FirstHarvestEpiphany>().pulse_line.clone();
        set_use_level(&mut app, true, true); advance_secs(&mut app, 0.0);
        let tapped = app.world().resource::<FirstHarvestEpiphany>().pulse_line.clone();
        assert_eq!((held.as_str(), tapped.as_str()), ("Step closer to the glow · then E", "Step closer to the glow · then E"));
        assert!(held.chars().count() <= LINE_BUDGET && crate::player_words::retired_in(&held).is_none());
    }
    #[test]
    fn pad_prompts_2a_f1_keyboard_floor() {
        let mut care = care_app(); care.update();
        assert_eq!(care_text(&mut care), "tap E take  ·  hold E tend");
        assert_eq!(tap_vs_hold_prompt(), "tap E take  ·  hold E tend");
        let mut app = player_input_tend_app(); crate::test_env::single_thread(&mut app);
        { let mut n = app.world_mut().resource_mut::<NearbyMercyNode>(); n.in_range = false; n.nodes_exist = true; n.name = Some("North Well"); }
        set_use_level(&mut app, false, true); advance_secs(&mut app, 0.0);
        assert_eq!(app.world().resource::<FirstHarvestEpiphany>().pulse_line, "Step closer to North Well · then E");
        set_use_level(&mut app, true, true); advance_secs(&mut app, 0.0);
        assert_eq!(app.world().resource::<FirstHarvestEpiphany>().pulse_line, "Step closer to North Well · then E");
        { let mut n = app.world_mut().resource_mut::<NearbyMercyNode>(); n.in_range = true; }
        set_use_level(&mut app, true, true); advance_secs(&mut app, 0.0);
        let take = app.world().resource::<FirstHarvestEpiphany>().pulse_line.clone();
        assert!(take.starts_with("Taken · +") && take.ends_with("hold E to tend"), "F1 {take}");
    }
    fn pulse_vis(app: &mut App) -> Visibility { *app.world_mut().query_filtered::<&Visibility, With<HarvestPulseRoot>>().single(app.world()).unwrap() }
    fn pulse_text(app: &mut App) -> String { app.world_mut().query_filtered::<&Text, With<HarvestPulseText>>().single(app.world()).unwrap().as_str().to_string() }
    fn f8_app() -> App {
        let mut app = App::new();
        app.add_plugins((bevy::MinimalPlugins, bevy::input::InputPlugin, crate::input::InputPlugin, crate::hud_presets::HudLayoutPlugin)).init_resource::<FirstHarvestEpiphany>().init_resource::<FirstSessionGuidance>().insert_resource(NearbyMercyNode { in_range: true, nodes_exist: true, name: Some("North Well"), distance: 0.0, ..default() }).insert_resource(CareCycleOffer::default()).insert_resource(crate::local_settings::LocalSettingsState { inner: shared::local_settings::LocalSettings::default(), dirty: false }).init_resource::<ThrivingMoments>().init_resource::<AbundanceJourneyEcho>().init_resource::<SoftRbePool>().init_resource::<WorldAnswer>().insert_resource(crate::hud_presets::ActiveHudPreset { id: Some(crate::hud_presets::HudPresetId::Classic) }).insert_resource(crate::title_screen::LaunchDoor::InYard).insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_millis(100))).add_systems(Startup, spawn_lived_surfaces).add_systems(Update, (handle_interact_harvest.after(crate::input::InputMapSet), update_world_care_prompt, update_harvest_pulse, update_welcome_back).chain());
        crate::test_env::single_thread(&mut app);
        let node = app.world_mut().spawn(MercyHarvestNode { name: "North Well", climate_id: 1, vitality: 1.0, harvests: 0, pulse: 0.0 }).id();
        app.world_mut().resource_mut::<NearbyMercyNode>().entity = Some(node); app
    }
    #[test]
    fn pad_prompts_2a_f8_pulse_clean_hide() {
        let mut app = f8_app(); let id = pad_connect(&mut app); south(&mut app, id, 1.0);
        let classic = pulse_text(&mut app);
        assert_eq!((pulse_vis(&mut app), classic.starts_with("Taken · +"), classic.ends_with("hold A to tend")), (Visibility::Visible, true, true), "F8 classic {classic}"); // TAKE-TEND-VISIBLE-1: the take line shows in the clean yard
        app.world_mut().resource_mut::<crate::hud_presets::ActiveHudPreset>().id = Some(crate::hud_presets::HudPresetId::Management);
        app.update(); let text = pulse_text(&mut app);
        assert_eq!((pulse_vis(&mut app), text.starts_with("Taken · +"), text.ends_with("hold A to tend")), (Visibility::Visible, true, true), "F8 {text}");
    }
    /// PAD-PROMPTS-2a F9. A connected pad with south_use off keeps the keyboard E on the care prompt and the pulses.
    #[test]
    fn pad_prompts_2a_f9_south_use_off_keeps_e() {
        let mut care = care_app();
        let mut inner = shared::local_settings::LocalSettings::default(); inner.gamepad_south_use = false;
        care.insert_resource(crate::local_settings::LocalSettingsState { inner, dirty: false });
        pad_connect(&mut care);
        assert_eq!(care_text(&mut care), "tap E take  ·  hold E tend");
        let mut app = pulse_app();
        app.world_mut().resource_mut::<crate::local_settings::LocalSettingsState>().inner.gamepad_south_use = false;
        pad_connect(&mut app);
        app.world_mut().write_message(bevy::input::keyboard::KeyboardInput { key_code: bevy::input::keyboard::KeyCode::KeyE, logical_key: bevy::input::keyboard::Key::Character("e".into()), state: bevy::input::ButtonState::Pressed, repeat: false, text: None, window: Entity::PLACEHOLDER });
        app.update();
        assert_eq!(pulse_of(&app), "Step closer to North Well · then E");
        app.update();
        assert_eq!(pulse_of(&app), "Step closer to North Well · then E", "TEND-FEEL-1: the held line is the same short line");
    }
    /// PAD-PROMPTS-2a F10. Care prompt goes keyboard, then A, then disconnects back to that same keyboard text.
    #[test]
    fn pad_prompts_2a_f10_care_hotplug() {
        use bevy::input::gamepad::{GamepadConnection, GamepadConnectionEvent};
        let mut app = care_app(); app.update();
        assert_eq!(care_text(&mut app), "tap E take  ·  hold E tend");
        let id = pad_connect(&mut app);
        assert_eq!(care_text(&mut app), "tap A take  ·  hold A tend");
        app.world_mut().write_message(GamepadConnectionEvent::new(id, GamepadConnection::Disconnected)); app.update();
        assert_eq!(care_text(&mut app), "tap E take  ·  hold E tend");
    }

    fn tts_cross(shell: bool) -> (Vec<u32>, f32) {
        let mut v = 1.0f32; let mut hit = Vec::new();
        for n in 1..=40 { let after = crate::mercy_harvest_nodes::vitality_after_harvest(v, shell); if take_tires_node(v, after) { hit.push(n); } v = after; }
        (hit, v)
    }

    /// CARD TAKE-TEND-SENSE-1 — from full, the 8th take crosses once. Shell Ward makes it the 11th. The floor is 0.45.
    #[test]
    fn tts1_the_eighth_take_from_full_tires_the_node_once_shell_ward_later() {
        let (plain, floor) = tts_cross(false); let (ward, floor_w) = tts_cross(true);
        assert_eq!((plain, ward), (vec![8], vec![11]));
        assert!((floor - 0.45).abs() < 1e-4 && (floor_w - 0.45).abs() < 1e-4, "{floor} {floor_w}");
        let s = crate::mercy_harvest_nodes::STRESSED_VITALITY;
        assert!(take_tires_node(s, s - 0.01) && !take_tires_node(s, s) && !take_tires_node(s - 0.01, 0.4));
        assert!(!tend_restores(1.0) && tend_restores(0.86));
    }
    fn tts_app() -> App {
        let mut app = player_input_tend_app();
        let node = app.world_mut().spawn(crate::mercy_harvest_nodes::MercyHarvestNode { name: "North Well", climate_id: 1, vitality: 1.0, harvests: 0, pulse: 0.0 }).id();
        { let mut n = app.world_mut().resource_mut::<NearbyMercyNode>(); n.entity = Some(node); n.name = Some("North Well"); n.in_range = true; n.nodes_exist = true; }
        app
    }
    fn tts_v(app: &App) -> f32 { let id = app.world().resource::<NearbyMercyNode>().entity.unwrap(); app.world().get::<crate::mercy_harvest_nodes::MercyHarvestNode>(id).unwrap().vitality }
    fn tts_set(app: &mut App, v: f32) { let id = app.world().resource::<NearbyMercyNode>().entity.unwrap(); app.world_mut().get_mut::<crate::mercy_harvest_nodes::MercyHarvestNode>(id).unwrap().vitality = v; }
    fn tts_tap(app: &mut App) { set_use_level(app, true, false); advance_secs(app, 0.0); set_use_level(app, false, false); advance_secs(app, 1.3); }
    fn tts_tend(app: &mut App) { set_use_level(app, false, true); advance_secs(app, 0.0); advance_secs(app, 0.5); set_use_level(app, false, false); advance_secs(app, 1.3); }
    fn tts_line(app: &App) -> String { app.world().resource::<FirstHarvestEpiphany>().pulse_line.clone() }
    /// CARD TAKE-TEND-SENSE-1 — real `handle_interact_harvest`. Tired on the crossing only. Tend line only when vitality returns.
    #[test]
    fn tts2_tired_line_on_the_crossing_take_and_tend_line_only_when_it_restores() {
        let mut app = tts_app(); tts_tap(&mut app);
        assert!(tts_line(&app).starts_with("Taken · +") && tts_line(&app).ends_with("hold E to tend"), "{}", tts_line(&app));
        tts_set(&mut app, crate::mercy_harvest_nodes::STRESSED_VITALITY); tts_tap(&mut app);
        assert_eq!(tts_line(&app), "North Well is tired · tend it for more");
        tts_tap(&mut app);
        assert!(tts_line(&app).starts_with("Take at "), "{}", tts_line(&app));
        let before = tts_v(&app); tts_tend(&mut app);
        assert_eq!(tts_v(&app), (before + 0.14).min(1.0));
        assert!(tts_line(&app).ends_with(" harmony") && tts_line(&app).starts_with("Tended North Well · +"), "{}", tts_line(&app));
        let (kept, until, tends) = { let s = app.world().resource::<FirstHarvestEpiphany>(); (s.pulse_line.clone(), s.pulse_until, s.tends_this_session) };
        tts_set(&mut app, 1.0); tts_tend(&mut app);
        { let s = app.world().resource::<FirstHarvestEpiphany>(); assert_eq!((s.pulse_line.as_str(), s.pulse_until, s.tends_this_session), (kept.as_str(), until, tends + 1)); }
        assert_eq!(app.world().resource::<WorldAnswer>().kind, AnswerKind::Tend);
        tts_set(&mut app, crate::mercy_harvest_nodes::STRESSED_VITALITY); tts_tap(&mut app);
        assert_eq!(tts_line(&app), "North Well is tired · tend it for more");
    }
    /// CARD TAKE-TEND-SENSE-1 — plain tired words, short, and the first take keeps its line.
    #[test]
    fn tts3_tired_words_are_plain_and_pass_the_clean_yard() {
        let line = take_tired_line("North Well");
        assert_eq!(line, "North Well is tired · tend it for more");
        assert!(line.chars().count() <= 56 && !line.chars().any(|c| c.is_ascii_digit()), "{}", line.chars().count());
        assert!(["blame", "money", "real"].iter().all(|w| !line.to_lowercase().contains(w)));
        assert!(crate::hud_presets::pulse_passes_clean_hide(&line));
        let src = include_str!("first_harvest_epiphany.rs");
        assert_eq!(src[..src.find("#[cfg(test)]").unwrap()].matches("!first && tired").count(), 1);
        let mut app = tts_app(); tts_tap(&mut app);
        assert!(tts_line(&app).starts_with("Taken · +") && !tts_line(&app).contains("is tired"), "{}", tts_line(&app));
        tts_set(&mut app, crate::mercy_harvest_nodes::STRESSED_VITALITY); tts_tap(&mut app);
        assert_eq!(tts_line(&app), line);
    }

    /// SANCTUARY-GUIDE-SYNC-1 — "Walk to a glow" is hidden while Sanctuary's starting questline
    /// is open and no glow is in reach, preserved when a glow IS in reach, and restored once all
    /// Sanctuary quests are completed.
    #[test]
    fn sgs1_hides_walk_to_glow_during_sanctuary_quest_when_out_of_reach() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<FirstHarvestEpiphany>()
            .init_resource::<FirstSessionGuidance>()
            .init_resource::<NearbyMercyNode>()
            .init_resource::<HexTravelState>()
            .init_resource::<crate::starting_quests::StartingQuestState>()
            .add_systems(Startup, spawn_lived_surfaces)
            .add_systems(Update, update_world_care_prompt);
        app.world_mut().resource_mut::<NearbyMercyNode>().nodes_exist = true;
        app.world_mut().resource_mut::<NearbyMercyNode>().in_range = false;
        app.world_mut().resource_mut::<FirstSessionGuidance>().objective = GuidanceObjective::ApproachGlowingNode;
        app.update();
        let vis = *app.world_mut().query_filtered::<&Visibility, With<WorldCarePromptRoot>>().single(app.world()).unwrap();
        assert_eq!(vis, Visibility::Hidden, "Walk to a glow must stay hidden while Sanctuary questline is open and out of reach");

        app.world_mut().resource_mut::<NearbyMercyNode>().in_range = true;
        app.update();
        let vis = *app.world_mut().query_filtered::<&Visibility, With<WorldCarePromptRoot>>().single(app.world()).unwrap();
        let txt = app.world_mut().query_filtered::<&Text, With<WorldCarePromptText>>().single(app.world()).unwrap().as_str().to_string();
        assert_eq!(vis, Visibility::Visible, "tend prompt must still show when a glow is in reach");
        assert_ne!(txt, "Walk to a glow", "in-reach prompt must show the interact/tend prompt, not Walk to a glow");

        app.world_mut().resource_mut::<NearbyMercyNode>().in_range = false;
        app.world_mut().resource_mut::<crate::starting_quests::StartingQuestState>().phase = crate::starting_quests::QuestPhase::AllCompleted;
        app.update();
        let vis = *app.world_mut().query_filtered::<&Visibility, With<WorldCarePromptRoot>>().single(app.world()).unwrap();
        assert_eq!(vis, Visibility::Visible, "once Sanctuary quests are complete, care prompt returns normally");
    }
}

