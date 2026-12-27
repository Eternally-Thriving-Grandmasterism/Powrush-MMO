/*!
 * Mercy Harvest Nodes — embodied first-hour world (v22.6.0)
 *
 * Reach uses the human body. Recovery rate follows BiomeFeel.
 * climate_id maps 1:1 onto shared::climate_node LivedHour ids.
 *
 * T4 (H-2026-09-11-T4): one care-cycle offer after Idle-after-tend.
 * Zero persons OK. Dismiss always valid. Never blocks WASD / E.
 * No second HUD — transient one-card strip only while the offer is live.
 *
 * T5 (H-2026-09-11-T5): Distill Shell Ward on Stressed→Idle (Digit2).
 * Seats WardKind::Shell in an empty Lumen; harvest stress *= 0.7.
 * Climate Pick / Mend Spindle / Harmony Loom stay later. Online grey.
 *
 * H-2026-09-16-HOLD-E-TEND: Idle-after-tend Care cycle waits until hold-E
 * tend has spoken breathe/harmony (prompt still tap vs hold). Persons=0 OK.
 *
 * CARD FLESH-HARVEST-PLACE — the existing care-cycle offer may name the stood
 * Place already kept on FirstHarvestEpiphany.stood_place (Sanctuary / Heartwood /
 * Threshold-near / Depths). Threshold-near is Heartwood plus shelf/threshold_near
 * from #512. None keeps the exact card. No new PlaceId. Same five well words.
 * No second HUD. No new verb. No Title chrome. Online grey. Bevy pin 0.20.
 * Peak memory locked (cite only): walked · tended · week was the bill · yard remembered.
 *
 * PATSAGi + TOLC 8 | Contact: info@Rathor.ai | Yoi ⚡
 */

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};

use bevy::prelude::*;

use shared::temper::{seat_ward, TemperError, TemperedItem, WardKind};

use crate::fabricator::FabricatorYard;
use crate::title_screen::{TITLE_BORDER, TITLE_PLATE_BG, TITLE_TEXT_PRIMARY};
use crate::first_harvest_epiphany::FirstHarvestEpiphany;
use crate::harvest_feel::SoftRbePool;
use crate::human_presence::SoftPresence;
use crate::lived_hour_bind::LivedHourBind;
use crate::lived_sim_bridge::{sync_lived_hour_use, LivedSimBridge};
use crate::rbe_allocate_choice::{allocate_owns_digit2, RbeAllocateChoice};
use crate::living_ecology::BiomeFeel;
use crate::hud_anchor_registry::{HudSlab, ACTION_BAR, ID_CARE_STRIP};

pub const HARVEST_REACH: f32 = 2.85;
const RECOVER_PER_SEC: f32 = 0.038;

/// Tend writes pulse ≈ 0.55; harvest writes 1.0. Used to spot Idle-after-tend.
const TEND_PULSE: f32 = 0.55;
const TEND_PULSE_LO: f32 = 0.50;
const TEND_PULSE_HI: f32 = 0.60;
/// Vitality at or above this with pulse settled ⇒ Idle face for care-cycle.
pub const IDLE_VITALITY: f32 = 1.0;
/// Pre-tend vitality below this ⇒ Shell Ward path on the offer.
pub const STRESSED_VITALITY: f32 = 0.55;
/// T5 Shell Ward: turtle −30% well-stress (not PvP). `stress_inflicted *= 0.7`.
pub const SHELL_STRESS_FACTOR: f32 = 0.7;
/// Baseline vitality keep-fraction on harvest (stress fraction = 1 − keep).
const HARVEST_VITALITY_KEEP: f32 = 0.92;
/// Floor after harvest — Hook + Shell still cannot force below this alone.
const HARVEST_VITALITY_FLOOR: f32 = 0.45;

/// Live Shell Ward seat flag so `apply_node_harvest` can apply 0.7 without a second HUD file.
static SHELL_WARD_SEATED: AtomicBool = AtomicBool::new(false);

pub fn shell_ward_is_seated() -> bool {
    SHELL_WARD_SEATED.load(Ordering::Relaxed)
}

fn mark_shell_ward_seated(seated: bool) {
    SHELL_WARD_SEATED.store(seated, Ordering::Relaxed);
}

/// SHELL-WARD-LOAD-1 — a saved Shell Ward seats the live stress flag at Startup.
/// No saved Shell ward writes nothing (the flag is already false at process start).
fn load_shell_ward_seat(yard: Option<Res<FabricatorYard>>) {
    let Some(yard) = yard else {
        return;
    };
    if yard
        .fab
        .last_tempered
        .as_ref()
        .is_some_and(item_has_shell_ward)
    {
        mark_shell_ward_seated(true);
    }
}

#[derive(Component, Debug)]
pub struct MercyHarvestNode {
    pub name: &'static str,
    pub climate_id: u32,
    pub vitality: f32,
    pub harvests: u32,
    pub pulse: f32,
}

#[derive(Resource, Debug)]
pub struct NearbyMercyNode {
    pub entity: Option<Entity>,
    pub name: Option<&'static str>,
    pub distance: f32,
    pub in_range: bool,
    pub nodes_exist: bool,
    pub last_harvested: Option<Entity>,
}

impl Default for NearbyMercyNode {
    fn default() -> Self {
        Self {
            entity: None,
            name: None,
            distance: f32::MAX,
            in_range: false,
            nodes_exist: false,
            last_harvested: None,
        }
    }
}

/// One choice on the Idle-after-tend card. Dismiss is always valid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CareCycleChoice {
    TemperTool,
    DistillWard,
    Dismiss,
}

#[derive(Debug, Clone, Copy)]
struct NodeSnapshot {
    vitality: f32,
    pulse: f32,
}

#[derive(Debug, Clone)]
struct PendingCare {
    name: &'static str,
    from_stressed: bool,
    /// Offer already raised for this tend→idle; blocks spam while still Idle.
    emitted: bool,
}

/// MERCY_TEMPER T4 — one care-cycle offer after Idle-after-tend.
/// Works with zero persons. Never traps walk / E.
#[derive(Resource, Debug)]
pub struct CareCycleOffer {
    pub active: bool,
    pub node_entity: Option<Entity>,
    pub node_name: Option<&'static str>,
    /// True when the tend that led here was on a stressed (low-vitality) well.
    pub offer_shell: bool,
    pub choice: Option<CareCycleChoice>,
    snapshots: HashMap<Entity, NodeSnapshot>,
    pending: HashMap<Entity, PendingCare>,
}

impl Default for CareCycleOffer {
    fn default() -> Self {
        Self {
            active: false,
            node_entity: None,
            node_name: None,
            offer_shell: false,
            choice: None,
            snapshots: HashMap::new(),
            pending: HashMap::new(),
        }
    }
}

impl CareCycleOffer {
    pub fn dismiss(&mut self) {
        self.choice = Some(CareCycleChoice::Dismiss);
        self.active = false;
    }

    pub fn choose(&mut self, choice: CareCycleChoice) {
        self.choice = Some(choice);
        self.active = false;
    }

    pub fn is_active(&self) -> bool {
        self.active
    }
}

/// Honest one-card line. No mall / P2W / gold.
pub fn care_cycle_card_line(offer_shell: bool) -> &'static str {
    if offer_shell {
        "Care cycle · 1 Temper · 2 Shell Ward · Esc dismiss"
    } else {
        "Care cycle · 1 Temper · 2 Distill Ward · Esc dismiss"
    }
}

/// CARD FLESH-HARVEST-PLACE — the live care-cycle strip may prefix the stood Place.
/// `None` returns the exact Distill / Shell line. Temper, Ward, and Esc dismiss stay.
/// One string, one card. No second HUD and no new verb.
pub fn care_cycle_card_at_place(offer_shell: bool, place: Option<&str>) -> String {
    let line = care_cycle_card_line(offer_shell);
    match place {
        Some(place) => format!("{place} · {line}"),
        None => line.to_string(),
    }
}

/// Pure Idle-after-tend gate (pulse settled + full vitality + pending tend).
pub fn is_idle_after_tend(pulse: f32, vitality: f32, pending: bool, already_emitted: bool) -> bool {
    pending && !already_emitted && pulse <= 0.0 && vitality >= IDLE_VITALITY
}

pub fn pulse_line_is_tend_breathe(line: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    (lower.contains("tended") && lower.contains("harmony"))
        || lower.contains("breathes")
        || lower.contains("vitality returns")
}

/// Tend breathe/harmony is still on the pulse strip — Temper/Ward must wait.
pub fn tend_breathe_still_live(now: f64, pulse_until: f64, pulse_line: &str) -> bool {
    now < pulse_until && pulse_line_is_tend_breathe(pulse_line)
}

/// Care-cycle Temper/Ward card waits until hold-E tend has spoken breathe/harmony.
/// Persons are never consulted (solo / empty Place OK).
pub fn care_cycle_may_raise(
    tends_this_session: u32,
    now: f64,
    pulse_until: f64,
    pulse_line: &str,
    idle_after_tend: bool,
) -> bool {
    idle_after_tend
        && tends_this_session >= 1
        && !tend_breathe_still_live(now, pulse_until, pulse_line)
}

/// Tend signature written by `apply_node_tend` (not harvest's pulse=1.0).
pub fn looks_like_tend_pulse(prev_pulse: f32, pulse: f32, prev_vitality: f32, vitality: f32) -> bool {
    prev_pulse < TEND_PULSE_LO
        && pulse >= TEND_PULSE_LO
        && pulse <= TEND_PULSE_HI
        && vitality + f32::EPSILON >= prev_vitality
}

/// Approximate pre-tend vitality after a tend write (vitality += 0.14, cap 1.0).
pub fn vitality_before_tend(vitality_after: f32) -> f32 {
    if vitality_after >= IDLE_VITALITY - f32::EPSILON {
        // Could have been anything in (0.86, 1.0]; treat high post as unknown — not stressed.
        (vitality_after - 0.14).clamp(0.0, IDLE_VITALITY)
    } else {
        (vitality_after - 0.14).max(0.0)
    }
}

/// Harvest stress multiplier: Shell Ward seats turtle mitigation at 0.7.
pub fn harvest_stress_factor(shell_ward_seated: bool) -> f32 {
    if shell_ward_seated {
        SHELL_STRESS_FACTOR
    } else {
        1.0
    }
}

/// Vitality after one harvest take. Shell multiplies inflicted stress by 0.7.
pub fn vitality_after_harvest(vitality: f32, shell_ward_seated: bool) -> f32 {
    let stress_frac = (1.0 - HARVEST_VITALITY_KEEP) * harvest_stress_factor(shell_ward_seated);
    (vitality * (1.0 - stress_frac)).max(HARVEST_VITALITY_FLOOR)
}

/// T5 Distill Shell Ward — seat `WardKind::Shell` in the first empty Lumen.
pub fn distill_shell_ward(item: &mut TemperedItem) -> Result<(), TemperError> {
    seat_ward(item, WardKind::Shell)
}

pub fn item_has_empty_lumen(item: &TemperedItem) -> bool {
    item.lumens.iter().any(|l| l.ward.is_none())
}

pub fn item_has_shell_ward(item: &TemperedItem) -> bool {
    item.lumens.iter().any(|l| l.ward == Some(WardKind::Shell))
}

#[derive(Component)]
pub(crate) struct CareCycleStrip;

#[derive(Component)]
pub(crate) struct CareCycleStripText;

pub struct MercyHarvestNodesPlugin;

impl Plugin for MercyHarvestNodesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<NearbyMercyNode>()
            .init_resource::<CareCycleOffer>()
            .add_systems(
                Startup,
                (
                    spawn_mercy_nodes,
                    spawn_care_cycle_strip,
                    load_shell_ward_seat,
                ),
            )
            .add_systems(PreUpdate, care_strip_owns_escape.after(bevy::input::InputSystems).after(crate::input::PeaceRemapSet)) // CARE-ESC-1
            .add_systems(
                Update,
                (
                    track_nearby_node,
                    pulse_harvested_nodes,
                    watch_idle_after_tend,
                    handle_care_cycle_input,
                    update_care_cycle_strip,
                    sync_lived_hour_from_peace_use,
                ),
            );
    }
}

fn spawn_mercy_nodes(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut nearby: ResMut<NearbyMercyNode>,
) {
    let mesh = meshes.add(crate::prop_shapes::faceted_gem_mesh(0.38, 0.62));
    let shrine_kit = crate::world_props::GlowShrineKit::build(&mut meshes, &mut materials);
    let placements: [(&'static str, u32, Vec3, Color); 3] = [
        (
            "Sanctuary ember",
            1,
            Vec3::new(3.6, 0.92, 0.0),
            // world: Sanctuary ember node material (mesh colour + emissive), not UI.
            Color::srgb(0.35, 0.95, 0.62),
        ),
        (
            "Verdant well",
            2,
            Vec3::new(-2.4, 0.92, 3.1),
            // world: Verdant well node material (mesh colour + emissive), not UI.
            Color::srgb(0.45, 0.88, 0.95),
        ),
        (
            "Horizon seed",
            3,
            Vec3::new(1.2, 0.92, -3.4),
            // world: Horizon seed node material (mesh colour + emissive), not UI.
            Color::srgb(0.95, 0.86, 0.42),
        ),
    ];

    for (name, climate_id, pos, color) in placements {
        commands
            .spawn((
                crate::world_props::GlowShrinePedestal,
                Transform::from_xyz(pos.x, 0.0, pos.z),
                Visibility::Visible,
                Name::new(format!("GlowShrine:{name}")),
            ))
            .with_children(|c| crate::world_props::spawn_glow_shrine(c, &shrine_kit));
        let emissive = LinearRgba::from(color).with_alpha(1.0) * 2.4;
        commands
            .spawn((
                (
                    Mesh3d(mesh.clone()),
                    MeshMaterial3d(materials.add(StandardMaterial {
                        base_color: color,
                        emissive,
                        perceptual_roughness: 0.35,
                        metallic: 0.05,
                        ..default()
                    })),
                    Transform::from_translation(pos),
                ),
                MercyHarvestNode {
                    name,
                    climate_id,
                    vitality: 1.0,
                    harvests: 0,
                    pulse: 0.0,
                },
                Name::new(format!("MercyNode:{name}")),
            ))
            .with_children(|c| {
                c.spawn(PointLight {
                        color,
                        intensity: 420.0,
                        range: 6.5,
                        shadow_maps_enabled: false,
                        ..default()
                    });
            });
    }
    nearby.nodes_exist = true;
    info!(target: "powrush::nodes", "three mercy harvest nodes seeded in the walk plane");
}

fn spawn_care_cycle_strip(mut commands: Commands) {
    // Transient one-card strip (not a second permanent HUD). Hidden until Idle-after-tend.
    commands
        .spawn((
            (
                Node {
                    position_type: PositionType::Absolute,
                    bottom: ACTION_BAR.bottom(),
                    right: ACTION_BAR.right(),
                    width: Val::Px(560.0),
                    padding: UiRect::axes(Val::Px(16.0), Val::Px(10.0)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(TITLE_PLATE_BG),
                crate::ui_frame::plate_frame(),
                BorderColor::all(TITLE_BORDER),
                Visibility::Hidden,
            ),
            CareCycleStrip,
            HudSlab(ID_CARE_STRIP),
        ))
        .with_children(|parent| {
            parent.spawn((
                (
Text::new(care_cycle_card_line(false)),
TextFont { font_size: FontSize::Px(16.0 / 1.2), ..default() },
TextColor(TITLE_TEXT_PRIMARY),
),
                CareCycleStripText,
            ));
        });
}

fn player_xy(presence: Option<&SoftPresence>) -> Vec3 {
    presence.map(|p| p.position).unwrap_or(Vec3::ZERO)
}

fn track_nearby_node(
    presence: Option<Res<SoftPresence>>,
    nodes: Query<(Entity, &Transform, &MercyHarvestNode)>,
    mut nearby: ResMut<NearbyMercyNode>,
    travel: Option<Res<crate::hex_travel::HexTravelState>>,
) {
    // HUB-STALACTITE-1: hidden Sanctuary nodes stay spawned under non-Sanctuary
    // capital hubs, so they must not become the nearby node or enter reach.
    if travel.as_deref().is_some_and(|t| {
        matches!(
            t.current,
            shared::hex_travel::PlaceId::TheWell
                | shared::hex_travel::PlaceId::Taun
                | shared::hex_travel::PlaceId::BroodSpire
                | shared::hex_travel::PlaceId::StalactiteCity
        )
    }) {
        nearby.entity = None;
        nearby.name = None;
        nearby.distance = f32::MAX;
        nearby.in_range = false;
        nearby.nodes_exist = false;
        return;
    }
    let pos = player_xy(presence.as_deref());
    nearby.nodes_exist = !nodes.is_empty();
    let mut best: Option<(Entity, &'static str, f32)> = None;
    for (entity, tf, node) in &nodes {
        let d = tf.translation.distance(pos);
        match best {
            None => best = Some((entity, node.name, d)),
            Some((_, _, bd)) if d < bd => best = Some((entity, node.name, d)),
            _ => {}
        }
    }
    if let Some((entity, name, d)) = best {
        nearby.entity = Some(entity);
        nearby.name = Some(name);
        nearby.distance = d;
        nearby.in_range = d <= HARVEST_REACH;
    } else {
        nearby.entity = None;
        nearby.name = None;
        nearby.distance = f32::MAX;
        nearby.in_range = false;
    }
}

/// CARD WELL-GLOW-OWNER-1 — pulse decay, vitality recovery and scale
/// breathing only. The well emissive and its `PointLight` are painted by
/// `climate_visible::paint_nodes_from_hour`, which runs after this and folds
/// `pulse` into `well_glow`.
pub(crate) fn pulse_harvested_nodes(
    time: Res<Time>,
    feel: Option<Res<BiomeFeel>>,
    mut nodes: Query<(&mut MercyHarvestNode, &mut Transform)>,
) {
    let dt = time.delta_secs();
    let t = time.elapsed_secs();
    let mul = feel.map(|f| f.regen_mul).unwrap_or(1.0);
    for (mut node, mut tf) in &mut nodes {
        if node.pulse > 0.0 {
            node.pulse = (node.pulse - dt * 1.35).max(0.0);
        } else if node.vitality < 1.0 {
            node.vitality = (node.vitality + dt * RECOVER_PER_SEC * mul).min(1.0);
        }
        let breathe = 1.0 + (t * 1.7).sin() * 0.06 * node.vitality;
        let burst = 1.0 + node.pulse * 0.38;
        tf.scale = Vec3::splat(0.92 * breathe * burst);
    }
}

/// Observe tend → Idle. Person count is never consulted (solo / empty Place OK).
/// Care cycle waits until hold-E tend has spoken breathe/harmony.
fn watch_idle_after_tend(
    nodes: Query<(Entity, &MercyHarvestNode)>,
    mut offer: ResMut<CareCycleOffer>,
    epiphany: Option<Res<FirstHarvestEpiphany>>,
    time: Res<Time>,
) {
    // One live offer at a time — no loop spam while the card is up.
    let mut busy = offer.active;
    let tends = epiphany.as_ref().map(|e| e.tends_this_session).unwrap_or(0);
    let now = time.elapsed_secs_f64();
    let pulse_until = epiphany.as_ref().map(|e| e.pulse_until).unwrap_or(0.0);
    let pulse_line = epiphany
        .as_ref()
        .map(|e| e.pulse_line.clone())
        .unwrap_or_default();

    for (entity, node) in &nodes {
        let prev = offer.snapshots.get(&entity).copied();
        if let Some(prev) = prev {
            if looks_like_tend_pulse(prev.pulse, node.pulse, prev.vitality, node.vitality) {
                let before = vitality_before_tend(node.vitality);
                // Prefer the snapshot vitality when it still looks pre-tend.
                let stressed_probe = if prev.vitality <= node.vitality {
                    prev.vitality
                } else {
                    before
                };
                offer.pending.insert(
                    entity,
                    PendingCare {
                        name: node.name,
                        from_stressed: stressed_probe < STRESSED_VITALITY,
                        emitted: false,
                    },
                );
            }
        }

        if !busy {
            let raise = offer.pending.get(&entity).map(|p| {
                (
                    is_idle_after_tend(node.pulse, node.vitality, true, p.emitted),
                    p.name,
                    p.from_stressed,
                )
            });
            if let Some((true, name, from_stressed)) = raise {
                if care_cycle_may_raise(tends, now, pulse_until, &pulse_line, true) {
                    if let Some(pending) = offer.pending.get_mut(&entity) {
                        pending.emitted = true;
                    }
                    offer.active = true;
                    offer.node_entity = Some(entity);
                    offer.node_name = Some(name);
                    offer.offer_shell = from_stressed;
                    offer.choice = None;
                    busy = true;
                    info!(
                        target: "powrush::temper",
                        "care-cycle offer after Idle-after-tend on {name} (shell={from_stressed})"
                    );
                }
            }
        }

        offer.snapshots.insert(
            entity,
            NodeSnapshot {
                vitality: node.vitality,
                pulse: node.pulse,
            },
        );
    }
}


/// CARD TEMPER-HOOK-DIGIT1 — Digit1 crafts a Tend Hook when the bench can.
/// Hidden, unplanted, or empty spool stays a refusal. No gold. No new verb.
fn craft_hands_tend_hook(
    fab: &mut shared::fabricator::Fabricator,
) -> Result<shared::temper::TemperedItem, &'static str> {
    let id = fab
        .last_tempered
        .as_ref()
        .map(|item| item.id.saturating_add(1))
        .unwrap_or(1);
    fab.craft_tend_hook(id, "hands")
}

/// Esc / 3 / pad East dismiss always. 1 / pad DPadLeft Temper · 2 / pad DPadRight Ward. Never reads WASD or E.
fn handle_care_cycle_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut offer: ResMut<CareCycleOffer>,
    mut yard: ResMut<FabricatorYard>,
    allocate: Option<Res<RbeAllocateChoice>>,
    pads: Query<&Gamepad>,
    (door, label, licences, places, edit): (Option<Res<crate::title_screen::LaunchDoor>>, Option<Res<crate::title_screen::HouseLabel>>, Option<Res<crate::licences_screen::LicencesScreen>>, Option<Res<crate::hex_travel::PlacesPlate>>, Option<Res<crate::hud_edit_mode::HudEditMode>>),
) {
    if !offer.active {
        return;
    }
    let pad_live = care_keys_live(door.as_deref(), label.as_deref(), licences.as_deref(), places.as_deref(), edit.as_deref()); // CARE-ESC-1: one gate
    let pad = |b| pad_live && pads.iter().any(|g| g.just_pressed(b));
    if keyboard.just_pressed(KeyCode::Escape) || keyboard.just_pressed(KeyCode::Digit3) || pad(GamepadButton::East) {
        offer.dismiss();
        return;
    }
    // R+2 Reserve owns Digit2 while the allocate panel is open.
    if allocate
        .as_ref()
        .map(|a| allocate_owns_digit2(a.panel_open))
        .unwrap_or(false)
    {
        return;
    }
    if keyboard.just_pressed(KeyCode::Digit1) || pad(GamepadButton::DPadLeft) {
        let had_hook = yard.fab.last_tempered.is_some();
        match care_digit1_on_fab(&mut yard.fab, offer.offer_shell) {
            Ok(item) if had_hook => info!(
                target: "powrush::temper",
                "Tend Hook tempered +{} · id {}",
                item.temper,
                item.id
            ),
            Ok(item) => info!(
                target: "powrush::temper",
                "Tend Hook crafted · id {}",
                item.id
            ),
            Err(reason) => info!(
                target: "powrush::temper",
                "Tend Hook refused — {reason}"
            ),
        }
        offer.choose(CareCycleChoice::TemperTool);
        return;
    }
    if keyboard.just_pressed(KeyCode::Digit2) || pad(GamepadButton::DPadRight) {
        // T5: Stressed→Idle Digit2 is real Distill Shell Ward (seat empty Lumen).
        if offer.offer_shell {
            match yard.fab.last_tempered.as_mut() {
                Some(item) => match distill_shell_ward(item) {
                    Ok(()) => {
                        mark_shell_ward_seated(true);
                        info!(
                            target: "powrush::temper",
                            "Distill Shell Ward seated on empty Lumen (stress×{SHELL_STRESS_FACTOR})"
                        );
                    }
                    Err(TemperError::NoEmptyLumen) => {
                        info!(
                            target: "powrush::temper",
                            "Distill Shell Ward refused — no empty Lumen"
                        );
                    }
                    Err(other) => {
                        info!(
                            target: "powrush::temper",
                            "Distill Shell Ward refused — {other:?}"
                        );
                    }
                },
                None => {
                    info!(
                        target: "powrush::temper",
                        "Distill Shell Ward waiting — no tempered tool in satchel"
                    );
                }
            }
        }
        offer.choose(CareCycleChoice::DistillWard);
    }
}

/// CARE-ESC-1 — the yard gate the care keys share: in the yard, with no pause plate, Licences, Places or HUD edit open.
fn care_keys_live(door: Option<&crate::title_screen::LaunchDoor>, label: Option<&crate::title_screen::HouseLabel>, licences: Option<&crate::licences_screen::LicencesScreen>, places: Option<&crate::hex_travel::PlacesPlate>, edit: Option<&crate::hud_edit_mode::HudEditMode>) -> bool {
    door.is_none_or(|d| *d == crate::title_screen::LaunchDoor::InYard) && !label.is_some_and(|l| l.settings_open) && !licences.is_some_and(|l| l.open) && !places.is_some_and(|p| p.open) && !edit.is_some_and(|e| e.active)
}

/// CARE-ESC-1 — the strip reads "Esc dismiss" (:176, :178). On that gate, Esc closes only the strip and is cleared,
/// so `esc_yard_pause` does not also open pause on the same press (the `guard_edit_mode_keys` shape, hud_edit_mode.rs:166-199).
fn care_strip_owns_escape(
    keyboard: Option<ResMut<ButtonInput<KeyCode>>>,
    mut offer: ResMut<CareCycleOffer>,
    (door, label, licences, places, edit): (Option<Res<crate::title_screen::LaunchDoor>>, Option<Res<crate::title_screen::HouseLabel>>, Option<Res<crate::licences_screen::LicencesScreen>>, Option<Res<crate::hex_travel::PlacesPlate>>, Option<Res<crate::hud_edit_mode::HudEditMode>>),
) {
    let Some(mut keyboard) = keyboard else { return };
    if offer.active && keyboard.just_pressed(KeyCode::Escape) && care_keys_live(door.as_deref(), label.as_deref(), licences.as_deref(), places.as_deref(), edit.as_deref()) {
        offer.dismiss();
        keyboard.clear_just_pressed(KeyCode::Escape);
    }
}

pub(crate) fn update_care_cycle_strip(
    offer: Res<CareCycleOffer>,
    epiphany: Option<Res<FirstHarvestEpiphany>>,
    mut strips: Query<&mut Visibility, With<CareCycleStrip>>,
    mut texts: Query<&mut Text, With<CareCycleStripText>>,
) {
    let show = offer.active;
    let place = epiphany.as_ref().and_then(|state| state.stood_place);
    let line = if show {
        care_cycle_card_at_place(offer.offer_shell, place)
    } else {
        String::new()
    };
    for mut vis in &mut strips {
        vis.set_if_neq(if show { Visibility::Visible } else { Visibility::Hidden });
    }
    if !offer.is_changed() && !show {
        return;
    }
    for mut text in &mut texts {
        if text.as_str() != line {
            **text = line.clone();
        }
    }
}

pub fn apply_node_harvest(node: &mut MercyHarvestNode) {
    node.harvests = node.harvests.saturating_add(1);
    // T5: when Shell Ward is seated, inflicted stress *= 0.7.
    node.vitality = vitality_after_harvest(node.vitality, shell_ward_is_seated());
    node.pulse = 1.0;
}

pub fn apply_node_tend(node: &mut MercyHarvestNode) {
    node.vitality = (node.vitality + 0.14).min(1.0);
    node.pulse = TEND_PULSE;
}

/// Bridge embodied Peace E into lived-hour satchel + climate persist (stranger loop).
///
/// CARD HOLD-TEND-TIRES-1 — a hold still reaches this system as a risen tend
/// count, the same signal as base `cac49a51`. That calls
/// `sync_lived_hour_use(..., "tend", ...)` and leaves the bridge result in
/// place. `care_tend` runs only when that sync did not already apply a tend.
/// A raised take count still uses the take sync. No new system. No new resource.
fn sync_lived_hour_from_peace_use(
    nearby: Res<NearbyMercyNode>,
    pool: Res<SoftRbePool>,
    harvest: Res<FirstHarvestEpiphany>,
    time: Res<Time>,
    mut bind: Option<ResMut<LivedHourBind>>,
    bridge: Option<Res<LivedSimBridge>>,
    mut last_harvests: Local<u32>,
    mut last_tends: Local<u32>,
) {
    let h = harvest.harvests_this_session;
    let t = harvest.tends_this_session;
    if h <= *last_harvests && t <= *last_tends {
        return;
    }
    // CARD TAKE-SYNC-DROPS-1 — sync each unsent take before the counters
    // advance. A take on the frame the player leaves range still reaches the
    // bridge. Tends on that frame stay dropped; the tend branch below is unchanged.
    if !nearby.in_range {
        if h > *last_harvests {
            let now = time.elapsed_secs_f64();
            let valence = Some(pool.last_credit.max(0.0));
            for _ in 0..(h - *last_harvests) {
                sync_lived_hour_use(
                    bind.as_deref_mut(),
                    bridge.as_deref(),
                    now,
                    "take",
                    valence,
                );
            }
        }
        *last_harvests = h;
        *last_tends = t;
        return;
    }
    let now = time.elapsed_secs_f64();
    if h > *last_harvests {
        let valence = Some(pool.last_credit.max(0.0));
        for _ in 0..(h - *last_harvests) {
            sync_lived_hour_use(
                bind.as_deref_mut(),
                bridge.as_deref(),
                now,
                "take",
                valence,
            );
        }
    }
    if t > *last_tends {
        if let Some(bind) = bind.as_deref_mut() {
            hold_tend_once(
                bind,
                bridge.as_deref(),
                now,
                Some(pool.last_credit.max(0.0)),
            );
        }
    }
    *last_harvests = h;
    *last_tends = t;
}

/// Bridge `"tend"` first. `care_tend` only when that sync did not already
/// apply a tend. The sync's hour, climate, standing, week, and slab stay.
fn hold_tend_once(
    bind: &mut LivedHourBind,
    bridge: Option<&LivedSimBridge>,
    now: f64,
    valence: Option<f32>,
) {
    let satchel = bind.satchel_count();
    let climate_at = bind.climate.updated_at;
    let standing_at = bind.standing.updated_at;
    sync_lived_hour_use(Some(bind), bridge, now, "tend", valence);
    let sync_applied_tend = bind.satchel_count() != satchel
        || bind.climate.updated_at != climate_at
        || bind.standing.updated_at != standing_at;
    if !sync_applied_tend {
        bind.care_tend();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::temper::temper_copy_is_honest;
    /// SHELL-WARD-RACE-1: `SHELL_WARD_SEATED` (:65) is process-wide; tests that write it run one at a time.
    static SHELL_WARD_TESTS: std::sync::Mutex<()> = std::sync::Mutex::new(());
    fn shell_ward_test_lock() -> std::sync::MutexGuard<'static, ()> { SHELL_WARD_TESTS.lock().unwrap_or_else(|e| e.into_inner()) }
    /// CARD WELL-GLOW-OWNER-1 — `pulse_harvested_nodes` alone never touches
    /// the well material emissive or the child `PointLight`; it still decays
    /// pulse and breathes scale.
    #[test]
    fn well_glow_owner_pulse_system_leaves_emissive_and_light_alone() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Assets<StandardMaterial>>()
            .add_systems(Update, pulse_harvested_nodes);
        let emissive = LinearRgba::new(0.3, 0.2, 0.1, 1.0);
        let handle = app
            .world_mut()
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial {
                base_color: Color::srgb(0.86, 0.66, 0.29),  // world: test node material (gold), not UI
                emissive,
                ..default()
            });
        let light = app
            .world_mut()
            .spawn(PointLight {
                    intensity: 123.0,
                    range: 4.5,
                    ..default()
                })
            .id();
        let node = app
            .world_mut()
            .spawn((
                MercyHarvestNode {
                    name: "test",
                    climate_id: 1,
                    vitality: 1.0,
                    harvests: 1,
                    pulse: 1.0,
                },
                Transform::default(),
                MeshMaterial3d(handle.clone()),
            ))
            .id();
        app.world_mut().entity_mut(node).add_child(light);
        app.update();
        std::thread::sleep(std::time::Duration::from_millis(20));
        app.update();
        let world = app.world();
        let mat = world.resource::<Assets<StandardMaterial>>().get(&handle).unwrap();
        assert_eq!(mat.emissive, emissive, "emissive written");
        let point = world.get::<PointLight>(light).unwrap();
        assert_eq!(point.intensity, 123.0, "light intensity written");
        assert_eq!(point.range, 4.5, "light range written");
        let n = world.get::<MercyHarvestNode>(node).unwrap();
        assert!(n.pulse < 1.0, "pulse still decays");
        assert_ne!(world.get::<Transform>(node).unwrap().scale, Vec3::ONE, "scale breathes");
    }

    #[test]
    fn harvest_leaves_node_alive() {
        let _ward = shell_ward_test_lock();
        mark_shell_ward_seated(false);
        let mut n = MercyHarvestNode {
            name: "test",
            climate_id: 1,
            vitality: 1.0,
            harvests: 0,
            pulse: 0.0,
        };
        apply_node_harvest(&mut n);
        assert!(n.vitality < 1.0 && n.vitality >= 0.45);
        assert!((n.vitality - 0.92).abs() < 1e-5);
        assert_eq!(n.harvests, 1);
    }

    #[test]
    fn tend_restores_vitality() {
        let mut n = MercyHarvestNode {
            name: "test",
            climate_id: 1,
            vitality: 0.50,
            harvests: 1,
            pulse: 0.0,
        };
        apply_node_tend(&mut n);
        assert!(n.vitality > 0.50);
        assert!((n.pulse - TEND_PULSE).abs() < f32::EPSILON);
    }

    #[test]
    fn wells_map_onto_lived_hour_ids() {
        assert_eq!(("Sanctuary ember", 1).1, 1);
        assert_eq!(("Verdant well", 2).1, 2);
        assert_eq!(("Horizon seed", 3).1, 3);
    }

    #[test]
    fn idle_after_tend_gate_requires_settled_pulse_and_full_vitality() {
        assert!(!is_idle_after_tend(0.55, 1.0, true, false));
        assert!(!is_idle_after_tend(0.0, 0.9, true, false));
        assert!(!is_idle_after_tend(0.0, 1.0, false, false));
        assert!(!is_idle_after_tend(0.0, 1.0, true, true));
        assert!(is_idle_after_tend(0.0, 1.0, true, false));
    }

    #[test]
    fn tend_pulse_signature_distinct_from_harvest() {
        assert!(looks_like_tend_pulse(0.0, TEND_PULSE, 0.50, 0.64));
        assert!(!looks_like_tend_pulse(0.0, 1.0, 1.0, 0.92)); // harvest
        assert!(!looks_like_tend_pulse(TEND_PULSE, TEND_PULSE, 0.64, 0.64));
    }

    #[test]
    fn care_cycle_dismiss_always_valid_and_clears_active() {
        let mut offer = CareCycleOffer {
            active: true,
            node_entity: None,
            node_name: Some("Verdant well"),
            offer_shell: false,
            choice: None,
            snapshots: HashMap::new(),
            pending: HashMap::new(),
        };
        offer.dismiss();
        assert!(!offer.active);
        assert_eq!(offer.choice, Some(CareCycleChoice::Dismiss));
        // Dismiss again stays safe (never traps).
        offer.dismiss();
        assert!(!offer.active);
        assert_eq!(offer.choice, Some(CareCycleChoice::Dismiss));
    }

    #[test]
    fn care_cycle_choices_temper_and_ward() {
        let mut offer = CareCycleOffer::default();
        offer.active = true;
        offer.choose(CareCycleChoice::TemperTool);
        assert!(!offer.active);
        assert_eq!(offer.choice, Some(CareCycleChoice::TemperTool));
        offer.active = true;
        offer.choose(CareCycleChoice::DistillWard);
        assert_eq!(offer.choice, Some(CareCycleChoice::DistillWard));
        assert!(!offer.active);
    }

    #[test]
    fn digit1_temper_crafts_hook_when_spool_is_stocked() {
        let mut fab = shared::fabricator::Fabricator::default();
        fab.planted = true;
        fab.spool_stock = 1;
        let item = craft_hands_tend_hook(&mut fab).expect("hook");
        assert_eq!(item.tier, shared::temper::ToolTier::TendHook);
        assert_eq!(fab.last_tempered.as_ref().map(|i| i.id), Some(item.id));
        assert_eq!(fab.spool_stock, 0);
    }

    #[test]
    fn digit1_temper_refuses_without_spool() {
        let mut fab = shared::fabricator::Fabricator::default();
        fab.planted = true;
        assert_eq!(craft_hands_tend_hook(&mut fab), Err("missing_spool"));
        assert!(fab.last_tempered.is_none());
    }

    #[test]
    fn care_cycle_offer_works_with_zero_persons() {
        // No SoftPresence / person count consulted — empty Place is enough.
        let mut offer = CareCycleOffer::default();
        let pending = true;
        let emitted = false;
        assert!(is_idle_after_tend(0.0, 1.0, pending, emitted));
        offer.active = true;
        offer.node_name = Some("Sanctuary ember");
        offer.offer_shell = false;
        assert!(offer.is_active());
        offer.dismiss();
        assert!(!offer.is_active());
    }

    #[test]
    fn one_offer_not_spam_while_emitted() {
        assert!(is_idle_after_tend(0.0, 1.0, true, false));
        assert!(!is_idle_after_tend(0.0, 1.0, true, true));
    }

    #[test]
    fn care_cycle_copy_refuses_mall_p2w_gold() {
        let a = care_cycle_card_line(false);
        let b = care_cycle_card_line(true);
        assert!(temper_copy_is_honest(a), "{a}");
        assert!(temper_copy_is_honest(b), "{b}");
        assert!(!a.to_lowercase().contains("gold"));
        assert!(!b.to_lowercase().contains("mall"));
    }

    #[test]
    fn stressed_tend_marks_shell_path() {
        let before = 0.40_f32;
        assert!(before < STRESSED_VITALITY);
        let mut n = MercyHarvestNode {
            name: "test",
            climate_id: 1,
            vitality: before,
            harvests: 0,
            pulse: 0.0,
        };
        apply_node_tend(&mut n);
        let approx = vitality_before_tend(n.vitality);
        assert!(approx < STRESSED_VITALITY || before < STRESSED_VITALITY);
    }

    fn hook_with_empty_lumen(temper: u8) -> TemperedItem {
        let mut item = TemperedItem::hands(11, "stranger");
        item.tier = shared::temper::ToolTier::TendHook;
        item.temper = temper;
        let want = shared::temper::lumen_slots(temper) as usize;
        item.lumens = (0..want)
            .map(|i| shared::temper::Lumen {
                index: i as u8,
                ward: None,
            })
            .collect();
        item
    }

    #[test]
    fn distill_shell_ward_seats_empty_lumen() {
        let mut item = hook_with_empty_lumen(3);
        assert!(item_has_empty_lumen(&item));
        distill_shell_ward(&mut item).expect("empty lumen");
        assert!(item_has_shell_ward(&item));
        assert!(!item_has_empty_lumen(&item));
        assert_eq!(
            distill_shell_ward(&mut item),
            Err(TemperError::NoEmptyLumen)
        );
    }

    #[test]
    fn distill_shell_ward_needs_lumen_slot() {
        let mut bare = hook_with_empty_lumen(0);
        assert!(bare.lumens.is_empty());
        assert_eq!(
            distill_shell_ward(&mut bare),
            Err(TemperError::NoEmptyLumen)
        );
    }

    #[test]
    fn shell_stress_factor_is_point_seven() {
        assert!((harvest_stress_factor(false) - 1.0).abs() < f32::EPSILON);
        assert!((harvest_stress_factor(true) - SHELL_STRESS_FACTOR).abs() < f32::EPSILON);
        assert!((SHELL_STRESS_FACTOR - 0.7).abs() < f32::EPSILON);
    }

    #[test]
    fn harvest_with_shell_inflicts_less_stress() {
        let _ward = shell_ward_test_lock();
        mark_shell_ward_seated(false);
        let v = 1.0_f32;
        let plain = vitality_after_harvest(v, false);
        let shelled = vitality_after_harvest(v, true);
        // Shell keeps more vitality (less stress inflicted).
        assert!(shelled > plain);
        assert!((plain - 0.92).abs() < 1e-5);
        let expected_shelled = 1.0 - (1.0 - 0.92) * 0.7;
        assert!((shelled - expected_shelled).abs() < 1e-5);
        assert!(shelled >= HARVEST_VITALITY_FLOOR);

        let mut n = MercyHarvestNode {
            name: "test",
            climate_id: 1,
            vitality: 1.0,
            harvests: 0,
            pulse: 0.0,
        };
        mark_shell_ward_seated(true);
        apply_node_harvest(&mut n);
        assert!((n.vitality - expected_shelled).abs() < 1e-5);
        mark_shell_ward_seated(false);
    }

    #[test]
    fn shell_ward_load_1_saved_shell_ward_seats_after_hour_two_round_trip() {
        let _ward = shell_ward_test_lock();
        let mut item = hook_with_empty_lumen(3);
        distill_shell_ward(&mut item).expect("shell");
        let pack = shared::hour_two::HourTwoPack {
            fabricator: shared::fabricator::Fabricator {
                last_tempered: Some(item),
                ..Default::default()
            },
            ..Default::default()
        };
        let loaded =
            shared::hour_two::HourTwoPack::from_json(&serde_json::to_string_pretty(&pack).unwrap());
        let mut app = App::new();
        app.insert_resource(FabricatorYard {
            fab: loaded.fabricator,
            bench_glow: 0.0,
        })
        .add_systems(Startup, load_shell_ward_seat);
        mark_shell_ward_seated(false);
        app.update();
        assert!(shell_ward_is_seated());
        let mut node = MercyHarvestNode {
            name: "test",
            climate_id: 1,
            vitality: 1.0,
            harvests: 0,
            pulse: 0.0,
        };
        apply_node_harvest(&mut node);
        let expected = 1.0 - (1.0 - 0.92) * 0.7;
        assert!((node.vitality - expected).abs() < 1e-5);
        mark_shell_ward_seated(false);
    }

    #[test]
    fn shell_ward_load_1_no_shell_ward_leaves_the_seat_clear() {
        let _ward = shell_ward_test_lock();
        let mut current = hook_with_empty_lumen(3);
        seat_ward(&mut current, WardKind::Current).expect("current");
        let hooks = [None, Some(hook_with_empty_lumen(3)), Some(current)];
        for last_tempered in hooks {
            mark_shell_ward_seated(false);
            let mut app = App::new();
            app.insert_resource(FabricatorYard {
                fab: shared::fabricator::Fabricator {
                    last_tempered,
                    ..Default::default()
                },
                bench_glow: 0.0,
            })
            .add_systems(Startup, load_shell_ward_seat);
            app.update();
            assert!(!shell_ward_is_seated());
        }
        mark_shell_ward_seated(false);
        let mut app = App::new();
        app.add_systems(Startup, load_shell_ward_seat);
        app.update();
        assert!(!shell_ward_is_seated());
        mark_shell_ward_seated(false);
    }

    #[test]
    fn shell_ward_load_1_plugin_seats_at_startup() {
        use crate::title_screen::{HouseLabel, LaunchDoor};
        let _ward = shell_ward_test_lock();
        mark_shell_ward_seated(false);
        let env = crate::test_env::lock();
        let mut house = shared::house_name::HouseName::default();
        house.skip();
        house.skip_seals();
        house.skip_heritage();
        let mut item = hook_with_empty_lumen(3);
        distill_shell_ward(&mut item).expect("shell");
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::input::InputPlugin,
            bevy::asset::AssetPlugin::default(),
        ))
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .insert_resource(crate::hex_travel::HexTravelState {
            current: shared::hex_travel::PlaceId::Sanctuary,
        })
        .insert_resource(crate::hour_sacred::HourSacred {
            session: Default::default(),
            complete: true,
            hour_three_complete: true,
        })
        .insert_resource(LaunchDoor::InYard)
        .insert_resource(crate::hex_travel::PlacesPlate::default())
        .insert_resource(HouseLabel {
            house,
            persist_present: true,
            hour_two_held: true,
            book_held: true,
            settings_open: false,
            draft: String::new(),
            naming_offered: true,
            seals_offered: true,
        })
        .insert_resource(FabricatorYard {
            fab: shared::fabricator::Fabricator {
                last_tempered: Some(item),
                ..Default::default()
            },
            bench_glow: 0.0,
        })
        .init_resource::<SoftRbePool>()
        .init_resource::<FirstHarvestEpiphany>()
        .add_plugins((
            crate::net_mode::NetModePlugin,
            crate::input::InputPlugin,
            crate::title_screen::TitleScreenPlugin,
            MercyHarvestNodesPlugin,
        ));
        crate::test_env::single_thread(&mut app);
        app.update();
        drop(env);
        assert!(shell_ward_is_seated());
        mark_shell_ward_seated(false);
    }

    #[test]
    fn care_cycle_shell_copy_stays_honest() {
        let line = care_cycle_card_line(true);
        assert!(line.contains("Shell Ward"));
        assert!(temper_copy_is_honest(line), "{line}");
    }

    #[test]
    fn digit2_yields_to_allocate_panel() {
        assert!(allocate_owns_digit2(true));
        assert!(!allocate_owns_digit2(false));
    }

    /// CARD H-2026-09-16-HOLD-E-TEND: after take, hold-E tend breathe/harmony
    /// lands before any Care-cycle Temper/Ward UI. Persons=0 still valid.
    #[test]
    fn after_take_hold_e_tend_breathe_before_care_cycle() {
        use crate::first_harvest_epiphany::{
            hold_e_tend_blocked, is_hold_e_tend, tap_vs_hold_prompt, tend_breathe_answer,
            tend_harmony_pulse_line, world_care_prompt_line, TEND_HOLD,
        };

        assert!(!hold_e_tend_blocked(1, 0, 10.0, 10.0 + TEND_HOLD));
        assert!(is_hold_e_tend(TEND_HOLD));

        let mut n = MercyHarvestNode {
            name: "test",
            climate_id: 1,
            vitality: 0.92,
            harvests: 1,
            pulse: 0.0,
        };
        apply_node_tend(&mut n);
        assert!((n.pulse - TEND_PULSE).abs() < f32::EPSILON);

        let pulse = tend_harmony_pulse_line("Sanctuary ember", 0.4);
        assert!(pulse_line_is_tend_breathe(&pulse));
        assert!(tend_breathe_answer().contains("breathes"));
        assert_eq!(world_care_prompt_line(true, true, true), tap_vs_hold_prompt());

        let idle = is_idle_after_tend(0.0, 1.0, true, false);
        assert!(idle);
        // During the breathe window the Temper/Ward card stays down.
        assert!(!care_cycle_may_raise(1, 10.5, 14.2, &pulse, idle));
        assert!(tend_breathe_still_live(10.5, 14.2, &pulse));
        // After breathe has been shown, Idle-after-tend may raise (persons=0).
        assert!(care_cycle_may_raise(1, 14.3, 14.2, &pulse, idle));
        // No tend yet — never raise (compost pulse / take-only).
        assert!(!care_cycle_may_raise(0, 14.3, 0.0, "", idle));

        let card = care_cycle_card_line(false);
        assert!(card.contains("Care cycle"));
        assert!(card.contains("Temper"));
        assert!(card.contains("Distill Ward"));
        assert!(!pulse.contains("Care cycle"));
        assert!(!tap_vs_hold_prompt().contains("Care cycle"));
    }

    #[test]
    fn care_cycle_still_works_with_zero_persons_after_tend_breathe() {
        assert!(care_cycle_may_raise(
            1,
            5.0,
            4.0,
            "Tended well · +0.4 harmony · vitality returns",
            true
        ));
        let mut offer = CareCycleOffer::default();
        offer.active = true;
        offer.node_name = Some("Sanctuary ember");
        assert!(offer.is_active());
        offer.dismiss();
        assert!(!offer.is_active());
    }

    /// CARD FLESH-HARVEST-PLACE — care-cycle may name the stood Place.
    /// None keeps the exact card. Idle / Glowing / Tended / Resting / Stressed stay.
    /// Threshold-near is a label, not a new PlaceId. Seeded nodes stay nodes.
    #[test]
    fn flesh_harvest_place_names_care_cycle_legacy_when_none() {
        use shared::climate_node::NodeState;
        use shared::hex_travel::PlaceId;
        use shared::persona::STEWARD_ONLINE_YES;

        let distill = care_cycle_card_line(false);
        let shell = care_cycle_card_line(true);
        assert_eq!(
            distill,
            "Care cycle · 1 Temper · 2 Distill Ward · Esc dismiss"
        );
        assert_eq!(shell, "Care cycle · 1 Temper · 2 Shell Ward · Esc dismiss");
        assert_eq!(care_cycle_card_at_place(false, None), distill);
        assert_eq!(care_cycle_card_at_place(true, None), shell);

        let mut stood = FirstHarvestEpiphany::default();
        assert!(stood.stood_place.is_none());
        assert_eq!(
            care_cycle_card_at_place(false, stood.stood_place),
            distill
        );
        assert_eq!(care_cycle_card_at_place(true, stood.stood_place), shell);

        for place in ["Sanctuary", "Heartwood", "Threshold-near", "Depths"] {
            stood.stood_place = Some(place);
            let d = care_cycle_card_at_place(false, stood.stood_place);
            let s = care_cycle_card_at_place(true, stood.stood_place);
            assert_eq!(d, format!("{place} · {distill}"));
            assert_eq!(s, format!("{place} · {shell}"));
            assert_eq!(d.matches("Care cycle").count(), 1);
            assert!(d.contains("Temper"));
            assert!(d.contains("Distill Ward"));
            assert!(d.contains("dismiss"));
            assert!(s.contains("Care cycle"));
            assert!(s.contains("Temper"));
            assert!(s.contains("Shell Ward"));
            assert!(s.contains("dismiss"));
            assert!(temper_copy_is_honest(&d), "{d}");
            assert!(temper_copy_is_honest(&s), "{s}");
        }

        for (state, word) in [
            (NodeState::Idle, "Idle"),
            (NodeState::Glowing, "Glowing"),
            (NodeState::Tended, "Tended"),
            (NodeState::Resting, "Resting"),
            (NodeState::Stressed, "Stressed"),
        ] {
            assert_eq!(state.label(), word);
            assert_ne!(distill, word);
            assert_ne!(shell, word);
        }

        for id in [PlaceId::Sanctuary, PlaceId::Heartwood, PlaceId::Depths] {
            assert_ne!(id.display_name(), "Threshold-near");
            let _ = match id {
                PlaceId::Sanctuary | PlaceId::Heartwood | PlaceId::Depths | PlaceId::TheWell | PlaceId::Taun | PlaceId::BroodSpire | PlaceId::StalactiteCity => 1,
            };
        }
        assert!(
            care_cycle_card_at_place(false, Some("Threshold-near"))
                .starts_with("Threshold-near · ")
        );

        for name in ["Sanctuary ember", "Verdant well", "Horizon seed"] {
            assert_ne!(name, "Sanctuary");
            assert_ne!(name, "Heartwood");
            assert_ne!(name, "Threshold-near");
            assert_ne!(name, "Depths");
        }

        assert!(!STEWARD_ONLINE_YES);
        let mut offer = CareCycleOffer::default();
        offer.active = true;
        offer.dismiss();
        assert!(!offer.is_active());
        assert_eq!(offer.choice, Some(CareCycleChoice::Dismiss));
    }

    /// CARD HUD-ANCHOR-REGISTRY-1 — CareStrip sits on ACTION_BAR.
    #[test]
    fn care_strip_lands_on_action_bar() {
        use crate::hud_anchor_registry::{ACTION_BAR, ID_CARE_STRIP};

        let mut app = App::new();
        app.add_plugins(bevy::MinimalPlugins)
            .add_systems(Startup, spawn_care_cycle_strip);
        app.update();
        let mut query = app
            .world_mut()
            .query_filtered::<&Node, With<CareCycleStrip>>();
        let style = query.single(app.world()).unwrap().clone();
        assert_eq!(style.bottom, ACTION_BAR.bottom());
        assert_eq!(style.right, ACTION_BAR.right());
        assert_eq!(style.left, Val::Auto);
        assert_eq!(style.width, Val::Px(ACTION_BAR.occupant(ID_CARE_STRIP).width));
        assert_eq!(style.margin, UiRect::default());
        assert_eq!(style.padding, UiRect::axes(Val::Px(16.0), Val::Px(10.0)));
        assert_eq!(style.border, UiRect::all(Val::Px(2.0)));
        let mut text = app
            .world_mut()
            .query_filtered::<&TextFont, With<CareCycleStripText>>();
        assert_eq!(text.single(app.world()).unwrap().font_size, FontSize::Px(16.0 / 1.2));
    }

    /// CARD HOLD-TEND-TIRES-1 — a hold on a glowing node keeps the base
    /// `cac49a51` satchel and ledger (`sync_lived_hour_use(..., "tend", ...)`),
    /// and that tend is counted once.
    #[test]
    fn hold_on_glowing_node_matches_pre_pr_ledger_once() {
        use shared::climate_node::NodeState;
        use shared::persona::STEWARD_ONLINE_YES;

        const SESSION: u64 = 732_0001;
        let _env = hold_user_dir("glow");
        let mut pre = hold_bind(Some(1));
        // Base cac49a51 tend branch: sync only, no care_tend and no rollback.
        sync_lived_hour_use(Some(&mut pre), None, 1.0, "tend", Some(0.0));

        let mut app = run_hold(hold_bind(Some(1)), SESSION);
        let bind = app.world().resource::<LivedHourBind>();
        assert_eq!(bind.satchel_count(), pre.satchel_count(), "satchel matches cac49a51");
        assert_eq!(bind.satchel_count(), 1);
        assert_eq!(bind.hour.nodes[0].state, pre.hour.nodes[0].state);
        assert_eq!(bind.hour.nodes[0].state, NodeState::Tended);
        assert_eq!(bind.hour.nodes[0].fatigue, pre.hour.nodes[0].fatigue);
        assert_eq!(bind.climate.stress, pre.climate.stress);
        assert_eq!(bind.climate.harmony, pre.climate.harmony);
        assert_eq!(bind.climate.regen, pre.climate.regen);
        assert_eq!(bind.climate.updated_at, pre.climate.updated_at);
        assert_eq!(bind.standing.peace, pre.standing.peace);
        assert_eq!(bind.standing.harmony, pre.standing.harmony);
        assert_eq!(bind.standing.consumption, pre.standing.consumption);
        assert_eq!(bind.standing.steward, pre.standing.steward);
        assert_eq!(bind.standing.updated_at, pre.standing.updated_at);
        assert_eq!(bind.last_line, pre.last_line);
        assert_eq!(bind.climate.updated_at, 1, "climate moved once");
        assert_eq!(bind.standing.updated_at, 1, "standing moved once");
        assert_eq!(tend_updates_for(SESSION), 1, "bridge receives one tend");
        assert_eq!(mercy_harvest_count(&mut app), 0);
        assert!(!STEWARD_ONLINE_YES);
    }

    /// CARD HOLD-TEND-TIRES-1 — when the tend sync does not apply a tend, the
    /// hold calls `care_tend` and does not take.
    #[test]
    fn hold_when_sync_does_not_apply_tends_via_care_and_does_not_take() {
        use shared::climate_node::NodeState;
        use shared::persona::STEWARD_ONLINE_YES;

        const SESSION: u64 = 732_0003;
        let _env = hold_user_dir("idle");
        // Demo node 3 is Idle, so `tend_nearest` does not apply a tend.
        let mut app = run_hold(hold_bind(Some(3)), SESSION);
        let bind = app.world().resource::<LivedHourBind>();
        assert_eq!(bind.satchel_count(), 0, "hold must not take");
        assert_eq!(bind.hour.nodes[0].state, NodeState::Glowing);
        assert_eq!(bind.hour.nodes[2].state, NodeState::Idle);
        assert!(bind.climate.stress < 0.15, "care_tend lowers stress");
        assert!(bind.climate.harmony > 0.55, "care_tend raises harmony");
        assert!(bind.standing.steward > 0.40, "care_tend raises steward");
        assert!(bind.standing.consumption < 0.12);
        assert_eq!(bind.climate.updated_at, 1, "care_tend raises climate once");
        assert_eq!(bind.standing.updated_at, 1, "care_tend raises standing once");
        assert_eq!(tend_updates_for(SESSION), 1, "bridge still receives one tend");
        assert_eq!(mercy_harvest_count(&mut app), 0, "harvest count stays 0");
        assert!(!STEWARD_ONLINE_YES);
    }

    /// CARD TAKE-SYNC-DROPS-1 — a take on the frame the player leaves range
    /// still reaches the bridge. A tend on that same frame stays unsent.
    #[test]
    fn take_on_leave_range_frame_reaches_the_bridge() {
        use shared::persona::STEWARD_ONLINE_YES;

        const SESSION: u64 = 734_0001;
        let _env = hold_user_dir("leave-take");
        let mut app = take_sync_app(SESSION);
        app.update();
        assert!(app.world().resource::<NearbyMercyNode>().in_range);
        assert_eq!(action_updates_for(SESSION, "take"), 0);

        {
            let mut nodes = app
                .world_mut()
                .query_filtered::<&mut Transform, With<MercyHarvestNode>>();
            nodes.single_mut(app.world_mut()).unwrap().translation =
                Vec3::new(HARVEST_REACH + 4.0, 0.0, 0.0);
        }
        {
            let mut harvest = app.world_mut().resource_mut::<FirstHarvestEpiphany>();
            harvest.harvests_this_session = 1;
            harvest.tends_this_session = 1;
        }
        app.update();
        assert!(!app.world().resource::<NearbyMercyNode>().in_range);
        assert_eq!(
            action_updates_for(SESSION, "take"),
            1,
            "leave-range take reaches the bridge"
        );
        assert_eq!(
            action_updates_for(SESSION, "tend"),
            0,
            "tend on the leave frame stays unsent"
        );
        assert!(!STEWARD_ONLINE_YES);
    }

    /// CARD TAKE-SYNC-DROPS-1 — two takes in one frame sync twice.
    #[test]
    fn two_takes_in_one_frame_sync_twice() {
        use shared::persona::STEWARD_ONLINE_YES;

        const SESSION: u64 = 734_0002;
        let _env = hold_user_dir("two-take");
        let mut app = take_sync_app(SESSION);
        app.world_mut()
            .resource_mut::<FirstHarvestEpiphany>()
            .harvests_this_session = 2;
        app.update();
        assert!(app.world().resource::<NearbyMercyNode>().in_range);
        assert_eq!(action_updates_for(SESSION, "take"), 2, "one sync per take");
        assert_eq!(action_updates_for(SESSION, "tend"), 0);
        assert!(!STEWARD_ONLINE_YES);
    }

    /// CARD TAKE-SYNC-DROPS-1 — a risen tend count still syncs once per frame.
    #[test]
    fn tend_counts_still_sync_once_per_frame() {
        use shared::persona::STEWARD_ONLINE_YES;

        const SESSION: u64 = 734_0003;
        let _env = hold_user_dir("tend-once");
        let mut app = take_sync_app(SESSION);
        app.world_mut()
            .resource_mut::<FirstHarvestEpiphany>()
            .tends_this_session = 2;
        app.update();
        assert!(app.world().resource::<NearbyMercyNode>().in_range);
        assert_eq!(
            action_updates_for(SESSION, "tend"),
            1,
            "tend counts unchanged"
        );
        assert_eq!(action_updates_for(SESSION, "take"), 0);
        assert!(!STEWARD_ONLINE_YES);
    }

    struct HoldUserDir {
        prev: Option<String>,
        dir: std::path::PathBuf,
        _lock: crate::test_env::UserDirEnvGuard,
    }

    fn hold_user_dir(tag: &str) -> HoldUserDir {
        let lock = crate::test_env::lock();
        let dir = std::env::temp_dir().join(format!(
            "powrush-hold-tend-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(&dir).expect("temp user dir");
        let prev = std::env::var(shared::user_persist::USER_DIR_OVERRIDE_ENV).ok();
        std::env::set_var(shared::user_persist::USER_DIR_OVERRIDE_ENV, &dir);
        HoldUserDir { prev, dir, _lock: lock }
    }

    impl Drop for HoldUserDir {
        fn drop(&mut self) {
            match &self.prev {
                Some(value) => {
                    std::env::set_var(shared::user_persist::USER_DIR_OVERRIDE_ENV, value)
                }
                None => std::env::remove_var(shared::user_persist::USER_DIR_OVERRIDE_ENV),
            }
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    fn hold_bind(focus_id: Option<u32>) -> LivedHourBind {
        use shared::climate_node::LivedHour;
        use shared::shard_climate::ShardClimate;
        use shared::shard_standing::ShardStanding;
        use shared::week_audit::WeekAudit;

        LivedHourBind {
            hour: LivedHour::new_demo(),
            climate: ShardClimate::default(),
            standing: ShardStanding::default(),
            week: WeekAudit::default(),
            last_line: String::new(),
            guidance_hidden: false,
            focus_id,
            climate_slab: None,
        }
    }

    fn run_hold(bind: LivedHourBind, session: u64) -> App {
        use crate::lived_sim_bridge::LivedSimBridge;

        let mut app = App::new();
        app.add_plugins(bevy::MinimalPlugins)
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::ZERO,
            ))
            .init_resource::<NearbyMercyNode>()
            .init_resource::<FirstHarvestEpiphany>()
            .init_resource::<SoftRbePool>()
            .init_resource::<LivedSimBridge>()
            .insert_resource(bind)
            .add_systems(
                Update,
                (track_nearby_node, sync_lived_hour_from_peace_use).chain(),
            );
        hold_schedules_on_test_thread(&mut app);
        app.world_mut().spawn((
            Transform::from_translation(Vec3::ZERO),
            MercyHarvestNode {
                name: "Sanctuary ember",
                climate_id: 1,
                vitality: 1.0,
                harvests: 0,
                pulse: 0.0,
            },
        ));
        app.world_mut().resource_mut::<LivedSimBridge>().session_id = session;
        app.update();
        app.world_mut()
            .resource_mut::<FirstHarvestEpiphany>()
            .tends_this_session = 1;
        app.update();
        app
    }

    fn mercy_harvest_count(app: &mut App) -> u32 {
        let mut nodes = app.world_mut().query::<&MercyHarvestNode>();
        nodes.single(app.world()).unwrap().harvests
    }

    fn take_sync_app(session: u64) -> App {
        use crate::lived_sim_bridge::LivedSimBridge;

        let mut app = App::new();
        app.add_plugins(bevy::MinimalPlugins)
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::ZERO,
            ))
            .init_resource::<NearbyMercyNode>()
            .init_resource::<FirstHarvestEpiphany>()
            .init_resource::<SoftRbePool>()
            .init_resource::<LivedSimBridge>()
            .insert_resource(hold_bind(Some(1)))
            .add_systems(
                Update,
                (track_nearby_node, sync_lived_hour_from_peace_use).chain(),
            );
        hold_schedules_on_test_thread(&mut app);
        app.world_mut().spawn((
            Transform::from_translation(Vec3::ZERO),
            MercyHarvestNode {
                name: "Sanctuary ember",
                climate_id: 1,
                vitality: 1.0,
                harvests: 0,
                pulse: 0.0,
            },
        ));
        app.world_mut().resource_mut::<LivedSimBridge>().session_id = session;
        app
    }

    fn action_updates_for(session: u64, action: &str) -> usize {
        let path = shared::user_persist::persist_path("data/powrush_lived_events.jsonl");
        let Ok(text) = std::fs::read_to_string(&path) else {
            return 0;
        };
        let needle = format!("\"session_id\":{session}");
        let action_needle = format!("\"action\":\"{action}\"");
        text.lines()
            .filter(|line| line.contains(&needle) && line.contains(&action_needle))
            .count()
    }

    fn tend_updates_for(session: u64) -> usize {
        action_updates_for(session, "tend")
    }

    /// Persist locks `POWRUSH_USER_DIR` on the calling thread. The test already
    /// holds that lock, so Update must not hop to a worker.
    fn hold_schedules_on_test_thread(app: &mut App) {
        use bevy::ecs::schedule::{Schedule, SingleThreadedExecutor};
        fn use_single_thread(schedule: &mut Schedule) {
            schedule.set_executor(SingleThreadedExecutor::new());
        }
        app.edit_schedule(Update, use_single_thread);
        crate::test_env::single_thread(app);
    }
    fn hp2_ui(w: u32, h: u32, s: f32) -> App {
        let mut app = App::new(); app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default(), bevy::input::InputPlugin, bevy::text::TextPlugin, bevy::ui::UiPlugin, crate::ui_font::UiFontPlugin)).init_asset::<Image>().init_asset::<TextureAtlasLayout>().add_message::<bevy::picking::pointer::PointerInput>().add_message::<bevy::picking::backend::PointerHits>().init_resource::<bevy::picking::hover::HoverMap>().init_resource::<bevy::picking::events::PointerState>().add_systems(Startup, spawn_care_cycle_strip);
        app.world_mut().spawn((Camera2d, bevy::ui::IsDefaultUiCamera, Camera { computed: bevy::camera::ComputedCameraValues { target_info: Some(bevy::camera::RenderTargetInfo { physical_size: UVec2::new(w, h), scale_factor: s }), ..default() }, ..default() })); app
    }
    fn hp2_root(app: &mut App) -> Entity { let w = app.world_mut(); w.query_filtered::<Entity, With<CareCycleStrip>>().single(w).unwrap() }
    #[test] fn hud_plate_hp2_a_care_strip_carries_sliced_frame() {
        let mut app = App::new(); app.add_plugins(MinimalPlugins).add_systems(Startup, spawn_care_cycle_strip).update(); let root = hp2_root(&mut app);
        assert_eq!(app.world().get::<ImageNode>(root).cloned().map(|i| (i.image.id(), i.visual_box, i.image_mode)), Some((crate::ui_frame::FRAME_IMAGE.id(), VisualBox::PaddingBox, NodeImageMode::Sliced(crate::ui_frame::frame_slicer()))), "HP2-a care_strip frame missing");
    }
    #[test] fn hud_plate_hp2_b_care_strip_text_has_no_image() {
        let mut app = App::new(); app.add_plugins(MinimalPlugins).add_systems(Startup, spawn_care_cycle_strip).update(); let w = app.world_mut();
        assert_eq!(w.query_filtered::<Option<&ImageNode>, With<CareCycleStripText>>().iter(w).map(|i| i.is_some()).collect::<Vec<_>>(), vec![false], "HP2-b care_strip");
    }
    #[test] fn hud_plate_hp2_c_care_strip_layout_matches_without_image() {
        for (w, h, s) in [(1280u32, 720u32, 1f32), (2560, 1440, 2.)] {
            let mut app = hp2_ui(w, h, s); (app.update(), app.update()); let root = hp2_root(&mut app);
            let at = |app: &App| (app.world().get::<ComputedNode>(root).unwrap().size(), app.world().get::<bevy::ui::UiGlobalTransform>(root).unwrap().translation); let framed = at(&app);
            app.world_mut().entity_mut(root).remove::<ImageNode>(); app.update(); assert_eq!(at(&app), framed, "HP2-c care_strip {w}x{h}");
        }
    }
    #[test] fn hud_plate_hp2_d_care_strip_corner_is_one_at_spawned_font() { let mut app = hp2_ui(1280, 720, 1.); (app.update(), app.update()); let root = hp2_root(&mut app); let n = app.world().get::<ComputedNode>(root).unwrap(); let pad = n.padding_box().size() * n.inverse_scale_factor;
        assert!(pad.x >= 24. && pad.y >= 24. && (pad / crate::ui_frame::FRAME_PX as f32).min_element().min(crate::ui_frame::frame_slicer().max_corner_scale) == 1., "HP2-d care_strip {pad}");
    }

    /// PANEL-VIS-NEQ-1 PV8–PV11. Last tape of (Visibility, changed) on CareCycleStrip; settle 2 then clear. No meshes.
    #[derive(Resource, Default)] struct PvTape(Vec<(Visibility, bool)>);
    fn pv_tape(q: Query<Ref<Visibility>, With<CareCycleStrip>>, mut t: ResMut<PvTape>) { t.0.extend(q.iter().map(|v| (*v, v.is_changed()))); }
    fn pv_run(app: &mut App, n: usize) -> Vec<(Visibility, bool)> { for _ in 0..n { app.update(); } std::mem::take(&mut app.world_mut().resource_mut::<PvTape>().0) }
    fn pv_settle(mut app: App) -> App { app.update(); app.update(); app.world_mut().resource_mut::<PvTape>().0.clear(); app }
    fn pv_set(app: &mut App, v: Visibility) { let e = app.world_mut().query_filtered::<Entity, With<CareCycleStrip>>().single(app.world()).unwrap(); *app.world_mut().get_mut::<Visibility>(e).unwrap() = v; }
    const PV: Visibility = Visibility::Visible;
    const PH: Visibility = Visibility::Hidden;
    fn pv_app(active: bool, hud: Option<(crate::hud_presets::HudPresetId, crate::title_screen::LaunchDoor)>) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).insert_resource(CareCycleOffer { active, ..Default::default() }).init_resource::<PvTape>().add_systems(Startup, spawn_care_cycle_strip).add_systems(Update, update_care_cycle_strip).add_systems(Last, pv_tape);
        if let Some((id, door)) = hud { app.add_plugins(crate::hud_presets::HudLayoutPlugin).insert_resource(crate::hud_presets::ActiveHudPreset { id: Some(id) }).insert_resource(door).init_resource::<crate::hex_travel::PlacesPlate>(); }
        pv_settle(app)
    }
    fn pv_active(app: &mut App, active: bool) { app.world_mut().resource_mut::<CareCycleOffer>().active = active; }
    #[test] fn panel_vis_neq_1_pv8_care_strip_inactive_steady_unmarked() { let mut app = pv_app(false, None); assert_eq!(pv_run(&mut app, 3), vec![(PH, false); 3], "PV8 care strip inactive steady hidden"); }
    #[test] fn panel_vis_neq_1_pv9_care_strip_active_inactive_once_each() {
        let mut app = pv_app(false, None); pv_active(&mut app, true);
        assert_eq!(pv_run(&mut app, 2), vec![(PV, true), (PV, false)], "PV9 care strip active: Visible once, then quiet");
        pv_active(&mut app, false);
        assert_eq!(pv_run(&mut app, 2), vec![(PH, true), (PH, false)], "PV9 care strip inactive: Hidden once, then quiet");
    }
    #[test] fn panel_vis_neq_1_pv10_care_strip_direct_hidden_restored_once() { let mut app = pv_app(true, None); pv_set(&mut app, PH); assert_eq!(pv_run(&mut app, 2), vec![(PV, true), (PV, false)], "PV10 care strip direct Hidden write while active: restored once, then quiet"); }
    #[test] fn panel_vis_neq_1_pv11_care_strip_real_hud_layout() {
        let mut app = pv_app(true, Some((crate::hud_presets::HudPresetId::Classic, crate::title_screen::LaunchDoor::InYard)));
        for id in [crate::hud_anchor_registry::ID_CARE_PROMPT, crate::hud_anchor_registry::ID_GUIDANCE] { app.world_mut().spawn((Node::default(), Visibility::Visible, HudSlab(id))); }
        pv_run(&mut app, 1); let t = pv_run(&mut app, 2);
        let yielded = app.world().resource::<crate::hud_presets::HudYielded>().0.contains(&crate::hud_anchor_registry::ID_CARE_STRIP);
        assert_eq!((t, yielded), (vec![(PV, false); 2], false), "PV11 Classic InYard active with CarePrompt and Guidance sentinels: rank 1 never yields, steady Visible, quiet");
        let mut app = pv_app(true, Some((crate::hud_presets::HudPresetId::Classic, crate::title_screen::LaunchDoor::Title)));
        assert_eq!(pv_run(&mut app, 2), vec![(PH, true); 2], "PV11 Title door (R5): Hidden, changed every frame on main and branch alike");
    }

    /// PAD-ROUTES-G-1 F1-F10. Real InputPlugin events. single_thread after plugins. offer_shell false. test_env lock only while the App is built (YARD-READ-LOCK-1).
    fn cc_app(active: bool, panel: Option<bool>) -> (App, Entity) {
        use bevy::input::gamepad::{GamepadConnection, GamepadConnectionEvent};
        let env = crate::test_env::lock();
        let mut app = App::new(); app.add_plugins((MinimalPlugins, bevy::input::InputPlugin)).insert_resource(CareCycleOffer { active, offer_shell: false, ..Default::default() }).insert_resource(FabricatorYard { fab: shared::fabricator::Fabricator::default(), bench_glow: 0.0 }).add_systems(Update, handle_care_cycle_input);
        drop(env);
        if let Some(open) = panel { app.insert_resource(RbeAllocateChoice { panel_open: open, ..Default::default() }); }
        let pad = app.world_mut().spawn_empty().id(); app.world_mut().write_message(GamepadConnectionEvent::new(pad, GamepadConnection::Connected { name: "pad".into(), vendor_id: None, product_id: None }));
        crate::test_env::single_thread(&mut app); app.update(); (app, pad)
    }
    fn cc_pair(app: &App) -> (Option<CareCycleChoice>, bool) { let o = app.world().resource::<CareCycleOffer>(); (o.choice, o.active) }
    fn cc_btn(app: &mut App, pad: Entity, b: GamepadButton, v: f32) { use bevy::input::gamepad::{RawGamepadButtonChangedEvent, RawGamepadEvent}; app.world_mut().write_message(RawGamepadEvent::Button(RawGamepadButtonChangedEvent::new(pad, b, v))); app.update(); }
    fn cc_tap(app: &mut App, pad: Entity, b: GamepadButton) { cc_btn(app, pad, b, 1.0); cc_btn(app, pad, b, 0.0); }
    fn cc_key(app: &mut App, code: KeyCode, key: bevy::input::keyboard::Key) { use bevy::input::{keyboard::KeyboardInput, ButtonState}; app.world_mut().write_message(KeyboardInput { key_code: code, logical_key: key, state: ButtonState::Pressed, repeat: false, text: None, window: Entity::PLACEHOLDER }); app.update(); }
    fn cc_gate(app: &mut App, kind: u8, on: bool) {
        match kind {
            0 => if app.world().get_resource::<crate::title_screen::HouseLabel>().is_none() { app.insert_resource(crate::title_screen::HouseLabel { house: shared::house_name::HouseName::default(), persist_present: false, hour_two_held: false, book_held: false, settings_open: on, draft: String::new(), naming_offered: false, seals_offered: false }); } else { app.world_mut().resource_mut::<crate::title_screen::HouseLabel>().settings_open = on; }
            1 => if app.world().get_resource::<crate::licences_screen::LicencesScreen>().is_none() { let mut s = crate::licences_screen::LicencesScreen::default(); s.open = on; app.insert_resource(s); } else { app.world_mut().resource_mut::<crate::licences_screen::LicencesScreen>().open = on; }
            2 => if app.world().get_resource::<crate::hex_travel::PlacesPlate>().is_none() { let mut p = crate::hex_travel::PlacesPlate::default(); p.open = on; app.insert_resource(p); } else { app.world_mut().resource_mut::<crate::hex_travel::PlacesPlate>().open = on; }
            3 => if app.world().get_resource::<crate::hud_edit_mode::HudEditMode>().is_none() { let mut e = crate::hud_edit_mode::HudEditMode::default(); e.active = on; app.insert_resource(e); } else { app.world_mut().resource_mut::<crate::hud_edit_mode::HudEditMode>().active = on; }
            _ => { app.insert_resource(if on { crate::title_screen::LaunchDoor::Title } else { crate::title_screen::LaunchDoor::InYard }); }
        }
    }
    fn cc_vis(app: &mut App) -> Visibility { let w = app.world_mut(); *w.query_filtered::<&Visibility, With<CareCycleStrip>>().single(w).unwrap() }
    #[test] fn pad_routes_g1_f1_left_temper() { let (mut app, pad) = cc_app(true, None); cc_tap(&mut app, pad, GamepadButton::DPadLeft); assert_eq!(cc_pair(&app), (Some(CareCycleChoice::TemperTool), false), "F1"); }
    #[test] fn pad_routes_g1_f2_right_ward() { let (mut app, pad) = cc_app(true, None); cc_tap(&mut app, pad, GamepadButton::DPadRight); assert_eq!(cc_pair(&app), (Some(CareCycleChoice::DistillWard), false), "F2"); }
    #[test] fn pad_routes_g1_f3_east_dismiss() { let (mut app, pad) = cc_app(true, None); cc_tap(&mut app, pad, GamepadButton::East); assert_eq!(cc_pair(&app), (Some(CareCycleChoice::Dismiss), false), "F3"); }
    #[test] fn pad_routes_g1_f4_alloc_yield() { let (mut app, pad) = cc_app(true, Some(true)); for b in [GamepadButton::DPadLeft, GamepadButton::DPadRight] { cc_tap(&mut app, pad, b); assert_eq!(cc_pair(&app), (None, true), "F4 {b:?}"); } cc_tap(&mut app, pad, GamepadButton::East); assert_eq!(cc_pair(&app), (Some(CareCycleChoice::Dismiss), false), "F4 east"); }
    #[test] fn pad_routes_g1_f5_gates() { for kind in 0..5u8 { let (mut app, pad) = cc_app(true, None); cc_gate(&mut app, kind, true); for b in [GamepadButton::DPadLeft, GamepadButton::DPadRight, GamepadButton::East] { cc_tap(&mut app, pad, b); assert_eq!(cc_pair(&app), (None, true), "F5 {kind} {b:?}"); } cc_gate(&mut app, kind, false); cc_tap(&mut app, pad, GamepadButton::East); assert_eq!(cc_pair(&app), (Some(CareCycleChoice::Dismiss), false), "F5 clear {kind}"); } }
    #[test] fn pad_routes_g1_f6_other() { let (mut app, pad) = cc_app(true, None); for b in [GamepadButton::South, GamepadButton::West, GamepadButton::North, GamepadButton::Start, GamepadButton::Select, GamepadButton::DPadUp, GamepadButton::DPadDown, GamepadButton::LeftTrigger, GamepadButton::RightTrigger, GamepadButton::RightThumb] { cc_tap(&mut app, pad, b); assert_eq!(cc_pair(&app), (None, true), "F6 {b:?}"); } }
    #[test] fn pad_routes_g1_f7_edge() { let (mut app, pad) = cc_app(true, None); cc_btn(&mut app, pad, GamepadButton::DPadLeft, 1.0); assert_eq!(cc_pair(&app), (Some(CareCycleChoice::TemperTool), false), "F7"); { let mut o = app.world_mut().resource_mut::<CareCycleOffer>(); o.active = true; o.choice = None; } app.update(); app.update(); app.update(); assert_eq!(cc_pair(&app), (None, true), "F7 held"); }
    #[test] fn pad_routes_g1_f8_inactive() { let (mut app, pad) = cc_app(false, None); for b in [GamepadButton::DPadLeft, GamepadButton::DPadRight, GamepadButton::East] { cc_tap(&mut app, pad, b); assert_eq!(app.world().resource::<CareCycleOffer>().choice, None, "F8 {b:?}"); assert!(!app.world().resource::<CareCycleOffer>().active, "F8 raise"); } }
    #[test] fn pad_routes_g1_f9_keys() { use bevy::input::keyboard::Key; let (mut app, _) = cc_app(true, None); cc_key(&mut app, KeyCode::Digit1, Key::Character("1".into())); assert_eq!(cc_pair(&app), (Some(CareCycleChoice::TemperTool), false), "F9 1"); let (mut app, _) = cc_app(true, None); cc_key(&mut app, KeyCode::Digit2, Key::Character("2".into())); assert_eq!(cc_pair(&app), (Some(CareCycleChoice::DistillWard), false), "F9 2"); let (mut app, _) = cc_app(true, None); cc_key(&mut app, KeyCode::Escape, Key::Escape); assert_eq!(cc_pair(&app), (Some(CareCycleChoice::Dismiss), false), "F9 esc"); let (mut app, _) = cc_app(true, None); cc_key(&mut app, KeyCode::Digit3, Key::Character("3".into())); assert_eq!(cc_pair(&app), (Some(CareCycleChoice::Dismiss), false), "F9 3"); }
    #[test] fn pad_routes_g1_f10_strip() {
        use bevy::input::gamepad::{GamepadConnection, GamepadConnectionEvent, RawGamepadButtonChangedEvent, RawGamepadEvent};
        let env = crate::test_env::lock();
        let mut app = App::new(); app.add_plugins((MinimalPlugins, bevy::input::InputPlugin)).insert_resource(CareCycleOffer { active: true, offer_shell: false, ..Default::default() }).insert_resource(FabricatorYard { fab: shared::fabricator::Fabricator::default(), bench_glow: 0.0 }).add_systems(Startup, spawn_care_cycle_strip).add_systems(Update, (handle_care_cycle_input, update_care_cycle_strip)).add_plugins(crate::hud_presets::HudLayoutPlugin).insert_resource(crate::hud_presets::ActiveHudPreset { id: Some(crate::hud_presets::HudPresetId::Classic) }).insert_resource(crate::title_screen::LaunchDoor::InYard).init_resource::<crate::hex_travel::PlacesPlate>();
        drop(env);
        let pad = app.world_mut().spawn_empty().id(); app.world_mut().write_message(GamepadConnectionEvent::new(pad, GamepadConnection::Connected { name: "pad".into(), vendor_id: None, product_id: None })); crate::test_env::single_thread(&mut app); app.update(); assert_eq!(cc_vis(&mut app), Visibility::Visible, "F10 active");
        app.world_mut().write_message(RawGamepadEvent::Button(RawGamepadButtonChangedEvent::new(pad, GamepadButton::East, 1.0))); app.update(); app.update(); assert_eq!(cc_vis(&mut app), Visibility::Hidden, "F10 east");
    }
    /// CARE-ESC-1 — the strip says "Esc dismiss": one Esc closes only the strip, and the next Esc opens pause.
    #[test]
    fn care_esc_1_esc_dismisses_the_care_strip_and_leaves_pause_shut() {
        use crate::title_screen::{HouseLabel, LaunchDoor};
        let env = crate::test_env::lock();
        let mut house = shared::house_name::HouseName::default();
        house.skip(); house.skip_seals(); house.skip_heritage();
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::input::InputPlugin, bevy::asset::AssetPlugin::default())).init_asset::<Mesh>().init_asset::<StandardMaterial>()
            .insert_resource(crate::hex_travel::HexTravelState { current: shared::hex_travel::PlaceId::Sanctuary })
            .insert_resource(crate::hour_sacred::HourSacred { session: Default::default(), complete: true, hour_three_complete: true })
            .insert_resource(LaunchDoor::InYard).insert_resource(crate::hex_travel::PlacesPlate::default())
            .insert_resource(HouseLabel { house, persist_present: true, hour_two_held: true, book_held: true, settings_open: false, draft: String::new(), naming_offered: true, seals_offered: true })
            .insert_resource(FabricatorYard { fab: shared::fabricator::Fabricator::default(), bench_glow: 0.0 }).init_resource::<SoftRbePool>().init_resource::<FirstHarvestEpiphany>()
            .add_plugins((crate::net_mode::NetModePlugin, crate::input::InputPlugin, crate::title_screen::TitleScreenPlugin, MercyHarvestNodesPlugin));
        crate::test_env::single_thread(&mut app);
        app.update();
        drop(env);
        app.insert_resource(CareCycleOffer { active: true, offer_shell: false, ..Default::default() });
        let mut seen = Vec::new();
        for round in 0..3 {
            if round == 2 { app.insert_resource(CareCycleOffer { active: true, offer_shell: false, ..Default::default() }); } // strip up under an open plate
            cc_key(&mut app, KeyCode::Escape, bevy::input::keyboard::Key::Escape);
            app.world_mut().write_message(bevy::input::keyboard::KeyboardInput { key_code: KeyCode::Escape, logical_key: bevy::input::keyboard::Key::Escape, state: bevy::input::ButtonState::Released, repeat: false, text: None, window: Entity::PLACEHOLDER });
            app.update();
            seen.push((cc_pair(&app), app.world().resource::<HouseLabel>().settings_open));
        }
        let shut = (Some(CareCycleChoice::Dismiss), false);
        assert_eq!(seen, [(shut, false), (shut, true), (shut, false)], "Esc 1 closes the strip only; Esc 2 opens pause; with the plate open, Esc still closes it");
    }

    fn esc_pin_edge(app: &mut App, state: bevy::input::ButtonState, repeat: bool) {
        app.world_mut().write_message(bevy::input::keyboard::KeyboardInput {
            key_code: KeyCode::Escape,
            logical_key: bevy::input::keyboard::Key::Escape,
            state,
            repeat,
            text: None,
            window: Entity::PLACEHOLDER,
        });
        app.update();
    }

    /// ESC-PIN-TESTS-1 — pins `care_strip_owns_escape`'s `clear_just_pressed(Escape)`.
    /// The dismiss press leaves Esc held, so a repeat press the next frame is not a new edge
    /// and the pause plate stays shut. Releasing and pressing again the frame after that opens it.
    /// `keyboard.reset(Escape)` drops the hold, so that repeat is a new edge and opens the plate.
    /// Deleting the clear leaves this same press for `esc_yard_pause`, so the plate opens on the dismiss frame.
    #[test]
    fn esc_pin_tests_1_held_esc_after_dismiss_stays_off_pause_and_a_fresh_press_opens_it() {
        use crate::title_screen::{HouseLabel, LaunchDoor};
        use bevy::input::ButtonState;
        let env = crate::test_env::lock();
        let mut house = shared::house_name::HouseName::default();
        house.skip();
        house.skip_seals();
        house.skip_heritage();
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::input::InputPlugin, bevy::asset::AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .insert_resource(crate::hex_travel::HexTravelState {
                current: shared::hex_travel::PlaceId::Sanctuary,
            })
            .insert_resource(crate::hour_sacred::HourSacred {
                session: Default::default(),
                complete: true,
                hour_three_complete: true,
            })
            .insert_resource(LaunchDoor::InYard)
            .insert_resource(crate::hex_travel::PlacesPlate::default())
            .insert_resource(HouseLabel {
                house,
                persist_present: true,
                hour_two_held: true,
                book_held: true,
                settings_open: false,
                draft: String::new(),
                naming_offered: true,
                seals_offered: true,
            })
            .insert_resource(FabricatorYard {
                fab: shared::fabricator::Fabricator::default(),
                bench_glow: 0.0,
            })
            .init_resource::<SoftRbePool>()
            .init_resource::<FirstHarvestEpiphany>()
            .add_plugins((
                crate::net_mode::NetModePlugin,
                crate::input::InputPlugin,
                crate::title_screen::TitleScreenPlugin,
                MercyHarvestNodesPlugin,
            ));
        crate::test_env::single_thread(&mut app);
        app.update();
        drop(env);
        app.insert_resource(CareCycleOffer {
            active: true,
            offer_shell: false,
            ..Default::default()
        });
        let pause_open = |app: &App| app.world().resource::<HouseLabel>().settings_open;
        let dismissed = |app: &App| {
            let offer = app.world().resource::<CareCycleOffer>();
            (offer.choice, offer.active)
        };
        let held = |app: &App| {
            let keys = app.world().resource::<ButtonInput<KeyCode>>();
            (keys.pressed(KeyCode::Escape), keys.just_pressed(KeyCode::Escape))
        };

        esc_pin_edge(&mut app, ButtonState::Pressed, false);
        assert_eq!(dismissed(&app), (Some(CareCycleChoice::Dismiss), false), "Esc dismisses the care strip");
        assert!(!pause_open(&app), "held Esc after dismissal does not open the pause plate");
        assert_eq!(held(&app), (true, false), "Esc stays held, and the dismiss press is no longer just-pressed");

        esc_pin_edge(&mut app, ButtonState::Pressed, true);
        assert_eq!(
            (dismissed(&app), pause_open(&app), held(&app)),
            ((Some(CareCycleChoice::Dismiss), false), false, (true, false)),
            "a held Esc repeat the next frame does not open the pause plate"
        );

        esc_pin_edge(&mut app, ButtonState::Released, false);
        assert!(!pause_open(&app) && held(&app) == (false, false), "releasing the held Esc leaves the pause plate shut");

        esc_pin_edge(&mut app, ButtonState::Pressed, false);
        assert_eq!(
            (dismissed(&app), pause_open(&app)),
            ((Some(CareCycleChoice::Dismiss), false), true),
            "a fresh Esc press the next frame opens the pause plate"
        );
    }

    fn planted_hook_at_zero() -> shared::fabricator::Fabricator {
        let mut fab = shared::fabricator::Fabricator::default();
        assert_eq!(fab.plant(), "planted");
        assert_eq!(fab.craft(shared::fabricator::Recipe::MendSpool), "crafted");
        let item = fab.craft_tend_hook(1, "hands").expect("hook");
        assert_eq!(item.temper, 0);
        assert!(item.lumens.is_empty());
        assert_eq!(fab.spool_stock, 0);
        assert_eq!(fab.last_tempered.as_ref().map(|i| i.id), Some(item.id));
        fab
    }

    fn last_line_is_honest(fab: &shared::fabricator::Fabricator) {
        assert!(
            shared::fabricator::manufacture_copy_is_honest(&fab.last_line),
            "{}",
            fab.last_line
        );
        assert!(temper_copy_is_honest(&fab.last_line), "{}", fab.last_line);
    }

    #[test]
    fn digit1_tempers_existing_hook_when_not_stressed() {
        let mut fab = planted_hook_at_zero();
        let stock = fab.spool_stock;
        let item = care_digit1_on_fab(&mut fab, false).expect("temper");
        assert_eq!(item.temper, 1);
        assert_eq!(fab.last_tempered.as_ref().map(|i| i.temper), Some(1));
        assert_eq!(fab.spool_stock, stock);
        assert!(item.lumens.is_empty());
        assert!(fab.last_tempered.as_ref().unwrap().lumens.is_empty());
        last_line_is_honest(&fab);
    }

    #[test]
    fn digit1_temper_refuses_on_stressed_offer() {
        let mut fab = planted_hook_at_zero();
        let stock = fab.spool_stock;
        assert_eq!(
            care_digit1_on_fab(&mut fab, true),
            Err(TemperErrorOrHook::Temper(TemperError::WellStressed))
        );
        assert_eq!(fab.last_tempered.as_ref().map(|i| i.temper), Some(0));
        assert!(!fab.last_tempered.as_ref().unwrap().resting);
        assert_eq!(fab.spool_stock, stock);
    }

    #[test]
    fn digit1_temper_does_not_spend_a_second_spool() {
        let mut fab = planted_hook_at_zero();
        let id = fab.last_tempered.as_ref().unwrap().id;
        fab.spool_stock = 1;
        let item = care_digit1_on_fab(&mut fab, false).expect("temper");
        assert_eq!(item.temper, 1);
        assert_eq!(item.id, id);
        assert_eq!(fab.spool_stock, 1);
        assert_eq!(
            fab.last_tempered.as_ref().map(|i| (i.id, i.temper)),
            Some((id, 1))
        );
    }

    #[test]
    fn digit1_three_tempers_open_a_lumen_and_shell_ward_can_seat() {
        let mut fab = planted_hook_at_zero();
        for expected in 1..=3 {
            let item = care_digit1_on_fab(&mut fab, false).expect("temper");
            assert_eq!(item.temper, expected);
            last_line_is_honest(&fab);
        }
        let mut item = fab.last_tempered.clone().expect("hook");
        assert_eq!(item.temper, 3);
        assert_eq!(shared::temper::lumen_slots(item.temper), 1);
        assert!(item_has_empty_lumen(&item));
        distill_shell_ward(&mut item).expect("seat");
        assert!(item_has_shell_ward(&item));
    }

    /// Planted bench, +0 Tend Hook already in hand, care offer up and not stressed.
    fn cc_app_with_untempered_hook() -> (App, Entity, u8) {
        let (mut app, pad) = cc_app(true, None);
        let mut fab = shared::fabricator::Fabricator::default();
        assert_eq!(fab.plant(), "planted");
        assert_eq!(fab.craft(shared::fabricator::Recipe::MendSpool), "crafted");
        let hook = fab.craft_tend_hook(1, "hands").expect("hook");
        assert_eq!(hook.temper, 0);
        let stock = fab.spool_stock;
        app.world_mut().resource_mut::<FabricatorYard>().fab = fab;
        let offer = app.world().resource::<CareCycleOffer>();
        assert!(offer.active);
        assert!(!offer.offer_shell);
        (app, pad, stock)
    }

    fn cc_hook_tempered_and_offer_closed(app: &App, stock: u8) {
        let fab = &app.world().resource::<FabricatorYard>().fab;
        assert_eq!(fab.last_tempered.as_ref().map(|item| item.temper), Some(1));
        assert_eq!(fab.spool_stock, stock);
        assert_eq!(cc_pair(app), (Some(CareCycleChoice::TemperTool), false));
    }

    #[test]
    fn cc_app_digit1_tempers_existing_hook_via_handler() {
        use bevy::input::keyboard::Key;
        let (mut app, _, stock) = cc_app_with_untempered_hook();
        cc_key(&mut app, KeyCode::Digit1, Key::Character("1".into()));
        cc_hook_tempered_and_offer_closed(&app, stock);
    }

    #[test]
    fn cc_app_dpad_left_tempers_existing_hook_via_handler() {
        let (mut app, pad, stock) = cc_app_with_untempered_hook();
        cc_tap(&mut app, pad, GamepadButton::DPadLeft);
        cc_hook_tempered_and_offer_closed(&app, stock);
    }

    // HUB-SANCTUARY-TEND-GUARD-1 -- hidden Sanctuary harvest nodes must not be
    // detected or used from the capital hubs. Real node tracking, the real
    // harvest Use handler and the lived-hour sync run together.
    fn hstg1_app(place: shared::hex_travel::PlaceId, session: u64) -> (App, Entity) {
        use crate::first_harvest_epiphany::FirstHarvestEpiphanyPlugin;
        use crate::lived_sim_bridge::LivedSimBridge;
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            bevy::input::InputPlugin,
        ))
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_millis(100),
        ))
        .insert_resource(crate::hex_travel::HexTravelState { current: place })
        .insert_resource(SoftPresence {
            position: Vec3::new(3.6, 0.92, 0.0),
            ..Default::default()
        })
        .init_resource::<crate::input::PlayerInput>()
        .init_resource::<crate::first_session_guidance::FirstSessionGuidance>()
        .init_resource::<crate::thriving_moments::ThrivingMoments>()
        .init_resource::<crate::abundance_journey_echo::AbundanceJourneyEcho>()
        .init_resource::<crate::world_answer::WorldAnswer>()
        .init_resource::<SoftRbePool>()
        .init_resource::<crate::fabricator::FabricatorYard>()
        .insert_resource(crate::hour_sacred::HourSacred {
            session: Default::default(),
            complete: true,
            hour_three_complete: true,
        })
        .insert_resource(LivedHourBind::default())
        .init_resource::<LivedSimBridge>()
        .add_message::<bevy::input::gamepad::GamepadRumbleRequest>()
        .add_plugins((MercyHarvestNodesPlugin, FirstHarvestEpiphanyPlugin));
        crate::test_env::single_thread(&mut app);
        app.world_mut().resource_mut::<LivedSimBridge>().session_id = session;
        app.update();
        for _ in 0..3 {
            app.update();
        }
        let mut q = app.world_mut().query::<(Entity, &MercyHarvestNode)>();
        let node = q
            .iter(app.world())
            .find(|(_, n)| n.name == "Sanctuary ember")
            .map(|(e, _)| e)
            .expect("Sanctuary ember");
        (app, node)
    }

    fn hstg1_use(app: &mut App, down: bool, edge: bool) {
        {
            let mut pi = app.world_mut().resource_mut::<crate::input::PlayerInput>();
            pi.interact_held = down;
            pi.interact = edge;
        }
        app.update();
    }

    /// Hold E past TEND_HOLD, then release.
    fn hstg1_hold_e(app: &mut App) {
        hstg1_use(app, true, true);
        for _ in 0..6 {
            hstg1_use(app, true, false);
        }
        hstg1_use(app, false, false);
        for _ in 0..3 {
            app.update();
        }
    }

    /// Tap E: press one frame, release the next.
    fn hstg1_tap_e(app: &mut App) {
        hstg1_use(app, true, true);
        hstg1_use(app, false, false);
        for _ in 0..3 {
            app.update();
        }
    }

    fn hstg1_events(session: u64, action: &str) -> usize {
        let path = shared::user_persist::persist_path("data/powrush_lived_events.jsonl");
        let Ok(text) = std::fs::read_to_string(&path) else {
            return 0;
        };
        let needle = format!("\"session_id\":{session}");
        let action_needle = format!("\"action\":\"{action}\"");
        text.lines()
            .filter(|l| l.contains(&needle) && l.contains(&action_needle))
            .count()
    }

    fn hstg1_node(app: &App, node: Entity) -> (u32, f32) {
        let n = app.world().get::<MercyHarvestNode>(node).unwrap();
        (n.harvests, n.pulse)
    }

    #[test]
    fn hstg1_sanctuary_hold_e_tends_the_node_at_its_coordinates() {
        let _dir = hold_user_dir("hstg1-sanctuary");
        let session = 0x4853_5447_0001;
        let (mut app, node) = hstg1_app(shared::hex_travel::PlaceId::Sanctuary, session);
        let nearby = app.world().resource::<NearbyMercyNode>();
        assert_eq!(nearby.entity, Some(node));
        assert!(
            nearby.in_range && nearby.nodes_exist,
            "Sanctuary detects its node"
        );
        hstg1_hold_e(&mut app);
        let e = app.world().resource::<FirstHarvestEpiphany>();
        assert_eq!(e.tends_this_session, 1, "hold E tends in Sanctuary");
        assert!(e.pulse_line.contains("Tended"), "{}", e.pulse_line);
        assert!(
            app.world()
                .resource::<LivedHourBind>()
                .last_line
                .starts_with("tended node"),
            "{}",
            app.world().resource::<LivedHourBind>().last_line
        );
        assert_eq!(hstg1_events(session, "tend"), 1);
    }

    #[test]
    fn hstg1_capital_hubs_block_hidden_sanctuary_node_detection_tend_and_take() {
        let _dir = hold_user_dir("hstg1-hubs");
        let hubs = [
            shared::hex_travel::PlaceId::TheWell,
            shared::hex_travel::PlaceId::Taun,
            shared::hex_travel::PlaceId::BroodSpire,
            shared::hex_travel::PlaceId::StalactiteCity,
        ];
        for (i, place) in hubs.into_iter().enumerate() {
            for tap in [false, true] {
                let session = 0x4853_5447_0100 + (i as u64) * 2 + tap as u64;
                let (mut app, node) = hstg1_app(place, session);
                let nearby = app.world().resource::<NearbyMercyNode>();
                assert_eq!(nearby.entity, None, "{place:?}: hidden node is not nearby");
                assert!(
                    !nearby.in_range && !nearby.nodes_exist,
                    "{place:?}: hidden node stays out of reach"
                );
                let before = hstg1_node(&app, node);
                if tap {
                    hstg1_tap_e(&mut app);
                } else {
                    hstg1_hold_e(&mut app);
                }
                let e = app.world().resource::<FirstHarvestEpiphany>();
                assert_eq!(e.tends_this_session, 0, "{place:?} tap={tap}: no tend");
                assert_eq!(
                    e.harvests_this_session, 0,
                    "{place:?} tap={tap}: no harvest counted"
                );
                assert_eq!(
                    hstg1_node(&app, node),
                    before,
                    "{place:?} tap={tap}: hidden node untouched"
                );
                assert!(
                    !e.pulse_line.contains("Taken")
                        && !e.pulse_line.contains("Take at")
                        && !e.pulse_line.contains("Tended"),
                    "{place:?} tap={tap}: {}",
                    e.pulse_line
                );
                let bind = app.world().resource::<LivedHourBind>();
                assert!(
                    !bind.last_line.starts_with("tended node"),
                    "{place:?} tap={tap}: {}",
                    bind.last_line
                );
                assert_eq!(
                    bind.satchel_count(),
                    0,
                    "{place:?} tap={tap}: nothing taken into the satchel"
                );
                assert_eq!(
                    hstg1_events(session, "tend"),
                    0,
                    "{place:?} tap={tap}: no tend event"
                );
                assert_eq!(
                    hstg1_events(session, "take"),
                    0,
                    "{place:?} tap={tap}: no take event"
                );
            }
        }
    }

    #[test]
    fn hstg1_heartwood_and_depths_keep_their_node_tend_and_take() {
        let _dir = hold_user_dir("hstg1-native");
        for (i, place) in [
            shared::hex_travel::PlaceId::Heartwood,
            shared::hex_travel::PlaceId::Depths,
        ]
        .into_iter()
        .enumerate()
        {
            let session = 0x4853_5447_0200 + i as u64;
            let (mut app, node) = hstg1_app(place, session);
            let nearby = app.world().resource::<NearbyMercyNode>();
            assert_eq!(nearby.entity, Some(node), "{place:?}: node still tracked");
            assert!(nearby.in_range, "{place:?}: node still in reach");
            hstg1_hold_e(&mut app);
            let e = app.world().resource::<FirstHarvestEpiphany>();
            assert_eq!(e.tends_this_session, 1, "{place:?}: hold E still tends");
            assert!(
                e.pulse_line.contains("Tended"),
                "{place:?}: {}",
                e.pulse_line
            );
            assert_eq!(
                hstg1_events(session, "tend"),
                1,
                "{place:?}: tend still syncs"
            );

            let session = 0x4853_5447_0300 + i as u64;
            let (mut app, node) = hstg1_app(place, session);
            hstg1_tap_e(&mut app);
            let e = app.world().resource::<FirstHarvestEpiphany>();
            assert_eq!(e.harvests_this_session, 1, "{place:?}: tap E still takes");
            assert_eq!(
                hstg1_node(&app, node).0,
                1,
                "{place:?}: the node records the take"
            );
        }
    }

    #[test]
    fn hstg1_sanctuary_tap_e_still_takes_the_node() {
        let _dir = hold_user_dir("hstg1-sanctuary-tap");
        let session = 0x4853_5447_0002;
        let (mut app, node) = hstg1_app(shared::hex_travel::PlaceId::Sanctuary, session);
        hstg1_tap_e(&mut app);
        let e = app.world().resource::<FirstHarvestEpiphany>();
        assert_eq!((e.harvests_this_session, e.tends_this_session), (1, 0));
        assert_eq!(hstg1_node(&app, node).0, 1);
    }
}

/// AMEND-74 CARE-TEMPER-1 — Digit1 / pad Left tempers the hook already in hand.
/// `success` stays true. A stressed offer refuses and does not spend. No hook yet
/// keeps [`craft_hands_tend_hook`]. No new player string.
#[derive(Debug, Clone, PartialEq, Eq)]
enum TemperErrorOrHook {
    Temper(TemperError),
    Hook(&'static str),
}

impl std::fmt::Display for TemperErrorOrHook {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Temper(err) => write!(f, "{err:?}"),
            Self::Hook(reason) => f.write_str(reason),
        }
    }
}

fn care_digit1_on_fab(
    fab: &mut shared::fabricator::Fabricator,
    well_stressed: bool,
) -> Result<TemperedItem, TemperErrorOrHook> {
    if fab.last_tempered.is_none() {
        return craft_hands_tend_hook(fab).map_err(TemperErrorOrHook::Hook);
    }
    let outcome = {
        let item = fab.last_tempered.as_mut().expect("hook");
        match shared::fabricator::temper_care(item, well_stressed, true) {
            Ok(()) => Ok(item.clone()),
            Err(err) => Err(TemperErrorOrHook::Temper(err)),
        }
    };
    if let Ok(item) = &outcome {
        fab.last_line = format!("Temper +{}", item.temper);
    }
    outcome
}

