//! QUEST-STALACTITE-1: the Cydruid hollows capital hub quest in Stalactite City.
//!
//! The Frame Steward (HUB-LIAISONS-1) stands on the steward dais in
//! PlaceId::StalactiteCity and carries the gold quest marker. Talking to the Frame Steward
//! (E) opens the Conduit Relay Check quest card in the shared quest dialogue
//! (the regal NPC Dialogue & Portrait panel), the same flow as
//! QUEST-HEARTWOOD-1, QUEST-DEPTHS-1, QUEST-THE-WELL-1, QUEST-TAUN-1 and QUEST-TBS-1.
//!
//! Accepting starts "Inspect frame conduit stations": three frame conduit
//! stations stand on Stalactite City's civic plaza. While the quest is active, E beside a
//! conduit station inspects it once. Each conduit station counts once (a saved bitmask), so
//! progress runs 0/3 to 3/3 and the Now / J Goals tracker follows it live.
//! At 3/3 the Frame Steward shows the gold ? and the turn-in pays Tending XP and
//! Bandages, with the "Quest complete" banner.
//!
//! Progress is saved in optional session fields; older saves load it fresh.
//! Canon: docs/design/STARTING_AREAS_GDD.md sections 1.3, 5 and 10, and
//! client/src/stalactite_city_hub.rs (Cydruid Relay centerpiece, amber conduit
//! rings, Frame Steward dais). The banner is "Cydruids of Heartwood"; Cydruids
//! are humans housed in cyborg frames, so stations use machined iron-slate,
//! brushed bronze and amber-to-cyan conduit lamps. Copy is ASCII and uses only
//! canon names.

use bevy::prelude::*;
use shared::hex_travel::PlaceId;

use crate::combat_core::{play_find, set_pulse};
use crate::find_label::{MarkVerb, WorldMark};
use crate::first_harvest_epiphany::FirstHarvestEpiphany;
use crate::hex_travel::HexTravelState;
use crate::hub_liaisons::HubLiaisonNpc;
use crate::human_presence::SoftPresence;
use crate::hunt_skin::{add_capped, Materials};
use crate::input::PlayerInput;
use crate::level_up::push_level_up;
use crate::skill_xp::TEND;
use crate::starting_quests::{
    quest_accepted_line, quest_complete_line, DialogueUi, PeoplesId, QuestDef, QuestDialogueField,
    PortraitDialogueBridge, QuestObjectiveKind, QuestPhase, QuestReward, RewardTargets,
    StartingQuestState, StartingZoneDef,
};

/// Three frame conduit stations around Stalactite City's civic plaza (x, z).
/// On open plaza sightlines near the Frame Steward dais, clear of the
/// Cydruid Relay centerpiece, the return pad, the steward stanchions, and
/// every hub solid.
pub const STATION_SPOTS: [[f32; 2]; 3] = [[-7.6, -3.4], [7.6, -3.4], [-8.2, -11.6]];
/// Ground reach (m) for E at a frame conduit station.
pub const STATION_REACH: f32 = 2.4;
/// Ground reach (m) for E talk at the Frame Steward.
pub const LIAISON_TALK_REACH: f32 = 3.6;
const QUEST_PULSE_SECS: f64 = 4.0;
const ALL_STATIONS: u8 = 0b111;

/// Station palette from stalactite_city_hub.rs: machined dark slate, iron
/// frame, brushed bronze, and amber conduit lamps that turn cyan once checked.
const STATION_SLATE: [f32; 3] = [0.14, 0.15, 0.21];
const STATION_IRON_SLATE: [f32; 3] = [0.21, 0.23, 0.30];
const STATION_IRON: [f32; 3] = [0.32, 0.35, 0.42];
const STATION_BRONZE: [f32; 3] = [0.74, 0.54, 0.28];
const STATION_AMBER: [f32; 3] = [0.92, 0.60, 0.22];
const STATION_CYAN: [f32; 3] = [0.18, 0.62, 0.68];

pub const STALACTITE_QUESTS: &[QuestDef] = &[QuestDef {
    id: "conduit_relay_check",
    title: "Conduit Relay Check",
    lore: "Welcome to Stalactite City. Inspect the three frame conduit stations on the civic plaza, then report back to me.",
    turn_in_lore: "All three frame conduit stations are inspected. The Cydruids of Heartwood relay reads steady. Take these field bandages.",
    objective_label: "Inspect frame conduit stations",
    objective: QuestObjectiveKind::FutureZoneHook,
    target: 3,
    reward: QuestReward {
        skill_index: TEND,
        skill_xp: 30,
        bandages: 2,
        ore: 0,
        scrap: 0,
        grant_forged_blade: false,
        summary: "+30 Tending XP, 2 Bandages",
    },
}];

pub const STALACTITE_ZONE: StartingZoneDef = StartingZoneDef {
    peoples: PeoplesId::Cydruid,
    place: PlaceId::StalactiteCity,
    zone_name: "Stalactite City",
    homeland_banner: "Cydruids of Heartwood - Stalactite City",
    giver_name: "Frame Steward",
    giver_title: "Cydruids of Heartwood",
    playable_now: true,
    quests: STALACTITE_QUESTS,
};

pub fn stalactite_zone() -> &'static StartingZoneDef {
    &STALACTITE_ZONE
}

pub fn stalactite_quest() -> &'static QuestDef {
    &STALACTITE_QUESTS[0]
}

/// Marker on a frame conduit station root; holds its index in STATION_SPOTS.
#[derive(Component, Debug, Clone, Copy)]
pub struct FrameConduitStation {
    pub index: usize,
}

/// Marker on a station conduit lamp, swapped from amber to cyan once inspected.
#[derive(Component, Debug)]
struct StationLamp;

#[derive(Component, Debug)]
struct StalactiteQuestMarkerRoot {
    base_y: f32,
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum StalactiteQuestMarkerPart {
    Exclaim,
    Question,
    Dot,
}

#[derive(Resource, Debug, Clone)]
struct StalactiteQuestMats {
    gold: Handle<StandardMaterial>,
    silver: Handle<StandardMaterial>,
    lamp_idle: Handle<StandardMaterial>,
    lamp_done: Handle<StandardMaterial>,
}

/// Relay station prompt and E hold state.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct StalactiteQuestRuntime {
    /// Relay station within inspect reach while the quest is active.
    pub near_station: Option<usize>,
    hold_e_until_release: bool,
}

#[derive(Component)]
struct StationPromptRoot;
#[derive(Component)]
struct StationPromptText;

pub fn station_prompt(index: usize, inspected: bool) -> String {
    if inspected {
        format!("Frame conduit station {} inspected", index + 1)
    } else {
        format!("E inspect frame conduit station {}", index + 1)
    }
}

fn ground_dist(a: [f32; 2], x: f32, z: f32) -> f32 {
    ((a[0] - x).powi(2) + (a[1] - z).powi(2)).sqrt()
}

/// Nearest conduit station within inspect reach, if any.
pub fn station_in_reach(x: f32, z: f32) -> Option<usize> {
    STATION_SPOTS
        .iter()
        .enumerate()
        .map(|(i, s)| (i, ground_dist(*s, x, z)))
        .filter(|(_, d)| *d <= STATION_REACH)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, _)| i)
}

impl StartingQuestState {
    pub fn stalactite_inspected_count(&self) -> u32 {
        (self.stalactite_mask & ALL_STATIONS).count_ones()
    }

    pub fn stalactite_station_inspected(&self, index: usize) -> bool {
        index < 3 && self.stalactite_mask & (1 << index) != 0
    }

    /// Live Now / J Goals tracker line while in Stalactite City.
    pub fn stalactite_hud_tracker_line(&self) -> Option<String> {
        let zone = stalactite_zone();
        let q = stalactite_quest();
        match self.stalactite_phase {
            QuestPhase::Available => Some(format!("Talk to {} (!)", zone.giver_name)),
            QuestPhase::Active => Some(format!(
                "{} ({}/{})",
                q.objective_label,
                self.stalactite_progress.min(q.target),
                q.target
            )),
            QuestPhase::ReadyToTurnIn => Some(format!("Return to {} (?)", zone.giver_name)),
            QuestPhase::AllCompleted => None,
        }
    }

    /// J Goals journal entry for Conduit Relay Check. Shown in Stalactite City, and
    /// anywhere once the quest is accepted, until it is completed.
    pub fn stalactite_journal_entry(&self, place: PlaceId) -> Option<String> {
        let q = stalactite_quest();
        match self.stalactite_phase {
            QuestPhase::Available if place == PlaceId::StalactiteCity => {
                Some(format!("- {}\n  Talk to the Frame Steward in Stalactite City.", q.title))
            }
            QuestPhase::Active => Some(format!(
                "- {}\n  {}: {}/{}\n  Gives: {}",
                q.title,
                q.objective_label,
                self.stalactite_progress.min(q.target),
                q.target,
                q.reward.summary
            )),
            QuestPhase::ReadyToTurnIn => Some(format!(
                "- {}\n  Return to the Frame Steward in Stalactite City.\n  Gives: {}",
                q.title, q.reward.summary
            )),
            QuestPhase::AllCompleted if place == PlaceId::StalactiteCity => Some(format!("(done) {}", q.title)),
            _ => None,
        }
    }

    pub fn accept_stalactite(&mut self) -> Option<&'static QuestDef> {
        if self.stalactite_phase != QuestPhase::Available {
            return None;
        }
        self.stalactite_phase = QuestPhase::Active;
        self.stalactite_progress = 0;
        self.stalactite_mask = 0;
        Some(stalactite_quest())
    }

    /// Inspect one conduit station. Only inside Stalactite City, only while active, and each
    /// conduit station counts once.
    pub fn inspect_stalactite_station(&mut self, in_stalactite: bool, index: usize) -> bool {
        if !in_stalactite || self.stalactite_phase != QuestPhase::Active || index >= 3 {
            return false;
        }
        if self.stalactite_station_inspected(index) {
            return false;
        }
        self.stalactite_mask |= 1 << index;
        let q = stalactite_quest();
        self.stalactite_progress = self.stalactite_inspected_count().min(q.target);
        if self.stalactite_progress >= q.target {
            self.stalactite_phase = QuestPhase::ReadyToTurnIn;
        }
        true
    }

    pub fn complete_stalactite(
        &mut self,
        materials: Option<&mut Materials>,
        skills: Option<&mut crate::skill_xp::SkillXp>,
    ) -> Option<(&'static QuestDef, Option<(usize, u32)>)> {
        if self.stalactite_phase != QuestPhase::ReadyToTurnIn {
            return None;
        }
        let q = stalactite_quest();
        let reward = q.reward;
        let leveled = skills
            .and_then(|s| s.gain(reward.skill_index, reward.skill_xp))
            .map(|lvl| (reward.skill_index, lvl));
        if let Some(m) = materials {
            if reward.bandages > 0 {
                add_capped(&mut m.bandages, reward.bandages);
            }
        }
        self.stalactite_phase = QuestPhase::AllCompleted;
        self.stalactite_progress = q.target;
        Some((q, leveled))
    }

    pub fn stalactite_to_save(&self) -> (Option<u8>, Option<u32>, Option<u8>) {
        let phase = match self.stalactite_phase {
            QuestPhase::Available => 0,
            QuestPhase::Active => 1,
            QuestPhase::ReadyToTurnIn => 2,
            QuestPhase::AllCompleted => 3,
        };
        (Some(phase), Some(self.stalactite_progress), Some(self.stalactite_mask & ALL_STATIONS))
    }

    /// Bounded restore: unknown phases load fresh, the mask keeps 3 bits, and
    /// progress is recounted from the mask so a damaged save cannot claim more.
    pub fn restore_stalactite(&mut self, phase: Option<u8>, _progress: Option<u32>, mask: Option<u8>) {
        self.stalactite_phase = match phase {
            Some(1) => QuestPhase::Active,
            Some(2) => QuestPhase::ReadyToTurnIn,
            Some(3) => QuestPhase::AllCompleted,
            _ => QuestPhase::Available,
        };
        let q = stalactite_quest();
        self.stalactite_mask = mask.unwrap_or(0) & ALL_STATIONS;
        match self.stalactite_phase {
            QuestPhase::Available => {
                self.stalactite_mask = 0;
                self.stalactite_progress = 0;
            }
            QuestPhase::Active => {
                self.stalactite_progress = self.stalactite_inspected_count();
                if self.stalactite_progress >= q.target {
                    self.stalactite_phase = QuestPhase::ReadyToTurnIn;
                }
            }
            QuestPhase::ReadyToTurnIn | QuestPhase::AllCompleted => {
                self.stalactite_mask = ALL_STATIONS;
                self.stalactite_progress = q.target;
            }
        }
    }
}

pub struct QuestStalactitePlugin;

impl Plugin for QuestStalactitePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<StalactiteQuestRuntime>().add_systems(
            Update,
            (
                sync_stalactite_stations,
                sync_stalactite_marker,
                stalactite_liaison_talk,
                inspect_stalactite_station,
                animate_stalactite_marker,
                station_prompt_ui,
            )
                .chain()
                .after(crate::hunt_skin::tend_hunt)
                .before(crate::first_harvest_epiphany::handle_interact_harvest)
                .after(crate::hub_liaisons::hub_liaison_interact),
        );
    }
}

fn here_stalactite(travel: Option<&HexTravelState>) -> bool {
    travel.is_some_and(|t| t.current == PlaceId::StalactiteCity)
}

fn lit(mats: &mut Assets<StandardMaterial>, rgb: [f32; 3], metallic: f32, roughness: f32) -> Handle<StandardMaterial> {
    mats.add(StandardMaterial {
        base_color: Color::srgb(rgb[0], rgb[1], rgb[2]),
        metallic,
        perceptual_roughness: roughness,
        ..default()
    })
}

fn glow(mats: &mut Assets<StandardMaterial>, rgb: [f32; 3], boost: f32) -> Handle<StandardMaterial> {
    mats.add(StandardMaterial {
        base_color: Color::srgb(rgb[0], rgb[1], rgb[2]),
        emissive: LinearRgba::rgb(rgb[0] * boost, rgb[1] * boost, rgb[2] * boost),
        metallic: 0.15,
        perceptual_roughness: 0.2,
        ..default()
    })
}

fn unlit(mats: &mut Assets<StandardMaterial>, rgb: [f32; 3]) -> Handle<StandardMaterial> {
    mats.add(StandardMaterial {
        base_color: Color::srgb(rgb[0], rgb[1], rgb[2]),
        emissive: LinearRgba::rgb(rgb[0] * 1.4, rgb[1] * 1.4, rgb[2] * 1.4),
        unlit: true,
        ..default()
    })
}

fn sync_stalactite_stations(
    mut cmd: Commands,
    travel: Option<Res<HexTravelState>>,
    mut assets: Option<StalactiteMarkerAssets>,
    state: Res<StartingQuestState>,
    mut lamps: Query<(&ChildOf, &mut MeshMaterial3d<StandardMaterial>), With<StationLamp>>,
    stations: Query<(Entity, &FrameConduitStation)>,
) {
    if !here_stalactite(travel.as_deref()) {
        for (e, _) in &stations {
            cmd.entity(e).despawn();
        }
        return;
    }
    if stations.is_empty() {
        let Some(assets) = assets.as_mut() else { return };
        let (Some(meshes), Some(mats)) = (assets.meshes.as_deref_mut(), assets.mats.as_deref_mut()) else {
            return;
        };
        let stone = lit(mats, STATION_SLATE, 0.06, 0.62);
        let stone_top = lit(mats, STATION_IRON_SLATE, 0.06, 0.56);
        let gold = lit(mats, STATION_BRONZE, 0.78, 0.26);
        let pewter = lit(mats, STATION_IRON, 0.65, 0.28);
        let lamp_idle = glow(mats, STATION_AMBER, 2.2);
        let lamp_done = glow(mats, STATION_CYAN, 2.2);
        cmd.insert_resource(StalactiteQuestMats {
            gold: unlit(mats, crate::starting_quests::MARKER_GOLD),
            silver: unlit(mats, crate::starting_quests::MARKER_SILVER),
            lamp_idle: lamp_idle.clone(),
            lamp_done: lamp_done.clone(),
        });
        let base = meshes.add(crate::prop_shapes::octagonal_plinth_mesh(0.62, 0.22, 0.04));
        let top = meshes.add(crate::prop_shapes::octagonal_plinth_mesh(0.46, 0.16, 0.03));
        let ring = meshes.add(crate::prop_shapes::octagonal_ring_mesh(0.40, 0.50, 0.05));
        let shaft = meshes.add(crate::prop_shapes::crystal_shard_mesh(0.13, 1.35));
        let gem = meshes.add(crate::prop_shapes::faceted_gem_mesh(0.17, 0.36));
        for (index, [x, z]) in STATION_SPOTS.iter().enumerate() {
            let done = state.stalactite_station_inspected(index)
                || matches!(state.stalactite_phase, QuestPhase::ReadyToTurnIn | QuestPhase::AllCompleted);
            cmd.spawn((
                Name::new("FrameConduitStation"),
                FrameConduitStation { index },
                Transform::from_xyz(*x, 0.0, *z),
                Visibility::Visible,
                WorldMark {
                    place: PlaceId::StalactiteCity,
                    age: crate::fight_end::DROP_GROW,
                    name: "Frame conduit station",
                    verb: MarkVerb::Talk,
                    lift: 2.4,
                    claimed: false,
                },
            ))
            .with_children(|p| {
                p.spawn((Name::new("FrameConduitStationBase"), Mesh3d(base.clone()), MeshMaterial3d(stone.clone()), Transform::from_xyz(0.0, 0.0, 0.0)));
                p.spawn((Name::new("FrameConduitStationTop"), Mesh3d(top.clone()), MeshMaterial3d(stone_top.clone()), Transform::from_xyz(0.0, 0.22, 0.0)));
                p.spawn((Name::new("FrameConduitStationBronzeRing"), Mesh3d(ring.clone()), MeshMaterial3d(gold.clone()), Transform::from_xyz(0.0, 0.38, 0.0)));
                p.spawn((Name::new("FrameConduitStationShaft"), Mesh3d(shaft.clone()), MeshMaterial3d(pewter.clone()), Transform::from_xyz(0.0, 0.38, 0.0)));
                p.spawn((
                    Name::new("FrameConduitStationLamp"),
                    StationLamp,
                    Mesh3d(gem.clone()),
                    MeshMaterial3d(if done { lamp_done.clone() } else { lamp_idle.clone() }),
                    Transform::from_xyz(0.0, 1.95, 0.0),
                ));
            });
        }
        return;
    }
    let Some(m) = assets.as_ref().and_then(|a| a.stored.as_deref()) else { return };
    for (parent, mut mat) in &mut lamps {
        let Ok((_, st)) = stations.get(parent.parent()) else { continue };
        let done = state.stalactite_station_inspected(st.index)
            || matches!(state.stalactite_phase, QuestPhase::ReadyToTurnIn | QuestPhase::AllCompleted);
        let want = if done { &m.lamp_done } else { &m.lamp_idle };
        if mat.0 != *want {
            mat.0 = want.clone();
        }
    }
}

#[derive(bevy::ecs::system::SystemParam)]
struct StalactiteMarkerAssets<'w> {
    meshes: Option<ResMut<'w, Assets<Mesh>>>,
    mats: Option<ResMut<'w, Assets<StandardMaterial>>>,
    stored: Option<Res<'w, StalactiteQuestMats>>,
}

type LiaisonRoots<'w, 's> = Query<'w, 's, (Entity, &'static HubLiaisonNpc, Option<&'static Children>)>;

fn sync_stalactite_marker(
    mut cmd: Commands,
    travel: Option<Res<HexTravelState>>,
    liaisons: LiaisonRoots,
    markers: Query<(), With<StalactiteQuestMarkerRoot>>,
    assets: Option<StalactiteMarkerAssets>,
    mut state: ResMut<StartingQuestState>,
) {
    if !here_stalactite(travel.as_deref()) {
        if state.stalactite_dialogue {
            state.dialogue_open = false;
            state.stalactite_dialogue = false;
        }
        return;
    }
    let Some((root, _, children)) = liaisons.iter().find(|(_, n, _)| n.place == PlaceId::StalactiteCity) else {
        return;
    };
    if children.is_some_and(|c| c.iter().any(|e| markers.get(e).is_ok())) {
        return;
    }
    let Some(mut assets) = assets else { return };
    let gold = if let Some(m) = assets.stored.as_deref() {
        m.gold.clone()
    } else {
        let Some(mats) = assets.mats.as_deref_mut() else { return };
        unlit(mats, crate::starting_quests::MARKER_GOLD)
    };
    let Some(meshes) = assets.meshes.as_deref_mut() else { return };
    let exclaim = meshes.add(crate::character_shapes::quest_exclaim_mesh());
    let question = meshes.add(crate::character_shapes::quest_question_mesh());
    let dot = meshes.add(crate::prop_shapes::faceted_gem_mesh(0.095, 0.18));
    let marker = cmd
        .spawn((
            Name::new("StalactiteQuestMarkerRoot"),
            StalactiteQuestMarkerRoot { base_y: 2.24 },
            Transform::from_xyz(0.0, 2.24, 0.0),
            Visibility::Visible,
        ))
        .with_children(|m| {
            m.spawn((Name::new("StalactiteQuestExclaimBar"), StalactiteQuestMarkerPart::Exclaim, Mesh3d(exclaim), MeshMaterial3d(gold.clone()), Transform::IDENTITY, Visibility::Visible));
            m.spawn((Name::new("StalactiteQuestQuestionHook"), StalactiteQuestMarkerPart::Question, Mesh3d(question), MeshMaterial3d(gold.clone()), Transform::IDENTITY, Visibility::Hidden));
            m.spawn((Name::new("StalactiteQuestMarkerDot"), StalactiteQuestMarkerPart::Dot, Mesh3d(dot), MeshMaterial3d(gold), Transform::IDENTITY, Visibility::Visible));
        })
        .id();
    cmd.entity(root).add_child(marker);
}

fn animate_stalactite_marker(
    state: Res<StartingQuestState>,
    time: Option<Res<Time>>,
    mats: Option<Res<StalactiteQuestMats>>,
    mut roots: Query<(&StalactiteQuestMarkerRoot, &mut Transform, &mut Visibility), Without<StalactiteQuestMarkerPart>>,
    mut parts: Query<(&StalactiteQuestMarkerPart, &mut Visibility, &mut MeshMaterial3d<StandardMaterial>), Without<StalactiteQuestMarkerRoot>>,
) {
    let t = time.as_deref().map_or(0.0, |tm| tm.elapsed_secs());
    let bob = (t * 2.6).sin() * 0.08;
    let show_root = state.stalactite_phase != QuestPhase::AllCompleted;
    for (mr, mut tf, mut vis) in &mut roots {
        tf.translation.y = mr.base_y + bob;
        tf.rotation = Quat::from_rotation_y(t * 0.9);
        vis.set_if_neq(if show_root { Visibility::Visible } else { Visibility::Hidden });
    }
    let show_exclaim = state.stalactite_phase == QuestPhase::Available;
    let show_question = matches!(state.stalactite_phase, QuestPhase::Active | QuestPhase::ReadyToTurnIn);
    let mat_handle = mats.as_deref().map(|m| {
        if state.stalactite_phase == QuestPhase::Active { m.silver.clone() } else { m.gold.clone() }
    });
    for (part, mut vis, mut mat) in &mut parts {
        match part {
            StalactiteQuestMarkerPart::Exclaim => vis.set_if_neq(if show_exclaim { Visibility::Visible } else { Visibility::Hidden }),
            StalactiteQuestMarkerPart::Question => vis.set_if_neq(if show_question { Visibility::Visible } else { Visibility::Hidden }),
            StalactiteQuestMarkerPart::Dot => false
        };
        if let Some(h) = &mat_handle {
            if mat.0 != *h {
                mat.0 = h.clone();
            }
        }
    }
}

/// E at the Frame Steward opens the quest card instead of the plain
/// orientation card while the quest is not yet complete.
fn stalactite_liaison_talk(
    mut state: ResMut<StartingQuestState>,
    mut liaison: Option<ResMut<crate::hub_liaisons::HubLiaisonState>>,
    travel: Option<Res<HexTravelState>>,
    presence: Option<Res<SoftPresence>>,
    input: Option<Res<PlayerInput>>,
    mut epi: Option<ResMut<FirstHarvestEpiphany>>,
    liaisons: Query<&HubLiaisonNpc>,
) {
    if !here_stalactite(travel.as_deref()) || state.stalactite_phase == QuestPhase::AllCompleted {
        return;
    }
    if !liaisons.iter().any(|n| n.place == PlaceId::StalactiteCity) {
        return;
    }
    let spot = crate::stalactite_city_hub::STEWARD_DAIS_SPOT;
    let dist = presence.as_deref().map_or(f32::MAX, |p| ground_dist(spot, p.position.x, p.position.z));
    if dist > LIAISON_TALK_REACH {
        return;
    }
    // The Liaison owns E here: keep the orientation card from opening too.
    if let Some(l) = liaison.as_deref_mut() {
        if l.open == Some(PlaceId::StalactiteCity) {
            l.open = None;
        }
    }
    if let Some(e) = epi.as_deref_mut() {
        e.hunt_claims_e = true;
    }
    let pressed = input.as_deref().is_some_and(|i| i.interact);
    if pressed && !state.dialogue_open {
        state.dialogue_open = true;
        state.stalactite_dialogue = true;
        state.heartwood_dialogue = false;
        state.depths_dialogue = false;
        state.well_dialogue = false;
        state.taun_dialogue = false;
        state.tbs_dialogue = false;
    }
}

#[derive(bevy::ecs::system::SystemParam)]
struct StalactiteInspectFx<'w> {
    presence: Option<Res<'w, SoftPresence>>,
    input: Option<Res<'w, PlayerInput>>,
    time: Option<Res<'w, Time>>,
    assets: Option<Res<'w, AssetServer>>,
    mute: Option<Res<'w, crate::local_settings::MasterMuteGain>>,
}

fn inspect_stalactite_station(
    mut cmd: Commands,
    mut state: ResMut<StartingQuestState>,
    mut rt: ResMut<StalactiteQuestRuntime>,
    travel: Option<Res<HexTravelState>>,
    mut epi: Option<ResMut<FirstHarvestEpiphany>>,
    fx: StalactiteInspectFx,
) {
    let in_stalactite = here_stalactite(travel.as_deref());
    let near = if in_stalactite && state.stalactite_phase == QuestPhase::Active {
        fx.presence.as_deref().and_then(|p| station_in_reach(p.position.x, p.position.z))
    } else {
        None
    };
    rt.near_station = near;
    let pressed = fx.input.as_deref().is_some_and(|i| i.interact);
    let held = fx.input.as_deref().is_some_and(|i| i.interact_held || i.interact);
    if !held {
        rt.hold_e_until_release = false;
    }
    let Some(i) = near else {
        if rt.hold_e_until_release {
            if let Some(e) = epi.as_deref_mut() {
                e.hunt_claims_e = true;
            }
        }
        return;
    };
    if let Some(e) = epi.as_deref_mut() {
        e.hunt_claims_e = true;
    }
    if state.dialogue_open || rt.hold_e_until_release || !pressed {
        return;
    }
    if state.inspect_stalactite_station(in_stalactite, i) {
        rt.hold_e_until_release = true;
        let q = stalactite_quest();
        let line = format!("{} ({}/{})", q.objective_label, state.stalactite_progress.min(q.target), q.target);
        let now = fx.time.as_deref().map_or(0.0, |t| t.elapsed_secs_f64());
        if let Some(e) = epi.as_mut() {
            set_pulse(e, line, now + QUEST_PULSE_SECS);
        }
        play_find(&mut cmd, fx.assets.as_deref(), fx.mute.as_deref());
    }
}

fn station_prompt_ui(
    mut cmd: Commands,
    rt: Res<StalactiteQuestRuntime>,
    state: Res<StartingQuestState>,
    cams: Query<Entity, With<crate::ui_above_world::LivedUiCamera>>,
    roots: Query<Entity, With<StationPromptRoot>>,
    mut texts: Query<&mut Text, With<StationPromptText>>,
) {
    let want = rt.near_station.filter(|_| !state.dialogue_open).map(|i| station_prompt(i, state.stalactite_station_inspected(i)));
    match (want, roots.iter().next()) {
        (Some(line), None) => {
            let Ok(cam) = cams.single() else { return };
            cmd.spawn((
                StationPromptRoot,
                Node {
                    position_type: PositionType::Absolute,
                    bottom: Val::Px(150.0),
                    width: Val::Percent(100.0),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                bevy::ui::UiTargetCamera(cam),
                GlobalZIndex(60),
            ))
            .with_children(|c| {
                c.spawn((
                    StationPromptText,
                    Node { padding: UiRect::axes(Val::Px(12.0), Val::Px(5.0)), ..default() },
                    BackgroundColor(Color::srgba(0.04, 0.03, 0.08, 0.82)),
                    Text::new(line),
                    TextFont { font_size: FontSize::Px(18.0), ..default() },
                    TextColor(Color::srgb(0.96, 0.90, 0.70)),
                ));
            });
        }
        (Some(line), Some(_)) => {
            for mut t in &mut texts {
                if t.0 != line {
                    t.0 = line.clone();
                }
            }
        }
        (None, Some(_)) => {
            for e in &roots {
                cmd.entity(e).despawn();
            }
        }
        (None, None) => {}
    }
}

/// Drives the shared quest dialogue while the Frame Steward opened it.
pub(crate) fn drive_stalactite_dialogue(
    cmd: &mut Commands,
    state: &mut StartingQuestState,
    keyboard: &mut Option<ResMut<ButtonInput<KeyCode>>>,
    ui: &mut DialogueUi,
    rewards: &mut RewardTargets,
    just_opened: &mut bool,
    bridge: &mut Option<ResMut<PortraitDialogueBridge>>,
) {
    let zone = stalactite_zone();
    let q = stalactite_quest();
    let lore_copy = if state.stalactite_phase == QuestPhase::ReadyToTurnIn { q.turn_in_lore } else { q.lore };
    let btn = match state.stalactite_phase {
        QuestPhase::Available => "[E] Accept Quest",
        QuestPhase::ReadyToTurnIn => "[E] Complete Quest",
        QuestPhase::Active | QuestPhase::AllCompleted => "[E] Continue",
    };
    let objective = format!(
        "Objective: {} ({}/{})",
        q.objective_label,
        state.stalactite_progress.min(q.target),
        q.target
    );
    let reward = format!("Rewards: {}", q.reward.summary);
    let speaker = format!("{} - {}", zone.giver_name, zone.giver_title);
    for (field, mut t) in &mut ui.fields {
        match field {
            QuestDialogueField::Banner => t.0 = zone.homeland_banner.to_string(),
            QuestDialogueField::Title => t.0 = q.title.to_string(),
            QuestDialogueField::Speaker => t.0 = speaker.clone(),
            QuestDialogueField::Lore => t.0 = lore_copy.to_string(),
            QuestDialogueField::Objective => t.0 = objective.clone(),
            QuestDialogueField::Reward => t.0 = reward.clone(),
            QuestDialogueField::PrimaryLabel => t.0 = btn.to_string(),
        }
    }
    if !*just_opened {
        *just_opened = true;
        return;
    }
    let esc_pressed = keyboard.as_deref().is_some_and(|k| k.just_pressed(KeyCode::Escape));
    let portrait_close = bridge.as_deref_mut().is_some_and(|b| std::mem::take(&mut b.close_request));
    if esc_pressed || !ui.close_clicks.is_empty() || portrait_close {
        if esc_pressed {
            if let Some(k) = keyboard.as_deref_mut() {
                k.clear_just_pressed(KeyCode::Escape);
            }
        }
        state.dialogue_open = false;
        *just_opened = false;
        return;
    }
    let e_pressed = keyboard
        .as_deref()
        .is_some_and(|k| k.just_pressed(KeyCode::KeyE) || k.just_pressed(KeyCode::Enter));
    let portrait_primary = bridge.as_deref_mut().is_some_and(|b| std::mem::take(&mut b.primary_request));
    if !e_pressed && ui.primary_clicks.is_empty() && !portrait_primary {
        return;
    }
    if let Some(k) = keyboard.as_deref_mut() {
        k.clear_just_pressed(KeyCode::Enter);
    }
    let now = rewards.time.as_deref().map_or(0.0, |t| t.elapsed_secs_f64());
    match state.stalactite_phase {
        QuestPhase::Available => {
            if state.accept_stalactite().is_some() {
                if let Some(epi) = rewards.epi.as_mut() {
                    set_pulse(epi, quest_accepted_line(q.title), now + QUEST_PULSE_SECS);
                }
                play_find(cmd, rewards.assets.as_deref(), rewards.mute.as_deref());
            }
        }
        QuestPhase::ReadyToTurnIn => {
            if let Some((done, leveled)) = state.complete_stalactite(
                rewards.materials.as_deref_mut(),
                rewards.skills.as_deref_mut(),
            ) {
                if let Some(epi) = rewards.epi.as_mut() {
                    set_pulse(epi, quest_complete_line(done.title), now + QUEST_PULSE_SECS);
                }
                play_find(cmd, rewards.assets.as_deref(), rewards.mute.as_deref());
                if let Some((skill_idx, lvl)) = leveled {
                    push_level_up(cmd, skill_idx, lvl);
                }
            }
        }
        QuestPhase::Active | QuestPhase::AllCompleted => {}
    }
    state.dialogue_open = false;
    *just_opened = false;
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::hub_liaisons::{HubLiaisonState, HubLiaisonsPlugin};
    use crate::skill_xp::SkillXp;
    use crate::starting_quests::StartingQuestsPlugin;
    use crate::stalactite_city_hub::{point_clear_of_solids, StalactiteCityHubPlugin};

    fn qsc1_app(place: PlaceId) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(HexTravelState { current: place })
            .init_resource::<SoftPresence>()
            .init_resource::<PlayerInput>()
            .init_resource::<Materials>()
            .init_resource::<SkillXp>()
            .init_resource::<FirstHarvestEpiphany>()
            .add_plugins(StalactiteCityHubPlugin)
            .add_plugins(HubLiaisonsPlugin)
            .add_plugins(StartingQuestsPlugin)
            .add_plugins(QuestStalactitePlugin);
        crate::test_env::single_thread(&mut app);
        for _ in 0..3 {
            app.update();
        }
        app
    }

    fn qsc1_press(app: &mut App, x: f32, z: f32) {
        app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(x, 0.9, z);
        app.world_mut().resource_mut::<PlayerInput>().interact = false;
        app.update();
        app.world_mut().resource_mut::<PlayerInput>().interact = true;
        app.update();
        app.world_mut().resource_mut::<PlayerInput>().interact = false;
        app.update();
    }

    fn qsc1_key(app: &mut App, key: KeyCode) {
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(key);
        app.update();
        {
            let mut k = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            k.release(key);
            k.clear();
        }
        app.update();
    }

    fn qsc1_talk_liaison(app: &mut App) {
        let [x, z] = crate::stalactite_city_hub::STEWARD_DAIS_SPOT;
        qsc1_press(app, x, z + 2.0);
    }

    fn count<T: Component>(app: &mut App) -> usize {
        app.world_mut().query_filtered::<Entity, With<T>>().iter(app.world()).count()
    }

    #[test]
    fn qsc1_stations_and_marker_spawn_only_in_stalactite() {
        let mut app = qsc1_app(PlaceId::StalactiteCity);
        assert_eq!(count::<FrameConduitStation>(&mut app), 3);
        assert_eq!(count::<StalactiteQuestMarkerRoot>(&mut app), 1, "gold quest marker on the Frame Steward");
        for place in [PlaceId::Sanctuary, PlaceId::Heartwood, PlaceId::Depths, PlaceId::TheWell, PlaceId::Taun, PlaceId::BroodSpire] {
            let mut other = qsc1_app(place);
            assert_eq!(count::<FrameConduitStation>(&mut other), 0, "{place:?} gets no frame conduit stations");
            assert_eq!(count::<StalactiteQuestMarkerRoot>(&mut other), 0, "{place:?} gets no Stalactite City quest marker");
            let line = other.world().resource::<StartingQuestState>().hud_tracker_line(place).unwrap_or_default();
            assert!(!line.contains("conduit station") && !line.contains("Conduit Relay"), "{place:?}: {line}");
        }
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Sanctuary;
        app.update();
        app.update();
        assert_eq!(count::<FrameConduitStation>(&mut app), 0, "conduit stations despawn on leaving Stalactite City");
    }

    #[test]
    fn qsc1_liaison_offers_quest_and_plain_card_stays_shut() {
        let mut app = qsc1_app(PlaceId::StalactiteCity);
        assert_eq!(
            app.world().resource::<StartingQuestState>().hud_tracker_line(PlaceId::StalactiteCity).as_deref(),
            Some("Talk to Frame Steward (!)")
        );
        qsc1_talk_liaison(&mut app);
        let st = app.world().resource::<StartingQuestState>();
        assert!(st.dialogue_open && st.stalactite_dialogue, "E at the Frame Steward opens the quest card");
        assert_eq!(app.world().resource::<HubLiaisonState>().open, None, "orientation card does not stack");
        assert_eq!(st.stalactite_phase, QuestPhase::Available);
        qsc1_key(&mut app, KeyCode::KeyE);
        let st = app.world().resource::<StartingQuestState>();
        assert_eq!(st.stalactite_phase, QuestPhase::Active);
        assert!(!st.dialogue_open);
        assert_eq!(
            st.hud_tracker_line(PlaceId::StalactiteCity).as_deref(),
            Some("Inspect frame conduit stations (0/3)")
        );
    }

    #[test]
    fn qsc1_accept_steps_turn_in_and_reward() {
        let mut app = qsc1_app(PlaceId::StalactiteCity);
        qsc1_talk_liaison(&mut app);
        qsc1_key(&mut app, KeyCode::KeyE);
        for (i, [x, z]) in STATION_SPOTS.iter().enumerate() {
            qsc1_press(&mut app, *x, z + 1.0);
            let st = app.world().resource::<StartingQuestState>();
            assert_eq!(st.stalactite_progress, i as u32 + 1, "conduit station {i}");
            qsc1_press(&mut app, *x, z + 1.0);
            assert_eq!(app.world().resource::<StartingQuestState>().stalactite_progress, i as u32 + 1, "no double count");
        }
        let st = app.world().resource::<StartingQuestState>();
        assert_eq!(st.stalactite_phase, QuestPhase::ReadyToTurnIn);
        assert_eq!(
            st.hud_tracker_line(PlaceId::StalactiteCity).as_deref(),
            Some("Return to Frame Steward (?)")
        );
        let bandages = app.world().resource::<Materials>().bandages;
        let tend = app.world().resource::<SkillXp>().xp[TEND];
        qsc1_talk_liaison(&mut app);
        assert!(app.world().resource::<StartingQuestState>().dialogue_open);
        qsc1_key(&mut app, KeyCode::KeyE);
        let st = app.world().resource::<StartingQuestState>();
        assert_eq!(st.stalactite_phase, QuestPhase::AllCompleted);
        assert_eq!(st.hud_tracker_line(PlaceId::StalactiteCity), None);
        assert_eq!(app.world().resource::<Materials>().bandages, bandages + 2);
        assert!(app.world().resource::<SkillXp>().xp[TEND] >= tend + 30);
        let epi = app.world().resource::<FirstHarvestEpiphany>();
        assert_eq!(epi.pulse_line, "Quest complete: Conduit Relay Check");
    }

    #[test]
    fn qsc1_progress_only_counts_inside_stalactite_and_persists_across_reload() {
        let mut st = StartingQuestState::default();
        assert!(st.accept_stalactite().is_some());
        assert!(!st.inspect_stalactite_station(false, 0), "outside Stalactite City never counts");
        assert!(st.inspect_stalactite_station(true, 1));
        assert_eq!(st.stalactite_progress, 1);
        let (phase, progress, mask) = st.stalactite_to_save();
        let mut again = StartingQuestState::default();
        again.restore_stalactite(phase, progress, mask);
        assert_eq!(again.stalactite_phase, QuestPhase::Active);
        assert_eq!(again.stalactite_progress, 1);
        assert!(again.stalactite_station_inspected(1));
        assert!(!again.inspect_stalactite_station(true, 1), "saved conduit station stays counted once");
        assert!(again.inspect_stalactite_station(true, 0));
        assert!(again.inspect_stalactite_station(true, 2));
        assert_eq!(again.stalactite_phase, QuestPhase::ReadyToTurnIn);
        let (phase, progress, mask) = again.stalactite_to_save();
        let mut done = StartingQuestState::default();
        done.restore_stalactite(phase, progress, mask);
        assert_eq!(done.stalactite_phase, QuestPhase::ReadyToTurnIn);
        let mut mats = Materials::default();
        assert!(done.complete_stalactite(Some(&mut mats), None).is_some());
        let (phase, progress, mask) = done.stalactite_to_save();
        let mut reloaded = StartingQuestState::default();
        reloaded.restore_stalactite(phase, progress, mask);
        assert_eq!(reloaded.stalactite_phase, QuestPhase::AllCompleted, "completion persists");
        let mut fresh = StartingQuestState::default();
        fresh.restore_stalactite(None, None, None);
        assert_eq!(fresh.stalactite_phase, QuestPhase::Available, "older saves load fresh");
        let mut bad = StartingQuestState::default();
        bad.restore_stalactite(Some(1), Some(3), Some(0b1000_0001));
        assert_eq!(bad.stalactite_progress, 1, "damaged save recounts from the mask");
        let mut bad_phase = StartingQuestState::default();
        bad_phase.restore_stalactite(Some(200), Some(99), Some(255));
        assert_eq!(bad_phase.stalactite_phase, QuestPhase::Available);
        assert_eq!(bad_phase.stalactite_mask, 0);
    }

    #[test]
    fn qsc1_other_chains_stay_intact() {
        let st = StartingQuestState::default();
        assert_eq!(st.hud_tracker_line(PlaceId::Sanctuary).as_deref(), Some("Talk to Warden Vance (!)"));
        assert_eq!(st.hud_tracker_line(PlaceId::Heartwood).as_deref(), Some("Talk to Frame Steward (!)"));
        assert_eq!(st.hud_tracker_line(PlaceId::Depths).as_deref(), Some("Talk to Dominion Commander (!)"));
        assert_eq!(st.hud_tracker_line(PlaceId::Taun).as_deref(), Some("Talk to Relay Captain (!)"));
        assert_eq!(st.hud_tracker_line(PlaceId::BroodSpire).as_deref(), Some("Talk to Dominion Commander (!)"));
        assert_eq!(st.hud_tracker_line(PlaceId::StalactiteCity).as_deref(), Some("Talk to Frame Steward (!)"));
        assert_eq!(st.hud_tracker_line(PlaceId::TheWell).as_deref(), Some("Talk to Prism Choir Liaison (!)"), "Well quest chain stays intact");
        assert_eq!(stalactite_zone().place, PlaceId::StalactiteCity);
        assert_eq!(stalactite_quest().target, 3);
    }

    #[test]
    fn qsc1_journal_text_follows_progress_and_marks_done() {
        let mut st = StartingQuestState::default();
        assert_eq!(
            st.stalactite_journal_entry(PlaceId::StalactiteCity).as_deref(),
            Some("- Conduit Relay Check
  Talk to the Frame Steward in Stalactite City.")
        );
        assert_eq!(st.stalactite_journal_entry(PlaceId::Sanctuary), None, "no offer entry outside Stalactite City");
        assert!(st.accept_stalactite().is_some());
        assert_eq!(
            st.stalactite_journal_entry(PlaceId::StalactiteCity).as_deref(),
            Some("- Conduit Relay Check
  Inspect frame conduit stations: 0/3
  Gives: +30 Tending XP, 2 Bandages")
        );
        assert!(st.inspect_stalactite_station(true, 0));
        let entry = st.stalactite_journal_entry(PlaceId::StalactiteCity).unwrap();
        assert!(entry.contains("Inspect frame conduit stations: 1/3"), "{entry}");
        assert!(st.inspect_stalactite_station(true, 1));
        assert!(st.inspect_stalactite_station(true, 2));
        assert_eq!(
            st.stalactite_journal_entry(PlaceId::StalactiteCity).as_deref(),
            Some("- Conduit Relay Check
  Return to the Frame Steward in Stalactite City.
  Gives: +30 Tending XP, 2 Bandages")
        );
        assert!(st.complete_stalactite(None, None).is_some());
        assert_eq!(st.stalactite_journal_entry(PlaceId::StalactiteCity).as_deref(), Some("(done) Conduit Relay Check"));
        assert_eq!(st.stalactite_journal_entry(PlaceId::Sanctuary), None);
        // The Well journal stays independent of the Stalactite City quest.
        assert_eq!(
            st.well_journal_entry(PlaceId::TheWell).as_deref(),
            Some("- Prism Choir Stations
  Talk to the Prism Choir Liaison in The Well.")
        );
    }

    #[test]
    fn qsc1_now_card_tracker_uses_real_newline() {
        let mut st = StartingQuestState::default();
        let offer = st.stalactite_hud_tracker_line().unwrap();
        assert!(st.accept_stalactite().is_some());
        assert!(st.inspect_stalactite_station(true, 0));
        let progress = st.stalactite_hud_tracker_line().unwrap();
        for tracker in [&offer, &progress] {
            assert!(!tracker.contains("\\n"), "literal backslash-n in tracker: {tracker}");
        }
        // The Now card joins the place line and the Stalactite City tracker with a real newline,
        // written in source as the two characters backslash and n (never a doubled backslash).
        let now = include_str!("climate_visible.rs");
        let start = now.find("} else if let Some(q) = stalactite_quest_line {").expect("Stalactite City Now branch");
        let branch = &now[start..start + 160];
        let one_backslash_n = "format!(\"{line}\\n{q}\")";
        let two_backslashes_n = "format!(\"{line}\\\\n{q}\")";
        assert!(branch.contains(one_backslash_n), "{branch}");
        assert!(!branch.contains(two_backslashes_n), "literal backslash-n in the Stalactite City Now card: {branch}");
        let card = format!("Stalactite City - Cydruids of Heartwood\n{progress}");
        assert!(!card.contains("\\n"), "{card}");
        assert_eq!(card.lines().count(), 2, "{card}");
    }

    #[test]
    fn qsc1_canon_copy_ascii_and_stalactite_named() {
        let q = stalactite_quest();
        let z = stalactite_zone();
        let mut copy: Vec<String> = vec![
            q.title.into(), q.lore.into(), q.turn_in_lore.into(), q.objective_label.into(), q.reward.summary.into(),
            z.zone_name.into(), z.homeland_banner.into(), z.giver_name.into(),
            station_prompt(0, false), station_prompt(2, true),
        ];
        let mut st = StartingQuestState::default();
        for phase in [QuestPhase::Available, QuestPhase::Active, QuestPhase::ReadyToTurnIn] {
            st.stalactite_phase = phase;
            copy.push(st.stalactite_hud_tracker_line().unwrap());
        }
        for s in &copy {
            assert!(s.is_ascii(), "non-ASCII copy: {s}");
            assert!(!s.to_lowercase().contains("prism choir"), "{s}");
            assert!(!s.to_lowercase().contains("harmonic"), "{s}");
            assert!(!s.to_lowercase().contains("canon"), "meta copy: {s}");
        }
        assert_eq!(z.giver_name, "Frame Steward");
        let prod = include_str!("quest_stalactite.rs").split("#[cfg(test)]").next().unwrap();
        assert!(prod.is_ascii(), "non-ASCII in added code");
        assert!(!prod.contains("#[allow("), "no new allow");
    }

    #[test]
    fn qsc1_stations_clear_of_solids_pad_dais_and_standards() {
        for (i, [x, z]) in STATION_SPOTS.iter().enumerate() {
            assert!(point_clear_of_solids(*x, *z, 0.7), "conduit station {i} hits a solid");
            assert!(crate::stalactite_city_hub::stalactite_deck_walkable(Vec2::new(*x, *z), 1.0), "conduit station {i} stays on the foundry deck");
            assert!(ground_dist(crate::stalactite_city_hub::RETURN_PAD_SPOT, *x, *z) > crate::stalactite_city_hub::RETURN_PAD_REACH + STATION_REACH);
            assert!(ground_dist(crate::stalactite_city_hub::STEWARD_DAIS_SPOT, *x, *z) > LIAISON_TALK_REACH + STATION_REACH);
            for b in [-2.6_f32, 2.6] {
                let [lx, lz] = crate::stalactite_city_hub::STEWARD_DAIS_SPOT;
                assert!(ground_dist([lx + b, lz - 0.8], *x, *z) > 1.2, "conduit station {i} overlaps a steward stanchion");
            }
        }
    }

    #[test]
    fn qsc1_entity_policy_and_no_foliage_invariants_hold() {
        let policy = include_str!("entity_policy.rs");
        assert!(policy.contains("site!(\"stalactite_city_hub.rs\", 1)"));
        assert!(policy.contains("site!(\"quest_stalactite.rs\", 8)"), "conduit station and marker Mesh3d sites registered");
        let src = include_str!("quest_stalactite.rs").split("#[cfg(test)]").next().unwrap().to_lowercase();
        for bad in ["grass", "foliage", "leaf", "vine", "bark", "jade", "green", "conclave", "ore vein", "resource belt"] {
            assert!(!src.contains(bad), "{bad} on the Stalactite City plaza");
        }
        assert!(!src.contains("imagenode"), "no ImageNode writes");
    }
}
