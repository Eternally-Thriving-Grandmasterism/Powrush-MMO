//! Lived-hour climate visible — Slice 16 (v23.2.23) + P2 week feel
//!
//! Node states paint the three wells. Tick restores a tired field.
//! Teaching claim (23.2.25) may replace the hand hint with one sentence.
//! Soft border breath when the week audit line answers (not a second HUD).
//! Does not replace harvest_feel. Contact: info@Rathor.ai
//!
//! CARD L1 SANCTUARY-WANT — first minutes on the Sanctuary yard slab speak
//! People + Want. Cite ART_BIBLE: Human | warm grey-gold | Sanctuary — cite only.
//! Want = the yard needs tending or the well goes quiet.
//! Cite PLACE_DRESS Sanctuary yard · DRIVE_LORE practices-after-House — cite, no pack.
//! H hushes this clause; Place · well mood stay. Comfort Low is slab text, 0 meshes.
//!
//! CARD L6 LANDING-WANT — after People-door land, this same first-minutes
//! clause follows PlaceId (Sanctuary / Heartwood / Depths). Garden boot
//! (no land) stays on title `garden_boot_want_line` / GARDEN_WANT.
//! Copy already on tip. 0 meshes · 0 new verbs · Online grey.
//!
//! CARD FLESH-SANCTUARY-DRESS — Sanctuary well emissive lifts so the warm-gold
//! glow stays readable on graphite-warm earth. Other Places keep the shared
//! scale. Comfort L/M/H. No Ultra. Cite PEAK_MEMORY_LAW: walked to a well ·
//! tended it · week was the bill · yard remembered. 0 meshes · Online grey.
//!
//! CARD FLESH-THRESHOLD-DRESS — pipe-air iron fog lives on the Threshold
//! climate look. The shelf is still Heartwood plus `threshold_near` (no
//! PlaceId). HEARTWOOD-LOOK-1: this slab names the room "Heartwood" at the
//! orb too; the shared well glow keeps the tend-seam accent readable.
//!
//! CARD FLESH-WELL-SPEECH — the same well words (Idle / Glowing / Tended /
//! Resting / Stressed) take the Place dress already named on these looks.
//! Sanctuary warm-gold yard · Heartwood lamp hush · Threshold tend-seam /
//! pipe-air (still Heartwood + near) · Depths teal Peace / wet-stone quiet.
//! One slab. No new state verb. Peak memory stays the walked line; this
//! caption does not grow a second slogan. 0 meshes · Online grey.
//!
//! CARD OPT-REDUCED-MOTION-PULSE — when reduced_motion is on (Comfort Low
//! sets that same flag), the slab breath stays at rest. Place dress words
//! still name Idle / Glowing / Tended / Resting / Stressed. One slab.
//! No new state verb. No second HUD.

use bevy::prelude::*;

use shared::climate_node::{ClimateNode, NodeState};
use shared::heartwood_wards::WARDS_NOTICE;

use crate::hud_anchor_registry::{HudSlab, CLIMATE_STATE};
use crate::skirmish_well::{tick_well_glow_breath, well_glow_pulse};
use crate::first_session_guidance::{FirstSessionGuidance, GoalLine};
// HUD-NOW-1: the old long-form card words stay as pure helpers under test only (their tests keep pinning them); the live card does not call them.
#[cfg(test)]
use crate::first_session_guidance::{
    first_minutes_people_want_line, first_minutes_people_want_line_for_place, want_for_place, DEPTHS_WANT, HEARTWOOD_WANT,
    SANCTUARY_PEOPLE, SANCTUARY_WANT,
};
use crate::heartwood_lip::ThresholdShelfSession;
use crate::hex_travel::HexTravelState;
use shared::hex_travel::PlaceId;
use crate::heartwood_wards::WardSession;
use crate::lived_hour_bind::LivedHourBind;
use crate::local_settings::LocalColorblindWells;
use crate::local_settings::LocalSettingsState;
use crate::mercy_harvest_nodes::{MercyHarvestNode, NearbyMercyNode};
use crate::depths_landing::DepthsPeaceTend;
use crate::difficulty::AreaDifficulty;
use crate::title_screen::{TITLE_BORDER, TITLE_PLATE_BG, TITLE_TEXT_PRIMARY};

#[derive(Component)]
pub(crate) struct ClimateStateRoot;
#[derive(Component)]
struct ClimateStateText;

/// Soft pulse when Take · Tend · week answers on the existing slab (P2 / C1).
/// Reuses skirmish `well_glow` breath — not a second HUD.
#[derive(Resource, Default)]
struct WeekFeelGlow {
    glow: f32,
    last_updated: u64,
    last_climate: u64,
    last_line: String,
    primed: bool,
}

impl WeekFeelGlow {
    /// Prime on first sight (no boot breath). Fire on later Take · Tend · week.
    fn note_bind(&mut self, week_updated: u64, climate_updated: u64, last_line: &str) {
        if week_feel_should_breathe(
            week_updated,
            self.last_updated,
            climate_updated,
            self.last_climate,
            last_line,
            &self.last_line,
            self.primed,
        ) {
            self.glow = 1.0;
        }
        self.last_updated = week_updated;
        self.last_climate = climate_updated;
        if self.last_line != last_line {
            self.last_line = last_line.to_string();
        }
        self.primed = true;
    }
}

/// Take writes "tended node N". Tend / week bump climate and week clocks.
fn week_feel_should_breathe(
    week_updated: u64,
    last_week: u64,
    climate_updated: u64,
    last_climate: u64,
    last_line: &str,
    prev_line: &str,
    primed: bool,
) -> bool {
    if !primed {
        return false;
    }
    week_updated != last_week
        || climate_updated != last_climate
        || take_line_fired(last_line, prev_line)
}

fn take_line_fired(last_line: &str, prev_line: &str) -> bool {
    last_line != prev_line && last_line.starts_with("tended node")
}

/// CARD OPT-REDUCED-MOTION-PULSE — ceiling on the glow fed to
/// [`well_glow_pulse`] while reduced motion is on. Full Take/Tend breath
/// is glow 1.0 (border alpha lift 0.40). This cap keeps that lift at rest
/// so the words stay the read. Comfort Low sets `reduced_motion`.
const REDUCED_MOTION_WELL_PULSE_CAP: f32 = 0.0;

/// Slab rim + fill for one glow. Reduced motion holds the rest colors.
fn well_slab_pulse(glow: f32, reduced_motion: bool) -> crate::skirmish_well::WellGlowPulse {
    let glow = if glow.is_finite() {
        glow.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let glow = if reduced_motion {
        glow.min(REDUCED_MOTION_WELL_PULSE_CAP)
    } else {
        glow
    };
    well_glow_pulse(glow)
}

#[derive(Resource, Default)]
struct WardsNoticeGlow {
    glow: f32,
    last_near: bool,
    last_tends: u32,
}

pub struct ClimateVisiblePlugin;

impl Plugin for ClimateVisiblePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WeekFeelGlow>()
            .init_resource::<WardsNoticeGlow>()
            .add_systems(Startup, spawn_climate_state_slab)
            .add_systems(PreUpdate, focus_lived_hour_on_nearby)
            .add_systems(
                Update,
                (
                    paint_nodes_from_hour
                        .after(crate::mercy_harvest_nodes::pulse_harvested_nodes),
                    tick_week_feel_glow,
                    tick_wards_notice_glow,
                    // SENTRY-FIGHT-1: read the care prompt after it is written this frame, so the card and the prompt never disagree for a frame.
                    update_climate_state_slab.after(crate::first_harvest_epiphany::update_world_care_prompt),
                ),
            );
    }
}

fn focus_lived_hour_on_nearby(
    nearby: Res<NearbyMercyNode>,
    nodes: Query<&MercyHarvestNode>,
    mut bind: ResMut<LivedHourBind>,
) {
    let id = nearby
        .entity
        .and_then(|e| nodes.get(e).ok())
        .map(|n| n.climate_id);
    if bind.focus_id != id {
        bind.focus_id = id;
    }
}

fn paint_nodes_from_hour(
    bind: Res<LivedHourBind>,
    travel: Option<Res<HexTravelState>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    nodes: Query<(
        &MercyHarvestNode,
        &MeshMaterial3d<StandardMaterial>,
        Option<&Children>,
    )>,
    mut lights: Query<&mut PointLight>,
) {
    // Boot yard is Sanctuary when travel has not landed yet.
    let place = travel.map(|t| t.current).unwrap_or(PlaceId::Sanctuary);
    for (node, handle, children) in &nodes {
        let state = well_state_in_hour(&bind.hour.nodes, node.climate_id);
        let mul = state.glow_mul();
        let (emissive_mul, intensity, range) = well_glow(place, mul, node.pulse);
        if let Some(mut mat) = materials.get_mut(handle) {
            // CARD VP-GLOW-1 — warm lamp on the one well glow (Depths stays cold).
            mat.emissive =
                crate::climate_plane::warm_lamp_emissive(place, mat.base_color, emissive_mul);
        }
        if let Some(children) = children {
            for child in children.iter() {
                if let Ok(mut light) = lights.get_mut(child) {
                    light.intensity = intensity;
                    light.range = range;
                }
            }
        }
    }
}

/// CARD WELL-GLOW-OWNER-1 — harvest-pulse flash on the well emissive multiplier.
pub const WELL_PULSE_EMISSIVE: f32 = 6.2;
/// CARD WELL-GLOW-OWNER-1 — harvest-pulse flash on the well light intensity.
pub const WELL_PULSE_INTENSITY: f32 = 2800.0;
/// CARD WELL-GLOW-OWNER-1 — harvest-pulse flash on the well light range.
pub const WELL_PULSE_RANGE: f32 = 3.5;

/// CARD WELL-GLOW-OWNER-1 — the one well glow: `(emissive_mul, intensity,
/// range)` for a Place, the hour mood (`NodeState::glow_mul`) and the node
/// harvest `pulse` (kept by `mercy_harvest_nodes::pulse_harvested_nodes`).
/// At pulse 0 this is the hour painter alone.
pub fn well_glow(place: PlaceId, mood: f32, pulse: f32) -> (f32, f32, f32) {
    let scale = crate::climate_plane::well_glow_scale_for_place(place);
    (
        scale * mood + pulse * WELL_PULSE_EMISSIVE,
        well_point_intensity(place, mood) + pulse * WELL_PULSE_INTENSITY,
        well_point_range(place, mood) + pulse * WELL_PULSE_RANGE,
    )
}

/// Point-light strength for a well. Sanctuary reads on graphite-warm earth;
/// Heartwood and Depths keep the shared greybox lamp.
fn well_point_intensity(place: PlaceId, mul: f32) -> f32 {
    let (base, span) = match place {
        PlaceId::Sanctuary => (120.0, 540.0),
        PlaceId::Heartwood | PlaceId::Depths | PlaceId::TheWell | PlaceId::Taun | PlaceId::BroodSpire | PlaceId::StalactiteCity => (80.0, 420.0),
    };
    base + span * mul
}

fn well_point_range(place: PlaceId, mul: f32) -> f32 {
    let (base, span) = match place {
        PlaceId::Sanctuary => (3.6, 4.4),
        PlaceId::Heartwood | PlaceId::Depths | PlaceId::TheWell | PlaceId::Taun | PlaceId::BroodSpire | PlaceId::StalactiteCity => (3.0, 4.0),
    };
    base + span * mul
}

fn tick_week_feel_glow(bind: Res<LivedHourBind>, time: Res<Time>, mut glow: ResMut<WeekFeelGlow>) {
    glow.note_bind(
        bind.week.updated_at,
        bind.climate.updated_at,
        &bind.last_line,
    );
    glow.glow = tick_well_glow_breath(glow.glow, time.delta_secs());
}

fn tick_wards_notice_glow(
    wards: Option<Res<WardSession>>,
    time: Res<Time>,
    mut glow: ResMut<WardsNoticeGlow>,
) {
    let (near, tends) = wards
        .as_deref()
        .map(|session| (session.near, session.dress.tends))
        .unwrap_or((false, 0));
    if (near && !glow.last_near) || tends != glow.last_tends {
        glow.glow = 1.0;
    }
    glow.last_near = near;
    glow.last_tends = tends;
    glow.glow = tick_well_glow_breath(glow.glow, time.delta_secs());
}

/// CARD UI-SCALE-SLABS-1 / HUD-SCALE-1 — climate slab type follows `text_scale` (11 px floor, upper cap lifted).
pub fn climate_slab_font_px(text_scale: f32) -> f32 {
    crate::ui_kit::scaled_px(14.0, text_scale)
}

fn spawn_climate_state_slab(mut commands: Commands) {
    commands
        .spawn((
            (
                Node {
                    position_type: PositionType::Absolute,
                    bottom: CLIMATE_STATE.bottom(),
                    left: CLIMATE_STATE.left(),
                    width: Val::Px(420.0),
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                    justify_content: JustifyContent::FlexStart,
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(TITLE_PLATE_BG.with_alpha(1.0)),
                crate::ui_frame::plate_frame(),
                BorderColor::all(TITLE_BORDER.with_alpha(1.0)),
                Visibility::Hidden,
            ),
            ClimateStateRoot,
            HudSlab(CLIMATE_STATE.id),
        ))
        .with_children(|p| {
            p.spawn((
                (
Text::new(""),
TextFont { font_size: FontSize::Px(14.0 / 1.2), ..default() },
TextColor(TITLE_TEXT_PRIMARY),
),
                ClimateStateText,
            ));
            p.spawn(crate::ui_theme::race_trim_bar());
            p.spawn(crate::ui_theme::class_trim_bar());
        });
}

/// CARD INTERACT-PROMPT-1 — the live Use key label from Settings. With no
/// settings resource, the LocalSettings default's key_use speaks instead.
pub(crate) fn use_key_label(settings: Option<&LocalSettingsState>) -> &'static str {
    settings
        .map(|s| s.inner.key_use)
        .unwrap_or_else(|| shared::local_settings::LocalSettings::default().key_use)
        .display_label()
}

/// CARD INTERACT-PROMPT-1 — in-range line `[<key>] Use · name · caption · hint`.
/// One Use-key token per line: a hint that opens on the fixed "E " (the shared
/// Glowing hand hint "E tend") hands its key over to the live label.
#[cfg(test)]
fn in_range_use_line(name: &str, caption: &str, hint: &str, key: &str) -> String {
    let hint = hint.strip_prefix("E ").unwrap_or(hint);
    format!("[{key}] Use · {name} · {caption} · {hint}")
}

/// HUD-NOW-1 — the one thing to do, in plain words, for the Now card's first line. Empty when there is nothing to say.
/// Words are the ones already on screen (tend, glow, breathe); the node's own name and its mood words are not here.
/// They follow what a hold really does (mercy_harvest_nodes::hold_tend_once): a Glowing node takes, an Idle node gets a care tend,
/// a Tended node only tires further, and a Resting or Stressed node refuses and costs standing (on_tired_refuse), so those say "let it breathe".
/// `shapes` (Colorblind wells on) adds the B3 shape token: after the state word for Tended, Resting and Stressed, and first for Glowing and Idle,
/// which have no state word on this line. Either way the state never rests on hue alone.
/// FIGHT-HUD-1: the walk line, shared with the bottom care prompt (first_harvest_epiphany::world_care_prompt_line).
pub(crate) const WALK_TO_GLOW: &str = "Walk to a glow";

pub(crate) fn now_action(in_range: bool, glow_to_tend: bool, near: Option<NodeState>, key: &str, shapes: bool) -> String {
    let Some(state) = near.filter(|_| in_range) else {
        return if glow_to_tend { WALK_TO_GLOW.to_string() } else { String::new() };
    };
    let (word, todo) = match state {
        NodeState::Glowing | NodeState::Idle => (None, format!("Hold {key} · Tend")),
        NodeState::Tended => (Some("Tended"), "let it breathe".to_string()),
        NodeState::Resting => (Some("Resting"), "let it breathe".to_string()),
        NodeState::Stressed => (Some("Tired"), "let it breathe".to_string()),
    };
    let shape = shapes.then(|| well_state_token(state));
    word.into_iter().chain(shape).chain(std::iter::once(todo.as_str())).collect::<Vec<_>>().join(" · ")
}

/// FIGHT-HUD-1: true when the bottom care prompt is showing and says the walk line, so the walk line is not said twice.
fn walk_prompt_on_screen<'a>(prompt_visible: bool, mut texts: impl Iterator<Item = &'a str>) -> bool {
    prompt_visible && texts.any(|t| t == WALK_TO_GLOW)
}

/// The slab's last few params, grouped to stay under Bevy's 16-param limit (GOALS-ALWAYS-1 added the goal line).
type SlabExtras<'w, 's> = (Res<'w, Time>, Option<Res<'w, AreaDifficulty>>, Local<'s, DangerHold>, Query<'w, 's, (), With<Gamepad>>, Option<Res<'w, GoalLine>>);

/// NITS-1 — where the player stands: the node in reach, the hour's nodes and the place.
#[derive(bevy::ecs::system::SystemParam)]
struct SlabWorld<'w, 's> {
    nearby: Res<'w, NearbyMercyNode>,
    bind: Res<'w, LivedHourBind>,
    travel: Res<'w, HexTravelState>,
    nodes: Query<'w, 's, &'static MercyHarvestNode>,
}

/// NITS-1 — the notices that can take the slab's first line, the guidance switch, and the glows that lift its rim.
#[derive(bevy::ecs::system::SystemParam)]
struct SlabNotices<'w, 's> {
    threshold: Option<Res<'w, ThresholdShelfSession>>,
    wards: Option<Res<'w, WardSession>>,
    depths: Option<Res<'w, DepthsPeaceTend>>,
    guidance: Option<Res<'w, FirstSessionGuidance>>,
    week_glow: Res<'w, WeekFeelGlow>,
    wards_glow: Res<'w, WardsNoticeGlow>,
    /// TEND-FEEL-2: where the player stands and the fight state, so the card drops "Walk to a glow" while a foe is in strike reach.
    /// SENTRY-FIGHT-1: and the Threshold Sentry's state, so the card reads the same foe reach as the care prompt (any_foe_in_reach).
    foe: NowFoe<'w>,
    /// FIGHT-HUD-1: the bottom care prompt, so the card does not say "Walk to a glow" while that prompt already does.
    care_prompt: (Query<'w, 's, &'static Visibility, CarePromptRootOnly>, Query<'w, 's, &'static Text, CarePromptTextOnly>),
    /// QUEST-SANCTUARY-1: when Sanctuary's starting questline is active, drop the bare Walk to a glow stub on line 1.
    starting_quests: Option<Res<'w, crate::starting_quests::StartingQuestState>>,
}
/// SENTRY-FIGHT-1: where the player stands, the Prowler fight and the Sentry, read together for the Now card's foe reach.
type NowFoe<'w> = (Option<Res<'w, crate::human_presence::SoftPresence>>, Option<Res<'w, crate::combat_core::CombatState>>, Option<Res<'w, crate::droid::DroidState>>);
/// FIGHT-HUD-1: the bottom care prompt's root and text, kept apart from the Now card's own root and text.
type CarePromptRootOnly = (With<crate::first_harvest_epiphany::WorldCarePromptRoot>, Without<ClimateStateRoot>);
type CarePromptTextOnly = (With<crate::first_harvest_epiphany::WorldCarePromptText>, Without<ClimateStateText>);

/// NITS-1 — the local settings the slab reads (text size, reduced motion, the use key) and Colorblind wells.
#[derive(bevy::ecs::system::SystemParam)]
struct SlabLook<'w> {
    settings: Option<Res<'w, LocalSettingsState>>,
    colorblind: Option<Res<'w, LocalColorblindWells>>,
}

fn update_climate_state_slab(
    world: SlabWorld,
    notices: SlabNotices,
    look: SlabLook,
    mut root: Query<
        (&mut Visibility, &mut BorderColor, &mut BackgroundColor),
        With<ClimateStateRoot>,
    >,
    mut text_q: Query<(&mut Text, &mut TextFont), With<ClimateStateText>>,
    (time, diff, mut hold, pads, goal): SlabExtras,
) {
    let SlabWorld { nearby, bind, travel, nodes } = world;
    let SlabNotices { threshold, wards, depths, guidance, week_glow, wards_glow, foe, care_prompt, starting_quests } = notices;
    let walk_prompt_shown = walk_prompt_on_screen(care_prompt.0.iter().any(|v| *v == Visibility::Visible), care_prompt.1.iter().map(|t| t.as_str()));
    let foe_in_reach = matches!(foe, (Some(p), Some(c), d) if crate::droid::any_foe_in_reach(travel.current, &c, d.as_deref(), p.position.x, p.position.z)); // SENTRY-FIGHT-1: the Sentry's reach too
    let SlabLook { settings, colorblind } = look;
    if danger_line_due(hold.last, travel.current) {
        hold.last = Some(travel.current);
        hold.until = time.elapsed_secs_f64() + crate::first_whisper::HOLD_SECS;
    }
    let danger = danger_hold_line(time.elapsed_secs_f64(), hold.until, travel.current, diff.as_deref());
    let threshold_face = threshold_face_if_near(threshold.as_deref());
    let wards_line = wards_notice_if_near(wards.as_deref());
    let depths_line = depths_restore_line(depths.as_deref());
    let guidance_hidden = climate_caption_guidance_hidden(
        bind.guidance_hidden,
        guidance.as_ref().map(|g| g.dismissed).unwrap_or(false),
    );
    let place = place_clarity_label(travel.current);
    // H-2026-09-10-1: place + well mood stay on this one slab even when H hid the card.
    let show = climate_slab_should_show(
        nearby.in_range,
        threshold_face.is_some(),
        wards_line.is_some(),
        depths_line.is_some(),
        guidance_hidden,
    );
    let glow = week_glow.glow.max(if wards_line.is_some() {
        wards_glow.glow
    } else {
        0.0
    });
    for (mut vis, mut border, mut bg) in &mut root {
        vis.set_if_neq(if show { Visibility::Visible } else { Visibility::Hidden });
        if show {
            // Same well_glow rim lift; Peace rest colors stay on this slab.
            // Reduced motion (Comfort Low sets the flag) holds that lift at rest.
            let reduced_motion = settings
                .as_ref()
                .map(|s| s.inner.reduced_motion)
                .unwrap_or(false);
            let pulse = well_slab_pulse(glow, reduced_motion);
            border.set_if_neq(Color::srgba(
                // VP-RIM-POLISH-1: the pulse lifts rim rgb (capped per channel);
                // rim alpha stays 1.0, so pulse.a is not used on the rim.
                (TITLE_BORDER.to_srgba().red + pulse.r).min(1.0),
                (TITLE_BORDER.to_srgba().green + pulse.g).min(1.0),
                (TITLE_BORDER.to_srgba().blue + pulse.b).min(1.0),
                1.0,
            )
            .into());
            bg.set_if_neq(Color::srgba(
                TITLE_PLATE_BG.to_srgba().red + pulse.bg_r,
                TITLE_PLATE_BG.to_srgba().green + pulse.bg_g,
                TITLE_PLATE_BG.to_srgba().blue + pulse.bg_b,
                1.0,
            )
            .into());
        }
    }
    if !show {
        return;
    }
    let nearest = nearby.entity.and_then(|e| nodes.get(e).ok());
    let pad_settings = shared::local_settings::LocalSettings::default();
    let live = settings.as_ref().map(|s| &s.inner).unwrap_or(&pad_settings);
    let use_pad = (!pads.is_empty()).then(|| crate::input::pad_hint(crate::input::PadVerb::Use, live)).flatten();
    // HUD-NOW-1: "Place · one thing to do". The mood, want, race and standing words are not on the card; the H toggle leaves the place alone.
    let near_state = nearest.map(|n| well_state_in_hour(&bind.hour.nodes, n.climate_id));
    let any_to_tend = bind.hour.nodes.iter().any(|c| c.state == NodeState::Glowing);
    let threshold_line = threshold_face.map(|face| threshold_now(face, use_pad.unwrap_or_else(|| use_key_label(settings.as_deref()))));
    let special = compose_climate_slab_line(None, wards_line, depths_line, threshold_line, String::new());
    let body = if travel.current == PlaceId::TheWell {
        "Prism Choir capital".to_string()
    } else if travel.current == PlaceId::Taun {
        crate::taun_hub::ARRIVAL_LINE.to_string()
    } else if travel.current == PlaceId::BroodSpire {
        crate::brood_spire_hub::ARRIVAL_LINE.to_string()
    } else if travel.current == PlaceId::StalactiteCity {
        crate::stalactite_city_hub::ARRIVAL_LINE.to_string()
    } else if !special.is_empty() {
        special
    } else if guidance_hidden {
        String::new()
    } else {
        let quest_replaces_walk = travel.current == PlaceId::Sanctuary && starting_quests.as_deref().is_some_and(|sq| sq.sanctuary_chain_open());
        now_action(nearby.in_range, nearby.nodes_exist && any_to_tend && !foe_in_reach && !walk_prompt_shown && !quest_replaces_walk, near_state, use_pad.unwrap_or_else(|| use_key_label(settings.as_deref())), colorblind.is_some_and(|c| c.show_shapes))
    };
    let line = danger.unwrap_or_else(|| {
        // A line is 44 characters at most: when the place would push a line past that, the line goes without it. A Wards or Depths notice names its own place;
        // the Resting line with Colorblind wells on (Resting · rest-bar · let it breathe) does not, so it shows no place.
        let with_place = place_clarity_line(place, body.clone());
        if with_place.chars().count() > crate::abundance_journey_echo::CARD_LINE_MAX && !body.is_empty() { body } else { with_place }
    });
    // GOALS-ALWAYS-1: the Now card always keeps the current goal as its last line, with H on or off.
    // HUB-AMBROSIAN-1: The Well shows its plain return-pad prompt instead of Sanctuary's glow-tending goal.
    // QUEST-THE-WELL-1: while the Prism Choir Stations quest is open, the Now card's
    // last line is the live quest tracker instead of the plain return-pad prompt.
    let well_quest_line = starting_quests
        .as_deref()
        .filter(|_| travel.current == PlaceId::TheWell)
        .and_then(|sq| sq.well_hud_tracker_line());
    // QUEST-TAUN-1: while the Nexus Relay Beacons quest is open, the Now card's
    // last line is the live quest tracker instead of the plain return-pad prompt.
    let taun_quest_line = starting_quests
        .as_deref()
        .filter(|_| travel.current == PlaceId::Taun)
        .and_then(|sq| sq.taun_hud_tracker_line());
    // QUEST-TBS-1: while the Psionic Relay Nodes quest is open, the Now card's
    // last line is the live quest tracker instead of the plain return-pad prompt.
    let tbs_quest_line = starting_quests
        .as_deref()
        .filter(|_| travel.current == PlaceId::BroodSpire)
        .and_then(|sq| sq.tbs_hud_tracker_line());
    // QUEST-STALACTITE-1: while the Conduit Relay Check quest is open, the Now card's
    // last line is the live quest tracker instead of the plain return-pad prompt.
    let stalactite_quest_line = starting_quests
        .as_deref()
        .filter(|_| travel.current == PlaceId::StalactiteCity)
        .and_then(|sq| sq.stalactite_hud_tracker_line());
    // UNBOUND-QUEST-1: in Depths, once Unbound Salvage is accepted and unfinished, the Now card's last line is the live Unbound quest tracker.
    let unbound_quest_line = starting_quests
        .as_deref()
        .filter(|_| travel.current == PlaceId::Depths)
        .filter(|sq| {
            matches!(
                sq.unbound_phase,
                crate::starting_quests::QuestPhase::Active | crate::starting_quests::QuestPhase::ReadyToTurnIn
            )
        })
        .and_then(|sq| sq.unbound_hud_tracker_line());
    let line = if let Some(q) = well_quest_line {
        format!("{line}\n{q}")
    } else if travel.current == PlaceId::TheWell {
        format!("{line}\n{}", crate::the_well_hub::RETURN_PAD_PROMPT)
    } else if let Some(q) = taun_quest_line {
        format!("{line}\n{q}")
    } else if travel.current == PlaceId::Taun {
        // HUB-TAUN-1: TAUN shows its plain return-pad prompt instead of Sanctuary's glow-tending goal.
        format!("{line}\n{}", crate::taun_hub::RETURN_PAD_PROMPT)
    } else if let Some(q) = tbs_quest_line {
        format!("{line}\n{q}")
    } else if travel.current == PlaceId::BroodSpire {
        // HUB-TBS-1: TBS shows its plain return-pad prompt instead of Sanctuary's glow-tending goal.
        format!("{line}\n{}", crate::brood_spire_hub::RETURN_PAD_PROMPT)
    } else if let Some(q) = stalactite_quest_line {
        format!("{line}\n{q}")
    } else if travel.current == PlaceId::StalactiteCity {
        // HUB-STALACTITE-1: Stalactite City shows its plain return-pad prompt instead of Sanctuary's glow-tending goal.
        format!("{line}\n{}", crate::stalactite_city_hub::RETURN_PAD_PROMPT)
    } else if let Some(q) = unbound_quest_line {
        format!("{line}\n{q}")
    } else {
        match goal.as_deref().map(|g| g.0.as_str()).filter(|g| !g.is_empty()) {
            Some(goal) if line.is_empty() => goal.to_string(),
            Some(goal) => format!("{line}\n{goal}"),
            None => line,
        }
    };
    let slab_px = settings
        .as_ref()
        .map(|state| climate_slab_font_px(state.inner.text_scale))
        .unwrap_or(14.0);
    for (mut text, mut font) in &mut text_q {
        match font.font_size {
            FontSize::Px(current) if (current - slab_px / 1.2).abs() <= 0.01 => {}
            _ => font.font_size = FontSize::Px(slab_px / 1.2),
        }
        if text.as_str() != line {
            **text = line.clone();
        }
    }
}

fn climate_caption_guidance_hidden(bind_hidden: bool, session_dismissed: bool) -> bool {
    bind_hidden || session_dismissed
}

fn climate_slab_should_show(
    well_in_range: bool,
    threshold_near: bool,
    wards_near: bool,
    depths_restore: bool,
    guidance_hidden: bool,
) -> bool {
    let _ = (well_in_range, threshold_near, wards_near, depths_restore, guidance_hidden);
    // H-2026-09-10-1: one climate slab always carries the place name; well mood
    // and near-speech still compose on top. H hides the guidance card, not this line.
    true
}

/// Hour place name on the one climate slab (four rooms, not a second HUD).
/// HEARTWOOD-LOOK-1: at the Threshold orb the room is still "Heartwood" (it was "Threshold", a name no first-time player has).
fn place_clarity_label(current: PlaceId) -> &'static str {
    match current {
        PlaceId::Sanctuary => "Sanctuary",
        PlaceId::Depths => "Depths",
        PlaceId::Heartwood => "Heartwood",
        PlaceId::TheWell => "The Well",
        PlaceId::Taun => "TAUN",
        PlaceId::BroodSpire => "TBS",
        PlaceId::StalactiteCity => "Stalactite City",
    }
}

fn place_clarity_line(place: &str, body: String) -> String {
    let body = body.trim();
    if body.is_empty() {
        place.to_string()
    } else if place_already_named(place, body) {
        body.to_string()
    } else {
        format!("{place} · {body}")
    }
}

/// CARD DANGER-READ-1 — entry danger line "Place · Tier" from existing words only:
/// `place_clarity_label` and the tier's `name()`. Pure
/// DANGER-READ-SHOW-1 shows it once per area entry on this slab, for `first_whisper::HOLD_SECS`.
fn entry_danger_line(place: PlaceId, tier: crate::difficulty::DifficultyTier) -> String {
    place_clarity_line(place_clarity_label(place), tier.name().to_string())
}

/// DANGER-READ-SHOW-1 — last place the danger line was armed for, and when its hold ends.
#[derive(Default)]
struct DangerHold {
    last: Option<PlaceId>,
    until: f64,
}

/// DANGER-READ-SHOW-1 — true only on entry into a different place (boot entry counts).
fn danger_line_due(prev: Option<PlaceId>, now: PlaceId) -> bool {
    prev != Some(now)
}

/// DANGER-READ-SHOW-1 — the slab text during the hold; reads `tier()` each frame, never `shown()`.
fn danger_hold_line(now: f64, until: f64, place: PlaceId, diff: Option<&AreaDifficulty>) -> Option<String> {
    diff.filter(|_| now < until).map(|d| entry_danger_line(place, d.tier(place)))
}

/// CARD L1 SANCTUARY-WANT / CARD L6 LANDING-WANT — first minutes speak
/// People + Want for the Place the body is in. Garden boot (no land) is
/// title `garden_boot_want_line`, not this slab. H hushes the clause;
/// Place · mood stay. Comfort Low is mesh LOD, not a text gate.
#[cfg(test)]
fn speak_first_minutes_people_want(
    place: &str,
    place_id: PlaceId,
    body: String,
    first_minutes: bool,
    guidance_hidden: bool,
) -> String {
    let base = place_clarity_line(place, body);
    if !first_minutes || guidance_hidden {
        return base;
    }
    let want = first_minutes_people_want_line_for_place(place_id);
    let want_text = want_for_place(place_id);
    if base.contains(SANCTUARY_PEOPLE) && base.contains(want_text) {
        base
    } else if base.is_empty() {
        want
    } else {
        format!("{base} · {want}")
    }
}

/// Only a whole leading clause counts as the place. A well called
/// "Sanctuary ember" must not swallow the "Sanctuary" room name.
fn place_already_named(place: &str, body: &str) -> bool {
    body == place
        || body
            .strip_prefix(place)
            .is_some_and(|rest| rest.starts_with(" · "))
}

/// Slab news when nothing is within arm's reach: the nearest well's mood leads,
/// and the teaching/standing clause hushes with H like the rest of the guidance.
#[cfg(test)]
fn climate_slab_fallback(
    mood: Option<String>,
    slab: Option<&str>,
    last_line: &str,
    guidance_hidden: bool,
) -> String {
    let clause = if guidance_hidden { None } else { slab };
    match (mood, clause) {
        (Some(mood), Some(slab)) => format!("{mood} · {slab}"),
        (Some(mood), None) => mood,
        // No well seeded in this room — keep the older teaching + clause shape.
        (None, Some(slab)) if !last_line.is_empty() => format!("{last_line} · {slab}"),
        (None, Some(slab)) => slab.to_string(),
        (None, None) if guidance_hidden => String::new(),
        (None, None) => last_line.to_string(),
    }
}

fn well_state_in_hour(nodes: &[ClimateNode], climate_id: u32) -> NodeState {
    nodes
        .iter()
        .find(|c| c.id == climate_id)
        .map(|c| c.state)
        .unwrap_or(NodeState::Idle)
}

#[cfg(test)]
fn well_state_caption(state: NodeState, shapes: bool) -> String {
    if shapes {
        format!("{} · {}", state.label(), well_state_token(state))
    } else {
        state.label().to_string()
    }
}

/// B3 colorblind tokens — nameable without hue alone (AGENT pack shapes).
fn well_state_token(state: NodeState) -> &'static str {
    match state {
        NodeState::Idle => "ring",
        NodeState::Glowing => "pip",
        NodeState::Tended => "notch",
        NodeState::Resting => "rest-bar",
        NodeState::Stressed => "crack",
    }
}

#[cfg(test)]
fn well_state_sentence(name: &str, state: NodeState, shapes: bool) -> String {
    format!("{name} is {}", well_state_caption(state, shapes))
}

/// CARD FLESH-WELL-SPEECH — dress already named on the FLESH climate looks.
/// Phrases the existing well words. Not a new state. Not a second slab row.
/// The "Threshold" dress is test vocabulary only; since HEARTWOOD-LOOK-1 the slab never names the room "Threshold".
#[cfg(test)]
fn well_place_dress(place_label: &str) -> &'static str {
    match place_label {
        "Heartwood" => "lamp hush",
        "Threshold" => "tend-seam · pipe-air",
        "Depths" => "teal Peace · wet-stone quiet",
        // Sanctuary, including the boot yard before a named land.
        _ => "warm-gold yard",
    }
}

#[cfg(test)]
fn place_color_well_caption(state: NodeState, shapes: bool, place_label: &str) -> String {
    format!(
        "{} · {}",
        well_state_caption(state, shapes),
        well_place_dress(place_label)
    )
}

#[cfg(test)]
fn well_state_sentence_in_place(
    name: &str,
    state: NodeState,
    shapes: bool,
    place_label: &str,
) -> String {
    format!(
        "{} · {}",
        well_state_sentence(name, state, shapes),
        well_place_dress(place_label)
    )
}

fn depths_restore_line(depths: Option<&DepthsPeaceTend>) -> Option<String> {
    depths
        .map(|session| session.last_line.trim())
        .filter(|line| !line.is_empty())
        .map(|line| line.to_string())
}

fn compose_climate_slab_line(
    well: Option<String>,
    wards: Option<String>,
    depths: Option<String>,
    threshold: Option<String>,
    fallback: String,
) -> String {
    match (well, wards) {
        (Some(well), Some(wards)) => format!("{well} · {wards}"),
        (Some(well), None) => well,
        (None, Some(wards)) => wards,
        (None, None) => depths.or(threshold).unwrap_or(fallback),
    }
}

/// The Threshold orb's face while the player is near it.
fn threshold_face_if_near(threshold: Option<&ThresholdShelfSession>) -> Option<NodeState> {
    threshold.filter(|session| session.near).map(|session| session.node.face())
}

/// HEARTWOOD-LOOK-1 — the Now card's plain line at the Threshold orb (was "Threshold node · Idle · Tend / Flow / Reserve / Mend").
/// One press tends it, so the line says the key, not "Hold"; a tended or tired orb reuses the wells' own words.
pub(crate) fn threshold_now(face: NodeState, key: &str) -> String {
    match face {
        NodeState::Idle | NodeState::Glowing => format!("{key} · Tend the glow"),
        NodeState::Tended | NodeState::Resting => "Tended · let it breathe".to_string(),
        NodeState::Stressed => "Tired · let it breathe".to_string(),
    }
}

fn wards_notice_if_near(wards: Option<&WardSession>) -> Option<String> {
    wards
        .filter(|session| session.near)
        .map(|_| WARDS_NOTICE.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// CARD INTERACT-PROMPT-1 — the Use key reads live from Settings, once per line.
    #[test]
    fn in_range_use_prompt_follows_key_use_once() {
        use shared::local_settings::{LocalSettings, PeaceKey};
        let mut inner = LocalSettings::default();
        let default_key = use_key_label(Some(&LocalSettingsState { inner: inner.clone(), dirty: false }));
        assert_eq!(default_key, "E");
        assert_eq!(use_key_label(None), inner.key_use.display_label());
        let cap = place_color_well_caption(NodeState::Glowing, true, "Heartwood");
        let line = in_range_use_line("North Well", &cap, NodeState::Glowing.hand_hint(), default_key);
        assert!(line.starts_with("[E] Use · North Well"));
        assert_eq!(line.matches("[E]").count(), 1);
        assert!(!line.contains("E tend"));
        inner.key_use = PeaceKey::F;
        let f_key = use_key_label(Some(&LocalSettingsState { inner, dirty: false }));
        assert_eq!(f_key, "F");
        for state in ALL_MOODS {
            let line = in_range_use_line("North Well", &cap, state.hand_hint(), f_key);
            assert_eq!(line.matches("[F]").count(), 1);
            assert!(!line.contains("[E]") && !line.contains("E tend"), "{line}");
        }
        // Guidance-hidden and out-of-range lines carry no key token.
        for state in ALL_MOODS {
            for place in ["Sanctuary", "Heartwood", "Depths"] {
                let quiet = well_state_sentence_in_place("North Well", state, true, place);
                assert!(!quiet.contains('[') && !quiet.contains(" Use"), "{quiet}");
            }
        }
    }
    use shared::climate_node::LivedHour;
    use shared::threshold_shelf::THRESHOLD_PEACE_VERBS;

    /// CARD HUD-ANCHOR-REGISTRY-2B — ClimateState position is the registry, Style is the coded literal.
    #[test]
    fn climate_state_style_byte_identical_to_coded_place() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_systems(Startup, spawn_climate_state_slab);
        app.update();
        let mut q = app
            .world_mut()
            .query_filtered::<&Node, With<ClimateStateRoot>>();
        let style = q.single(app.world()).unwrap().clone();
        let coded = Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(176.0),
            left: Val::Px(16.0),
            width: Val::Px(420.0),
            padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
            justify_content: JustifyContent::FlexStart,
            border: UiRect::all(Val::Px(1.0)),
            ..default()
        };
        assert_eq!(style, coded);
        assert_eq!(style.bottom, CLIMATE_STATE.bottom());
        assert_eq!(style.left, CLIMATE_STATE.left());
        assert_eq!(style.margin, UiRect::default());
        assert_eq!(style.width, Val::Px(CLIMATE_STATE.width));
    }

    const ALL_PLACES: [PlaceId; 3] = [PlaceId::Sanctuary, PlaceId::Heartwood, PlaceId::Depths];
    const ALL_MOODS: [NodeState; 5] = [
        NodeState::Glowing,
        NodeState::Tended,
        NodeState::Idle,
        NodeState::Resting,
        NodeState::Stressed,
    ];

    /// CARD WELL-GLOW-OWNER-1 — at pulse 0 `well_glow` is exactly the tip
    /// hour painter (place scale × mood, well_point_intensity / _range) for
    /// all three Places and every mood.
    #[test]
    fn well_glow_owner_pulse_zero_matches_hour_painter() {
        for place in ALL_PLACES {
            let scale = crate::climate_plane::well_glow_scale_for_place(place);
            for state in ALL_MOODS {
                let mood = state.glow_mul();
                let (emissive_mul, intensity, range) = well_glow(place, mood, 0.0);
                assert_eq!(emissive_mul, scale * mood, "{place:?} {state:?} emissive");
                assert_eq!(intensity, well_point_intensity(place, mood), "{place:?} {state:?}");
                assert_eq!(range, well_point_range(place, mood), "{place:?} {state:?}");
            }
        }
    }

    /// CARD WELL-GLOW-OWNER-1 — a full pulse flashes brighter and wider,
    /// by the named consts.
    #[test]
    fn well_glow_owner_pulse_one_is_brighter_and_wider() {
        assert_eq!(
            (WELL_PULSE_EMISSIVE, WELL_PULSE_INTENSITY, WELL_PULSE_RANGE),
            (6.2, 2800.0, 3.5)
        );
        for place in ALL_PLACES {
            for state in ALL_MOODS {
                let mood = state.glow_mul();
                let calm = well_glow(place, mood, 0.0);
                let flash = well_glow(place, mood, 1.0);
                assert!(flash.0 > calm.0, "{place:?} {state:?} emissive");
                assert!(flash.1 > calm.1, "{place:?} {state:?} intensity");
                assert!(flash.2 > calm.2, "{place:?} {state:?} range");
                assert!((flash.1 - calm.1 - WELL_PULSE_INTENSITY).abs() < 1e-3);
                assert!((flash.2 - calm.2 - WELL_PULSE_RANGE).abs() < 1e-5);
            }
        }
    }

    #[test]
    fn climate_slab_font_follows_text_scale() {
        assert_eq!(climate_slab_font_px(1.0), 14.0);
        assert!((climate_slab_font_px(1.35) - 18.9).abs() < 1e-4);
        assert!((climate_slab_font_px(0.85) - 11.9).abs() < 1e-4);
        assert_eq!(climate_slab_font_px(0.1), 11.0);
        assert_eq!(climate_slab_font_px(5.0), 70.0);
    }

    #[test]
    fn demo_nodes_map_to_three_wells() {
        let hour = LivedHour::new_demo();
        assert_eq!(hour.nodes.len(), 3);
        assert_eq!(hour.nodes[0].id, 1);
        assert_eq!(hour.nodes[1].id, 2);
        assert_eq!(hour.nodes[2].id, 3);
        assert_eq!(hour.nodes[2].state, NodeState::Idle);
    }

    #[test]
    fn stressed_is_dimmer_than_glow() {
        assert!(NodeState::Glowing.glow_mul() > NodeState::Tended.glow_mul());
        assert!(NodeState::Tended.glow_mul() > NodeState::Resting.glow_mul());
        assert!(NodeState::Resting.glow_mul() > NodeState::Stressed.glow_mul());
        assert!(NodeState::Stressed.glow_mul() > 0.0);
    }

    /// CARD FLESH-SANCTUARY-DRESS — Sanctuary well glow reads above the shared scale.
    /// State order holds: Glowing > Tended > Idle > Stressed. No new Place.
    #[test]
    fn flesh_sanctuary_well_glow_reads_above_shared_places() {
        let glow = NodeState::Glowing.glow_mul();
        let tended = NodeState::Tended.glow_mul();
        let idle = NodeState::Idle.glow_mul();
        let stressed = NodeState::Stressed.glow_mul();
        let sanctuary = PlaceId::Sanctuary;
        let heartwood = PlaceId::Heartwood;
        let depths = PlaceId::Depths;
        let s_scale = crate::climate_plane::well_glow_scale_for_place(sanctuary);
        let shared = crate::climate_plane::well_glow_scale_for_place(heartwood);
        assert!(s_scale > shared);
        assert_eq!(shared, crate::climate_plane::well_glow_scale_for_place(depths));
        assert!(s_scale * glow > s_scale * tended);
        assert!(s_scale * tended > s_scale * idle);
        assert!(s_scale * idle > s_scale * stressed);
        assert!(well_point_intensity(sanctuary, glow) > well_point_intensity(heartwood, glow));
        assert!(well_point_intensity(sanctuary, glow) > well_point_intensity(sanctuary, idle));
        assert!(well_point_intensity(sanctuary, idle) > well_point_intensity(sanctuary, stressed));
        assert!(well_point_range(sanctuary, glow) > well_point_range(depths, glow));
        assert!((well_point_intensity(heartwood, glow) - (80.0 + 420.0)).abs() < f32::EPSILON);
        assert!((well_point_range(depths, glow) - (3.0 + 4.0)).abs() < f32::EPSILON);
    }

    /// CARD FLESH-THRESHOLD-DRESS — shelf is Heartwood + near, not a PlaceId.
    /// Pipe-air fog is the climate look. This slab still names Threshold.
    /// Shared well glow keeps the tend-seam disk readable. No second HUD.
    #[test]
    fn flesh_threshold_dress_shelf_names_threshold_tend_seam_stays_readable() {
        use crate::climate_plane::{PlaceMood, PLACE_WELL_GLOW_SCALE, weather_bed_for};
        use shared::local_settings::WeatherFidelity;

        // HEARTWOOD-LOOK-1: the orb no longer renames the room.
        assert_eq!(place_clarity_label(PlaceId::Heartwood), "Heartwood");
        assert_eq!(place_clarity_label(PlaceId::Sanctuary), "Sanctuary");
        assert_eq!(place_clarity_label(PlaceId::Depths), "Depths");
        let line = place_clarity_line(
            "Threshold",
            well_state_sentence_in_place("North Well", NodeState::Glowing, true, "Threshold"),
        );
        assert_eq!(
            line,
            "Threshold · North Well is Glowing · pip · tend-seam · pipe-air"
        );
        assert!(line.contains("Glowing"));
        assert!(line.contains("tend-seam"));
        assert!(line.contains("pipe-air"));
        assert!(climate_slab_should_show(false, true, false, false, true));
        // Heartwood disk shares the greybox lamp. Fog carries the shelf, not a second glow.
        let heart = crate::climate_plane::well_glow_scale_for_place(PlaceId::Heartwood);
        assert_eq!(heart, PLACE_WELL_GLOW_SCALE);
        assert_eq!(
            heart,
            crate::climate_plane::well_glow_scale_for_place(PlaceId::Depths)
        );
        assert!(crate::climate_plane::well_glow_scale_for_place(PlaceId::Sanctuary) > heart);
        let glow = NodeState::Glowing.glow_mul();
        let idle = NodeState::Idle.glow_mul();
        assert!(glow > idle);
        assert!(heart * glow > heart * idle);
        assert!(
            (well_point_intensity(PlaceId::Heartwood, glow) - (80.0 + 420.0)).abs() < f32::EPSILON
        );
        assert!((well_point_range(PlaceId::Heartwood, glow) - (3.0 + 4.0)).abs() < f32::EPSILON);
        let pipe = weather_bed_for(Some(1), WeatherFidelity::Medium);
        let horizon = weather_bed_for(Some(4), WeatherFidelity::Medium);
        assert_eq!(pipe.mood, PlaceMood::ThresholdPipeAir);
        assert_eq!(horizon.mood, pipe.mood);
        assert_eq!(horizon.fog, pipe.fog);
        assert_eq!(horizon.sky, pipe.sky);
        let yard = weather_bed_for(Some(0), WeatherFidelity::Medium);
        let wood = weather_bed_for(Some(2), WeatherFidelity::Medium);
        let wet = weather_bed_for(Some(3), WeatherFidelity::Medium);
        assert_ne!(pipe.fog, yard.fog);
        assert_ne!(pipe.fog, wood.fog);
        assert_ne!(pipe.fog, wet.fog);
        // Tend disk stays in the clear band. Pipe-air closes before the open yard.
        assert!(pipe.fog_start >= 10.0);
        assert!(pipe.fog_end > pipe.fog_start);
        assert!(pipe.fog_end < yard.fog_end);
        assert!(pipe.fog_end > wet.fog_end);
        let mut session = ThresholdShelfSession::default();
        assert_eq!(threshold_face_if_near(Some(&session)), None);
        session.near = true;
        let speech = threshold_now(threshold_face_if_near(Some(&session)).expect("Threshold face"), "E");
        assert!(speech.contains("Tend"));
        let lower = speech.to_ascii_lowercase();
        assert!(!lower.contains("portal"));
        assert!(!lower.contains("market"));
    }

    /// HEARTWOOD-LOOK-1 T1 — near the orb the card reads plain words for each face, under the word and length budget, with none of the
    /// old terms; away from it there is no line. The shared speech (a log line only) keeps the four verbs.
    #[test]
    fn hwl1_t1_threshold_line_is_plain() {
        let mut session = ThresholdShelfSession::default();
        assert_eq!(threshold_face_if_near(Some(&session)), None);
        session.near = true;
        assert_eq!(threshold_face_if_near(Some(&session)), Some(NodeState::Idle));
        assert_eq!(threshold_now(NodeState::Idle, "E"), "E · Tend the glow");
        assert_eq!(threshold_now(NodeState::Glowing, "F"), "F · Tend the glow");
        assert_eq!(threshold_now(NodeState::Tended, "E"), "Tended · let it breathe");
        assert_eq!(threshold_now(NodeState::Resting, "E"), "Tended · let it breathe");
        assert_eq!(threshold_now(NodeState::Stressed, "E"), "Tired · let it breathe");
        for face in [NodeState::Idle, NodeState::Tended, NodeState::Stressed] {
            let line = threshold_now(face, "E");
            assert!(line.split_whitespace().filter(|w| *w != "·").count() <= 6 && line.chars().count() <= 44, "{line}");
            for jargon in ["Threshold", "node", "Flow", "Reserve", "Mend", "Idle"] { assert!(!line.contains(jargon), "{line}"); }
        }
        assert!(THRESHOLD_PEACE_VERBS.iter().all(|verb| session.node.speech().contains(verb)));
    }

    #[test]
    fn each_well_mood_keeps_its_word_and_distinct_shape() {
        let moods = [
            (NodeState::Idle, "Idle", "ring"),
            (NodeState::Glowing, "Glowing", "pip"),
            (NodeState::Tended, "Tended", "notch"),
            (NodeState::Resting, "Resting", "rest-bar"),
            (NodeState::Stressed, "Stressed", "crack"),
        ];
        for (state, label, token) in moods {
            assert_eq!(well_state_caption(state, true), format!("{label} · {token}"));
            assert_eq!(well_state_caption(state, false), label);
        }

        let mut tokens: Vec<_> = moods
            .iter()
            .map(|(state, _, _)| well_state_token(*state))
            .collect();
        tokens.sort_unstable();
        tokens.dedup();
        assert_eq!(tokens.len(), moods.len());
    }

    #[test]
    fn hidden_guidance_keeps_each_well_state_sentence_visible() {
        for (state, label, token) in [
            (NodeState::Idle, "Idle", "ring"),
            (NodeState::Glowing, "Glowing", "pip"),
            (NodeState::Tended, "Tended", "notch"),
            (NodeState::Resting, "Resting", "rest-bar"),
            (NodeState::Stressed, "Stressed", "crack"),
        ] {
            assert!(climate_slab_should_show(true, false, false, false, true));
            assert_eq!(
                well_state_sentence("North Well", state, true),
                format!("North Well is {label} · {token}")
            );
            // B2 captions stay when colorblind_wells is off (shapes gated).
            assert_eq!(
                well_state_sentence("North Well", state, false),
                format!("North Well is {label}")
            );
        }
        assert_eq!(
            well_state_sentence("Sanctuary ember", NodeState::Glowing, true),
            "Sanctuary ember is Glowing · pip"
        );
    }

    #[test]
    fn hidden_guidance_keeps_threshold_place_readable() {
        // H-2026-09-10-1: Threshold room name/speech survives H on this slab.
        assert!(climate_slab_should_show(false, true, false, false, true));
        assert!(climate_slab_should_show(false, true, false, false, false));
    }

    #[test]
    fn place_clarity_prefixes_well_mood_when_h_hid() {
        let line = place_clarity_line(
            "Sanctuary",
            well_state_sentence_in_place("North Well", NodeState::Idle, true, "Sanctuary"),
        );
        assert_eq!(
            line,
            "Sanctuary · North Well is Idle · ring · warm-gold yard"
        );
        assert!(line.contains("Idle"));
        assert!(line.contains("warm-gold yard"));
        let heart = place_clarity_label(PlaceId::Heartwood);
        assert_eq!(heart, "Heartwood");
        assert_eq!(place_clarity_label(PlaceId::Depths), "Depths");
    }

    #[test]
    fn a_well_named_after_the_room_keeps_the_room_name() {
        // H-2026-09-10-2: "Sanctuary ember" is not the "Sanctuary" clause.
        let line = place_clarity_line(
            "Sanctuary",
            well_state_sentence("Sanctuary ember", NodeState::Glowing, true),
        );
        assert_eq!(line, "Sanctuary · Sanctuary ember is Glowing · pip");
        // Place dress does not let the well name swallow the room.
        assert_eq!(
            place_clarity_line(
                "Sanctuary",
                well_state_sentence_in_place(
                    "Sanctuary ember",
                    NodeState::Glowing,
                    true,
                    "Sanctuary",
                ),
            ),
            "Sanctuary · Sanctuary ember is Glowing · pip · warm-gold yard"
        );
        // A real leading place clause still de-duplicates.
        assert_eq!(
            place_clarity_line("Sanctuary", "Sanctuary · the yard holds peace".into()),
            "Sanctuary · the yard holds peace"
        );
        assert_eq!(
            place_clarity_line("Sanctuary", "Sanctuary".into()),
            "Sanctuary"
        );
        assert_eq!(place_clarity_line("Depths", "  ".into()), "Depths");
    }

    #[test]
    fn out_of_reach_still_reads_place_and_mood() {
        // H-2026-09-10-2: was blank of mood until the body stood on the well.
        let hour = LivedHour::new_demo();
        let mood = well_state_sentence_in_place(
            "North Well",
            well_state_in_hour(&hour.nodes, 3),
            true,
            "Sanctuary",
        );
        let body = compose_climate_slab_line(
            None,
            None,
            None,
            None,
            climate_slab_fallback(
                Some(mood.clone()),
                Some("the yard holds peace"),
                "walk to a glow",
                false,
            ),
        );
        let line = place_clarity_line("Sanctuary", body);
        assert_eq!(
            line,
            "Sanctuary · North Well is Idle · ring · warm-gold yard · the yard holds peace"
        );
        assert!(
            !line.contains("walk to a glow"),
            "mood replaces the stand-in"
        );
    }

    #[test]
    fn hidden_guidance_leaves_place_and_mood_alone_on_the_slab() {
        let mood = well_state_sentence_in_place("North Well", NodeState::Idle, true, "Sanctuary");
        let body = compose_climate_slab_line(
            None,
            None,
            None,
            None,
            climate_slab_fallback(
                Some(mood),
                Some("the yard holds peace"),
                "walk to a glow",
                true,
            ),
        );
        assert_eq!(
            place_clarity_line("Sanctuary", body),
            "Sanctuary · North Well is Idle · ring · warm-gold yard"
        );
    }

    #[test]
    fn every_mood_reads_out_of_reach_in_every_place() {
        for place in [PlaceId::Sanctuary, PlaceId::Heartwood, PlaceId::Depths] {
            {
                let label = place_clarity_label(place);
                for state in [
                    NodeState::Idle,
                    NodeState::Glowing,
                    NodeState::Tended,
                    NodeState::Resting,
                    NodeState::Stressed,
                ] {
                    let fallback = climate_slab_fallback(
                        Some(well_state_sentence_in_place("North Well", state, true, label)),
                        None,
                        "",
                        true,
                    );
                    let line = place_clarity_line(label, fallback);
                    assert!(line.starts_with(label), "{line} must name the place");
                    assert!(line.contains(state.label()), "{line} must name the mood");
                    assert!(
                        line.contains(well_state_token(state)),
                        "{line} must carry the mood token"
                    );
                    assert!(
                        line.contains(well_place_dress(label)),
                        "{line} must speak the place dress"
                    );
                }
            }
        }
    }

    #[test]
    fn no_well_in_the_room_keeps_the_older_teaching_shape() {
        assert_eq!(
            climate_slab_fallback(None, Some("the yard holds peace"), "walk to a glow", false),
            "walk to a glow · the yard holds peace"
        );
        assert_eq!(
            climate_slab_fallback(None, Some("the yard holds peace"), "", false),
            "the yard holds peace"
        );
        assert_eq!(
            climate_slab_fallback(None, None, "walk to a glow", false),
            "walk to a glow"
        );
        // H hushes the teaching stand-in; the place alone still paints the slab.
        assert_eq!(
            climate_slab_fallback(None, None, "walk to a glow", true),
            ""
        );
        assert_eq!(
            place_clarity_line("Sanctuary", climate_slab_fallback(None, None, "", true)),
            "Sanctuary"
        );
    }

    #[test]
    fn near_speech_still_outranks_the_out_of_reach_mood() {
        let mood = well_state_sentence("North Well", NodeState::Idle, true);
        let fallback = climate_slab_fallback(Some(mood), None, "", false);
        assert_eq!(
            compose_climate_slab_line(
                None,
                Some(WARDS_NOTICE.to_string()),
                None,
                None,
                fallback.clone(),
            ),
            WARDS_NOTICE
        );
        assert_eq!(
            compose_climate_slab_line(
                None,
                None,
                Some("Depths Peace · restored".into()),
                None,
                fallback,
            ),
            "Depths Peace · restored"
        );
    }

    #[test]
    fn hour_lookup_falls_back_to_idle_for_an_unseeded_well() {
        let hour = LivedHour::new_demo();
        assert_eq!(well_state_in_hour(&hour.nodes, 1), NodeState::Glowing);
        assert_eq!(well_state_in_hour(&hour.nodes, 3), NodeState::Idle);
        assert_eq!(well_state_in_hour(&hour.nodes, 99), NodeState::Idle);
        assert_eq!(well_state_in_hour(&[], 1), NodeState::Idle);
    }

    #[test]
    fn dismissed_session_guidance_hides_climate_hints() {
        assert!(climate_caption_guidance_hidden(false, true));
        assert!(climate_caption_guidance_hidden(true, false));
        assert!(!climate_caption_guidance_hidden(false, false));
    }

    #[test]
    fn wards_use_the_existing_slab_even_when_guidance_is_hidden() {
        let mut wards = WardSession::default();
        wards.near = true;
        assert!(climate_slab_should_show(false, false, true, false, true));
        assert_eq!(
            wards_notice_if_near(Some(&wards)).as_deref(),
            Some(WARDS_NOTICE)
        );
    }
    #[test]
    fn well_stays_ahead_of_wards_when_both_are_near() {
        let well = well_state_sentence("Sanctuary ember", NodeState::Glowing, true);
        let line = compose_climate_slab_line(
            Some(well.clone()),
            Some(WARDS_NOTICE.to_string()),
            None,
            None,
            "fallback".into(),
        );
        assert!(line.starts_with(&well), "well sentence must remain first");
        assert!(line.contains(WARDS_NOTICE), "Wards notice stays on the same slab");
        assert_eq!(line, format!("{well} · {WARDS_NOTICE}"));
        assert_eq!(
            compose_climate_slab_line(Some(well.clone()), None, None, None, "fallback".into()),
            well
        );
        assert_eq!(
            compose_climate_slab_line(None, Some(WARDS_NOTICE.to_string()), None, None, "fallback".into()),
            WARDS_NOTICE
        );
    }

    #[test]
    fn depths_restore_line_shows_on_existing_slab() {
        let mut tend = DepthsPeaceTend::default();
        assert_eq!(depths_restore_line(Some(&tend)), None);
        // Place clarity: slab stays up with the place name even with no near speech.
        assert!(climate_slab_should_show(false, false, false, false, true));
        tend.last_line = "Depths Peace · restored".into();
        assert_eq!(
            depths_restore_line(Some(&tend)).as_deref(),
            Some("Depths Peace · restored")
        );
        assert!(climate_slab_should_show(false, false, false, true, true));
        assert_eq!(
            compose_climate_slab_line(
                None,
                None,
                Some("Depths Peace · restored".into()),
                None,
                "fallback".into(),
            ),
            "Depths Peace · restored"
        );
    }

    #[test]
    fn week_feel_reuses_well_glow_breath() {
        assert!((tick_well_glow_breath(1.0, 1.0) - 0.45).abs() < 1e-6);
        let peak = well_glow_pulse(1.0);
        assert!((peak.a - 0.40).abs() < 1e-6);
        assert!((peak.r - 0.20).abs() < 1e-6);
        // Peace rest alpha stays 0.42; lift matches the skirmish well.
        assert!(((0.42 + peak.a) - 0.82).abs() < 1e-6);
    }

    #[test]
    fn week_feel_breathes_on_take_tend_week() {
        let mut g = WeekFeelGlow::default();
        g.note_bind(1, 1, "walk to a glow");
        assert_eq!(g.glow, 0.0, "prime is not a breath");

        g.note_bind(1, 1, "tended node 1");
        assert_eq!(g.glow, 1.0, "Take");
        g.glow = tick_well_glow_breath(g.glow, 1.0);
        assert!((g.glow - 0.45).abs() < 1e-5);

        g.glow = 0.0;
        g.note_bind(1, 2, "tended node 1");
        assert_eq!(g.glow, 1.0, "Tend");

        g.glow = 0.0;
        g.note_bind(2, 2, "tended node 1");
        assert_eq!(g.glow, 1.0, "week");

        g.glow = 0.0;
        g.note_bind(2, 2, "tended node 1");
        assert_eq!(g.glow, 0.0, "idle");
    }

    #[test]
    fn take_tend_week_do_not_need_tons_to_breathe() {
        assert!(!week_feel_should_breathe(
            1, 0, 1, 0, "tended node 1", "", false
        ));
        assert!(week_feel_should_breathe(
            1, 1, 1, 1, "tended node 1", "walk to a glow", true
        ));
        assert!(week_feel_should_breathe(
            1, 1, 2, 1, "walk to a glow", "walk to a glow", true
        ));
        assert!(week_feel_should_breathe(
            2, 1, 1, 1, "this week · 0 tons · 0 restored", "walk to a glow", true
        ));
        assert!(!week_feel_should_breathe(
            1, 1, 1, 1, "walk to a glow", "walk to a glow", true
        ));
        assert!(take_line_fired("tended node 3", "walk to a glow"));
        assert!(!take_line_fired("walk to a glow", "walk to a glow"));
    }

    /// CARD L1 SANCTUARY-WANT — prove-line: People + Want on the Sanctuary slab.
    #[test]
    fn first_minutes_sanctuary_speaks_people_and_want() {
        let mood = well_state_sentence("North Well", NodeState::Idle, true);
        let line = speak_first_minutes_people_want(
            "Sanctuary",
            PlaceId::Sanctuary,
            mood,
            true,
            false,
        );
        assert!(line.contains("Sanctuary"));
        assert!(line.contains(SANCTUARY_PEOPLE));
        assert!(line.contains(SANCTUARY_WANT));
        assert!(line.contains("Human"));
        assert!(line.contains("the yard needs tending or the well goes quiet"));
        assert_eq!(
            first_minutes_people_want_line(),
            "Human · the yard needs tending or the well goes quiet"
        );
        // CARD L6 — Heartwood first minutes speak Heartwood Want, not Sanctuary well.
        let heart = speak_first_minutes_people_want(
            "Heartwood",
            PlaceId::Heartwood,
            well_state_sentence("North Well", NodeState::Idle, true),
            true,
            false,
        );
        assert!(!heart.contains(SANCTUARY_WANT));
        assert!(heart.contains(HEARTWOOD_WANT));
        assert!(!heart.contains("the well goes quiet"));
    }

    /// CARD L1 SANCTUARY-WANT — H hush drops People+Want; Place · mood stay.
    #[test]
    fn h_hush_drops_people_want_keeps_place_mood() {
        let mood = well_state_sentence_in_place("North Well", NodeState::Idle, true, "Sanctuary");
        let spoken = speak_first_minutes_people_want(
            "Sanctuary",
            PlaceId::Sanctuary,
            mood.clone(),
            true,
            false,
        );
        let hushed = speak_first_minutes_people_want(
            "Sanctuary",
            PlaceId::Sanctuary,
            mood,
            true,
            true,
        );
        assert!(spoken.contains(SANCTUARY_WANT));
        assert!(!hushed.contains(SANCTUARY_WANT));
        assert!(!hushed.contains("the yard needs tending or the well goes quiet"));
        assert_eq!(
            hushed,
            "Sanctuary · North Well is Idle · ring · warm-gold yard"
        );
        assert!(hushed.contains("Sanctuary"));
        assert!(hushed.contains("Idle"));
        assert!(hushed.contains("warm-gold yard"));
    }

    /// Comfort Low is mesh LOD — this Want is slab text, readable at every preset.
    #[test]
    fn comfort_low_keeps_people_want_readable() {
        use shared::local_settings::GraphicsPreset;
        let spoken = speak_first_minutes_people_want(
            "Sanctuary",
            PlaceId::Sanctuary,
            well_state_sentence("North Well", NodeState::Idle, true),
            true,
            false,
        );
        assert!(spoken.contains("Human"));
        assert!(spoken.contains("the yard needs tending or the well goes quiet"));
        assert!(spoken.contains("Sanctuary"));
        for _preset in GraphicsPreset::ALL {
            assert_eq!(
                speak_first_minutes_people_want(
                    "Sanctuary",
                    PlaceId::Sanctuary,
                    well_state_sentence("North Well", NodeState::Idle, true),
                    true,
                    false,
                ),
                spoken
            );
        }
        assert_eq!(GraphicsPreset::ALL.len(), 5);
        assert!(GraphicsPreset::ALL.contains(&GraphicsPreset::Low));
        assert!(GraphicsPreset::ALL.contains(&GraphicsPreset::Medium));
        assert!(GraphicsPreset::ALL.contains(&GraphicsPreset::High));
        assert_eq!(GraphicsPreset::Low.label(), "Low");
        assert_eq!(GraphicsPreset::Medium.label(), "Medium");
        assert_eq!(GraphicsPreset::High.label(), "High");
    }

    /// CARD L6 — Depths first minutes speak restore-not-Take, not Sanctuary well.
    #[test]
    fn first_minutes_depths_speaks_restore_not_take() {
        let line = speak_first_minutes_people_want(
            "Depths",
            PlaceId::Depths,
            well_state_sentence("North Well", NodeState::Idle, true),
            true,
            false,
        );
        assert!(line.contains(DEPTHS_WANT));
        assert!(line.contains("restored"));
        assert!(!line.contains("Take"));
        assert!(!line.contains(SANCTUARY_WANT));
    }

    /// Whole slab token. Hyphenated dress stays one word: `pip` is not `pipe` or `pipe-air`.
    fn slab_has_whole_token(line: &str, token: &str) -> bool {
        line.split(|c: char| c.is_whitespace() || c == '·')
            .any(|part| part == token)
    }

    /// CARD FLESH-WELL-SPEECH — existing well words stay; Place dress phrases them.
    /// Threshold is still Heartwood + near. No new state verb. No second HUD.
    /// Peak memory is not a new caption on this slab.
    #[test]
    fn flesh_well_speech_place_colors_existing_captions() {
        assert!(!slab_has_whole_token("pipe", "pip"));
        assert!(!slab_has_whole_token("pipe-air", "pip"));
        assert!(slab_has_whole_token("pip", "pip"));
        assert!(slab_has_whole_token(
            "Glowing · pip · tend-seam · pipe-air",
            "pip"
        ));
        assert!(!slab_has_whole_token(
            "Glowing · tend-seam · pipe-air",
            "pip"
        ));
        let states = [
            (NodeState::Idle, "Idle", "ring"),
            (NodeState::Glowing, "Glowing", "pip"),
            (NodeState::Tended, "Tended", "notch"),
            (NodeState::Resting, "Resting", "rest-bar"),
            (NodeState::Stressed, "Stressed", "crack"),
        ];
        let places = [
            (PlaceId::Sanctuary, false, "Sanctuary", "warm-gold yard"),
            (PlaceId::Heartwood, false, "Heartwood", "lamp hush"),
            (PlaceId::Heartwood, true, "Threshold", "tend-seam · pipe-air"),
            (PlaceId::Depths, false, "Depths", "teal Peace · wet-stone quiet"),
        ];
        for (place_id, near, label, dress) in places {
            // HEARTWOOD-LOOK-1: the slab says "Heartwood" at the orb; the Threshold row keeps only the test dress vocabulary.
            assert_eq!(place_clarity_label(place_id), if near { "Heartwood" } else { label });
            assert_eq!(well_place_dress(label), dress);
            for (state, word, token) in states {
                let bare = well_state_caption(state, true);
                assert_eq!(bare, format!("{word} · {token}"));
                let colored = place_color_well_caption(state, true, label);
                assert_eq!(colored, format!("{bare} · {dress}"));
                assert!(colored.starts_with(word));
                assert!(
                    slab_has_whole_token(&colored, token),
                    "{colored} must carry {token} as its own word"
                );
                let plain = place_color_well_caption(state, false, label);
                assert_eq!(plain, format!("{word} · {dress}"));
                assert!(
                    !slab_has_whole_token(&plain, token),
                    "{plain} must not count dress letters as {token}"
                );
                let sentence = well_state_sentence_in_place("North Well", state, true, label);
                assert_eq!(sentence, format!("North Well is {colored}"));
                let line = place_clarity_line(label, sentence);
                assert!(line.starts_with(label));
                assert!(line.contains(word));
                assert!(line.contains(dress));
                assert!(!line.contains("week was the bill"));
                let lower = line.to_ascii_lowercase();
                assert!(!lower.contains("online"));
                assert!(!lower.contains("portal"));
                assert!(!lower.contains("market"));
                // In-range slab still one line: name · colored words · existing hint.
                let in_range = format!(
                    "North Well · {} · {}",
                    place_color_well_caption(state, true, label),
                    state.hand_hint()
                );
                assert!(in_range.contains(word));
                assert!(in_range.contains(dress));
                assert!(!in_range.contains('\n'));
            }
        }
        assert_ne!(well_place_dress("Threshold"), well_place_dress(place_clarity_label(PlaceId::Heartwood)));
        assert_eq!(
            place_clarity_line(
                "Sanctuary",
                well_state_sentence_in_place("North Well", NodeState::Idle, true, "Sanctuary"),
            ),
            "Sanctuary · North Well is Idle · ring · warm-gold yard"
        );
        assert_eq!(
            place_clarity_line(
                "Heartwood",
                well_state_sentence_in_place("North Well", NodeState::Tended, false, "Heartwood"),
            ),
            "Heartwood · North Well is Tended · lamp hush"
        );
        assert_eq!(
            place_clarity_line(
                "Depths",
                well_state_sentence_in_place("North Well", NodeState::Resting, true, "Depths"),
            ),
            "Depths · North Well is Resting · rest-bar · teal Peace · wet-stone quiet"
        );
    }

    /// CARD OPT-REDUCED-MOTION-PULSE — reduced motion (and Comfort Low, which
    /// sets that flag) holds the slab breath at rest. Place dress words still
    /// name Idle / Glowing / Tended / Resting / Stressed. One slab.
    #[test]
    fn reduced_motion_caps_well_pulse_place_words_still_speak() {
        use shared::local_settings::{GraphicsPreset, LocalSettings};

        let full = well_slab_pulse(1.0, false);
        let quiet = well_slab_pulse(1.0, true);
        let rest = well_glow_pulse(0.0);
        assert!((full.a - 0.40).abs() < 1e-6, "full breath still lifts the rim");
        assert!(full.r > quiet.r && full.a > quiet.a);
        assert_eq!(quiet, rest, "reduced motion holds the slab at rest");
        assert!(quiet.a <= REDUCED_MOTION_WELL_PULSE_CAP * 0.40 + 1e-6);
        assert_eq!(well_slab_pulse(1.0, true), well_slab_pulse(0.4, true));
        // A glow already under the cap is unchanged when motion is allowed.
        assert_eq!(well_slab_pulse(0.0, false), rest);

        let mut low = LocalSettings::peace_defaults();
        assert!(!low.reduced_motion);
        low.set_graphics_preset(GraphicsPreset::Low);
        assert!(low.reduced_motion, "Comfort Low is reduced motion");
        assert_eq!(well_slab_pulse(1.0, low.reduced_motion), quiet);

        let mut toggled = LocalSettings::peace_defaults();
        toggled.toggle_reduced_motion();
        assert!(toggled.reduced_motion);
        assert_eq!(well_slab_pulse(1.0, toggled.reduced_motion), quiet);

        let mut mid = LocalSettings::peace_defaults();
        mid.set_graphics_preset(GraphicsPreset::Medium);
        assert!(!mid.reduced_motion);
        assert_eq!(well_slab_pulse(1.0, mid.reduced_motion), full);

        let words = [
            (NodeState::Idle, "Idle", "ring"),
            (NodeState::Glowing, "Glowing", "pip"),
            (NodeState::Tended, "Tended", "notch"),
            (NodeState::Resting, "Resting", "rest-bar"),
            (NodeState::Stressed, "Stressed", "crack"),
        ];
        let dresses = [
            ("Sanctuary", "warm-gold yard"),
            ("Heartwood", "lamp hush"),
            ("Threshold", "tend-seam · pipe-air"),
            ("Depths", "teal Peace · wet-stone quiet"),
        ];
        for (state, word, token) in words {
            for (place, dress) in dresses {
                let colored = place_color_well_caption(state, true, place);
                assert!(colored.starts_with(word), "{colored}");
                assert!(colored.contains(dress), "{colored}");
                assert!(slab_has_whole_token(&colored, token), "{colored}");
                let line = place_clarity_line(
                    place,
                    well_state_sentence_in_place("North Well", state, true, place),
                );
                assert!(line.contains(word));
                assert!(line.contains(dress));
                assert!(!line.contains('\n'));
            }
        }
        assert_eq!(GraphicsPreset::ALL.len(), 5);
        assert_eq!(GraphicsPreset::Low.label(), "Low");
        assert_eq!(GraphicsPreset::Medium.label(), "Medium");
        assert_eq!(GraphicsPreset::High.label(), "High");
        assert!(!GraphicsPreset::Low.label().contains("Ultra"));
        assert!(!GraphicsPreset::Medium.label().contains("Ultra"));
        assert!(!GraphicsPreset::High.label().contains("Ultra"));
    }

    /// CARD VP-HUD-GOLD-1 — rgb channels of one colour (srgb space).
    fn hud_gold_rgb(c: Color) -> (f32, f32, f32, f32) {
        let s = c.to_srgba();
        (s.red, s.green, s.blue, s.alpha)
    }

    fn hud_gold_assert_rgb(c: Color, want: Color, alpha: f32, what: &str) {
        let (r, g, b, a) = hud_gold_rgb(c);
        let (wr, wg, wb, _) = hud_gold_rgb(want);
        assert!((r - wr).abs() < 1e-6, "{what} red {r} vs {wr}");
        assert!((g - wg).abs() < 1e-6, "{what} green {g} vs {wg}");
        assert!((b - wb).abs() < 1e-6, "{what} blue {b} vs {wb}");
        assert!((a - alpha).abs() < 1e-6, "{what} alpha {a} vs {alpha}");
    }

    fn hud_gold_not_green(c: Color, what: &str) {
        let (r, g, b, _) = hud_gold_rgb(c);
        assert!(!(g > r && g > b), "{what} reads green: {r} {g} {b}");
    }

    /// Spawn the climate chip and run its sync once (Peace defaults, no disk
    /// settings). `week_glow` feeds the same breath the Take · Tend bind fires.
    fn hud_gold_climate_app(reduced_motion: bool, week_glow: f32) -> App {
        use shared::local_settings::LocalSettings;
        let mut inner = LocalSettings::peace_defaults();
        inner.reduced_motion = reduced_motion;
        let (bind, travel) = { let _env = crate::test_env::lock(); (LivedHourBind::default(), HexTravelState::default()) };
        let mut app = App::new();
        app.add_plugins(bevy::MinimalPlugins)
            .insert_resource(NearbyMercyNode::default())
            .insert_resource(bind)
            .insert_resource(travel)
            .insert_resource(WeekFeelGlow {
                glow: week_glow,
                ..default()
            })
            .insert_resource(WardsNoticeGlow::default())
            .insert_resource(LocalColorblindWells::default())
            .insert_resource(LocalSettingsState { inner, dirty: false })
            .add_systems(Startup, spawn_climate_state_slab)
            .add_systems(Update, update_climate_state_slab);
        app.update();
        app
    }

    fn hud_gold_climate_colors(app: &mut App) -> (Color, Color, Color) {
        let mut q = app
            .world_mut()
            .query_filtered::<(&BorderColor, &BackgroundColor), With<ClimateStateRoot>>();
        let (border, bg) = q.single(app.world()).unwrap();
        let (border, bg) = (({
            assert_eq!(border.top, border.right, "border edges");
            assert_eq!(border.top, border.bottom, "border edges");
            assert_eq!(border.top, border.left, "border edges");
            border.top
        }), bg.0);
        let mut t = app
            .world_mut()
            .query_filtered::<&TextColor, With<ClimateStateText>>();
        let text = t.single(app.world()).unwrap().0;
        (border, bg, text)
    }

    /// CARD VP-HUD-GOLD-1 — at glow 0 the climate chip rests on the title
    /// palette: gold rim (alpha 1.0, VP-RIM-POLISH-1), opaque plate fill (alpha 1.0), cream text.
    #[test]
    fn hud_gold_climate_chip_rest_is_title_palette() {
        let mut app = hud_gold_climate_app(false, 0.0);
        let (border, bg, text) = hud_gold_climate_colors(&mut app);
        hud_gold_assert_rgb(border, TITLE_BORDER, 1.0, "chip border");
        hud_gold_assert_rgb(bg, TITLE_PLATE_BG, 1.0, "chip fill");
        hud_gold_assert_rgb(text, TITLE_TEXT_PRIMARY, 1.0, "chip text");
    }

    /// CARD VP-HUD-GOLD-1 — spawn colours carry the palette; no base colour
    /// on the chip reads green (green above both red and blue).
    #[test]
    fn hud_gold_climate_chip_base_colours_not_green() {
        let mut app = App::new();
        app.add_plugins(bevy::MinimalPlugins)
            .add_systems(Startup, spawn_climate_state_slab);
        app.update();
        let (border, bg, text) = hud_gold_climate_colors(&mut app);
        hud_gold_assert_rgb(border, TITLE_BORDER, 1.0, "chip spawn border");
        hud_gold_assert_rgb(bg, TITLE_PLATE_BG, 1.0, "chip spawn fill");
        hud_gold_assert_rgb(text, TITLE_TEXT_PRIMARY, 1.0, "chip spawn text");
        for (c, what) in [(border, "border"), (bg, "fill"), (text, "text")] {
            hud_gold_not_green(c, what);
        }
    }

    /// CARD VP-HUD-GOLD-1 — reduced motion with a full breath pending holds
    /// the chip at the gold rest base; without it the pulse still adds on top.
    #[test]
    fn hud_gold_climate_chip_reduced_motion_holds_gold_rest() {
        let mut app = hud_gold_climate_app(true, 1.0);
        let (border, bg, _) = hud_gold_climate_colors(&mut app);
        hud_gold_assert_rgb(border, TITLE_BORDER, 1.0, "reduced border");
        hud_gold_assert_rgb(bg, TITLE_PLATE_BG, 1.0, "reduced fill");

        let mut app = hud_gold_climate_app(false, 1.0);
        let (border, _, _) = hud_gold_climate_colors(&mut app);
        let p = well_slab_pulse(1.0, false);
        let rest = TITLE_BORDER.to_srgba();
        let (r, g, b, a) = hud_gold_rgb(border);
        assert!((r - (rest.red + p.r).min(1.0)).abs() < 1e-6);
        assert!((g - (rest.green + p.g).min(1.0)).abs() < 1e-6);
        assert!((b - (rest.blue + p.b).min(1.0)).abs() < 1e-6);
        assert_eq!(a, 1.0, "rim alpha stays 1.0 under the pulse");
        hud_gold_not_green(border, "lifted chip border");
    }

    /// CARD VP-RIM-POLISH-1 — the rim pulse lives in rgb: at a full breath the
    /// chip rim rgb differs from the gold rest, and rim alpha stays 1.0.
    #[test]
    fn rim_polish_climate_chip_peak_rim_rgb_differs_from_rest() {
        let mut app = hud_gold_climate_app(false, 0.0);
        let (rest, _, _) = hud_gold_climate_colors(&mut app);
        let mut app = hud_gold_climate_app(false, 1.0);
        let (peak, _, _) = hud_gold_climate_colors(&mut app);
        let (rr, rg, rb, ra) = hud_gold_rgb(rest);
        let (pr, pg, pb, pa) = hud_gold_rgb(peak);
        assert!(
            (pr - rr).abs() + (pg - rg).abs() + (pb - rb).abs() > 1e-3,
            "peak rim rgb must differ from rest: rest=({rr},{rg},{rb}) peak=({pr},{pg},{pb})"
        );
        assert!(pr <= 1.0 && pg <= 1.0 && pb <= 1.0, "rim rgb capped at 1.0");
        assert_eq!(ra, 1.0, "rest rim alpha");
        assert_eq!(pa, 1.0, "peak rim alpha");
    }

    /// CARD VP-HUD-GOLD-1 (amended) — the climate chip fill is opaque: alpha
    /// is exactly 1.0 at spawn and after a pulse sync (rest, breath, reduced motion).
    #[test]
    fn hud_gold_climate_chip_fill_alpha_is_opaque() {
        let mut app = App::new();
        app.add_plugins(bevy::MinimalPlugins)
            .add_systems(Startup, spawn_climate_state_slab);
        app.update();
        let (_, bg, _) = hud_gold_climate_colors(&mut app);
        assert_eq!(bg.to_srgba().alpha, 1.0, "spawn fill alpha");
        for (reduced, glow) in [(false, 0.0), (false, 0.5), (false, 1.0), (true, 1.0)] {
            let mut app = hud_gold_climate_app(reduced, glow);
            let (_, bg, _) = hud_gold_climate_colors(&mut app);
            assert_eq!(
                bg.to_srgba().alpha,
                1.0,
                "synced fill alpha (reduced {reduced}, glow {glow})"
            );
        }
    }

    /// CARD DANGER-READ-1 — 3 places x 4 tiers, place and tier name only.
    #[test]
    fn entry_danger_line_pins_place_and_tier_only() {
        use crate::difficulty::TIERS;
        let places = [PlaceId::Sanctuary, PlaceId::Heartwood, PlaceId::Depths];
        let got: Vec<String> = places
            .iter()
            .flat_map(|&p| TIERS.map(|t| entry_danger_line(p, t)))
            .collect();
        assert_eq!(
            got,
            [
                "Sanctuary · Sheltered",
                "Sanctuary · Steady",
                "Sanctuary · Sworn",
                "Sanctuary · Unbroken",
                "Heartwood · Sheltered",
                "Heartwood · Steady",
                "Heartwood · Sworn",
                "Heartwood · Unbroken",
                "Depths · Sheltered",
                "Depths · Steady",
                "Depths · Sworn",
                "Depths · Unbroken",
            ]
        );
        for line in &got {
            let low = line.to_lowercase();
            for w in [
                "gold",
                "market",
                "xp",
                "band",
                "contested",
                "wellsworn",
                "oath",
                "threshold",
            ] {
                assert!(!low.contains(w), "{line} says {w}");
            }
            assert!(!line.chars().any(|c| c.is_ascii_digit()), "{line}");
            assert_eq!(line.matches(" · ").count(), 1, "{line}");
        }
    }

    /// DANGER-READ-SHOW-1 — entry into a different place is due, boot entry included.
    #[test]
    fn danger_line_due_on_entry_to_a_different_place() {
        for p in [PlaceId::Sanctuary, PlaceId::Heartwood, PlaceId::Depths] {
            assert!(danger_line_due(None, p));
        }
        assert!(danger_line_due(Some(PlaceId::Heartwood), PlaceId::Depths));
        assert!(danger_line_due(Some(PlaceId::Depths), PlaceId::Heartwood));
    }

    /// DANGER-READ-SHOW-1 — staying in the same place is not due.
    #[test]
    fn danger_line_due_false_in_the_same_place() {
        for p in [PlaceId::Sanctuary, PlaceId::Heartwood, PlaceId::Depths] {
            assert!(!danger_line_due(Some(p), p));
        }
    }

    /// DANGER-READ-SHOW-1 — Threshold is the Heartwood shelf label, not a PlaceId, so it is no entry.
    #[test]
    fn danger_line_due_threshold_is_no_entry() {
        assert_eq!(place_clarity_label(PlaceId::Heartwood), "Heartwood");
        assert!(!danger_line_due(Some(PlaceId::Heartwood), PlaceId::Heartwood));
    }

    /// DANGER-READ-SHOW-1 — the held text equals `entry_danger_line(place, tier())`, never `shown()`.
    #[test]
    fn danger_hold_text_equals_entry_danger_line_from_tier() {
        use crate::difficulty::DifficultyTier;
        let d = AreaDifficulty { default: DifficultyTier::Sworn, pending: [Some(DifficultyTier::Unbroken); 3], ..Default::default() };
        let got = danger_hold_line(1.0, 2.0, PlaceId::Heartwood, Some(&d));
        assert_eq!(got.as_deref(), Some(entry_danger_line(PlaceId::Heartwood, d.tier(PlaceId::Heartwood)).as_str()));
        assert_eq!(got.as_deref(), Some("Heartwood · Sworn"));
        assert_eq!(danger_hold_line(1.0, 2.0, PlaceId::Sanctuary, Some(&d)).as_deref(), Some("Sanctuary · Sheltered"));
        assert_eq!(danger_hold_line(2.0, 2.0, PlaceId::Heartwood, Some(&d)), None);
        assert_eq!(danger_hold_line(1.0, 2.0, PlaceId::Heartwood, None), None);
    }
    fn hp2_ui(w: u32, h: u32, s: f32) -> App {
        let mut app = App::new(); app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default(), bevy::input::InputPlugin, bevy::text::TextPlugin, bevy::ui::UiPlugin, crate::ui_font::UiFontPlugin)).init_asset::<Image>().init_asset::<TextureAtlasLayout>().add_message::<bevy::picking::pointer::PointerInput>().add_message::<bevy::picking::backend::PointerHits>().init_resource::<bevy::picking::hover::HoverMap>().init_resource::<bevy::picking::events::PointerState>().add_systems(Startup, spawn_climate_state_slab);
        app.world_mut().spawn((Camera2d, bevy::ui::IsDefaultUiCamera, Camera { computed: bevy::camera::ComputedCameraValues { target_info: Some(bevy::camera::RenderTargetInfo { physical_size: UVec2::new(w, h), scale_factor: s }), ..default() }, ..default() })); app
    }
    fn hp2_root(app: &mut App) -> Entity { let w = app.world_mut(); w.query_filtered::<Entity, With<ClimateStateRoot>>().single(w).unwrap() }
    #[test] fn hud_plate_hp2_a_climate_carries_sliced_frame() {
        let mut app = App::new(); app.add_plugins(MinimalPlugins).add_systems(Startup, spawn_climate_state_slab).update(); let root = hp2_root(&mut app);
        assert_eq!(app.world().get::<ImageNode>(root).cloned().map(|i| (i.image.id(), i.visual_box, i.image_mode)), Some((crate::ui_frame::FRAME_IMAGE.id(), VisualBox::PaddingBox, NodeImageMode::Sliced(crate::ui_frame::frame_slicer()))), "HP2-a climate frame missing");
    }
    #[test] fn hud_plate_hp2_b_climate_text_has_no_image() {
        let mut app = App::new(); app.add_plugins(MinimalPlugins).add_systems(Startup, spawn_climate_state_slab).update(); let w = app.world_mut();
        assert_eq!(w.query_filtered::<Option<&ImageNode>, With<ClimateStateText>>().iter(w).map(|i| i.is_some()).collect::<Vec<_>>(), vec![false], "HP2-b climate");
    }
    #[test] fn hud_plate_hp2_c_climate_layout_matches_without_image() {
        for (w, h, s) in [(1280u32, 720u32, 1f32), (2560, 1440, 2.)] {
            let mut app = hp2_ui(w, h, s); (app.update(), app.update()); let root = hp2_root(&mut app);
            let at = |app: &App| (app.world().get::<ComputedNode>(root).unwrap().size(), app.world().get::<bevy::ui::UiGlobalTransform>(root).unwrap().translation); let framed = at(&app);
            app.world_mut().entity_mut(root).remove::<ImageNode>(); app.update(); assert_eq!(at(&app), framed, "HP2-c climate {w}x{h}");
        }
    }
    #[test] fn hud_plate_hp2_d_climate_corner_is_one_at_text_scale_085() {
        let mut app = hp2_ui(1280, 720, 1.); app.add_systems(Update, |mut q: Query<(&mut Text, &mut TextFont), With<ClimateStateText>>| for (mut t, mut f) in &mut q { t.0 = "Calm · the field breathes".into(); f.font_size = FontSize::Px(climate_slab_font_px(0.85) / 1.2); }); (app.update(), app.update()); let root = hp2_root(&mut app); let n = app.world().get::<ComputedNode>(root).unwrap(); let pad = n.padding_box().size() * n.inverse_scale_factor;
        assert!(pad.x >= 24. && pad.y >= 24. && (pad / crate::ui_frame::FRAME_PX as f32).min_element().min(crate::ui_frame::frame_slicer().max_corner_scale) == 1., "HP2-d climate {pad}");
    }

    fn flow_slab(allocate: shared::local_settings::PeaceKey, use_key: shared::local_settings::PeaceKey, state: NodeState) -> String {
        use shared::local_settings::LocalSettings;
        let mut inner = LocalSettings::peace_defaults(); inner.key_allocate = allocate; inner.key_use = use_key;
        let mut hour = shared::climate_node::LivedHour::new_demo(); hour.nodes[0] = ClimateNode { id: 1, state, fatigue: 0.0 };
        let mut app = App::new();
        app.add_plugins(bevy::MinimalPlugins).insert_resource(NearbyMercyNode { in_range: true, nodes_exist: true, ..Default::default() }).insert_resource(LivedHourBind { hour, climate: Default::default(), standing: Default::default(), week: Default::default(), last_line: String::new(), guidance_hidden: false, focus_id: None, climate_slab: None }).insert_resource(HexTravelState { current: PlaceId::Sanctuary }).insert_resource(WeekFeelGlow::default()).insert_resource(WardsNoticeGlow::default()).insert_resource(LocalColorblindWells::default()).insert_resource(LocalSettingsState { inner, dirty: false }).add_systems(Startup, spawn_climate_state_slab).add_systems(Update, update_climate_state_slab);
        crate::test_env::single_thread(&mut app);
        let e = app.world_mut().spawn(MercyHarvestNode { name: "North Well", climate_id: 1, vitality: 1.0, harvests: 0, pulse: 0.0 }).id();
        app.world_mut().resource_mut::<NearbyMercyNode>().entity = Some(e); app.update();
        app.world_mut().query_filtered::<&Text, With<ClimateStateText>>().single(app.world()).unwrap().as_str().to_string()
    }
    /// KEY-HINTS-SYNC-1 KH-R, HUD-NOW-1: the hand hints still carry the allocate key, but the card says only the one thing to do, so no allocate key shows on it.
    #[test]
    fn kh_r_allocate_key_in_flow_hint() {
        use shared::local_settings::{LocalSettings, PeaceKey};
        assert_eq!((NodeState::Tended.hand_hint(), NodeState::Resting.hand_hint(), NodeState::Stressed.hand_hint()), ("let it breathe · R 1 flow", "R 1 flow restores", "only take faded it · R 1 flow"));
        let d = LocalSettings::peace_defaults();
        let (tended, resting, stressed) = (flow_slab(d.key_allocate, d.key_use, NodeState::Tended), flow_slab(d.key_allocate, d.key_use, NodeState::Resting), flow_slab(d.key_allocate, d.key_use, NodeState::Stressed));
        assert_eq!((tended.as_str(), resting.as_str(), stressed.as_str()), ("Sanctuary · Tended · let it breathe", "Sanctuary · Resting · let it breathe", "Sanctuary · Tired · let it breathe"), "R4");
        let glowing = flow_slab(PeaceKey::N, PeaceKey::F, NodeState::Glowing);
        assert!(glowing == "Sanctuary · Hold F · Tend" && !glowing.contains("N "), "R5 {glowing}");
        for state in [NodeState::Tended, NodeState::Resting, NodeState::Stressed] {
            let line = flow_slab(PeaceKey::N, PeaceKey::E, state);
            assert!(!line.contains("N ") && !line.contains("R 1") && !line.contains("flow"), "KH-R {line}");
        }
    }

    /// CLIMATE-CROWN-VIS-NEQ-1 CV1–CV3. Real HudLayoutPlugin (Management, yard) with a Last (Visibility, is_changed) tape on the climate slab root.
    #[derive(Resource, Default)] struct CvTape(Vec<(Visibility, bool)>);
    fn cv_tape(q: Query<Ref<Visibility>, With<ClimateStateRoot>>, mut t: ResMut<CvTape>) { t.0.extend(q.iter().map(|v| (*v, v.is_changed()))); }
    fn cv_app() -> App {
        use crate::hud_presets::{ActiveHudPreset, HudLayoutPlugin, HudPresetId};
        let (bind, travel) = { let _env = crate::test_env::lock(); (LivedHourBind::default(), HexTravelState::default()) };
        let mut app = App::new();
        app.add_plugins((bevy::MinimalPlugins, HudLayoutPlugin)).insert_resource(NearbyMercyNode::default()).insert_resource(bind).insert_resource(travel).insert_resource(WeekFeelGlow::default()).insert_resource(WardsNoticeGlow::default()).insert_resource(LocalColorblindWells::default()).insert_resource(LocalSettingsState { inner: shared::local_settings::LocalSettings::peace_defaults(), dirty: false }).insert_resource(ActiveHudPreset { id: Some(HudPresetId::Management) }).insert_resource(crate::title_screen::LaunchDoor::InYard).init_resource::<crate::hex_travel::PlacesPlate>().init_resource::<CvTape>().add_systems(Startup, spawn_climate_state_slab).add_systems(Update, update_climate_state_slab).add_systems(Last, cv_tape);
        app.update(); app.update(); app.world_mut().resource_mut::<CvTape>().0.clear(); app
    }
    fn cv_run(app: &mut App, n: usize) -> Vec<(Visibility, bool)> {
        let mut out = Vec::new();
        for _ in 0..n { app.update(); let v = *app.world_mut().query_filtered::<&Visibility, With<ClimateStateRoot>>().single(app.world()).unwrap(); let e = *app.world().resource::<CvTape>().0.last().unwrap(); assert_eq!(v, e.0, "final Visibility each step"); out.push(e); }
        app.world_mut().resource_mut::<CvTape>().0.clear(); out
    }
    #[test] fn climate_crown_vis_neq_1_cv1_steady_climate_slab_unmarked() {
        let mut app = cv_app();
        assert_eq!(cv_run(&mut app, 3), vec![(Visibility::Visible, false); 3], "CV1 steady: Visible, no is_changed after settle");
    }
    #[test] fn climate_crown_vis_neq_1_cv2_places_plate_hides_then_restores_once() {
        let (mut app, v, h) = (cv_app(), Visibility::Visible, Visibility::Hidden);
        app.world_mut().resource_mut::<crate::hex_travel::PlacesPlate>().open = true;
        assert_eq!(cv_run(&mut app, 2), vec![(h, true); 2], "CV2 open: Hidden, changed each frame (as main)");
        assert!(app.world().resource::<crate::hud_presets::HudYielded>().0.is_empty(), "CV2: the R5 hide is not R2");
        app.world_mut().resource_mut::<crate::hex_travel::PlacesPlate>().open = false;
        assert_eq!(cv_run(&mut app, 2), vec![(v, true), (v, false)], "CV2 close: Visible changed once, then quiet");
    }
    #[test] fn climate_crown_vis_neq_1_cv3_direct_hidden_write_restored_once() {
        let mut app = cv_app(); let e = app.world_mut().query_filtered::<Entity, With<ClimateStateRoot>>().single(app.world()).unwrap();
        *app.world_mut().get_mut::<Visibility>(e).unwrap() = Visibility::Hidden;
        assert_eq!(cv_run(&mut app, 2), vec![(Visibility::Visible, true), (Visibility::Visible, false)], "CV3 direct Hidden write: restored Visible once, then quiet");
    }

    /// CLIMATE-SLAB-COLOR-NEQ-1 CF1–CF3. hud_gold_climate_app with a Last (BorderColor, changed, BackgroundColor, changed) tape on the climate slab root.
    type CfRow = (BorderColor, bool, BackgroundColor, bool);
    #[derive(Resource, Default)] struct CfTape(Vec<CfRow>);
    fn cf_tape(q: Query<(Ref<BorderColor>, Ref<BackgroundColor>), With<ClimateStateRoot>>, mut t: ResMut<CfTape>) { t.0.extend(q.iter().map(|(b, g)| (*b, b.is_changed(), *g, g.is_changed()))); }
    fn cf_app(reduced_motion: bool, glow: f32) -> App {
        let mut app = hud_gold_climate_app(reduced_motion, glow); app.init_resource::<CfTape>().add_systems(Last, cf_tape);
        app.update(); app.world_mut().resource_mut::<CfTape>().0.clear(); app
    }
    fn cf_run(app: &mut App, n: usize) -> Vec<CfRow> { for _ in 0..n { app.update(); } std::mem::take(&mut app.world_mut().resource_mut::<CfTape>().0) }
    /// Rest is the spawn palette (:304/:306); lifted is the existing rim/fill expectation (hud_gold_climate_chip_reduced_motion_holds_gold_rest).
    fn cf_rest(changed: bool) -> CfRow { (BorderColor::all(TITLE_BORDER.with_alpha(1.0)), changed, BackgroundColor(TITLE_PLATE_BG.with_alpha(1.0)), changed) }
    fn cf_lifted(glow: f32, changed: bool) -> CfRow {
        let (p, t, b) = (well_slab_pulse(glow, false), TITLE_BORDER.to_srgba(), TITLE_PLATE_BG.to_srgba());
        (BorderColor::all(Color::srgba((t.red + p.r).min(1.0), (t.green + p.g).min(1.0), (t.blue + p.b).min(1.0), 1.0)), changed, BackgroundColor(Color::srgba(b.red + p.bg_r, b.green + p.bg_g, b.blue + p.bg_b, 1.0)), changed)
    }
    #[test] fn climate_slab_color_neq_1_cf1_rest_steady_unmarked() {
        let mut app = cf_app(false, 0.0);
        assert_eq!(cf_run(&mut app, 3), vec![cf_rest(false); 3], "CF1 rest steady: rest colours, unchanged after settle");
    }
    #[test] fn climate_slab_color_neq_1_cf2_reduced_motion_holds_rest_unmarked() {
        let mut app = cf_app(true, 1.0);
        assert_eq!(cf_run(&mut app, 3), vec![cf_rest(false); 3], "CF2 reduced motion at glow 1.0: rest colours, unchanged");
        app.world_mut().resource_mut::<WeekFeelGlow>().glow = 0.6;
        assert_eq!(cf_run(&mut app, 1), vec![cf_rest(false)], "CF2 reduced motion at glow 0.6: still rest, unchanged");
    }
    #[test] fn climate_slab_color_neq_1_cf3_glow_steps_mark_once_each_then_quiet() {
        let mut app = cf_app(false, 0.0);
        for glow in [1.0, 0.5] { app.world_mut().resource_mut::<WeekFeelGlow>().glow = glow; assert_eq!(cf_run(&mut app, 2), vec![cf_lifted(glow, true), cf_lifted(glow, false)], "CF3 glow {glow}: changed once, then quiet"); }
        app.world_mut().resource_mut::<WeekFeelGlow>().glow = 0.0;
        assert_eq!(cf_run(&mut app, 2), vec![cf_rest(true), cf_rest(false)], "CF3 glow 0.0: back to exact rest once, then quiet");
    }

    fn pad_on(app: &mut App) -> Entity {
        use bevy::input::gamepad::{GamepadConnection, GamepadConnectionEvent};
        let id = app.world_mut().spawn_empty().id(); app.world_mut().write_message(GamepadConnectionEvent::new(id, GamepadConnection::Connected { name: "pad".into(), vendor_id: None, product_id: None })); app.update(); id
    }
    fn pad_off(app: &mut App, id: Entity) {
        use bevy::input::gamepad::{GamepadConnection, GamepadConnectionEvent};
        app.world_mut().write_message(GamepadConnectionEvent::new(id, GamepadConnection::Disconnected)); app.update();
    }
    fn slab_app(state: NodeState, inner: shared::local_settings::LocalSettings) -> App {
        let mut hour = shared::climate_node::LivedHour::new_demo(); hour.nodes[0] = ClimateNode { id: 1, state, fatigue: 0.0 };
        let mut app = App::new();
        app.add_plugins((bevy::MinimalPlugins, bevy::input::InputPlugin)).insert_resource(NearbyMercyNode { in_range: true, nodes_exist: true, ..Default::default() }).insert_resource(LivedHourBind { hour, climate: Default::default(), standing: Default::default(), week: Default::default(), last_line: String::new(), guidance_hidden: false, focus_id: None, climate_slab: None }).insert_resource(HexTravelState { current: PlaceId::Sanctuary }).insert_resource(WeekFeelGlow::default()).insert_resource(WardsNoticeGlow::default()).insert_resource(LocalColorblindWells::default()).insert_resource(LocalSettingsState { inner, dirty: false }).add_systems(Startup, spawn_climate_state_slab).add_systems(Update, update_climate_state_slab);
        crate::test_env::single_thread(&mut app); let e = app.world_mut().spawn(MercyHarvestNode { name: "North Well", climate_id: 1, vitality: 1.0, harvests: 0, pulse: 0.0 }).id(); app.world_mut().resource_mut::<NearbyMercyNode>().entity = Some(e); app
    }
    #[test]
    fn pad_prompts_2a_f1_keyboard_floor() {
        use shared::local_settings::LocalSettings;
        let s = LocalSettings::default();
        let mut app = slab_app(NodeState::Glowing, s.clone()); app.update();
        for state in [NodeState::Glowing, NodeState::Tended, NodeState::Resting, NodeState::Stressed] {
            assert_eq!(slab_state(&mut app, state), flow_slab(s.key_allocate, s.key_use, state), "F1 {state:?}");
        }
    }
    fn slab_text(app: &mut App) -> String { app.world_mut().query_filtered::<&Text, With<ClimateStateText>>().single(app.world()).unwrap().as_str().to_string() }
    fn slab_state(app: &mut App, state: NodeState) -> String { app.world_mut().resource_mut::<LivedHourBind>().hour.nodes[0].state = state; app.update(); slab_text(app) }
    /// HN1 — HUD-NOW-1: the real Now card is "Place · one thing to do" and the goal. At most 2 lines, 44 characters a line, plain words, whatever the node state,
    /// key or pad, goal or H. It fails on the old card, which ran 2 to 3 wrapped lines of mood, want, race and standing words.
    #[test]
    fn hn1_the_now_card_is_two_short_plain_lines() {
        for goal in ["Tend three glows · J Goals", "Tend a glow", "Answer the muster beacon", "Take a contract at the Ledger"] {
            for (pad, hidden) in [(false, false), (false, true), (true, false), (true, true)] {
                for state in ALL_MOODS {
                    let mut app = slab_app(state, Default::default());
                    if pad { pad_on(&mut app); }
                    app.insert_resource(GoalLine(goal.into()));
                    app.world_mut().resource_mut::<LivedHourBind>().guidance_hidden = hidden;
                    app.update();
                    let text = slab_text(&mut app);
                    let lines: Vec<&str> = text.lines().collect();
                    let ctx = format!("{state:?} pad={pad} hidden={hidden}: {text}");
                    assert!(lines.len() == 2 && lines.iter().all(|l| l.chars().count() <= 44), "{ctx}");
                    assert_eq!(lines[1], goal, "{ctx}");
                    assert!(lines[0] == "Sanctuary" || lines[0].starts_with("Sanctuary · "), "{ctx}");
                    assert!(crate::player_words::is_player_text(&text) && crate::player_words::retired_in(&text).is_none(), "{ctx}");
                    for old in ["Idle", "Glowing", "ring", "pip", "E tend", "no glow yet", "warm-gold", "the yard", "Human", "Use ·", "[", "North Well", "flow"] {
                        assert!(!lines[0].contains(old), "{old}: {ctx}");
                    }
                }
            }
        }
    }

    /// TEND-FEEL-2 C1 — the card says "Walk to a glow" only when it applies: not while a foe is in strike reach, and again once the player steps away.
    #[test]
    fn tf2_c1_the_card_drops_walk_to_a_glow_while_a_foe_is_in_reach() {
        let mut app = slab_app(NodeState::Glowing, Default::default());
        app.insert_resource(GoalLine("Tend three glows".into()));
        app.init_resource::<crate::combat_core::CombatState>();
        let home = crate::combat_core::fight_home(app.world().resource::<HexTravelState>().current);
        app.insert_resource(crate::human_presence::SoftPresence { position: Vec3::new(home[0] + 40.0, 0.0, home[1] + 40.0), ..Default::default() });
        app.world_mut().resource_mut::<NearbyMercyNode>().in_range = false; app.update();
        assert_eq!(slab_text(&mut app), "Sanctuary · Walk to a glow\nTend three glows", "far from the foe the walk line stays");
        app.insert_resource(crate::human_presence::SoftPresence { position: Vec3::new(home[0], 0.0, home[1]), ..Default::default() }); app.update();
        let in_fight = slab_text(&mut app);
        assert!(!in_fight.contains("Walk to a glow") && in_fight.contains("Tend three glows"), "foe in reach: {in_fight:?}");
    }

    /// SENTRY-FIGHT-1 SF1-N1 — the real Now card in Heartwood: away from both foes it says "Walk to a glow"; in the Threshold Sentry's
    /// reach (2.85 m, the Prowler's) it keeps the place and the goal and drops the walk line, as the bottom prompt does; just outside
    /// that reach, or with the Sentry down, the walk line is back.
    #[test]
    fn sf1_n1_the_now_card_drops_walk_to_a_glow_in_the_sentrys_reach() {
        use crate::droid::{DroidState, DROID_HOME, DROID_REACH};
        let mut app = slab_app(NodeState::Glowing, Default::default());
        app.insert_resource(GoalLine("Tend three glows".into()));
        app.insert_resource(HexTravelState { current: PlaceId::Heartwood });
        app.init_resource::<crate::combat_core::CombatState>();
        app.init_resource::<DroidState>();
        app.world_mut().resource_mut::<NearbyMercyNode>().in_range = false;
        let [hx, hz] = DROID_HOME;
        let at = |app: &mut App, x: f32, z: f32| { app.insert_resource(crate::human_presence::SoftPresence { position: Vec3::new(x, 0.0, z), ..Default::default() }); };
        at(&mut app, hx + 3.0 * DROID_REACH, hz);
        app.update();
        assert_eq!(slab_text(&mut app), "Heartwood · Walk to a glow
Tend three glows", "away from both foes the walk line stays");
        at(&mut app, hx, hz);
        app.update();
        assert_eq!(slab_text(&mut app), "Heartwood
Tend three glows", "in the Sentry's reach: the place and the goal, no walk line");
        at(&mut app, hx + DROID_REACH + 0.05, hz);
        app.update();
        assert_eq!(slab_text(&mut app), "Heartwood · Walk to a glow
Tend three glows", "just outside its reach the walk line is back");
        at(&mut app, hx, hz);
        app.world_mut().resource_mut::<DroidState>().taken = crate::combat_core::HEALTH;
        app.update();
        assert_eq!(slab_text(&mut app), "Heartwood · Walk to a glow
Tend three glows", "a down Sentry no longer holds the walk line");
        assert_eq!(DROID_REACH, crate::mercy_harvest_nodes::HARVEST_REACH, "the Sentry's reach is the harvest reach");
    }

    /// FIGHT-HUD-1 C1: "Walk to a glow" shows once. While the bottom care prompt says it, the card keeps the place and the goal;
    /// when that prompt is hidden or says something else, the card says it again.
    #[test]
    fn fhud1_c1_the_card_leaves_walk_to_a_glow_to_the_bottom_prompt() {
        use crate::first_harvest_epiphany::{world_care_prompt_line, WorldCarePromptRoot, WorldCarePromptText};
        assert_eq!(world_care_prompt_line(false, true, false), WALK_TO_GLOW, "the prompt and the card share the words");
        let mut app = slab_app(NodeState::Glowing, Default::default());
        app.insert_resource(GoalLine("Tend three glows".into()));
        app.world_mut().resource_mut::<NearbyMercyNode>().in_range = false;
        let root = app.world_mut().spawn((WorldCarePromptRoot, Visibility::Visible)).id();
        let text = app.world_mut().spawn((WorldCarePromptText, Text::new(WALK_TO_GLOW))).id();
        app.update();
        assert_eq!(slab_text(&mut app), "Sanctuary\nTend three glows", "the prompt says it, so the card does not");
        *app.world_mut().get_mut::<Visibility>(root).unwrap() = Visibility::Hidden;
        app.update();
        assert_eq!(slab_text(&mut app), "Sanctuary · Walk to a glow\nTend three glows", "prompt hidden: the card says it");
        *app.world_mut().get_mut::<Visibility>(root).unwrap() = Visibility::Visible;
        **app.world_mut().get_mut::<Text>(text).unwrap() = "The node remembers your care".into();
        app.update();
        assert_eq!(slab_text(&mut app), "Sanctuary · Walk to a glow\nTend three glows", "the prompt says something else: the card says it");
        assert!(walk_prompt_on_screen(true, [WALK_TO_GLOW].into_iter()) && !walk_prompt_on_screen(false, [WALK_TO_GLOW].into_iter()));
        assert!(!walk_prompt_on_screen(true, ["Hold E · Tend"].into_iter()) && !walk_prompt_on_screen(true, std::iter::empty()));
    }

    /// NG1 N1 — the real goal-line system feeding the real Now card: in a fight its two lines are the place and the combat step (Level 1,
    /// Level 2, and a Human whose homeland chain is at its Prowler step before the book), both within 44 characters; out of reach it is
    /// back to the tend goal.
    #[test]
    fn ng1_n1_the_fight_card_names_the_place_and_the_combat_step() {
        use crate::homeland::{HomelandChain, ReachStep};
        for (level, chain, want) in [(1, None, "Strike the Prowler"), (2, None, "Level 3 opens Plate and Wall"), (1, Some(ReachStep::Prowler), "Strike the Prowler")] {
            let mut app = slab_app(NodeState::Glowing, Default::default());
            app.init_resource::<GoalLine>().init_resource::<crate::reveal::RevealState>().init_resource::<FirstSessionGuidance>()
                .init_resource::<crate::combat_core::CombatState>().init_resource::<crate::skill_xp::SkillXp>()
                .insert_resource(crate::title_screen::LaunchDoor::InYard)
                .add_systems(Update, crate::first_session_guidance::update_goal_line.before(update_climate_state_slab));
            app.world_mut().resource_mut::<FirstSessionGuidance>().nodes_present = 3;
            app.world_mut().resource_mut::<crate::skill_xp::SkillXp>().xp[crate::skill_xp::COMBAT] = crate::skill_xp::xp_for_level(level);
            if let Some(step) = chain { app.insert_resource(HomelandChain { step, raised_at: None, shown: false }); }
            let home = crate::combat_core::fight_home(app.world().resource::<HexTravelState>().current);
            let stand = |app: &mut App, d: f32| { app.insert_resource(crate::human_presence::SoftPresence { position: Vec3::new(home[0] + d, 0.0, home[1]), ..Default::default() }); app.update(); };
            app.world_mut().resource_mut::<NearbyMercyNode>().in_range = false;
            stand(&mut app, 0.0);
            let card = slab_text(&mut app);
            assert_eq!(card, format!("Sanctuary\n{want}"), "level {level} chain {chain:?}");
            assert!(card.lines().all(|l| l.chars().count() <= crate::abundance_journey_echo::CARD_LINE_MAX), "{card}");
            stand(&mut app, 40.0);
            assert!(slab_text(&mut app).ends_with("\nTend three glows"), "out of reach: {}", slab_text(&mut app));
        }
    }

    /// HN2 — the first line says the one thing to do: walk to a glow while one waits, hold the key when in reach, nothing to add when none is left; H leaves the place alone.
    #[test]
    fn hn2_the_first_line_is_the_one_thing_to_do() {
        let mut app = slab_app(NodeState::Glowing, Default::default());
        app.insert_resource(GoalLine("Tend three glows".into()));
        app.world_mut().resource_mut::<NearbyMercyNode>().in_range = false; app.update();
        assert_eq!(slab_text(&mut app), "Sanctuary · Walk to a glow\nTend three glows");
        app.world_mut().resource_mut::<NearbyMercyNode>().in_range = true; app.update();
        assert_eq!(slab_text(&mut app), "Sanctuary · Hold E · Tend\nTend three glows");
        // An Idle node in reach takes a care tend on hold (hold_tend_once), so it says the same as the bar's "hold E tend".
        app.world_mut().resource_mut::<LivedHourBind>().hour.nodes[0].state = NodeState::Idle; app.update();
        assert_eq!(slab_text(&mut app), "Sanctuary · Hold E · Tend\nTend three glows", "Idle in reach");
        app.world_mut().resource_mut::<LivedHourBind>().hour.nodes[0].state = NodeState::Glowing;
        app.world_mut().resource_mut::<LivedHourBind>().guidance_hidden = true; app.update();
        assert_eq!(slab_text(&mut app), "Sanctuary\nTend three glows", "H leaves the place and the goal");
        app.world_mut().resource_mut::<LivedHourBind>().guidance_hidden = false;
        app.world_mut().resource_mut::<NearbyMercyNode>().in_range = false;
        for n in app.world_mut().resource_mut::<LivedHourBind>().hour.nodes.iter_mut() { n.state = NodeState::Tended; }
        app.update();
        assert_eq!(slab_text(&mut app), "Sanctuary\nTend three glows", "nothing left to walk to");
        for n in app.world_mut().resource_mut::<LivedHourBind>().hour.nodes.iter_mut() { n.state = NodeState::Stressed; }
        app.update();
        assert_eq!(slab_text(&mut app), "Sanctuary\nTend three glows", "a tired node is not a glow to walk to");
    }

    /// HN5 — Colorblind wells on puts the B3 shape token on line 1 (after the state word for Tended, Resting and Stressed; Glowing and Idle have no state word,
    /// so it comes first), within 44 characters; off leaves none. With it on, the Resting line drops the place to stay within 44.
    /// Without it the Comfort button would cycle and change nothing.
    #[test]
    fn hn5_colorblind_wells_put_the_shape_on_the_card() {
        let mut app = slab_app(NodeState::Glowing, Default::default());
        let off: Vec<String> = ALL_MOODS.iter().map(|s| slab_state(&mut app, *s)).collect();
        assert!(off.iter().all(|l| ["pip", "ring", "notch", "rest-bar", "crack"].iter().all(|t| !l.contains(t))), "{off:?}");
        app.insert_resource(LocalColorblindWells { show_shapes: true });
        let on: Vec<(NodeState, String)> = ALL_MOODS.iter().map(|s| (*s, slab_state(&mut app, *s))).collect();
        for (state, line) in &on {
            let want = match state {
                NodeState::Glowing => "Sanctuary · pip · Hold E · Tend",
                NodeState::Idle => "Sanctuary · ring · Hold E · Tend",
                NodeState::Tended => "Sanctuary · Tended · notch · let it breathe",
                NodeState::Resting => "Resting · rest-bar · let it breathe",
                NodeState::Stressed => "Sanctuary · Tired · crack · let it breathe",
            };
            assert_eq!(line, want, "{state:?}");
            assert!(line.lines().all(|l| l.chars().count() <= 44), "{line}");
        }
    }

    /// HN3 — the notices that can take the card's first line (Wards, Depths Peace, the Threshold node) are measured as they really compose; the ones past 44 are pinned,
    /// so none can grow and none can hide. Those three are lore lines left as they are by this card.
    #[test]
    fn hn3_the_notice_lines_are_measured() {
        let line = |place: PlaceId, setup: &dyn Fn(&mut App)| -> String {
            let mut app = slab_app(NodeState::Glowing, Default::default());
            app.world_mut().resource_mut::<HexTravelState>().current = place; setup(&mut app); app.update(); slab_text(&mut app)
        };
        let wards = line(PlaceId::Heartwood, &|a| { a.insert_resource(crate::heartwood_wards::WardSession { near: true, ..Default::default() }); });
        let depths = line(PlaceId::Depths, &|a| { a.insert_resource(DepthsPeaceTend { near: true, tends: 1, last_line: "Depths Peace · teal · wet-stone · restored".into() }); });
        let shelf = line(PlaceId::Heartwood, &|a| { a.insert_resource(ThresholdShelfSession { near: true, ..Default::default() }); });
        let over: Vec<(&str, usize)> = [("wards", &wards), ("depths", &depths), ("shelf", &shelf)].into_iter().filter(|(_, l)| l.chars().count() > 44).map(|(n, l)| (n, l.chars().count())).collect();
        assert_eq!((wards.as_str(), depths.as_str()), ("Wards · E tend · Well · Grove · Ember", "Depths Peace · teal · wet-stone · restored"), "the place leaves when it would push the notice past 44");
        // HEARTWOOD-LOOK-1: the Threshold line is plain now and under 44, so none is over.
        assert!(over.is_empty() && shelf.ends_with("E · Tend the glow"), "{over:?} {shelf}");
    }

    /// HEARTWOOD-LOOK-1 T2 — the whole rendered Now card at the Threshold orb, as the real slab system writes it: the room stays "Heartwood",
    /// the line is plain, and the goal keeps the second line. Every line is 44 characters or fewer, and no old Threshold jargon is on the card.
    #[test]
    fn hwl1_t2_the_card_at_the_orb_reads_heartwood() {
        let card = |goal: Option<&str>| -> String {
            let mut app = slab_app(NodeState::Glowing, Default::default());
            app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Heartwood;
            app.insert_resource(ThresholdShelfSession { near: true, ..Default::default() });
            if let Some(goal) = goal { app.insert_resource(GoalLine(goal.into())); }
            app.update();
            slab_text(&mut app)
        };
        let with_goal = card(Some("Answer the muster beacon · J Goals"));
        assert_eq!(with_goal, "Heartwood · E · Tend the glow
Answer the muster beacon · J Goals");
        assert_eq!(card(None), "Heartwood · E · Tend the glow");
        assert!(with_goal.lines().all(|l| l.chars().count() <= 44), "{with_goal}");
        for old in ["Threshold", "node", "Idle", "Flow", "Reserve", "Mend"] { assert!(!with_goal.contains(old), "{old}: {with_goal}"); }
    }

    /// GA1b — GOALS-ALWAYS-1: the real Now card carries the current goal as its last line, with H up or down, and no goal line when there is no goal.
    #[test]
    fn ga1b_the_now_card_keeps_the_goal_line_under_h() {
        let goal = "Tend a glowing node · J Goals";
        let mut app = slab_app(NodeState::Glowing, Default::default());
        app.insert_resource(GoalLine(goal.into())); app.update();
        let up = slab_text(&mut app);
        assert!(up.ends_with(&format!("\n{goal}")), "{up}");
        app.world_mut().resource_mut::<LivedHourBind>().guidance_hidden = true; app.update();
        let down = slab_text(&mut app);
        assert!(down.ends_with(&format!("\n{goal}")) || down == goal, "H keeps the goal line: {down}");
        app.world_mut().resource_mut::<GoalLine>().0.clear(); app.update();
        assert!(!slab_text(&mut app).contains("J Goals"), "no goal, no line");
    }
    /// HUD-NOW-1 — the card's Use key follows the pad; the other states carry no key at all.
    #[test]
    fn pad_prompts_2a_f2_slab_under_pad() {
        use shared::local_settings::LocalSettings;
        let s = LocalSettings::default();
        assert_eq!((crate::input::pad_hint(crate::input::PadVerb::Use, &s), crate::input::pad_hint(crate::input::PadVerb::Allocate, &s), crate::input::pad_hint(crate::input::PadVerb::Flow, &s)), (Some("A"), Some("D-pad Up"), Some("D-pad Left")));
        let mut app = slab_app(NodeState::Glowing, s); pad_on(&mut app); let glow = slab_text(&mut app);
        assert_eq!(glow, "Sanctuary · Hold A · Tend", "F2 {glow}");
        for (state, want) in [(NodeState::Tended, "Sanctuary · Tended · let it breathe"), (NodeState::Resting, "Sanctuary · Resting · let it breathe"), (NodeState::Stressed, "Sanctuary · Tired · let it breathe")] {
            assert_eq!(slab_state(&mut app, state), want, "F2 {state:?}");
        }
    }
    #[test]
    fn pad_prompts_2a_f3_slab_hotplug() {
        let mut app = slab_app(NodeState::Glowing, shared::local_settings::LocalSettings::default()); app.update();
        let kb_glow = slab_text(&mut app); let kb_tend = slab_state(&mut app, NodeState::Tended);
        let id = pad_on(&mut app); let pad_tend = slab_text(&mut app); let pad_glow = slab_state(&mut app, NodeState::Glowing);
        assert_eq!((pad_glow.as_str(), pad_tend.as_str()), (kb_glow.replacen("Hold E", "Hold A", 1).as_str(), kb_tend.as_str()), "F3 {pad_glow} {pad_tend}");
        pad_off(&mut app, id);
        assert_eq!((slab_text(&mut app), slab_state(&mut app, NodeState::Tended)), (kb_glow, kb_tend), "F3 keyboard");
    }
    #[test]
    fn pad_prompts_2a_f4_south_use_off() {
        let mut inner = shared::local_settings::LocalSettings::default(); inner.gamepad_south_use = false;
        let mut app = slab_app(NodeState::Glowing, inner); app.update();
        let kb_glow = slab_text(&mut app); let kb_tend = slab_state(&mut app, NodeState::Tended); pad_on(&mut app);
        assert!(kb_glow == "Sanctuary · Hold E · Tend" && slab_state(&mut app, NodeState::Glowing) == kb_glow, "F4 Use stays E");
        assert_eq!(slab_state(&mut app, NodeState::Tended), kb_tend, "F4 the resting words carry no key");
    }
    #[test]
    fn pad_prompts_2a_f5_remap_interplay() {
        use shared::local_settings::{LocalSettings, PeaceKey};
        let mut inner = LocalSettings::default(); inner.key_use = PeaceKey::F; inner.key_allocate = PeaceKey::N;
        let mut app = slab_app(NodeState::Glowing, inner); app.update();
        let kb_glow = slab_text(&mut app); let kb_tend = slab_state(&mut app, NodeState::Tended);
        assert!(kb_glow == "Sanctuary · Hold F · Tend" && !kb_tend.contains("N ") && !kb_tend.contains("flow"), "F5 kb {kb_glow} {kb_tend}");
        pad_on(&mut app);
        assert_eq!(slab_state(&mut app, NodeState::Glowing), kb_glow.replacen("Hold F", "Hold A", 1), "F5 glow");
        assert_eq!(slab_state(&mut app, NodeState::Stressed), "Sanctuary · Tired · let it breathe", "F5 a tired node is refused, so it carries no key");
    }

    // WARDS-NOTICE-GLOW-EDGE-TESTS-1
    mod wng1 {
        use super::super::*;
        use bevy::ecs::system::RunSystemOnce;
        use std::time::Duration;

        const DT_MS: u64 = 100;

        fn dt() -> f32 {
            Duration::from_millis(DT_MS).as_secs_f32()
        }

        fn world(session: Option<(bool, u32)>, glow: WardsNoticeGlow) -> World {
            let mut world = World::new();
            let mut time = Time::<()>::default();
            time.advance_by(Duration::from_millis(DT_MS));
            world.insert_resource(time);
            world.insert_resource(glow);
            if let Some((near, tends)) = session {
                let mut wards = WardSession::default();
                wards.near = near;
                wards.dress.tends = tends;
                world.insert_resource(wards);
            }
            world
        }

        fn glow_of(glow: f32, last_near: bool, last_tends: u32) -> WardsNoticeGlow {
            WardsNoticeGlow {
                glow,
                last_near,
                last_tends,
            }
        }

        fn step(world: &mut World) -> (f32, bool, u32) {
            world.run_system_once(tick_wards_notice_glow).unwrap();
            let g = world.resource::<WardsNoticeGlow>();
            (g.glow, g.last_near, g.last_tends)
        }

        fn flashed() -> f32 {
            tick_well_glow_breath(1.0, dt())
        }

        #[test]
        fn wng1_a_flash_is_one_breath_below_full_and_quiet_decays() {
            assert!(
                flashed() > 0.0 && flashed() < 1.0,
                "a flash then one decay step"
            );
            let mut w = world(None, glow_of(0.5, false, 0));
            assert_eq!(step(&mut w), (tick_well_glow_breath(0.5, dt()), false, 0));
            let mut w = world(None, glow_of(0.0, false, 0));
            assert_eq!(step(&mut w).0, 0.0, "a dark notice stays dark");
        }

        #[test]
        fn wng1_walking_up_to_the_wards_flashes_on_the_edge_only() {
            let mut w = world(Some((true, 0)), WardsNoticeGlow::default());
            assert_eq!(step(&mut w), (flashed(), true, 0), "the near edge flashes");
            let after = flashed();
            assert_eq!(
                step(&mut w),
                (tick_well_glow_breath(after, dt()), true, 0),
                "staying near does not reflash"
            );
        }

        #[test]
        fn wng1_walking_away_never_flashes_and_coming_back_flashes_again() {
            let mut w = world(Some((false, 0)), glow_of(0.3, true, 0));
            assert_eq!(
                step(&mut w),
                (tick_well_glow_breath(0.3, dt()), false, 0),
                "leaving is quiet"
            );
            w.resource_mut::<WardSession>().near = true;
            assert_eq!(step(&mut w).0, flashed(), "back again flashes");
        }

        #[test]
        fn wng1_any_change_in_tends_flashes_even_away_from_the_wards() {
            for (last, now) in [(0, 1), (3, 4), (4, 2)] {
                let mut w = world(Some((false, now)), glow_of(0.0, false, last));
                assert_eq!(
                    step(&mut w),
                    (flashed(), false, now),
                    "tends {last} -> {now}"
                );
            }
            let mut w = world(Some((false, 2)), glow_of(0.0, false, 2));
            assert_eq!(step(&mut w), (0.0, false, 2), "same tends, no flash");
        }

        #[test]
        fn wng1_a_near_edge_and_a_tend_on_the_same_frame_flash_once_to_the_same_level() {
            let mut w = world(Some((true, 1)), WardsNoticeGlow::default());
            assert_eq!(step(&mut w), (flashed(), true, 1));
        }

        #[test]
        fn wng1_no_ward_session_reads_as_away_with_no_tends() {
            let mut w = world(None, glow_of(0.0, true, 0));
            assert_eq!(
                step(&mut w),
                (0.0, false, 0),
                "a missing session is not near"
            );
            let mut w = world(None, glow_of(0.0, false, 3));
            assert_eq!(
                step(&mut w),
                (flashed(), false, 0),
                "losing a session with tends reads as a tends change and flashes"
            );
        }

        #[test]
        fn wng1_no_time_means_the_flash_holds_at_full() {
            let mut w = world(Some((true, 0)), WardsNoticeGlow::default());
            *w.resource_mut::<Time>() = Time::<()>::default();
            assert_eq!(step(&mut w), (1.0, true, 0));
        }
    }

    /// LEAD-TESTS-1 (Lead add-on; AMEND-134 survivor `climate_visible.rs:183`). The lived hour's focus follows the
    /// nearby node's climate id, and clears when no node is near.
    #[test]
    fn lt1_focus_follows_the_nearby_node_and_clears() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.insert_resource(LivedHourBind {
            hour: shared::climate_node::LivedHour::new_demo(),
            climate: Default::default(),
            standing: Default::default(),
            week: Default::default(),
            last_line: String::new(),
            guidance_hidden: false,
            focus_id: None,
            climate_slab: None,
        });
        world.insert_resource(NearbyMercyNode::default());
        let node = world
            .spawn(MercyHarvestNode { name: "lt1", climate_id: 7, vitality: 1.0, harvests: 0, pulse: 0.0 })
            .id();
        world.resource_mut::<NearbyMercyNode>().entity = Some(node);
        world.run_system_once(focus_lived_hour_on_nearby).unwrap();
        assert_eq!(world.resource::<LivedHourBind>().focus_id, Some(7), "near a node: focus is its climate id");
        world.resource_mut::<NearbyMercyNode>().entity = None;
        world.run_system_once(focus_lived_hour_on_nearby).unwrap();
        assert_eq!(world.resource::<LivedHourBind>().focus_id, None, "no node near: focus clears");
    }
}

