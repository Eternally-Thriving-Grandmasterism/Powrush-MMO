//! QUEST-THE-WELL-1: the Ambrosian Prism Choir capital hub quest in The Well.
//!
//! The Prism Choir Liaison (HUB-LIAISONS-1) stands on the office plinth in
//! PlaceId::TheWell and carries the gold quest marker. Talking to the Liaison
//! (E) opens the Prism Choir Stations quest card in the shared quest dialogue
//! (the regal NPC Dialogue & Portrait panel), the same flow as
//! QUEST-HEARTWOOD-1 and QUEST-DEPTHS-1.
//!
//! Accepting starts "Inspect Prism Choir stations": three Prism Choir stations
//! stand on The Well's terraced plaza. While the quest is active, E beside a
//! station inspects it once. Each station counts once (a saved bitmask), so
//! progress runs 0/3 to 3/3 and the Now / J Goals tracker follows it live.
//! At 3/3 the Liaison shows the gold ? and the turn-in pays Tending XP and
//! Bandages, with the "Quest complete" banner.
//!
//! Progress is saved in optional session fields; older saves load it fresh.
//! Canon: docs/design/STARTING_AREAS_GDD.md sections 4 and 10.1. The hub is
//! "The Well"; copy is ASCII and uses only canon names.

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

/// Three Prism Choir stations around The Well's terraced plaza (x, z).
/// Clear of the central Well basin, the water canals, the return pad, the
/// Liaison plinth, and every hub solid.
pub const STATION_SPOTS: [[f32; 2]; 3] = [[-9.0, -3.6], [9.0, -3.6], [-5.8, -6.6]];
/// Ground reach (m) for E at a Prism Choir station.
pub const STATION_REACH: f32 = 2.4;
/// Ground reach (m) for E talk at the Prism Choir Liaison.
pub const LIAISON_TALK_REACH: f32 = 3.6;
const QUEST_PULSE_SECS: f64 = 4.0;
const ALL_STATIONS: u8 = 0b111;

pub const WELL_QUESTS: &[QuestDef] = &[QuestDef {
    id: "prism_choir_stations",
    title: "Prism Choir Stations",
    lore: "Welcome to The Well, the Prism Choir capital. Inspect the three Prism Choir stations around the terraced plaza, then report back to me.",
    turn_in_lore: "All three Prism Choir stations are inspected. The Prism Choir Liaison office logs your report. Take these field bandages.",
    objective_label: "Inspect Prism Choir stations",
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

pub const WELL_ZONE: StartingZoneDef = StartingZoneDef {
    peoples: PeoplesId::Ambrosian,
    place: PlaceId::TheWell,
    zone_name: "The Well",
    homeland_banner: "Prism Choir - The Well",
    giver_name: "Prism Choir Liaison",
    giver_title: "Prism Choir",
    playable_now: true,
    quests: WELL_QUESTS,
};

pub fn well_zone() -> &'static StartingZoneDef {
    &WELL_ZONE
}

pub fn well_quest() -> &'static QuestDef {
    &WELL_QUESTS[0]
}

/// Marker on a Prism Choir station root; holds its index in STATION_SPOTS.
#[derive(Component, Debug, Clone, Copy)]
pub struct PrismChoirStation {
    pub index: usize,
}

/// Marker on a station crystal, swapped to gold once inspected.
#[derive(Component, Debug)]
struct StationCrystal;

#[derive(Component, Debug)]
struct WellQuestMarkerRoot {
    base_y: f32,
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum WellQuestMarkerPart {
    Exclaim,
    Question,
    Dot,
}

#[derive(Resource, Debug, Clone)]
struct WellQuestMats {
    gold: Handle<StandardMaterial>,
    silver: Handle<StandardMaterial>,
    crystal_idle: Handle<StandardMaterial>,
    crystal_done: Handle<StandardMaterial>,
}

/// Station prompt and E hold state.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct WellQuestRuntime {
    /// Station within inspect reach while the quest is active.
    pub near_station: Option<usize>,
    hold_e_until_release: bool,
}

#[derive(Component)]
struct StationPromptRoot;
#[derive(Component)]
struct StationPromptText;

pub fn station_prompt(index: usize, inspected: bool) -> String {
    if inspected {
        format!("Prism Choir station {} inspected", index + 1)
    } else {
        format!("E inspect Prism Choir station {}", index + 1)
    }
}

fn ground_dist(a: [f32; 2], x: f32, z: f32) -> f32 {
    ((a[0] - x).powi(2) + (a[1] - z).powi(2)).sqrt()
}

/// Nearest station within inspect reach, if any.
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
    pub fn well_inspected_count(&self) -> u32 {
        (self.well_mask & ALL_STATIONS).count_ones()
    }

    pub fn well_station_inspected(&self, index: usize) -> bool {
        index < 3 && self.well_mask & (1 << index) != 0
    }

    /// Live Now / J Goals tracker line while in The Well.
    pub fn well_hud_tracker_line(&self) -> Option<String> {
        let zone = well_zone();
        let q = well_quest();
        match self.well_phase {
            QuestPhase::Available => Some(format!("Talk to {} (!)", zone.giver_name)),
            QuestPhase::Active => Some(format!(
                "{} ({}/{})",
                q.objective_label,
                self.well_progress.min(q.target),
                q.target
            )),
            QuestPhase::ReadyToTurnIn => Some(format!("Return to {} (?)", zone.giver_name)),
            QuestPhase::AllCompleted => None,
        }
    }

    /// J Goals journal entry for Prism Choir Stations. Shown in The Well, and
    /// anywhere once the quest is accepted, until it is completed.
    pub fn well_journal_entry(&self, place: PlaceId) -> Option<String> {
        let q = well_quest();
        match self.well_phase {
            QuestPhase::Available if place == PlaceId::TheWell => {
                Some(format!("- {}\n  Talk to the Prism Choir Liaison in The Well.", q.title))
            }
            QuestPhase::Active => Some(format!(
                "- {}\n  {}: {}/{}\n  Gives: {}",
                q.title,
                q.objective_label,
                self.well_progress.min(q.target),
                q.target,
                q.reward.summary
            )),
            QuestPhase::ReadyToTurnIn => Some(format!(
                "- {}\n  Return to the Prism Choir Liaison in The Well.\n  Gives: {}",
                q.title, q.reward.summary
            )),
            QuestPhase::AllCompleted if place == PlaceId::TheWell => Some(format!("(done) {}", q.title)),
            _ => None,
        }
    }

    pub fn accept_well(&mut self) -> Option<&'static QuestDef> {
        if self.well_phase != QuestPhase::Available {
            return None;
        }
        self.well_phase = QuestPhase::Active;
        self.well_progress = 0;
        self.well_mask = 0;
        Some(well_quest())
    }

    /// Inspect one station. Only inside The Well, only while active, and each
    /// station counts once.
    pub fn inspect_well_station(&mut self, in_well: bool, index: usize) -> bool {
        if !in_well || self.well_phase != QuestPhase::Active || index >= 3 {
            return false;
        }
        if self.well_station_inspected(index) {
            return false;
        }
        self.well_mask |= 1 << index;
        let q = well_quest();
        self.well_progress = self.well_inspected_count().min(q.target);
        if self.well_progress >= q.target {
            self.well_phase = QuestPhase::ReadyToTurnIn;
        }
        true
    }

    pub fn complete_well(
        &mut self,
        materials: Option<&mut Materials>,
        skills: Option<&mut crate::skill_xp::SkillXp>,
    ) -> Option<(&'static QuestDef, Option<(usize, u32)>)> {
        if self.well_phase != QuestPhase::ReadyToTurnIn {
            return None;
        }
        let q = well_quest();
        let reward = q.reward;
        let leveled = skills
            .and_then(|s| s.gain(reward.skill_index, reward.skill_xp))
            .map(|lvl| (reward.skill_index, lvl));
        if let Some(m) = materials {
            if reward.bandages > 0 {
                add_capped(&mut m.bandages, reward.bandages);
            }
        }
        self.well_phase = QuestPhase::AllCompleted;
        self.well_progress = q.target;
        Some((q, leveled))
    }

    pub fn well_to_save(&self) -> (Option<u8>, Option<u32>, Option<u8>) {
        let phase = match self.well_phase {
            QuestPhase::Available => 0,
            QuestPhase::Active => 1,
            QuestPhase::ReadyToTurnIn => 2,
            QuestPhase::AllCompleted => 3,
        };
        (Some(phase), Some(self.well_progress), Some(self.well_mask & ALL_STATIONS))
    }

    /// Bounded restore: unknown phases load fresh, the mask keeps 3 bits, and
    /// progress is recounted from the mask so a damaged save cannot claim more.
    pub fn restore_well(&mut self, phase: Option<u8>, _progress: Option<u32>, mask: Option<u8>) {
        self.well_phase = match phase {
            Some(1) => QuestPhase::Active,
            Some(2) => QuestPhase::ReadyToTurnIn,
            Some(3) => QuestPhase::AllCompleted,
            _ => QuestPhase::Available,
        };
        let q = well_quest();
        self.well_mask = mask.unwrap_or(0) & ALL_STATIONS;
        match self.well_phase {
            QuestPhase::Available => {
                self.well_mask = 0;
                self.well_progress = 0;
            }
            QuestPhase::Active => {
                self.well_progress = self.well_inspected_count();
                if self.well_progress >= q.target {
                    self.well_phase = QuestPhase::ReadyToTurnIn;
                }
            }
            QuestPhase::ReadyToTurnIn | QuestPhase::AllCompleted => {
                self.well_mask = ALL_STATIONS;
                self.well_progress = q.target;
            }
        }
    }
}

pub struct QuestTheWellPlugin;

impl Plugin for QuestTheWellPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WellQuestRuntime>().add_systems(
            Update,
            (
                sync_well_stations,
                sync_well_marker,
                well_liaison_talk,
                inspect_well_station,
                animate_well_marker,
                station_prompt_ui,
            )
                .chain()
                .after(crate::hunt_skin::tend_hunt)
                .before(crate::first_harvest_epiphany::handle_interact_harvest)
                .after(crate::hub_liaisons::hub_liaison_interact),
        );
    }
}

fn here_well(travel: Option<&HexTravelState>) -> bool {
    travel.is_some_and(|t| t.current == PlaceId::TheWell)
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

fn sync_well_stations(
    mut cmd: Commands,
    travel: Option<Res<HexTravelState>>,
    mut assets: Option<WellMarkerAssets>,
    state: Res<StartingQuestState>,
    mut crystals: Query<(&ChildOf, &mut MeshMaterial3d<StandardMaterial>), With<StationCrystal>>,
    stations: Query<(Entity, &PrismChoirStation)>,
) {
    if !here_well(travel.as_deref()) {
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
        let stone = lit(mats, crate::the_well_hub::WELL_STONE_MID, 0.06, 0.62);
        let stone_top = lit(mats, crate::the_well_hub::WELL_STONE_LIGHT, 0.06, 0.56);
        let gold = lit(mats, crate::the_well_hub::WELL_GOLD_TRIM, 0.78, 0.26);
        let pewter = lit(mats, crate::the_well_hub::WELL_PEWTER_RIB, 0.65, 0.28);
        let crystal_idle = glow(mats, crate::the_well_hub::WELL_CYAN_PRISM, 2.2);
        let crystal_done = glow(mats, crate::the_well_hub::WELL_LANTERN_GOLD, 2.2);
        cmd.insert_resource(WellQuestMats {
            gold: unlit(mats, crate::starting_quests::MARKER_GOLD),
            silver: unlit(mats, crate::starting_quests::MARKER_SILVER),
            crystal_idle: crystal_idle.clone(),
            crystal_done: crystal_done.clone(),
        });
        let base = meshes.add(crate::prop_shapes::octagonal_plinth_mesh(0.62, 0.22, 0.04));
        let top = meshes.add(crate::prop_shapes::octagonal_plinth_mesh(0.46, 0.16, 0.03));
        let ring = meshes.add(crate::prop_shapes::octagonal_ring_mesh(0.40, 0.50, 0.05));
        let shaft = meshes.add(crate::prop_shapes::crystal_shard_mesh(0.13, 1.35));
        let gem = meshes.add(crate::prop_shapes::faceted_gem_mesh(0.17, 0.36));
        for (index, [x, z]) in STATION_SPOTS.iter().enumerate() {
            let done = state.well_station_inspected(index)
                || matches!(state.well_phase, QuestPhase::ReadyToTurnIn | QuestPhase::AllCompleted);
            cmd.spawn((
                Name::new("PrismChoirStation"),
                PrismChoirStation { index },
                Transform::from_xyz(*x, 0.0, *z),
                Visibility::Visible,
                WorldMark {
                    place: PlaceId::TheWell,
                    age: crate::fight_end::DROP_GROW,
                    name: "Prism Choir station",
                    verb: MarkVerb::Talk,
                    lift: 2.4,
                    claimed: false,
                },
            ))
            .with_children(|p| {
                p.spawn((Name::new("PrismChoirStationBase"), Mesh3d(base.clone()), MeshMaterial3d(stone.clone()), Transform::from_xyz(0.0, 0.0, 0.0)));
                p.spawn((Name::new("PrismChoirStationTop"), Mesh3d(top.clone()), MeshMaterial3d(stone_top.clone()), Transform::from_xyz(0.0, 0.22, 0.0)));
                p.spawn((Name::new("PrismChoirStationGoldRing"), Mesh3d(ring.clone()), MeshMaterial3d(gold.clone()), Transform::from_xyz(0.0, 0.38, 0.0)));
                p.spawn((Name::new("PrismChoirStationShaft"), Mesh3d(shaft.clone()), MeshMaterial3d(pewter.clone()), Transform::from_xyz(0.0, 0.38, 0.0)));
                p.spawn((
                    Name::new("PrismChoirStationCrystal"),
                    StationCrystal,
                    Mesh3d(gem.clone()),
                    MeshMaterial3d(if done { crystal_done.clone() } else { crystal_idle.clone() }),
                    Transform::from_xyz(0.0, 1.95, 0.0),
                ));
            });
        }
        return;
    }
    let Some(m) = assets.as_ref().and_then(|a| a.stored.as_deref()) else { return };
    for (parent, mut mat) in &mut crystals {
        let Ok((_, st)) = stations.get(parent.parent()) else { continue };
        let done = state.well_station_inspected(st.index)
            || matches!(state.well_phase, QuestPhase::ReadyToTurnIn | QuestPhase::AllCompleted);
        let want = if done { &m.crystal_done } else { &m.crystal_idle };
        if mat.0 != *want {
            mat.0 = want.clone();
        }
    }
}

#[derive(bevy::ecs::system::SystemParam)]
struct WellMarkerAssets<'w> {
    meshes: Option<ResMut<'w, Assets<Mesh>>>,
    mats: Option<ResMut<'w, Assets<StandardMaterial>>>,
    stored: Option<Res<'w, WellQuestMats>>,
}

type LiaisonRoots<'w, 's> = Query<'w, 's, (Entity, &'static HubLiaisonNpc, Option<&'static Children>)>;

fn sync_well_marker(
    mut cmd: Commands,
    travel: Option<Res<HexTravelState>>,
    liaisons: LiaisonRoots,
    markers: Query<(), With<WellQuestMarkerRoot>>,
    assets: Option<WellMarkerAssets>,
    mut state: ResMut<StartingQuestState>,
) {
    if !here_well(travel.as_deref()) {
        if state.well_dialogue {
            state.dialogue_open = false;
            state.well_dialogue = false;
        }
        return;
    }
    let Some((root, _, children)) = liaisons.iter().find(|(_, n, _)| n.place == PlaceId::TheWell) else {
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
            Name::new("WellQuestMarkerRoot"),
            WellQuestMarkerRoot { base_y: 2.24 },
            Transform::from_xyz(0.0, 2.24, 0.0),
            Visibility::Visible,
        ))
        .with_children(|m| {
            m.spawn((Name::new("WellQuestExclaimBar"), WellQuestMarkerPart::Exclaim, Mesh3d(exclaim), MeshMaterial3d(gold.clone()), Transform::IDENTITY, Visibility::Visible));
            m.spawn((Name::new("WellQuestQuestionHook"), WellQuestMarkerPart::Question, Mesh3d(question), MeshMaterial3d(gold.clone()), Transform::IDENTITY, Visibility::Hidden));
            m.spawn((Name::new("WellQuestMarkerDot"), WellQuestMarkerPart::Dot, Mesh3d(dot), MeshMaterial3d(gold), Transform::IDENTITY, Visibility::Visible));
        })
        .id();
    cmd.entity(root).add_child(marker);
}

fn animate_well_marker(
    state: Res<StartingQuestState>,
    time: Option<Res<Time>>,
    mats: Option<Res<WellQuestMats>>,
    mut roots: Query<(&WellQuestMarkerRoot, &mut Transform, &mut Visibility), Without<WellQuestMarkerPart>>,
    mut parts: Query<(&WellQuestMarkerPart, &mut Visibility, &mut MeshMaterial3d<StandardMaterial>), Without<WellQuestMarkerRoot>>,
) {
    let t = time.as_deref().map_or(0.0, |tm| tm.elapsed_secs());
    let bob = (t * 2.6).sin() * 0.08;
    let show_root = state.well_phase != QuestPhase::AllCompleted;
    for (mr, mut tf, mut vis) in &mut roots {
        tf.translation.y = mr.base_y + bob;
        tf.rotation = Quat::from_rotation_y(t * 0.9);
        vis.set_if_neq(if show_root { Visibility::Visible } else { Visibility::Hidden });
    }
    let show_exclaim = state.well_phase == QuestPhase::Available;
    let show_question = matches!(state.well_phase, QuestPhase::Active | QuestPhase::ReadyToTurnIn);
    let mat_handle = mats.as_deref().map(|m| {
        if state.well_phase == QuestPhase::Active { m.silver.clone() } else { m.gold.clone() }
    });
    for (part, mut vis, mut mat) in &mut parts {
        match part {
            WellQuestMarkerPart::Exclaim => vis.set_if_neq(if show_exclaim { Visibility::Visible } else { Visibility::Hidden }),
            WellQuestMarkerPart::Question => vis.set_if_neq(if show_question { Visibility::Visible } else { Visibility::Hidden }),
            WellQuestMarkerPart::Dot => false
        };
        if let Some(h) = &mat_handle {
            if mat.0 != *h {
                mat.0 = h.clone();
            }
        }
    }
}

/// E at the Prism Choir Liaison opens the quest card instead of the plain
/// orientation card while the quest is not yet complete.
fn well_liaison_talk(
    mut state: ResMut<StartingQuestState>,
    mut liaison: Option<ResMut<crate::hub_liaisons::HubLiaisonState>>,
    travel: Option<Res<HexTravelState>>,
    presence: Option<Res<SoftPresence>>,
    input: Option<Res<PlayerInput>>,
    mut epi: Option<ResMut<FirstHarvestEpiphany>>,
    liaisons: Query<&HubLiaisonNpc>,
) {
    if !here_well(travel.as_deref()) || state.well_phase == QuestPhase::AllCompleted {
        return;
    }
    if !liaisons.iter().any(|n| n.place == PlaceId::TheWell) {
        return;
    }
    let spot = crate::the_well_hub::LIAISON_PLINTH_SPOT;
    let dist = presence.as_deref().map_or(f32::MAX, |p| ground_dist(spot, p.position.x, p.position.z));
    if dist > LIAISON_TALK_REACH {
        return;
    }
    // The Liaison owns E here: keep the orientation card from opening too.
    if let Some(l) = liaison.as_deref_mut() {
        if l.open == Some(PlaceId::TheWell) {
            l.open = None;
        }
    }
    if let Some(e) = epi.as_deref_mut() {
        e.hunt_claims_e = true;
    }
    let pressed = input.as_deref().is_some_and(|i| i.interact);
    if pressed && !state.dialogue_open {
        state.dialogue_open = true;
        state.well_dialogue = true;
        state.heartwood_dialogue = false;
        state.depths_dialogue = false;
        state.taun_dialogue = false;
        state.tbs_dialogue = false;
        state.stalactite_dialogue = false;
    }
}

#[derive(bevy::ecs::system::SystemParam)]
struct WellInspectFx<'w> {
    presence: Option<Res<'w, SoftPresence>>,
    input: Option<Res<'w, PlayerInput>>,
    time: Option<Res<'w, Time>>,
    assets: Option<Res<'w, AssetServer>>,
    mute: Option<Res<'w, crate::local_settings::MasterMuteGain>>,
}

fn inspect_well_station(
    mut cmd: Commands,
    mut state: ResMut<StartingQuestState>,
    mut rt: ResMut<WellQuestRuntime>,
    travel: Option<Res<HexTravelState>>,
    mut epi: Option<ResMut<FirstHarvestEpiphany>>,
    fx: WellInspectFx,
) {
    let in_well = here_well(travel.as_deref());
    let near = if in_well && state.well_phase == QuestPhase::Active {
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
    if state.inspect_well_station(in_well, i) {
        rt.hold_e_until_release = true;
        let q = well_quest();
        let line = format!("{} ({}/{})", q.objective_label, state.well_progress.min(q.target), q.target);
        let now = fx.time.as_deref().map_or(0.0, |t| t.elapsed_secs_f64());
        if let Some(e) = epi.as_mut() {
            set_pulse(e, line, now + QUEST_PULSE_SECS);
        }
        play_find(&mut cmd, fx.assets.as_deref(), fx.mute.as_deref());
    }
}

fn station_prompt_ui(
    mut cmd: Commands,
    rt: Res<WellQuestRuntime>,
    state: Res<StartingQuestState>,
    cams: Query<Entity, With<crate::ui_above_world::LivedUiCamera>>,
    roots: Query<Entity, With<StationPromptRoot>>,
    mut texts: Query<&mut Text, With<StationPromptText>>,
) {
    let want = rt.near_station.filter(|_| !state.dialogue_open).map(|i| station_prompt(i, state.well_station_inspected(i)));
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

/// Drives the shared quest dialogue while the Prism Choir Liaison opened it.
pub(crate) fn drive_well_dialogue(
    cmd: &mut Commands,
    state: &mut StartingQuestState,
    keyboard: &mut Option<ResMut<ButtonInput<KeyCode>>>,
    ui: &mut DialogueUi,
    rewards: &mut RewardTargets,
    just_opened: &mut bool,
    bridge: &mut Option<ResMut<PortraitDialogueBridge>>,
) {
    let zone = well_zone();
    let q = well_quest();
    let lore_copy = if state.well_phase == QuestPhase::ReadyToTurnIn { q.turn_in_lore } else { q.lore };
    let btn = match state.well_phase {
        QuestPhase::Available => "[E] Accept Quest",
        QuestPhase::ReadyToTurnIn => "[E] Complete Quest",
        QuestPhase::Active | QuestPhase::AllCompleted => "[E] Continue",
    };
    let objective = format!(
        "Objective: {} ({}/{})",
        q.objective_label,
        state.well_progress.min(q.target),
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
    match state.well_phase {
        QuestPhase::Available => {
            if state.accept_well().is_some() {
                if let Some(epi) = rewards.epi.as_mut() {
                    set_pulse(epi, quest_accepted_line(q.title), now + QUEST_PULSE_SECS);
                }
                play_find(cmd, rewards.assets.as_deref(), rewards.mute.as_deref());
            }
        }
        QuestPhase::ReadyToTurnIn => {
            if let Some((done, leveled)) = state.complete_well(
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
    use crate::the_well_hub::{point_clear_of_solids, TheWellHubPlugin};

    fn qtw1_app(place: PlaceId) -> App {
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
            .add_plugins(TheWellHubPlugin)
            .add_plugins(HubLiaisonsPlugin)
            .add_plugins(StartingQuestsPlugin)
            .add_plugins(QuestTheWellPlugin);
        crate::test_env::single_thread(&mut app);
        for _ in 0..3 {
            app.update();
        }
        app
    }

    fn qtw1_press(app: &mut App, x: f32, z: f32) {
        app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(x, 0.9, z);
        app.world_mut().resource_mut::<PlayerInput>().interact = false;
        app.update();
        app.world_mut().resource_mut::<PlayerInput>().interact = true;
        app.update();
        app.world_mut().resource_mut::<PlayerInput>().interact = false;
        app.update();
    }

    fn qtw1_key(app: &mut App, key: KeyCode) {
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(key);
        app.update();
        {
            let mut k = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            k.release(key);
            k.clear();
        }
        app.update();
    }

    fn qtw1_talk_liaison(app: &mut App) {
        let [x, z] = crate::the_well_hub::LIAISON_PLINTH_SPOT;
        qtw1_press(app, x, z + 2.0);
    }

    fn count<T: Component>(app: &mut App) -> usize {
        app.world_mut().query_filtered::<Entity, With<T>>().iter(app.world()).count()
    }

    #[test]
    fn qtw1_stations_and_marker_spawn_only_in_the_well() {
        let mut app = qtw1_app(PlaceId::TheWell);
        assert_eq!(count::<PrismChoirStation>(&mut app), 3);
        assert_eq!(count::<WellQuestMarkerRoot>(&mut app), 1, "gold quest marker on the Prism Choir Liaison");
        for place in [PlaceId::Sanctuary, PlaceId::Heartwood, PlaceId::Depths, PlaceId::Taun, PlaceId::BroodSpire, PlaceId::StalactiteCity] {
            let mut other = qtw1_app(place);
            assert_eq!(count::<PrismChoirStation>(&mut other), 0, "{place:?} gets no Prism Choir stations");
            assert_eq!(count::<WellQuestMarkerRoot>(&mut other), 0, "{place:?} gets no Well quest marker");
            let line = other.world().resource::<StartingQuestState>().hud_tracker_line(place).unwrap_or_default();
            assert!(!line.contains("Prism Choir"), "{place:?}: {line}");
        }
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Sanctuary;
        app.update();
        app.update();
        assert_eq!(count::<PrismChoirStation>(&mut app), 0, "stations despawn on leaving The Well");
    }

    #[test]
    fn qtw1_liaison_offers_quest_and_plain_card_stays_shut() {
        let mut app = qtw1_app(PlaceId::TheWell);
        assert_eq!(
            app.world().resource::<StartingQuestState>().hud_tracker_line(PlaceId::TheWell).as_deref(),
            Some("Talk to Prism Choir Liaison (!)")
        );
        qtw1_talk_liaison(&mut app);
        let st = app.world().resource::<StartingQuestState>();
        assert!(st.dialogue_open && st.well_dialogue, "E at the Prism Choir Liaison opens the quest card");
        assert_eq!(app.world().resource::<HubLiaisonState>().open, None, "orientation card does not stack");
        assert_eq!(st.well_phase, QuestPhase::Available);
        qtw1_key(&mut app, KeyCode::KeyE);
        let st = app.world().resource::<StartingQuestState>();
        assert_eq!(st.well_phase, QuestPhase::Active);
        assert!(!st.dialogue_open);
        assert_eq!(
            st.hud_tracker_line(PlaceId::TheWell).as_deref(),
            Some("Inspect Prism Choir stations (0/3)")
        );
    }

    #[test]
    fn qtw1_accept_steps_turn_in_and_reward() {
        let mut app = qtw1_app(PlaceId::TheWell);
        qtw1_talk_liaison(&mut app);
        qtw1_key(&mut app, KeyCode::KeyE);
        for (i, [x, z]) in STATION_SPOTS.iter().enumerate() {
            qtw1_press(&mut app, *x, z + 1.0);
            let st = app.world().resource::<StartingQuestState>();
            assert_eq!(st.well_progress, i as u32 + 1, "station {i}");
            qtw1_press(&mut app, *x, z + 1.0);
            assert_eq!(app.world().resource::<StartingQuestState>().well_progress, i as u32 + 1, "no double count");
        }
        let st = app.world().resource::<StartingQuestState>();
        assert_eq!(st.well_phase, QuestPhase::ReadyToTurnIn);
        assert_eq!(
            st.hud_tracker_line(PlaceId::TheWell).as_deref(),
            Some("Return to Prism Choir Liaison (?)")
        );
        let bandages = app.world().resource::<Materials>().bandages;
        let tend = app.world().resource::<SkillXp>().xp[TEND];
        qtw1_talk_liaison(&mut app);
        assert!(app.world().resource::<StartingQuestState>().dialogue_open);
        qtw1_key(&mut app, KeyCode::KeyE);
        let st = app.world().resource::<StartingQuestState>();
        assert_eq!(st.well_phase, QuestPhase::AllCompleted);
        assert_eq!(st.hud_tracker_line(PlaceId::TheWell), None);
        assert_eq!(app.world().resource::<Materials>().bandages, bandages + 2);
        assert!(app.world().resource::<SkillXp>().xp[TEND] >= tend + 30);
        let epi = app.world().resource::<FirstHarvestEpiphany>();
        assert_eq!(epi.pulse_line, "Quest complete: Prism Choir Stations");
    }

    #[test]
    fn qtw1_progress_only_counts_inside_the_well_and_persists_across_reload() {
        let mut st = StartingQuestState::default();
        assert!(st.accept_well().is_some());
        assert!(!st.inspect_well_station(false, 0), "outside The Well never counts");
        assert!(st.inspect_well_station(true, 1));
        assert_eq!(st.well_progress, 1);
        let (phase, progress, mask) = st.well_to_save();
        let mut again = StartingQuestState::default();
        again.restore_well(phase, progress, mask);
        assert_eq!(again.well_phase, QuestPhase::Active);
        assert_eq!(again.well_progress, 1);
        assert!(again.well_station_inspected(1));
        assert!(!again.inspect_well_station(true, 1), "saved station stays counted once");
        assert!(again.inspect_well_station(true, 0));
        assert!(again.inspect_well_station(true, 2));
        assert_eq!(again.well_phase, QuestPhase::ReadyToTurnIn);
        let (phase, progress, mask) = again.well_to_save();
        let mut done = StartingQuestState::default();
        done.restore_well(phase, progress, mask);
        assert_eq!(done.well_phase, QuestPhase::ReadyToTurnIn);
        let mut mats = Materials::default();
        assert!(done.complete_well(Some(&mut mats), None).is_some());
        let (phase, progress, mask) = done.well_to_save();
        let mut reloaded = StartingQuestState::default();
        reloaded.restore_well(phase, progress, mask);
        assert_eq!(reloaded.well_phase, QuestPhase::AllCompleted, "completion persists");
        let mut fresh = StartingQuestState::default();
        fresh.restore_well(None, None, None);
        assert_eq!(fresh.well_phase, QuestPhase::Available, "older saves load fresh");
        let mut bad = StartingQuestState::default();
        bad.restore_well(Some(1), Some(3), Some(0b1000_0001));
        assert_eq!(bad.well_progress, 1, "damaged save recounts from the mask");
        let mut bad_phase = StartingQuestState::default();
        bad_phase.restore_well(Some(200), Some(99), Some(255));
        assert_eq!(bad_phase.well_phase, QuestPhase::Available);
        assert_eq!(bad_phase.well_mask, 0);
    }

    #[test]
    fn qtw1_other_chains_stay_intact() {
        let st = StartingQuestState::default();
        assert_eq!(st.hud_tracker_line(PlaceId::Sanctuary).as_deref(), Some("Talk to Warden Vance (!)"));
        assert_eq!(st.hud_tracker_line(PlaceId::Heartwood).as_deref(), Some("Talk to Frame Steward (!)"));
        assert_eq!(st.hud_tracker_line(PlaceId::Depths).as_deref(), Some("Talk to Dominion Commander (!)"));
        // QUEST-TAUN-1: TAUN now carries its own Relay Captain quest tracker.
        assert_eq!(st.hud_tracker_line(PlaceId::Taun).as_deref(), Some("Talk to Relay Captain (!)"), "TAUN quest tracker");
        assert_eq!(well_zone().place, PlaceId::TheWell);
        assert_eq!(well_quest().target, 3);
    }

    #[test]
    fn qtw1_canon_copy_ascii_and_never_harmonic_well() {
        let q = well_quest();
        let z = well_zone();
        let mut copy: Vec<String> = vec![
            q.title.into(), q.lore.into(), q.turn_in_lore.into(), q.objective_label.into(), q.reward.summary.into(),
            z.zone_name.into(), z.homeland_banner.into(), z.giver_name.into(),
            station_prompt(0, false), station_prompt(2, true),
        ];
        let mut st = StartingQuestState::default();
        for phase in [QuestPhase::Available, QuestPhase::Active, QuestPhase::ReadyToTurnIn] {
            st.well_phase = phase;
            copy.push(st.well_hud_tracker_line().unwrap());
        }
        for s in &copy {
            assert!(s.is_ascii(), "non-ASCII copy: {s}");
            assert!(!s.to_lowercase().contains("harmonic well"), "{s}");
            assert!(!s.to_lowercase().contains("canon"), "meta copy: {s}");
        }
        assert_eq!(z.giver_name, "Prism Choir Liaison");
        let prod = include_str!("quest_the_well.rs").split("#[cfg(test)]").next().unwrap();
        assert!(prod.is_ascii(), "non-ASCII in added code");
        assert!(!prod.contains("#[allow("), "no new allow");
    }

    #[test]
    fn qtw1_stations_clear_of_solids_canals_pad_and_liaison() {
        for (i, [x, z]) in STATION_SPOTS.iter().enumerate() {
            assert!(point_clear_of_solids(*x, *z, 0.7), "station {i} hits a solid");
            let canal = *z >= -2.6 && *z <= 13.6 && (x.abs() - 7.2).abs() < 1.7;
            assert!(!canal, "station {i} stands in a water canal");
            assert!(ground_dist(crate::the_well_hub::RETURN_PAD_SPOT, *x, *z) > crate::the_well_hub::RETURN_PAD_USE_RADIUS + STATION_REACH);
            assert!(ground_dist(crate::the_well_hub::LIAISON_PLINTH_SPOT, *x, *z) > LIAISON_TALK_REACH + STATION_REACH);
            for b in [-4.6_f32, 4.6] {
                assert!(ground_dist([b, 4.4], *x, *z) > 1.2, "station {i} overlaps a banner");
            }
        }
    }

    #[test]
    fn qtw1_entity_policy_and_no_foliage_invariants_hold() {
        let policy = include_str!("entity_policy.rs");
        assert!(policy.contains("site!(\"the_well_hub.rs\", 1)"));
        assert!(policy.contains("site!(\"quest_the_well.rs\", 8)"), "station and marker Mesh3d sites registered");
        let src = include_str!("quest_the_well.rs").split("#[cfg(test)]").next().unwrap().to_lowercase();
        for bad in ["grass", "foliage", "leaf", "vine", "bark", "ore vein", "resource belt"] {
            assert!(!src.contains(bad), "{bad} on The Well plaza");
        }
        assert!(!src.contains("imagenode"), "no ImageNode writes");
    }
}
