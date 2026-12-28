//! QUEST-TAUN-1: the Quellorian orbital capital hub quest in TAUN.
//!
//! The Relay Captain (HUB-LIAISONS-1) stands on the Liaison dais in
//! PlaceId::Taun and carries the gold quest marker. Talking to the Relay Captain
//! (E) opens the Nexus Relay Beacons quest card in the shared quest dialogue
//! (the regal NPC Dialogue & Portrait panel), the same flow as
//! QUEST-HEARTWOOD-1, QUEST-DEPTHS-1 and QUEST-THE-WELL-1.
//!
//! Accepting starts "Inspect Nexus relay beacons": three Nexus relay beacons
//! stand on TAUN's orbital deck. While the quest is active, E beside a
//! beacon inspects it once. Each beacon counts once (a saved bitmask), so
//! progress runs 0/3 to 3/3 and the Now / J Goals tracker follows it live.
//! At 3/3 the Relay Captain shows the gold ? and the turn-in pays Tending XP and
//! Bandages, with the "Quest complete" banner.
//!
//! Progress is saved in optional session fields; older saves load it fresh.
//! Canon: docs/design/STARTING_AREAS_GDD.md sections 6 and 10.2, and
//! docs/AURORAL_NEXUS.md section 5. The hub is "TAUN", The Auroral
//! Unification Nexus; copy is ASCII and uses only canon names.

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

/// Three Nexus relay beacons around TAUN's orbital deck (x, z).
/// On open deck sightlines south of the Relay Captain dais, clear of the
/// Auroral Unification Core, the return pad, the dais standards, and every
/// hub solid.
pub const BEACON_SPOTS: [[f32; 2]; 3] = [[-7.6, -6.2], [7.6, -6.2], [-8.2, 0.8]];
/// Ground reach (m) for E at a Nexus relay beacon.
pub const BEACON_REACH: f32 = 2.4;
/// Ground reach (m) for E talk at the Relay Captain.
pub const LIAISON_TALK_REACH: f32 = 3.6;
const QUEST_PULSE_SECS: f64 = 4.0;
const ALL_BEACONS: u8 = 0b111;

pub const TAUN_QUESTS: &[QuestDef] = &[QuestDef {
    id: "nexus_relay_beacons",
    title: "Nexus Relay Beacons",
    lore: "Welcome to TAUN, The Auroral Unification Nexus. Inspect the three Nexus relay beacons on the orbital deck, then report back to me.",
    turn_in_lore: "All three Nexus relay beacons are inspected. The Relay Captain logs your report. Take these field bandages.",
    objective_label: "Inspect Nexus relay beacons",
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

pub const TAUN_ZONE: StartingZoneDef = StartingZoneDef {
    peoples: PeoplesId::Quellorian,
    place: PlaceId::Taun,
    zone_name: "TAUN",
    homeland_banner: "Quellorian Alliance - The Auroral Unification Nexus",
    giver_name: "Relay Captain",
    giver_title: "Quellorian Alliance",
    playable_now: true,
    quests: TAUN_QUESTS,
};

pub fn taun_zone() -> &'static StartingZoneDef {
    &TAUN_ZONE
}

pub fn taun_quest() -> &'static QuestDef {
    &TAUN_QUESTS[0]
}

/// Marker on a Nexus relay beacon root; holds its index in BEACON_SPOTS.
#[derive(Component, Debug, Clone, Copy)]
pub struct NexusRelayBeacon {
    pub index: usize,
}

/// Marker on a beacon crystal, swapped to gold once inspected.
#[derive(Component, Debug)]
struct BeaconCrystal;

#[derive(Component, Debug)]
struct TaunQuestMarkerRoot {
    base_y: f32,
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum TaunQuestMarkerPart {
    Exclaim,
    Question,
    Dot,
}

#[derive(Resource, Debug, Clone)]
struct TaunQuestMats {
    gold: Handle<StandardMaterial>,
    silver: Handle<StandardMaterial>,
    crystal_idle: Handle<StandardMaterial>,
    crystal_done: Handle<StandardMaterial>,
}

/// Beacon prompt and E hold state.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct TaunQuestRuntime {
    /// Beacon within inspect reach while the quest is active.
    pub near_beacon: Option<usize>,
    hold_e_until_release: bool,
}

#[derive(Component)]
struct BeaconPromptRoot;
#[derive(Component)]
struct BeaconPromptText;

pub fn beacon_prompt(index: usize, inspected: bool) -> String {
    if inspected {
        format!("Nexus relay beacon {} inspected", index + 1)
    } else {
        format!("E inspect Nexus relay beacon {}", index + 1)
    }
}

fn ground_dist(a: [f32; 2], x: f32, z: f32) -> f32 {
    ((a[0] - x).powi(2) + (a[1] - z).powi(2)).sqrt()
}

/// Nearest beacon within inspect reach, if any.
pub fn beacon_in_reach(x: f32, z: f32) -> Option<usize> {
    BEACON_SPOTS
        .iter()
        .enumerate()
        .map(|(i, s)| (i, ground_dist(*s, x, z)))
        .filter(|(_, d)| *d <= BEACON_REACH)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, _)| i)
}

impl StartingQuestState {
    pub fn taun_inspected_count(&self) -> u32 {
        (self.taun_mask & ALL_BEACONS).count_ones()
    }

    pub fn taun_beacon_inspected(&self, index: usize) -> bool {
        index < 3 && self.taun_mask & (1 << index) != 0
    }

    /// Live Now / J Goals tracker line while in TAUN.
    pub fn taun_hud_tracker_line(&self) -> Option<String> {
        let zone = taun_zone();
        let q = taun_quest();
        match self.taun_phase {
            QuestPhase::Available => Some(format!("Talk to {} (!)", zone.giver_name)),
            QuestPhase::Active => Some(format!(
                "{} ({}/{})",
                q.objective_label,
                self.taun_progress.min(q.target),
                q.target
            )),
            QuestPhase::ReadyToTurnIn => Some(format!("Return to {} (?)", zone.giver_name)),
            QuestPhase::AllCompleted => None,
        }
    }

    /// J Goals journal entry for Nexus Relay Beacons. Shown in TAUN, and
    /// anywhere once the quest is accepted, until it is completed.
    pub fn taun_journal_entry(&self, place: PlaceId) -> Option<String> {
        let q = taun_quest();
        match self.taun_phase {
            QuestPhase::Available if place == PlaceId::Taun => {
                Some(format!("- {}\n  Talk to the Relay Captain in TAUN.", q.title))
            }
            QuestPhase::Active => Some(format!(
                "- {}\n  {}: {}/{}\n  Gives: {}",
                q.title,
                q.objective_label,
                self.taun_progress.min(q.target),
                q.target,
                q.reward.summary
            )),
            QuestPhase::ReadyToTurnIn => Some(format!(
                "- {}\n  Return to the Relay Captain in TAUN.\n  Gives: {}",
                q.title, q.reward.summary
            )),
            QuestPhase::AllCompleted if place == PlaceId::Taun => Some(format!("(done) {}", q.title)),
            _ => None,
        }
    }

    pub fn accept_taun(&mut self) -> Option<&'static QuestDef> {
        if self.taun_phase != QuestPhase::Available {
            return None;
        }
        self.taun_phase = QuestPhase::Active;
        self.taun_progress = 0;
        self.taun_mask = 0;
        Some(taun_quest())
    }

    /// Inspect one beacon. Only inside TAUN, only while active, and each
    /// beacon counts once.
    pub fn inspect_taun_beacon(&mut self, in_taun: bool, index: usize) -> bool {
        if !in_taun || self.taun_phase != QuestPhase::Active || index >= 3 {
            return false;
        }
        if self.taun_beacon_inspected(index) {
            return false;
        }
        self.taun_mask |= 1 << index;
        let q = taun_quest();
        self.taun_progress = self.taun_inspected_count().min(q.target);
        if self.taun_progress >= q.target {
            self.taun_phase = QuestPhase::ReadyToTurnIn;
        }
        true
    }

    pub fn complete_taun(
        &mut self,
        materials: Option<&mut Materials>,
        skills: Option<&mut crate::skill_xp::SkillXp>,
    ) -> Option<(&'static QuestDef, Option<(usize, u32)>)> {
        if self.taun_phase != QuestPhase::ReadyToTurnIn {
            return None;
        }
        let q = taun_quest();
        let reward = q.reward;
        let leveled = skills
            .and_then(|s| s.gain(reward.skill_index, reward.skill_xp))
            .map(|lvl| (reward.skill_index, lvl));
        if let Some(m) = materials {
            if reward.bandages > 0 {
                add_capped(&mut m.bandages, reward.bandages);
            }
        }
        self.taun_phase = QuestPhase::AllCompleted;
        self.taun_progress = q.target;
        Some((q, leveled))
    }

    pub fn taun_to_save(&self) -> (Option<u8>, Option<u32>, Option<u8>) {
        let phase = match self.taun_phase {
            QuestPhase::Available => 0,
            QuestPhase::Active => 1,
            QuestPhase::ReadyToTurnIn => 2,
            QuestPhase::AllCompleted => 3,
        };
        (Some(phase), Some(self.taun_progress), Some(self.taun_mask & ALL_BEACONS))
    }

    /// Bounded restore: unknown phases load fresh, the mask keeps 3 bits, and
    /// progress is recounted from the mask so a damaged save cannot claim more.
    pub fn restore_taun(&mut self, phase: Option<u8>, _progress: Option<u32>, mask: Option<u8>) {
        self.taun_phase = match phase {
            Some(1) => QuestPhase::Active,
            Some(2) => QuestPhase::ReadyToTurnIn,
            Some(3) => QuestPhase::AllCompleted,
            _ => QuestPhase::Available,
        };
        let q = taun_quest();
        self.taun_mask = mask.unwrap_or(0) & ALL_BEACONS;
        match self.taun_phase {
            QuestPhase::Available => {
                self.taun_mask = 0;
                self.taun_progress = 0;
            }
            QuestPhase::Active => {
                self.taun_progress = self.taun_inspected_count();
                if self.taun_progress >= q.target {
                    self.taun_phase = QuestPhase::ReadyToTurnIn;
                }
            }
            QuestPhase::ReadyToTurnIn | QuestPhase::AllCompleted => {
                self.taun_mask = ALL_BEACONS;
                self.taun_progress = q.target;
            }
        }
    }
}

pub struct QuestTaunPlugin;

impl Plugin for QuestTaunPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TaunQuestRuntime>().add_systems(
            Update,
            (
                sync_taun_beacons,
                sync_taun_marker,
                taun_liaison_talk,
                inspect_taun_beacon,
                animate_taun_marker,
                beacon_prompt_ui,
            )
                .chain()
                .after(crate::hunt_skin::tend_hunt)
                .before(crate::first_harvest_epiphany::handle_interact_harvest)
                .after(crate::hub_liaisons::hub_liaison_interact),
        );
    }
}

fn here_taun(travel: Option<&HexTravelState>) -> bool {
    travel.is_some_and(|t| t.current == PlaceId::Taun)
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

fn sync_taun_beacons(
    mut cmd: Commands,
    travel: Option<Res<HexTravelState>>,
    mut assets: Option<TaunMarkerAssets>,
    state: Res<StartingQuestState>,
    mut crystals: Query<(&ChildOf, &mut MeshMaterial3d<StandardMaterial>), With<BeaconCrystal>>,
    beacons: Query<(Entity, &NexusRelayBeacon)>,
) {
    if !here_taun(travel.as_deref()) {
        for (e, _) in &beacons {
            cmd.entity(e).despawn();
        }
        return;
    }
    if beacons.is_empty() {
        let Some(assets) = assets.as_mut() else { return };
        let (Some(meshes), Some(mats)) = (assets.meshes.as_deref_mut(), assets.mats.as_deref_mut()) else {
            return;
        };
        let stone = lit(mats, crate::taun_hub::TAUN_TITANIUM, 0.06, 0.62);
        let stone_top = lit(mats, crate::taun_hub::TAUN_DECK_IVORY, 0.06, 0.56);
        let gold = lit(mats, crate::taun_hub::TAUN_GOLD_TRIM, 0.78, 0.26);
        let pewter = lit(mats, crate::taun_hub::TAUN_SLATE, 0.65, 0.28);
        let crystal_idle = glow(mats, crate::taun_hub::TAUN_VIOLET_SEAM, 2.2);
        let crystal_done = glow(mats, crate::taun_hub::TAUN_AURORA_BLUE, 2.2);
        cmd.insert_resource(TaunQuestMats {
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
        for (index, [x, z]) in BEACON_SPOTS.iter().enumerate() {
            let done = state.taun_beacon_inspected(index)
                || matches!(state.taun_phase, QuestPhase::ReadyToTurnIn | QuestPhase::AllCompleted);
            cmd.spawn((
                Name::new("NexusRelayBeacon"),
                NexusRelayBeacon { index },
                Transform::from_xyz(*x, 0.0, *z),
                Visibility::Visible,
                WorldMark {
                    place: PlaceId::Taun,
                    age: crate::fight_end::DROP_GROW,
                    name: "Nexus relay beacon",
                    verb: MarkVerb::Talk,
                    lift: 2.4,
                    claimed: false,
                },
            ))
            .with_children(|p| {
                p.spawn((Name::new("NexusRelayBeaconBase"), Mesh3d(base.clone()), MeshMaterial3d(stone.clone()), Transform::from_xyz(0.0, 0.0, 0.0)));
                p.spawn((Name::new("NexusRelayBeaconTop"), Mesh3d(top.clone()), MeshMaterial3d(stone_top.clone()), Transform::from_xyz(0.0, 0.22, 0.0)));
                p.spawn((Name::new("NexusRelayBeaconGoldRing"), Mesh3d(ring.clone()), MeshMaterial3d(gold.clone()), Transform::from_xyz(0.0, 0.38, 0.0)));
                p.spawn((Name::new("NexusRelayBeaconShaft"), Mesh3d(shaft.clone()), MeshMaterial3d(pewter.clone()), Transform::from_xyz(0.0, 0.38, 0.0)));
                p.spawn((
                    Name::new("NexusRelayBeaconCrystal"),
                    BeaconCrystal,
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
        let Ok((_, st)) = beacons.get(parent.parent()) else { continue };
        let done = state.taun_beacon_inspected(st.index)
            || matches!(state.taun_phase, QuestPhase::ReadyToTurnIn | QuestPhase::AllCompleted);
        let want = if done { &m.crystal_done } else { &m.crystal_idle };
        if mat.0 != *want {
            mat.0 = want.clone();
        }
    }
}

#[derive(bevy::ecs::system::SystemParam)]
struct TaunMarkerAssets<'w> {
    meshes: Option<ResMut<'w, Assets<Mesh>>>,
    mats: Option<ResMut<'w, Assets<StandardMaterial>>>,
    stored: Option<Res<'w, TaunQuestMats>>,
}

type LiaisonRoots<'w, 's> = Query<'w, 's, (Entity, &'static HubLiaisonNpc, Option<&'static Children>)>;

fn sync_taun_marker(
    mut cmd: Commands,
    travel: Option<Res<HexTravelState>>,
    liaisons: LiaisonRoots,
    markers: Query<(), With<TaunQuestMarkerRoot>>,
    assets: Option<TaunMarkerAssets>,
    mut state: ResMut<StartingQuestState>,
) {
    if !here_taun(travel.as_deref()) {
        if state.taun_dialogue {
            state.dialogue_open = false;
            state.taun_dialogue = false;
        }
        return;
    }
    let Some((root, _, children)) = liaisons.iter().find(|(_, n, _)| n.place == PlaceId::Taun) else {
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
            Name::new("TaunQuestMarkerRoot"),
            TaunQuestMarkerRoot { base_y: 2.24 },
            Transform::from_xyz(0.0, 2.24, 0.0),
            Visibility::Visible,
        ))
        .with_children(|m| {
            m.spawn((Name::new("TaunQuestExclaimBar"), TaunQuestMarkerPart::Exclaim, Mesh3d(exclaim), MeshMaterial3d(gold.clone()), Transform::IDENTITY, Visibility::Visible));
            m.spawn((Name::new("TaunQuestQuestionHook"), TaunQuestMarkerPart::Question, Mesh3d(question), MeshMaterial3d(gold.clone()), Transform::IDENTITY, Visibility::Hidden));
            m.spawn((Name::new("TaunQuestMarkerDot"), TaunQuestMarkerPart::Dot, Mesh3d(dot), MeshMaterial3d(gold), Transform::IDENTITY, Visibility::Visible));
        })
        .id();
    cmd.entity(root).add_child(marker);
}

fn animate_taun_marker(
    state: Res<StartingQuestState>,
    time: Option<Res<Time>>,
    mats: Option<Res<TaunQuestMats>>,
    mut roots: Query<(&TaunQuestMarkerRoot, &mut Transform, &mut Visibility), Without<TaunQuestMarkerPart>>,
    mut parts: Query<(&TaunQuestMarkerPart, &mut Visibility, &mut MeshMaterial3d<StandardMaterial>), Without<TaunQuestMarkerRoot>>,
) {
    let t = time.as_deref().map_or(0.0, |tm| tm.elapsed_secs());
    let bob = (t * 2.6).sin() * 0.08;
    let show_root = state.taun_phase != QuestPhase::AllCompleted;
    for (mr, mut tf, mut vis) in &mut roots {
        tf.translation.y = mr.base_y + bob;
        tf.rotation = Quat::from_rotation_y(t * 0.9);
        vis.set_if_neq(if show_root { Visibility::Visible } else { Visibility::Hidden });
    }
    let show_exclaim = state.taun_phase == QuestPhase::Available;
    let show_question = matches!(state.taun_phase, QuestPhase::Active | QuestPhase::ReadyToTurnIn);
    let mat_handle = mats.as_deref().map(|m| {
        if state.taun_phase == QuestPhase::Active { m.silver.clone() } else { m.gold.clone() }
    });
    for (part, mut vis, mut mat) in &mut parts {
        match part {
            TaunQuestMarkerPart::Exclaim => vis.set_if_neq(if show_exclaim { Visibility::Visible } else { Visibility::Hidden }),
            TaunQuestMarkerPart::Question => vis.set_if_neq(if show_question { Visibility::Visible } else { Visibility::Hidden }),
            TaunQuestMarkerPart::Dot => false
        };
        if let Some(h) = &mat_handle {
            if mat.0 != *h {
                mat.0 = h.clone();
            }
        }
    }
}

/// E at the Relay Captain opens the quest card instead of the plain
/// orientation card while the quest is not yet complete.
fn taun_liaison_talk(
    mut state: ResMut<StartingQuestState>,
    mut liaison: Option<ResMut<crate::hub_liaisons::HubLiaisonState>>,
    travel: Option<Res<HexTravelState>>,
    presence: Option<Res<SoftPresence>>,
    input: Option<Res<PlayerInput>>,
    mut epi: Option<ResMut<FirstHarvestEpiphany>>,
    liaisons: Query<&HubLiaisonNpc>,
) {
    if !here_taun(travel.as_deref()) || state.taun_phase == QuestPhase::AllCompleted {
        return;
    }
    if !liaisons.iter().any(|n| n.place == PlaceId::Taun) {
        return;
    }
    let spot = crate::taun_hub::LIAISON_DAIS_SPOT;
    let dist = presence.as_deref().map_or(f32::MAX, |p| ground_dist(spot, p.position.x, p.position.z));
    if dist > LIAISON_TALK_REACH {
        return;
    }
    // The Liaison owns E here: keep the orientation card from opening too.
    if let Some(l) = liaison.as_deref_mut() {
        if l.open == Some(PlaceId::Taun) {
            l.open = None;
        }
    }
    if let Some(e) = epi.as_deref_mut() {
        e.hunt_claims_e = true;
    }
    let pressed = input.as_deref().is_some_and(|i| i.interact);
    if pressed && !state.dialogue_open {
        state.dialogue_open = true;
        state.taun_dialogue = true;
        state.heartwood_dialogue = false;
        state.depths_dialogue = false;
        state.well_dialogue = false;
        state.tbs_dialogue = false;
        state.stalactite_dialogue = false;
    }
}

#[derive(bevy::ecs::system::SystemParam)]
struct TaunInspectFx<'w> {
    presence: Option<Res<'w, SoftPresence>>,
    input: Option<Res<'w, PlayerInput>>,
    time: Option<Res<'w, Time>>,
    assets: Option<Res<'w, AssetServer>>,
    mute: Option<Res<'w, crate::local_settings::MasterMuteGain>>,
}

fn inspect_taun_beacon(
    mut cmd: Commands,
    mut state: ResMut<StartingQuestState>,
    mut rt: ResMut<TaunQuestRuntime>,
    travel: Option<Res<HexTravelState>>,
    mut epi: Option<ResMut<FirstHarvestEpiphany>>,
    fx: TaunInspectFx,
) {
    let in_taun = here_taun(travel.as_deref());
    let near = if in_taun && state.taun_phase == QuestPhase::Active {
        fx.presence.as_deref().and_then(|p| beacon_in_reach(p.position.x, p.position.z))
    } else {
        None
    };
    rt.near_beacon = near;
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
    if state.inspect_taun_beacon(in_taun, i) {
        rt.hold_e_until_release = true;
        let q = taun_quest();
        let line = format!("{} ({}/{})", q.objective_label, state.taun_progress.min(q.target), q.target);
        let now = fx.time.as_deref().map_or(0.0, |t| t.elapsed_secs_f64());
        if let Some(e) = epi.as_mut() {
            set_pulse(e, line, now + QUEST_PULSE_SECS);
        }
        play_find(&mut cmd, fx.assets.as_deref(), fx.mute.as_deref());
    }
}

fn beacon_prompt_ui(
    mut cmd: Commands,
    rt: Res<TaunQuestRuntime>,
    state: Res<StartingQuestState>,
    cams: Query<Entity, With<crate::ui_above_world::LivedUiCamera>>,
    roots: Query<Entity, With<BeaconPromptRoot>>,
    mut texts: Query<&mut Text, With<BeaconPromptText>>,
) {
    let want = rt.near_beacon.filter(|_| !state.dialogue_open).map(|i| beacon_prompt(i, state.taun_beacon_inspected(i)));
    match (want, roots.iter().next()) {
        (Some(line), None) => {
            let Ok(cam) = cams.single() else { return };
            cmd.spawn((
                BeaconPromptRoot,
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
                    BeaconPromptText,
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

/// Drives the shared quest dialogue while the Relay Captain opened it.
pub(crate) fn drive_taun_dialogue(
    cmd: &mut Commands,
    state: &mut StartingQuestState,
    keyboard: &mut Option<ResMut<ButtonInput<KeyCode>>>,
    ui: &mut DialogueUi,
    rewards: &mut RewardTargets,
    just_opened: &mut bool,
    bridge: &mut Option<ResMut<PortraitDialogueBridge>>,
) {
    let zone = taun_zone();
    let q = taun_quest();
    let lore_copy = if state.taun_phase == QuestPhase::ReadyToTurnIn { q.turn_in_lore } else { q.lore };
    let btn = match state.taun_phase {
        QuestPhase::Available => "[E] Accept Quest",
        QuestPhase::ReadyToTurnIn => "[E] Complete Quest",
        QuestPhase::Active | QuestPhase::AllCompleted => "[E] Continue",
    };
    let objective = format!(
        "Objective: {} ({}/{})",
        q.objective_label,
        state.taun_progress.min(q.target),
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
    match state.taun_phase {
        QuestPhase::Available => {
            if state.accept_taun().is_some() {
                if let Some(epi) = rewards.epi.as_mut() {
                    set_pulse(epi, quest_accepted_line(q.title), now + QUEST_PULSE_SECS);
                }
                play_find(cmd, rewards.assets.as_deref(), rewards.mute.as_deref());
            }
        }
        QuestPhase::ReadyToTurnIn => {
            if let Some((done, leveled)) = state.complete_taun(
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
    use crate::taun_hub::{point_clear_of_solids, TaunHubPlugin};

    fn qt1_app(place: PlaceId) -> App {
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
            .add_plugins(TaunHubPlugin)
            .add_plugins(HubLiaisonsPlugin)
            .add_plugins(StartingQuestsPlugin)
            .add_plugins(QuestTaunPlugin);
        crate::test_env::single_thread(&mut app);
        for _ in 0..3 {
            app.update();
        }
        app
    }

    fn qt1_press(app: &mut App, x: f32, z: f32) {
        app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(x, 0.9, z);
        app.world_mut().resource_mut::<PlayerInput>().interact = false;
        app.update();
        app.world_mut().resource_mut::<PlayerInput>().interact = true;
        app.update();
        app.world_mut().resource_mut::<PlayerInput>().interact = false;
        app.update();
    }

    fn qt1_key(app: &mut App, key: KeyCode) {
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(key);
        app.update();
        {
            let mut k = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            k.release(key);
            k.clear();
        }
        app.update();
    }

    fn qt1_talk_liaison(app: &mut App) {
        let [x, z] = crate::taun_hub::LIAISON_DAIS_SPOT;
        qt1_press(app, x, z + 2.0);
    }

    fn count<T: Component>(app: &mut App) -> usize {
        app.world_mut().query_filtered::<Entity, With<T>>().iter(app.world()).count()
    }

    #[test]
    fn qt1_beacons_and_marker_spawn_only_in_taun() {
        let mut app = qt1_app(PlaceId::Taun);
        assert_eq!(count::<NexusRelayBeacon>(&mut app), 3);
        assert_eq!(count::<TaunQuestMarkerRoot>(&mut app), 1, "gold quest marker on the Relay Captain");
        for place in [PlaceId::Sanctuary, PlaceId::Heartwood, PlaceId::Depths, PlaceId::TheWell, PlaceId::BroodSpire, PlaceId::StalactiteCity] {
            let mut other = qt1_app(place);
            assert_eq!(count::<NexusRelayBeacon>(&mut other), 0, "{place:?} gets no Nexus relay beacons");
            assert_eq!(count::<TaunQuestMarkerRoot>(&mut other), 0, "{place:?} gets no TAUN quest marker");
            let line = other.world().resource::<StartingQuestState>().hud_tracker_line(place).unwrap_or_default();
            assert!(!line.contains("Nexus relay") && !line.contains("Relay Captain"), "{place:?}: {line}");
        }
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Sanctuary;
        app.update();
        app.update();
        assert_eq!(count::<NexusRelayBeacon>(&mut app), 0, "beacons despawn on leaving TAUN");
    }

    #[test]
    fn qt1_liaison_offers_quest_and_plain_card_stays_shut() {
        let mut app = qt1_app(PlaceId::Taun);
        assert_eq!(
            app.world().resource::<StartingQuestState>().hud_tracker_line(PlaceId::Taun).as_deref(),
            Some("Talk to Relay Captain (!)")
        );
        qt1_talk_liaison(&mut app);
        let st = app.world().resource::<StartingQuestState>();
        assert!(st.dialogue_open && st.taun_dialogue, "E at the Relay Captain opens the quest card");
        assert_eq!(app.world().resource::<HubLiaisonState>().open, None, "orientation card does not stack");
        assert_eq!(st.taun_phase, QuestPhase::Available);
        qt1_key(&mut app, KeyCode::KeyE);
        let st = app.world().resource::<StartingQuestState>();
        assert_eq!(st.taun_phase, QuestPhase::Active);
        assert!(!st.dialogue_open);
        assert_eq!(
            st.hud_tracker_line(PlaceId::Taun).as_deref(),
            Some("Inspect Nexus relay beacons (0/3)")
        );
    }

    #[test]
    fn qt1_accept_steps_turn_in_and_reward() {
        let mut app = qt1_app(PlaceId::Taun);
        qt1_talk_liaison(&mut app);
        qt1_key(&mut app, KeyCode::KeyE);
        for (i, [x, z]) in BEACON_SPOTS.iter().enumerate() {
            qt1_press(&mut app, *x, z + 1.0);
            let st = app.world().resource::<StartingQuestState>();
            assert_eq!(st.taun_progress, i as u32 + 1, "beacon {i}");
            qt1_press(&mut app, *x, z + 1.0);
            assert_eq!(app.world().resource::<StartingQuestState>().taun_progress, i as u32 + 1, "no double count");
        }
        let st = app.world().resource::<StartingQuestState>();
        assert_eq!(st.taun_phase, QuestPhase::ReadyToTurnIn);
        assert_eq!(
            st.hud_tracker_line(PlaceId::Taun).as_deref(),
            Some("Return to Relay Captain (?)")
        );
        let bandages = app.world().resource::<Materials>().bandages;
        let tend = app.world().resource::<SkillXp>().xp[TEND];
        qt1_talk_liaison(&mut app);
        assert!(app.world().resource::<StartingQuestState>().dialogue_open);
        qt1_key(&mut app, KeyCode::KeyE);
        let st = app.world().resource::<StartingQuestState>();
        assert_eq!(st.taun_phase, QuestPhase::AllCompleted);
        assert_eq!(st.hud_tracker_line(PlaceId::Taun), None);
        assert_eq!(app.world().resource::<Materials>().bandages, bandages + 2);
        assert!(app.world().resource::<SkillXp>().xp[TEND] >= tend + 30);
        let epi = app.world().resource::<FirstHarvestEpiphany>();
        assert_eq!(epi.pulse_line, "Quest complete: Nexus Relay Beacons");
    }

    #[test]
    fn qt1_progress_only_counts_inside_taun_and_persists_across_reload() {
        let mut st = StartingQuestState::default();
        assert!(st.accept_taun().is_some());
        assert!(!st.inspect_taun_beacon(false, 0), "outside TAUN never counts");
        assert!(st.inspect_taun_beacon(true, 1));
        assert_eq!(st.taun_progress, 1);
        let (phase, progress, mask) = st.taun_to_save();
        let mut again = StartingQuestState::default();
        again.restore_taun(phase, progress, mask);
        assert_eq!(again.taun_phase, QuestPhase::Active);
        assert_eq!(again.taun_progress, 1);
        assert!(again.taun_beacon_inspected(1));
        assert!(!again.inspect_taun_beacon(true, 1), "saved beacon stays counted once");
        assert!(again.inspect_taun_beacon(true, 0));
        assert!(again.inspect_taun_beacon(true, 2));
        assert_eq!(again.taun_phase, QuestPhase::ReadyToTurnIn);
        let (phase, progress, mask) = again.taun_to_save();
        let mut done = StartingQuestState::default();
        done.restore_taun(phase, progress, mask);
        assert_eq!(done.taun_phase, QuestPhase::ReadyToTurnIn);
        let mut mats = Materials::default();
        assert!(done.complete_taun(Some(&mut mats), None).is_some());
        let (phase, progress, mask) = done.taun_to_save();
        let mut reloaded = StartingQuestState::default();
        reloaded.restore_taun(phase, progress, mask);
        assert_eq!(reloaded.taun_phase, QuestPhase::AllCompleted, "completion persists");
        let mut fresh = StartingQuestState::default();
        fresh.restore_taun(None, None, None);
        assert_eq!(fresh.taun_phase, QuestPhase::Available, "older saves load fresh");
        let mut bad = StartingQuestState::default();
        bad.restore_taun(Some(1), Some(3), Some(0b1000_0001));
        assert_eq!(bad.taun_progress, 1, "damaged save recounts from the mask");
        let mut bad_phase = StartingQuestState::default();
        bad_phase.restore_taun(Some(200), Some(99), Some(255));
        assert_eq!(bad_phase.taun_phase, QuestPhase::Available);
        assert_eq!(bad_phase.taun_mask, 0);
    }

    #[test]
    fn qt1_other_chains_stay_intact() {
        let st = StartingQuestState::default();
        assert_eq!(st.hud_tracker_line(PlaceId::Sanctuary).as_deref(), Some("Talk to Warden Vance (!)"));
        assert_eq!(st.hud_tracker_line(PlaceId::Heartwood).as_deref(), Some("Talk to Frame Steward (!)"));
        assert_eq!(st.hud_tracker_line(PlaceId::Depths).as_deref(), Some("Talk to Dominion Commander (!)"));
        assert_eq!(st.hud_tracker_line(PlaceId::TheWell).as_deref(), Some("Talk to Prism Choir Liaison (!)"), "Well quest chain stays intact");
        assert_eq!(taun_zone().place, PlaceId::Taun);
        assert_eq!(taun_quest().target, 3);
    }

    #[test]
    fn qt1_journal_text_follows_progress_and_marks_done() {
        let mut st = StartingQuestState::default();
        assert_eq!(
            st.taun_journal_entry(PlaceId::Taun).as_deref(),
            Some("- Nexus Relay Beacons
  Talk to the Relay Captain in TAUN.")
        );
        assert_eq!(st.taun_journal_entry(PlaceId::Sanctuary), None, "no offer entry outside TAUN");
        assert!(st.accept_taun().is_some());
        assert_eq!(
            st.taun_journal_entry(PlaceId::Taun).as_deref(),
            Some("- Nexus Relay Beacons
  Inspect Nexus relay beacons: 0/3
  Gives: +30 Tending XP, 2 Bandages")
        );
        assert!(st.inspect_taun_beacon(true, 0));
        let entry = st.taun_journal_entry(PlaceId::Taun).unwrap();
        assert!(entry.contains("Inspect Nexus relay beacons: 1/3"), "{entry}");
        assert!(st.inspect_taun_beacon(true, 1));
        assert!(st.inspect_taun_beacon(true, 2));
        assert_eq!(
            st.taun_journal_entry(PlaceId::Taun).as_deref(),
            Some("- Nexus Relay Beacons
  Return to the Relay Captain in TAUN.
  Gives: +30 Tending XP, 2 Bandages")
        );
        assert!(st.complete_taun(None, None).is_some());
        assert_eq!(st.taun_journal_entry(PlaceId::Taun).as_deref(), Some("(done) Nexus Relay Beacons"));
        assert_eq!(st.taun_journal_entry(PlaceId::Sanctuary), None);
        // The Well journal stays independent of the TAUN quest.
        assert_eq!(
            st.well_journal_entry(PlaceId::TheWell).as_deref(),
            Some("- Prism Choir Stations
  Talk to the Prism Choir Liaison in The Well.")
        );
    }

    #[test]
    fn qt1_now_card_tracker_uses_real_newline() {
        let mut st = StartingQuestState::default();
        let offer = st.taun_hud_tracker_line().unwrap();
        assert!(st.accept_taun().is_some());
        assert!(st.inspect_taun_beacon(true, 0));
        let progress = st.taun_hud_tracker_line().unwrap();
        for tracker in [&offer, &progress] {
            assert!(!tracker.contains("\\n"), "literal backslash-n in tracker: {tracker}");
        }
        // The Now card joins the place line and the TAUN tracker with a real newline,
        // written in source as the two characters backslash and n (never a doubled backslash).
        let now = include_str!("climate_visible.rs");
        let start = now.find("} else if let Some(q) = taun_quest_line {").expect("TAUN Now branch");
        let branch = &now[start..start + 160];
        let one_backslash_n = "format!(\"{line}\\n{q}\")";
        let two_backslashes_n = "format!(\"{line}\\\\n{q}\")";
        assert!(branch.contains(one_backslash_n), "{branch}");
        assert!(!branch.contains(two_backslashes_n), "literal backslash-n in the TAUN Now card: {branch}");
        let card = format!("TAUN - Auroral Unification Nexus\n{progress}");
        assert!(!card.contains("\\n"), "{card}");
        assert_eq!(card.lines().count(), 2, "{card}");
    }

    #[test]
    fn qt1_canon_copy_ascii_and_taun_named() {
        let q = taun_quest();
        let z = taun_zone();
        let mut copy: Vec<String> = vec![
            q.title.into(), q.lore.into(), q.turn_in_lore.into(), q.objective_label.into(), q.reward.summary.into(),
            z.zone_name.into(), z.homeland_banner.into(), z.giver_name.into(),
            beacon_prompt(0, false), beacon_prompt(2, true),
        ];
        let mut st = StartingQuestState::default();
        for phase in [QuestPhase::Available, QuestPhase::Active, QuestPhase::ReadyToTurnIn] {
            st.taun_phase = phase;
            copy.push(st.taun_hud_tracker_line().unwrap());
        }
        for s in &copy {
            assert!(s.is_ascii(), "non-ASCII copy: {s}");
            assert!(!s.to_lowercase().contains("prism choir"), "{s}");
            assert!(!s.to_lowercase().contains("harmonic"), "{s}");
            assert!(!s.to_lowercase().contains("canon"), "meta copy: {s}");
        }
        assert_eq!(z.giver_name, "Relay Captain");
        let prod = include_str!("quest_taun.rs").split("#[cfg(test)]").next().unwrap();
        assert!(prod.is_ascii(), "non-ASCII in added code");
        assert!(!prod.contains("#[allow("), "no new allow");
    }

    #[test]
    fn qt1_beacons_clear_of_solids_pad_dais_and_standards() {
        for (i, [x, z]) in BEACON_SPOTS.iter().enumerate() {
            assert!(point_clear_of_solids(*x, *z, 0.7), "beacon {i} hits a solid");
            assert!(
                crate::taun_hub::taun_deck_walkable(Vec2::new(*x, *z), 1.0),
                "beacon {i} stays on the trident orbital deck"
            );
            assert!(ground_dist(crate::taun_hub::RETURN_PAD_SPOT, *x, *z) > crate::taun_hub::RETURN_PAD_USE_RADIUS + BEACON_REACH);
            assert!(ground_dist(crate::taun_hub::LIAISON_DAIS_SPOT, *x, *z) > LIAISON_TALK_REACH + BEACON_REACH);
            for b in [-2.6_f32, 2.6] {
                let [lx, lz] = crate::taun_hub::LIAISON_DAIS_SPOT;
                assert!(ground_dist([lx + b, lz - 0.5], *x, *z) > 1.2, "beacon {i} overlaps a dais standard");
            }
        }
    }

    #[test]
    fn qt1_entity_policy_and_no_foliage_invariants_hold() {
        let policy = include_str!("entity_policy.rs");
        assert!(policy.contains("site!(\"taun_hub.rs\", 1)"));
        assert!(policy.contains("site!(\"quest_taun.rs\", 8)"), "beacon and marker Mesh3d sites registered");
        let src = include_str!("quest_taun.rs").split("#[cfg(test)]").next().unwrap().to_lowercase();
        for bad in ["grass", "foliage", "leaf", "vine", "bark", "ore vein", "resource belt"] {
            assert!(!src.contains(bad), "{bad} on the TAUN orbital deck");
        }
        assert!(!src.contains("imagenode"), "no ImageNode writes");
    }
}
