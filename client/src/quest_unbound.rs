//! UNBOUND-QUEST-1: the first canon unplayable NPC faction questline, for The Unbound at the
//! Unbound Camp in Abyssal Depths (UNBOUND-CAMP-1, Merge 160).
//!
//! The Camp Keeper (an Unbound office, docs/design/FACTION_LEADERS.md section 8) speaks for
//! Vrendak the Unbound (docs/WORLD_BIBLE.md:121). While the quest is not complete, E at the
//! Camp Keeper opens the Unbound Salvage quest card in the shared quest dialogue (the regal
//! NPC Dialogue and Portrait panel), the same flow as QUEST-DEPTHS-1 and QUEST-STALACTITE-1.
//! Once the quest is complete, E opens the plain Camp Keeper card again, with one added line
//! that acknowledges the salvage.
//!
//! Accepting starts "Recover Depths salvage caches": three Dominion salvage caches stand on
//! the outer fringe of PlaceId::Depths. While the quest is active, E beside a cache recovers
//! it once. Each cache counts once (a saved bitmask), so progress runs 0/3 to 3/3 and the
//! Now card and J Goals journal follow it live. At 3/3 the Camp Keeper turn-in pays Smithing
//! XP and adds the unique Unbound Salvage Blade to unified Inventory as crafted gear, so it
//! is Temper +N, Combine and Salvage eligible (LOOT-VALUE-1) and shows the crafted Rare
//! quality border and glow. When every Inventory gear icon slot is taken, the turn-in shows
//! "Inventory full" and the quest stays ready to turn in, so the reward is never lost.
//!
//! Progress is saved in optional session fields; older saves load it fresh.
//! Copy is ASCII, single-line on the HUD, and uses only canon names.

use bevy::prelude::*;
use shared::economy_intent::{
    apply_intent, EconomyIntent, EconomyState, GearEntry, IntentEffect, IntentReject, ItemId,
    QuestId, RewardId,
};
use shared::hex_travel::PlaceId;

use crate::combat_core::{play_find, set_pulse};
use crate::find_label::{MarkVerb, WorldMark};
use crate::first_harvest_epiphany::FirstHarvestEpiphany;
use crate::forge::CraftedGear;
use crate::hex_travel::HexTravelState;
use crate::human_presence::SoftPresence;
use crate::hunt_skin::INVENTORY_FULL;
use crate::input::PlayerInput;
use crate::level_up::push_level_up;
use crate::loot_drops::FoundFinds;
use crate::loot_plus::LootPlusState;
use crate::skill_xp::SMITHING;
use crate::starting_quests::{
    quest_accepted_line, quest_complete_line, DialogueUi, PeoplesId, PortraitDialogueBridge, QuestDef,
    QuestDialogueField, QuestObjectiveKind, QuestPhase, QuestReward, RewardTargets, StartingQuestState,
    StartingZoneDef,
};
use crate::unbound_camp::{CampKeeperNpc, CampKeeperState, KEEPER_SPOT, TALK_REACH};

/// Three Dominion salvage caches on the outer fringe of the Depths plate (x, z), clear of the
/// landing seat, the Peace node, the three lantern veins, the Deep Lantern, the Dominion
/// Commander and the Unbound Camp.
pub const CACHE_SPOTS: [[f32; 2]; 3] = [[15.5, 13.5], [15.0, -14.5], [-15.5, -14.0]];
/// Ground reach (m) for E at a salvage cache.
pub const CACHE_REACH: f32 = 2.4;
/// Inventory gear icon slots (item_link.rs ICON_SLOTS). When every slot is taken by held gear,
/// the reward waits with the Camp Keeper instead of being lost.
pub const GEAR_ICON_SLOTS: usize = 6;
const QUEST_PULSE_SECS: f64 = 4.0;
const ALL_CACHES: u8 = 0b111;

/// Unique named reward: salvage-forged by the Unbound. Added to CraftedGear.
pub const REWARD_ITEM: &str = "Unbound Salvage Blade";
/// Line added to the plain Camp Keeper card once the quest is complete.
pub const KEEPER_DONE_LINE: &str = "The salvage you recovered is logged for Vrendak the Unbound.";
pub const CACHE_NAME: &str = "Depths salvage cache";

/// Unbound palette (unbound_camp.rs): matte charcoal and slate plate, deep crimson, dull gold.
const CACHE_CHARCOAL: [f32; 3] = [0.13, 0.14, 0.18];
const CACHE_SLATE: [f32; 3] = [0.21, 0.23, 0.29];
const CACHE_CRIMSON: [f32; 3] = [0.62, 0.06, 0.14];
const CACHE_DULL_GOLD: [f32; 3] = [0.95, 0.76, 0.24];
const CACHE_STEEL: [f32; 3] = [0.55, 0.57, 0.64];
pub const PALETTE: [[f32; 3]; 6] = [CACHE_CHARCOAL, CACHE_SLATE, CACHE_CRIMSON, CACHE_DULL_GOLD, CACHE_STEEL, CACHE_BLUE];

/// Cache part heights. Every part sits on the part below; the base sits on the ground (y = 0).
pub const CACHE_BASE_H: f32 = 0.92;
pub const CACHE_LID_H: f32 = 0.16;
/// Rectangular salvage-crate body width (x) and depth (z), metres.
pub const CACHE_W: f32 = 1.80;
pub const CACHE_D: f32 = 1.20;
/// Cool blue body so the crate stands out from the dark Depths floor.
const CACHE_BLUE: [f32; 3] = [0.16, 0.48, 0.88];

pub const UNBOUND_QUESTS: &[QuestDef] = &[QuestDef {
    id: "unbound_salvage",
    title: "Unbound Salvage",
    lore: "Vrendak the Unbound needs salvage for the camp. Recover the three Dominion salvage caches on the fringe of the Abyssal Depths, then return to me.",
    turn_in_lore: "All three salvage caches are recovered. Vrendak the Unbound thanks you. Take this blade, forged from the salvage.",
    objective_label: "Recover Depths salvage caches",
    objective: QuestObjectiveKind::FutureZoneHook,
    target: 3,
    reward: QuestReward {
        skill_index: SMITHING,
        skill_xp: 40,
        bandages: 0,
        ore: 0,
        scrap: 0,
        grant_forged_blade: false,
        summary: "+40 Smithing XP, Unbound Salvage Blade",
    },
}];

pub const UNBOUND_ZONE: StartingZoneDef = StartingZoneDef {
    peoples: PeoplesId::Draek,
    place: PlaceId::Depths,
    zone_name: "Abyssal Depths",
    homeland_banner: "The Unbound - camp on the fractured Earth fringe",
    giver_name: "Camp Keeper",
    giver_title: "The Unbound",
    playable_now: true,
    quests: UNBOUND_QUESTS,
};

pub fn unbound_zone() -> &'static StartingZoneDef {
    &UNBOUND_ZONE
}

pub fn unbound_quest() -> &'static QuestDef {
    &UNBOUND_QUESTS[0]
}

/// Marker on a salvage cache root; holds its index in CACHE_SPOTS.
#[derive(Component, Debug, Clone, Copy)]
pub struct UnboundSalvageCache {
    pub index: usize,
}

/// Marker on a cache gem, crimson while sealed and dull gold once recovered.
#[derive(Component, Debug)]
struct CacheGem;

#[derive(Component, Debug)]
struct UnboundQuestMarkerRoot {
    base_y: f32,
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
enum UnboundQuestMarkerPart {
    Exclaim,
    Question,
    Dot,
}

#[derive(Resource, Debug, Clone)]
struct UnboundQuestMats {
    gold: Handle<StandardMaterial>,
    silver: Handle<StandardMaterial>,
    gem_sealed: Handle<StandardMaterial>,
    gem_open: Handle<StandardMaterial>,
}

/// Cache prompt and E hold state.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct UnboundQuestRuntime {
    /// Salvage cache within recover reach while the quest is active.
    pub near_cache: Option<usize>,
    hold_e_until_release: bool,
}

#[derive(Component)]
struct CachePromptRoot;
#[derive(Component)]
struct CachePromptText;

pub fn cache_prompt(index: usize, recovered: bool) -> String {
    if recovered {
        format!("Depths salvage cache {} recovered", index + 1)
    } else {
        format!("E recover Depths salvage cache {}", index + 1)
    }
}

fn ground_dist(a: [f32; 2], x: f32, z: f32) -> f32 {
    ((a[0] - x).powi(2) + (a[1] - z).powi(2)).sqrt()
}

/// Nearest salvage cache within recover reach, if any.
pub fn cache_in_reach(x: f32, z: f32) -> Option<usize> {
    CACHE_SPOTS
        .iter()
        .enumerate()
        .map(|(i, s)| (i, ground_dist(*s, x, z)))
        .filter(|(_, d)| *d <= CACHE_REACH)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, _)| i)
}

/// Outcome of a Camp Keeper turn-in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnboundTurnIn {
    /// Not ready to turn in (or already completed): nothing changes.
    NotReady,
    /// Inventory gear slots are all taken: nothing granted, quest stays ready to turn in.
    InventoryFull,
    /// Reward granted and quest completed.
    Completed { leveled: Option<(usize, u32)> },
}

/// True when every Inventory gear icon slot is taken by held gear and plus drops.
pub fn gear_inventory_full(
    finds: Option<&FoundFinds>,
    crafted: Option<&CraftedGear>,
    plus: Option<&LootPlusState>,
) -> bool {
    crate::item_link::held_link_items(finds, crafted, plus).len() >= GEAR_ICON_SLOTS
}

impl StartingQuestState {
    pub fn unbound_recovered_count(&self) -> u32 {
        (self.unbound_mask & ALL_CACHES).count_ones()
    }

    pub fn unbound_cache_recovered(&self, index: usize) -> bool {
        index < 3 && self.unbound_mask & (1 << index) != 0
    }

    /// Live Now card tracker line for the Unbound quest while in Depths. None once complete.
    pub fn unbound_hud_tracker_line(&self) -> Option<String> {
        let q = unbound_quest();
        match self.unbound_phase {
            QuestPhase::Available => Some("Talk to Camp Keeper (!)".to_string()),
            QuestPhase::Active => Some(format!(
                "{} ({}/{})",
                q.objective_label,
                self.unbound_progress.min(q.target),
                q.target
            )),
            QuestPhase::ReadyToTurnIn => Some("Return to Camp Keeper (?)".to_string()),
            QuestPhase::AllCompleted => None,
        }
    }

    /// J Goals journal entry for Unbound Salvage. Shown in Depths, and anywhere once the quest
    /// is accepted, until it is completed.
    pub fn unbound_journal_entry(&self, place: PlaceId) -> Option<String> {
        let q = unbound_quest();
        match self.unbound_phase {
            QuestPhase::Available if place == PlaceId::Depths => {
                Some(format!("- {}\n  Talk to the Camp Keeper at the Unbound Camp in the Abyssal Depths.", q.title))
            }
            QuestPhase::Active => Some(format!(
                "- {}\n  {}: {}/{}\n  Gives: {}",
                q.title,
                q.objective_label,
                self.unbound_progress.min(q.target),
                q.target,
                q.reward.summary
            )),
            QuestPhase::ReadyToTurnIn => Some(format!(
                "- {}\n  Return to the Camp Keeper at the Unbound Camp.\n  Gives: {}",
                q.title, q.reward.summary
            )),
            QuestPhase::AllCompleted if place == PlaceId::Depths => Some(format!("(done) {}", q.title)),
            _ => None,
        }
    }

    pub fn accept_unbound(&mut self) -> Option<&'static QuestDef> {
        if self.unbound_phase != QuestPhase::Available {
            return None;
        }
        self.unbound_phase = QuestPhase::Active;
        self.unbound_progress = 0;
        self.unbound_mask = 0;
        Some(unbound_quest())
    }

    /// Recover one salvage cache. Only inside Depths, only while active, and each cache counts once.
    pub fn recover_unbound_cache(&mut self, in_depths: bool, index: usize) -> bool {
        if !in_depths || self.unbound_phase != QuestPhase::Active || index >= 3 {
            return false;
        }
        if self.unbound_cache_recovered(index) {
            return false;
        }
        self.unbound_mask |= 1 << index;
        let q = unbound_quest();
        self.unbound_progress = self.unbound_recovered_count().min(q.target);
        if self.unbound_progress >= q.target {
            self.unbound_phase = QuestPhase::ReadyToTurnIn;
        }
        true
    }

    /// Turn in at the Camp Keeper. Grants Smithing XP and the Unbound Salvage Blade into
    /// unified Inventory (CraftedGear). Refuses, and stays ready, when Inventory gear is full
    /// or the gear store is missing, so the reward is never lost. Never pays twice.
    pub fn turn_in_unbound(
        &mut self,
        crafted: Option<&mut CraftedGear>,
        finds: Option<&FoundFinds>,
        plus: Option<&LootPlusState>,
        skills: Option<&mut crate::skill_xp::SkillXp>,
    ) -> UnboundTurnIn {
        if self.unbound_phase != QuestPhase::ReadyToTurnIn {
            return UnboundTurnIn::NotReady;
        }
        let Some(gear) = crafted else {
            return UnboundTurnIn::InventoryFull;
        };
        let mut state = EconomyState::default();
        if self.unbound_phase == QuestPhase::ReadyToTurnIn {
            state.quest_ready.insert(QuestId::unbound_salvage());
        }
        for id in &self.claimed_rewards {
            state.claimed_rewards.insert(RewardId(id.clone()));
        }
        if let Some(f) = finds {
            for name in &f.names {
                let id = ItemId::from_gear_name(name);
                state.named_finds.insert(
                    id.clone(),
                    GearEntry {
                        id,
                        name: (*name).to_string(),
                        count: 1,
                    },
                );
            }
        }
        for name in gear.distinct_names() {
            let id = ItemId::from_gear_name(name);
            state.crafted_gear.insert(
                id.clone(),
                GearEntry {
                    id,
                    name: name.to_string(),
                    count: gear.count(name) as u32,
                },
            );
        }
        if let Some(p) = plus {
            state.plus1_drops = p.plus1_drops;
            state.plus2_drops = p.plus2_drops;
        }
        if let Some(s) = skills.as_deref() {
            state.skill_xp = s.xp;
        }

        let intent = EconomyIntent::ClaimQuestReward {
            quest_id: QuestId::unbound_salvage(),
            reward_id: RewardId::unbound_salvage(),
        };
        match apply_intent(&state, &intent) {
            Ok(applied) => {
                let (item_added, leveled) = match applied.effect {
                    IntentEffect::QuestRewardClaimed {
                        item_added,
                        leveled,
                        ..
                    } => (item_added, leveled),
                    _ => (false, None),
                };
                if item_added {
                    gear.add(REWARD_ITEM);
                }
                let leveled = if let Some(s) = skills {
                    s.xp = applied.state.skill_xp;
                    leveled
                } else {
                    None
                };
                let q = unbound_quest();
                self.unbound_phase = QuestPhase::AllCompleted;
                self.unbound_progress = q.target;
                self.unbound_mask = ALL_CACHES;
                for id in applied.state.claimed_rewards {
                    self.claimed_rewards.insert(id.0);
                }
                UnboundTurnIn::Completed { leveled }
            }
            Err(IntentReject::InventoryFull) => UnboundTurnIn::InventoryFull,
            Err(IntentReject::QuestNotReady(_) | IntentReject::RewardAlreadyClaimed(_)) => {
                UnboundTurnIn::NotReady
            }
            Err(_) => UnboundTurnIn::NotReady,
        }
    }

    /// INTENT-SEAM-1: compact sorted list of claimed reward ids for SAVE-SCHEMA-1 persistence.
    pub fn claimed_rewards_to_save(&self) -> Option<Vec<String>> {
        if self.claimed_rewards.is_empty() {
            None
        } else {
            Some(self.claimed_rewards.iter().cloned().collect())
        }
    }

    /// INTENT-SEAM-1: restore persisted claimed reward ids alongside legacy completion state.
    pub fn restore_claimed_rewards(&mut self, saved: Option<Vec<String>>) {
        if let Some(ids) = saved {
            for id in ids {
                if !id.is_empty() {
                    self.claimed_rewards.insert(id);
                }
            }
        }
        if self.unbound_phase == QuestPhase::AllCompleted {
            self.claimed_rewards
                .insert(RewardId::unbound_salvage().as_str().to_string());
        }
    }

    pub fn unbound_to_save(&self) -> (Option<u8>, Option<u32>, Option<u8>) {
        let phase = match self.unbound_phase {
            QuestPhase::Available => 0,
            QuestPhase::Active => 1,
            QuestPhase::ReadyToTurnIn => 2,
            QuestPhase::AllCompleted => 3,
        };
        (Some(phase), Some(self.unbound_progress), Some(self.unbound_mask & ALL_CACHES))
    }

    /// Bounded restore: unknown phases load fresh, the mask keeps 3 bits, and progress is
    /// recounted from the mask so a damaged save cannot claim more.
    pub fn restore_unbound(&mut self, phase: Option<u8>, _progress: Option<u32>, mask: Option<u8>) {
        self.unbound_phase = match phase {
            Some(1) => QuestPhase::Active,
            Some(2) => QuestPhase::ReadyToTurnIn,
            Some(3) => QuestPhase::AllCompleted,
            _ => QuestPhase::Available,
        };
        let q = unbound_quest();
        self.unbound_mask = mask.unwrap_or(0) & ALL_CACHES;
        match self.unbound_phase {
            QuestPhase::Available => {
                self.unbound_mask = 0;
                self.unbound_progress = 0;
            }
            QuestPhase::Active => {
                self.unbound_progress = self.unbound_recovered_count();
                if self.unbound_progress >= q.target {
                    self.unbound_phase = QuestPhase::ReadyToTurnIn;
                }
            }
            QuestPhase::ReadyToTurnIn => {
                self.unbound_mask = ALL_CACHES;
                self.unbound_progress = q.target;
            }
            QuestPhase::AllCompleted => {
                self.unbound_mask = ALL_CACHES;
                self.unbound_progress = q.target;
                self.claimed_rewards
                    .insert(RewardId::unbound_salvage().as_str().to_string());
            }
        }
    }
}

pub struct QuestUnboundPlugin;

impl Plugin for QuestUnboundPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<UnboundQuestRuntime>().add_systems(
            Update,
            (
                sync_unbound_caches,
                sync_unbound_marker,
                unbound_keeper_talk,
                recover_unbound_cache,
                animate_unbound_marker,
                cache_prompt_ui,
            )
                .chain()
                .after(crate::unbound_camp::camp_keeper_interact),
        );
    }
}

fn here_depths(travel: Option<&HexTravelState>) -> bool {
    travel.is_some_and(|t| t.current == PlaceId::Depths)
}

fn unlit(mats: &mut Assets<StandardMaterial>, rgb: [f32; 3]) -> Handle<StandardMaterial> {
    mats.add(StandardMaterial {
        base_color: Color::srgb(rgb[0], rgb[1], rgb[2]),
        unlit: true,
        ..default()
    })
}

/// Rectangular salvage-crate part built from axis-aligned boxes (centre, size).
/// Faces carry fixed shading so the crate reads as a solid box in the dark Depths.
fn crate_boxes(boxes: &[(Vec3, Vec3)]) -> Mesh {
    let mut pos: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut colors: Vec<[f32; 4]> = Vec::new();
    let mut uvs: Vec<[f32; 2]> = Vec::new();
    for &(centre, size) in boxes {
        let h = size * 0.5;
        // Outward normal, two in-plane axes (u cross v = normal), shade.
        let faces = [
            (Vec3::Y, Vec3::Z, Vec3::X, 1.0),
            (Vec3::NEG_Y, Vec3::X, Vec3::Z, 0.55),
            (Vec3::X, Vec3::Y, Vec3::Z, 0.72),
            (Vec3::NEG_X, Vec3::Z, Vec3::Y, 0.72),
            (Vec3::Z, Vec3::X, Vec3::Y, 0.88),
            (Vec3::NEG_Z, Vec3::Y, Vec3::X, 0.88),
        ];
        for (n, u, v, shade) in faces {
            let c = centre + n * h;
            let du = u * h;
            let dv = v * h;
            let quad = [c - du - dv, c + du - dv, c + du + dv, c - du + dv];
            for i in [0, 1, 2, 0, 2, 3] {
                pos.push(quad[i].to_array());
                normals.push(n.to_array());
                colors.push([shade, shade, shade, 1.0]);
                uvs.push([0.0, 0.0]);
            }
        }
    }
    let mut mesh = Mesh::new(
        bevy::mesh::PrimitiveTopology::TriangleList,
        bevy::asset::RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh
}

fn crate_box(size: [f32; 3], x: f32, bottom: f32, z: f32) -> (Vec3, Vec3) {
    (Vec3::new(x, bottom + size[1] * 0.5, z), Vec3::from_array(size))
}

/// Unfogged crate paint: the Depths fog must not hide a salvage cache.
fn crate_paint(mats: &mut Assets<StandardMaterial>, rgb: [f32; 3]) -> Handle<StandardMaterial> {
    mats.add(StandardMaterial {
        base_color: Color::srgb(rgb[0], rgb[1], rgb[2]),
        unlit: true,
        fog_enabled: false,
        ..default()
    })
}

#[derive(bevy::ecs::system::SystemParam)]
struct UnboundMarkerAssets<'w> {
    meshes: Option<ResMut<'w, Assets<Mesh>>>,
    mats: Option<ResMut<'w, Assets<StandardMaterial>>>,
    stored: Option<Res<'w, UnboundQuestMats>>,
}

fn sync_unbound_caches(
    mut cmd: Commands,
    travel: Option<Res<HexTravelState>>,
    mut assets: UnboundMarkerAssets,
    state: Res<StartingQuestState>,
    mut gems: Query<(&ChildOf, &mut MeshMaterial3d<StandardMaterial>), With<CacheGem>>,
    caches: Query<(Entity, &UnboundSalvageCache)>,
) {
    if !here_depths(travel.as_deref()) {
        for (e, _) in &caches {
            cmd.entity(e).despawn();
        }
        return;
    }
    if caches.is_empty() {
        let (Some(meshes), Some(mats)) = (assets.meshes.as_deref_mut(), assets.mats.as_deref_mut()) else {
            return;
        };
        let body_mat = crate_paint(mats, CACHE_BLUE);
        let lid_mat = crate_paint(mats, CACHE_STEEL);
        let steel = crate_paint(mats, CACHE_DULL_GOLD);
        let gem_sealed = crate_paint(mats, CACHE_CRIMSON);
        let gem_open = crate_paint(mats, CACHE_DULL_GOLD);
        cmd.insert_resource(UnboundQuestMats {
            gold: unlit(mats, crate::starting_quests::MARKER_GOLD),
            silver: unlit(mats, crate::starting_quests::MARKER_SILVER),
            gem_sealed: gem_sealed.clone(),
            gem_open: gem_open.clone(),
        });
        let base = meshes.add(crate_boxes(&[crate_box([CACHE_W, CACHE_BASE_H, CACHE_D], 0.0, 0.0, 0.0)]));
        let mut lid_parts = vec![crate_box([CACHE_W + 0.10, CACHE_LID_H, CACHE_D + 0.10], 0.0, 0.0, 0.0)];
        // Carrying handles on both ends of the lid, level with the lid slab.
        for x in [-1.0_f32, 1.0] {
            lid_parts.push(crate_box([0.14, CACHE_LID_H, 0.50], x * (CACHE_W * 0.5 + 0.10), 0.0, 0.0));
        }
        let lid = meshes.add(crate_boxes(&lid_parts));
        // Reinforcing frame: corner posts, top and bottom rails, and two straps.
        let mut frame = Vec::new();
        for x in [-CACHE_W * 0.5, CACHE_W * 0.5] {
            for z in [-CACHE_D * 0.5, CACHE_D * 0.5] {
                frame.push(crate_box([0.12, CACHE_BASE_H, 0.12], x * 0.98, 0.0, z * 0.98));
            }
        }
        for y in [0.0_f32, CACHE_BASE_H - 0.10] {
            for z in [-CACHE_D * 0.5, CACHE_D * 0.5] {
                frame.push(crate_box([CACHE_W, 0.10, 0.08], 0.0, y, z));
            }
            for x in [-CACHE_W * 0.5, CACHE_W * 0.5] {
                frame.push(crate_box([0.08, 0.10, CACHE_D], x, y, 0.0));
            }
        }
        for x in [-0.45_f32, 0.45] {
            frame.push(crate_box([0.10, CACHE_BASE_H, CACHE_D + 0.10], x, 0.0, 0.0));
        }
        let band = meshes.add(crate_boxes(&frame));
        // Status lock on top of the lid: crimson sealed, gold once recovered.
        let gem = meshes.add(crate_boxes(&[crate_box([0.42, 0.14, 0.42], 0.0, 0.0, 0.0)]));
        for (index, [x, z]) in CACHE_SPOTS.iter().enumerate() {
            let done = state.unbound_cache_recovered(index)
                || matches!(state.unbound_phase, QuestPhase::ReadyToTurnIn | QuestPhase::AllCompleted);
            cmd.spawn((
                Name::new("UnboundSalvageCache"),
                UnboundSalvageCache { index },
                Transform::from_xyz(*x, 0.0, *z),
                Visibility::Visible,
                WorldMark {
                    place: PlaceId::Depths,
                    age: crate::fight_end::DROP_GROW,
                    name: CACHE_NAME,
                    verb: MarkVerb::Talk,
                    lift: 2.2,
                    claimed: false,
                },
            ))
            .with_children(|p| {
                // UNBOUND-QUEST-1: single Mesh3d spawn site for the caches (entity_policy site guard).
                p.spawn((Name::new("UnboundSalvageCacheBase"), Mesh3d(base.clone()), MeshMaterial3d(body_mat.clone()), Transform::from_xyz(0.0, 0.0, 0.0)));
                p.spawn((Name::new("UnboundSalvageCacheBand"), Mesh3d(band.clone()), MeshMaterial3d(steel.clone()), Transform::from_xyz(0.0, 0.0, 0.0)));
                p.spawn((Name::new("UnboundSalvageCacheLid"), Mesh3d(lid.clone()), MeshMaterial3d(lid_mat.clone()), Transform::from_xyz(0.0, CACHE_BASE_H, 0.0)));
                p.spawn((
                    Name::new("UnboundSalvageCacheGem"),
                    CacheGem,
                    Mesh3d(gem.clone()),
                    MeshMaterial3d(if done { gem_open.clone() } else { gem_sealed.clone() }),
                    Transform::from_xyz(0.0, CACHE_BASE_H + CACHE_LID_H, 0.0),
                ));
            });
        }
        return;
    }
    let Some(m) = assets.stored.as_deref() else { return };
    for (parent, mut mat) in &mut gems {
        let Ok((_, cache)) = caches.get(parent.parent()) else { continue };
        let done = state.unbound_cache_recovered(cache.index)
            || matches!(state.unbound_phase, QuestPhase::ReadyToTurnIn | QuestPhase::AllCompleted);
        let want = if done { &m.gem_open } else { &m.gem_sealed };
        if mat.0 != *want {
            mat.0 = want.clone();
        }
    }
}

type KeeperRoots<'w, 's> = Query<'w, 's, (Entity, Option<&'static Children>), With<CampKeeperNpc>>;

fn sync_unbound_marker(
    mut cmd: Commands,
    travel: Option<Res<HexTravelState>>,
    keepers: KeeperRoots,
    markers: Query<(), With<UnboundQuestMarkerRoot>>,
    mut assets: UnboundMarkerAssets,
    mut state: ResMut<StartingQuestState>,
) {
    if !here_depths(travel.as_deref()) {
        if state.unbound_dialogue {
            state.dialogue_open = false;
            state.unbound_dialogue = false;
        }
        return;
    }
    // The Dominion Commander opened the shared dialogue: the Unbound card is not the one shown.
    if state.unbound_dialogue && (state.depths_dialogue || state.heartwood_dialogue) {
        state.unbound_dialogue = false;
    }
    if !state.dialogue_open {
        state.unbound_dialogue = false;
    }
    let Some((root, children)) = keepers.iter().next() else {
        return;
    };
    if children.is_some_and(|c| c.iter().any(|e| markers.get(e).is_ok())) {
        return;
    }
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
            Name::new("UnboundQuestMarkerRoot"),
            UnboundQuestMarkerRoot { base_y: 2.24 },
            Transform::from_xyz(0.0, 2.24, 0.0),
            Visibility::Visible,
        ))
        .with_children(|m| {
            // Marker parts share the cache Mesh3d spawn site count below.
            m.spawn((Name::new("UnboundQuestExclaimBar"), UnboundQuestMarkerPart::Exclaim, Mesh3d(exclaim), MeshMaterial3d(gold.clone()), Transform::IDENTITY, Visibility::Visible));
            m.spawn((Name::new("UnboundQuestQuestionHook"), UnboundQuestMarkerPart::Question, Mesh3d(question), MeshMaterial3d(gold.clone()), Transform::IDENTITY, Visibility::Hidden));
            m.spawn((Name::new("UnboundQuestMarkerDot"), UnboundQuestMarkerPart::Dot, Mesh3d(dot), MeshMaterial3d(gold), Transform::IDENTITY, Visibility::Visible));
        })
        .id();
    cmd.entity(root).add_child(marker);
}

fn animate_unbound_marker(
    state: Res<StartingQuestState>,
    time: Option<Res<Time>>,
    mats: Option<Res<UnboundQuestMats>>,
    mut roots: Query<(&UnboundQuestMarkerRoot, &mut Transform, &mut Visibility), Without<UnboundQuestMarkerPart>>,
    mut parts: Query<(&UnboundQuestMarkerPart, &mut Visibility, &mut MeshMaterial3d<StandardMaterial>), Without<UnboundQuestMarkerRoot>>,
) {
    let t = time.as_deref().map_or(0.0, |tm| tm.elapsed_secs());
    let bob = (t * 2.6).sin() * 0.08;
    let show_root = state.unbound_phase != QuestPhase::AllCompleted;
    for (mr, mut tf, mut vis) in &mut roots {
        tf.translation.y = mr.base_y + bob;
        tf.rotation = Quat::from_rotation_y(t * 0.9);
        vis.set_if_neq(if show_root { Visibility::Visible } else { Visibility::Hidden });
    }
    let show_exclaim = state.unbound_phase == QuestPhase::Available;
    let show_question = matches!(state.unbound_phase, QuestPhase::Active | QuestPhase::ReadyToTurnIn);
    let mat_handle = mats.as_deref().map(|m| {
        if state.unbound_phase == QuestPhase::Active { m.silver.clone() } else { m.gold.clone() }
    });
    for (part, mut vis, mut mat) in &mut parts {
        match part {
            UnboundQuestMarkerPart::Exclaim => vis.set_if_neq(if show_exclaim { Visibility::Visible } else { Visibility::Hidden }),
            UnboundQuestMarkerPart::Question => vis.set_if_neq(if show_question { Visibility::Visible } else { Visibility::Hidden }),
            UnboundQuestMarkerPart::Dot => false
        };
        if let Some(h) = &mat_handle {
            if mat.0 != *h {
                mat.0 = h.clone();
            }
        }
    }
}

#[derive(bevy::ecs::system::SystemParam)]
struct UnboundTalkCtx<'w> {
    map: Option<Res<'w, crate::map_minimap::MapState>>,
    travel: Option<Res<'w, HexTravelState>>,
    presence: Option<Res<'w, SoftPresence>>,
    input: Option<Res<'w, PlayerInput>>,
}

/// E at the Camp Keeper opens the Unbound Salvage quest card while the quest is not complete.
/// Runs after camp_keeper_interact, which leaves the plain card shut until completion.
fn unbound_keeper_talk(
    mut state: ResMut<StartingQuestState>,
    mut keeper: Option<ResMut<CampKeeperState>>,
    mut epi: Option<ResMut<FirstHarvestEpiphany>>,
    keepers: Query<(), With<CampKeeperNpc>>,
    ctx: UnboundTalkCtx,
) {
    if !here_depths(ctx.travel.as_deref()) || state.unbound_phase == QuestPhase::AllCompleted {
        return;
    }
    if keepers.is_empty() {
        return;
    }
    let dist = ctx.presence.as_deref().map_or(f32::MAX, |p| ground_dist(KEEPER_SPOT, p.position.x, p.position.z));
    if dist > TALK_REACH {
        return;
    }
    if let Some(k) = keeper.as_deref_mut() {
        if k.open {
            k.open = false;
        }
    }
    if let Some(e) = epi.as_deref_mut() {
        e.hunt_claims_e = true;
    }
    let map_open = ctx.map.as_deref().is_some_and(|m| m.world_open);
    let pressed = ctx.input.as_deref().is_some_and(|i| i.interact);
    if pressed && !state.dialogue_open && !map_open {
        state.dialogue_open = true;
        state.unbound_dialogue = true;
        state.heartwood_dialogue = false;
        state.depths_dialogue = false;
        state.well_dialogue = false;
        state.taun_dialogue = false;
        state.tbs_dialogue = false;
        state.stalactite_dialogue = false;
    }
}

#[derive(bevy::ecs::system::SystemParam)]
struct UnboundRecoverFx<'w> {
    presence: Option<Res<'w, SoftPresence>>,
    input: Option<Res<'w, PlayerInput>>,
    time: Option<Res<'w, Time>>,
    assets: Option<Res<'w, AssetServer>>,
    mute: Option<Res<'w, crate::local_settings::MasterMuteGain>>,
}

fn recover_unbound_cache(
    mut cmd: Commands,
    mut state: ResMut<StartingQuestState>,
    mut rt: ResMut<UnboundQuestRuntime>,
    travel: Option<Res<HexTravelState>>,
    mut epi: Option<ResMut<FirstHarvestEpiphany>>,
    fx: UnboundRecoverFx,
) {
    let in_depths = here_depths(travel.as_deref());
    let near = if in_depths && state.unbound_phase == QuestPhase::Active {
        fx.presence.as_deref().and_then(|p| cache_in_reach(p.position.x, p.position.z))
    } else {
        None
    };
    rt.near_cache = near;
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
    if state.recover_unbound_cache(in_depths, i) {
        rt.hold_e_until_release = true;
        let q = unbound_quest();
        let line = format!("{} ({}/{})", q.objective_label, state.unbound_progress.min(q.target), q.target);
        let now = fx.time.as_deref().map_or(0.0, |t| t.elapsed_secs_f64());
        if let Some(e) = epi.as_mut() {
            set_pulse(e, line, now + QUEST_PULSE_SECS);
        }
        play_find(&mut cmd, fx.assets.as_deref(), fx.mute.as_deref());
    }
}

fn cache_prompt_ui(
    mut cmd: Commands,
    rt: Res<UnboundQuestRuntime>,
    state: Res<StartingQuestState>,
    cams: Query<Entity, With<crate::ui_above_world::LivedUiCamera>>,
    roots: Query<Entity, With<CachePromptRoot>>,
    mut texts: Query<&mut Text, With<CachePromptText>>,
) {
    let want = rt.near_cache.filter(|_| !state.dialogue_open).map(|i| cache_prompt(i, state.unbound_cache_recovered(i)));
    match (want, roots.iter().next()) {
        (Some(line), None) => {
            let Ok(cam) = cams.single() else { return };
            cmd.spawn((
                CachePromptRoot,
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
                    CachePromptText,
                    Node { padding: UiRect::axes(Val::Px(12.0), Val::Px(5.0)), ..default() },
                    BackgroundColor(Color::srgba(0.04, 0.03, 0.06, 0.82)),
                    Text::new(line),
                    TextFont { font_size: FontSize::Px(18.0), ..default() },
                    TextColor(Color::srgb(CACHE_DULL_GOLD[0], CACHE_DULL_GOLD[1], CACHE_DULL_GOLD[2])),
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

/// Drives the shared quest dialogue while the Camp Keeper opened it.
pub(crate) fn drive_unbound_dialogue(
    cmd: &mut Commands,
    state: &mut StartingQuestState,
    keyboard: &mut Option<ResMut<ButtonInput<KeyCode>>>,
    ui: &mut DialogueUi,
    rewards: &mut RewardTargets,
    just_opened: &mut bool,
    bridge: &mut Option<ResMut<PortraitDialogueBridge>>,
) {
    let zone = unbound_zone();
    let q = unbound_quest();
    let lore_copy = if state.unbound_phase == QuestPhase::ReadyToTurnIn { q.turn_in_lore } else { q.lore };
    let btn = match state.unbound_phase {
        QuestPhase::Available => "[E] Accept Quest",
        QuestPhase::ReadyToTurnIn => "[E] Complete Quest",
        QuestPhase::Active | QuestPhase::AllCompleted => "[E] Continue",
    };
    let objective = format!(
        "Objective: {} ({}/{})",
        q.objective_label,
        state.unbound_progress.min(q.target),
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
        state.unbound_dialogue = false;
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
    match state.unbound_phase {
        QuestPhase::Available => {
            if state.accept_unbound().is_some() {
                if let Some(epi) = rewards.epi.as_mut() {
                    set_pulse(epi, quest_accepted_line(q.title), now + QUEST_PULSE_SECS);
                }
                play_find(cmd, rewards.assets.as_deref(), rewards.mute.as_deref());
            }
        }
        QuestPhase::ReadyToTurnIn => {
            let finds = rewards.finds.as_deref();
            let plus = rewards.plus.as_deref();
            let outcome = state.turn_in_unbound(
                rewards.crafted.as_deref_mut(),
                finds,
                plus,
                rewards.skills.as_deref_mut(),
            );
            match outcome {
                UnboundTurnIn::Completed { leveled } => {
                    if let Some(epi) = rewards.epi.as_mut() {
                        set_pulse(epi, quest_complete_line(q.title), now + QUEST_PULSE_SECS);
                    }
                    play_find(cmd, rewards.assets.as_deref(), rewards.mute.as_deref());
                    if let Some((skill_idx, lvl)) = leveled {
                        push_level_up(cmd, skill_idx, lvl);
                    }
                }
                UnboundTurnIn::InventoryFull => {
                    if let Some(epi) = rewards.epi.as_mut() {
                        set_pulse(epi, INVENTORY_FULL.to_string(), now + QUEST_PULSE_SECS);
                    }
                }
                UnboundTurnIn::NotReady => {}
            }
        }
        QuestPhase::Active | QuestPhase::AllCompleted => {}
    }
    state.dialogue_open = false;
    state.unbound_dialogue = false;
    *just_opened = false;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::skill_xp::SkillXp;
    use crate::starting_quests::StartingQuestsPlugin;
    use crate::unbound_camp::UnboundCampPlugin;
    use crate::hunt_skin::Materials;

    fn ubq_app(place: PlaceId) -> App {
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
            .init_resource::<CraftedGear>()
            .init_resource::<FoundFinds>()
            .init_resource::<LootPlusState>()
            .init_resource::<crate::map_minimap::MapState>()
            .add_plugins(UnboundCampPlugin)
            .add_plugins(StartingQuestsPlugin)
            .add_plugins(QuestUnboundPlugin);
        crate::test_env::single_thread(&mut app);
        for _ in 0..3 {
            app.update();
        }
        app
    }

    fn ubq_press(app: &mut App, x: f32, z: f32) {
        app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(x, 0.9, z);
        app.world_mut().resource_mut::<PlayerInput>().interact = false;
        app.update();
        app.world_mut().resource_mut::<PlayerInput>().interact = true;
        app.update();
        app.world_mut().resource_mut::<PlayerInput>().interact = false;
        app.update();
    }

    fn ubq_key(app: &mut App, key: KeyCode) {
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(key);
        app.update();
        {
            let mut k = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            k.release(key);
            k.clear();
        }
        app.update();
    }

    fn ubq_talk_keeper(app: &mut App) {
        ubq_press(app, KEEPER_SPOT[0] + 1.5, KEEPER_SPOT[1]);
    }

    fn count<T: Component>(app: &mut App) -> usize {
        app.world_mut().query_filtered::<Entity, With<T>>().iter(app.world()).count()
    }

    fn descendants(world: &World, root: Entity) -> Vec<Entity> {
        let mut out = Vec::new();
        let mut stack = vec![root];
        while let Some(e) = stack.pop() {
            out.push(e);
            if let Some(children) = world.get::<Children>(e) {
                stack.extend(children.iter());
            }
        }
        out
    }

    #[test]
    fn ubq1_caches_and_marker_spawn_only_in_depths_and_clean_up() {
        let mut app = ubq_app(PlaceId::Depths);
        assert_eq!(count::<UnboundSalvageCache>(&mut app), 3);
        assert_eq!(count::<UnboundQuestMarkerRoot>(&mut app), 1, "quest marker on the Camp Keeper");
        for place in [PlaceId::Sanctuary, PlaceId::Heartwood, PlaceId::TheWell, PlaceId::Taun, PlaceId::BroodSpire, PlaceId::StalactiteCity] {
            let mut other = ubq_app(place);
            assert_eq!(count::<UnboundSalvageCache>(&mut other), 0, "{place:?} gets no salvage caches");
            assert_eq!(count::<UnboundQuestMarkerRoot>(&mut other), 0, "{place:?} gets no Unbound quest marker");
        }
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Sanctuary;
        app.update();
        app.update();
        assert_eq!(count::<UnboundSalvageCache>(&mut app), 0, "caches despawn on leaving Depths");
    }

    #[test]
    fn ubq1_offer_progress_turn_in_reward_and_no_double_claim() {
        let mut app = ubq_app(PlaceId::Depths);
        // E at the Camp Keeper opens the Unbound quest card, not the plain card.
        ubq_talk_keeper(&mut app);
        let st = app.world().resource::<StartingQuestState>();
        assert!(st.dialogue_open && st.unbound_dialogue, "E at the Camp Keeper opens the Unbound quest card");
        assert!(!app.world().resource::<CampKeeperState>().open, "plain Camp Keeper card stays shut while the quest is open");
        assert_eq!(st.unbound_phase, QuestPhase::Available);
        // Caches do not count before the quest is accepted.
        ubq_key(&mut app, KeyCode::Escape);
        assert!(!app.world().resource::<StartingQuestState>().dialogue_open);
        ubq_press(&mut app, CACHE_SPOTS[0][0], CACHE_SPOTS[0][1] + 1.0);
        assert_eq!(app.world().resource::<StartingQuestState>().unbound_progress, 0, "no progress before accept");

        ubq_talk_keeper(&mut app);
        ubq_key(&mut app, KeyCode::KeyE);
        let st = app.world().resource::<StartingQuestState>();
        assert_eq!(st.unbound_phase, QuestPhase::Active);
        assert!(!st.dialogue_open);
        assert_eq!(st.unbound_hud_tracker_line().as_deref(), Some("Recover Depths salvage caches (0/3)"));
        assert_eq!(st.hud_tracker_line(PlaceId::Depths).as_deref(), Some("Recover Depths salvage caches (0/3)"));

        for (i, [x, z]) in CACHE_SPOTS.iter().enumerate() {
            ubq_press(&mut app, *x, z + 1.0);
            assert_eq!(app.world().resource::<StartingQuestState>().unbound_progress, i as u32 + 1, "cache {i}");
            ubq_press(&mut app, *x, z + 1.0);
            assert_eq!(app.world().resource::<StartingQuestState>().unbound_progress, i as u32 + 1, "cache {i} counts once");
        }
        let st = app.world().resource::<StartingQuestState>();
        assert_eq!(st.unbound_phase, QuestPhase::ReadyToTurnIn);
        assert_eq!(st.hud_tracker_line(PlaceId::Depths).as_deref(), Some("Return to Camp Keeper (?)"));

        let smith = app.world().resource::<SkillXp>().xp[SMITHING];
        ubq_talk_keeper(&mut app);
        assert!(app.world().resource::<StartingQuestState>().dialogue_open && app.world().resource::<StartingQuestState>().unbound_dialogue);
        ubq_key(&mut app, KeyCode::KeyE);
        let st = app.world().resource::<StartingQuestState>();
        assert_eq!(st.unbound_phase, QuestPhase::AllCompleted);
        assert_eq!(app.world().resource::<CraftedGear>().count(REWARD_ITEM), 1, "reward blade is in unified Inventory gear");
        assert!(app.world().resource::<SkillXp>().xp[SMITHING] >= smith + 40);
        assert_eq!(app.world().resource::<FirstHarvestEpiphany>().pulse_line, "Quest complete: Unbound Salvage");

        // Cannot double-claim: talking again opens the plain card with the acknowledgement line.
        let smith_after = app.world().resource::<SkillXp>().xp[SMITHING];
        ubq_talk_keeper(&mut app);
        assert!(!app.world().resource::<StartingQuestState>().dialogue_open, "completed quest does not reopen the quest card");
        assert!(app.world().resource::<CampKeeperState>().open, "plain Camp Keeper card opens after completion");
        ubq_talk_keeper(&mut app);
        assert_eq!(app.world().resource::<CraftedGear>().count(REWARD_ITEM), 1, "no second blade");
        assert_eq!(app.world().resource::<SkillXp>().xp[SMITHING], smith_after, "no second XP");
        let mut st = app.world_mut().resource_mut::<StartingQuestState>();
        assert_eq!(st.turn_in_unbound(None, None, None, None), UnboundTurnIn::NotReady);
    }

    #[test]
    fn ubq1_inventory_full_keeps_reward_and_quest_ready() {
        let mut st = StartingQuestState::default();
        assert!(st.accept_unbound().is_some());
        for i in 0..3 {
            assert!(st.recover_unbound_cache(true, i));
        }
        assert_eq!(st.unbound_phase, QuestPhase::ReadyToTurnIn);
        // Fill every Inventory gear icon slot with held gear.
        let mut finds = FoundFinds::default();
        for f in shared::temper::NAMED_FINDS.iter().take(GEAR_ICON_SLOTS) {
            finds.names.push(f.name);
        }
        let mut gear = CraftedGear::default();
        let mut skills = SkillXp::default();
        let smith = skills.xp[SMITHING];
        assert!(gear_inventory_full(Some(&finds), Some(&gear), None));
        assert_eq!(
            st.turn_in_unbound(Some(&mut gear), Some(&finds), None, Some(&mut skills)),
            UnboundTurnIn::InventoryFull
        );
        assert_eq!(st.unbound_phase, QuestPhase::ReadyToTurnIn, "quest stays ready to turn in");
        assert_eq!(gear.count(REWARD_ITEM), 0);
        assert_eq!(skills.xp[SMITHING], smith, "no XP paid while the reward cannot be stored");
        assert_eq!(
            st.turn_in_unbound(None, Some(&finds), None, Some(&mut skills)),
            UnboundTurnIn::InventoryFull,
            "missing gear store never completes the quest"
        );
        assert_eq!(st.unbound_phase, QuestPhase::ReadyToTurnIn);
        // Make room: the same turn-in now grants the blade and completes.
        finds.names.pop();
        assert!(!gear_inventory_full(Some(&finds), Some(&gear), None));
        assert!(matches!(
            st.turn_in_unbound(Some(&mut gear), Some(&finds), None, Some(&mut skills)),
            UnboundTurnIn::Completed { .. }
        ));
        assert_eq!(st.unbound_phase, QuestPhase::AllCompleted);
        assert_eq!(gear.count(REWARD_ITEM), 1);
        assert!(skills.xp[SMITHING] >= smith + 40);
        assert_eq!(INVENTORY_FULL, "Inventory full");
        // The icon slot count matches item_link.rs.
        assert!(include_str!("item_link.rs").contains(&format!("const ICON_SLOTS: usize = {GEAR_ICON_SLOTS};")));
    }

    #[test]
    fn ubq1_reward_is_temper_forge_salvage_eligible_with_non_brown_quality() {
        let mut gear = CraftedGear::default();
        gear.add(crate::forge::FORGED_BLADE);
        gear.add(REWARD_ITEM);
        assert!(gear.distinct_names().contains(&REWARD_ITEM), "listed in Inventory GEAR");
        assert!(gear.equip(REWARD_ITEM), "can be equipped like other crafted gear");
        // Temper +N / Combine: equipped crafted gear below +9 with a plus drop can combine.
        let mut plus = LootPlusState::default();
        assert!(plus.add_drop(1));
        assert!(crate::loot_plus::can_combine(None, Some(&gear), Some(&plus)), "Temper +N combine eligible");
        let (name, lvl) = crate::loot_plus::combine_equipped(None, Some(&gear), &mut plus).expect("combine");
        assert_eq!((name.as_str(), lvl), (REWARD_ITEM, 1));
        // Salvage from Inventory.
        assert!(crate::salvage::can_salvage(Some(&gear), Some(&plus), None), "salvage eligible");
        // Salvage picks surplus gear first; once the Forged Blade is gone the reward itself is the target.
        let mut only_reward = gear.clone();
        assert!(only_reward.remove_one(crate::forge::FORGED_BLADE));
        let target = crate::salvage::next_salvage_target(Some(&only_reward), Some(&plus), None).expect("salvage target");
        assert!(matches!(&target, crate::salvage::SalvageTarget::Crafted { name, .. } if name == REWARD_ITEM), "{target:?}");
        assert!(crate::salvage::target_still_owned(&target, Some(&only_reward), Some(&plus), None));
        // Quality colour and icon border/glow: crafted Rare, same as Forged Blade.
        let links = crate::item_link::held_link_items(None, Some(&gear), Some(&plus));
        let link = links.iter().find(|l| l.name.starts_with(REWARD_ITEM)).expect("reward has an Inventory icon");
        assert_eq!(link.quality, crate::item_link::ItemQuality::Rare);
        assert_eq!(link.link_text(), "[Unbound Salvage Blade +1]");
        let q = link.quality;
        assert!(q.border_px() > 0.0 && q.glow_blur_px() > 0.0);
        let c = q.color().to_srgba();
        assert!(!crate::climate_plane::is_brown_beige_family(q.color()), "quality colour {:?}", (c.red, c.green, c.blue));
        for rgb in PALETTE {
            assert!(!crate::climate_plane::is_brown_beige_family(Color::srgb(rgb[0], rgb[1], rgb[2])), "{rgb:?}");
        }
        // Saved with crafted gear.
        let saved = CraftedGear::from_save(Some(gear.items.clone()), gear.equipped.clone());
        assert_eq!(saved.count(REWARD_ITEM), 1);
    }

    #[test]
    fn ubq1_progress_persists_across_reload_and_older_saves_load_fresh() {
        let mut st = StartingQuestState::default();
        assert!(st.accept_unbound().is_some());
        assert!(!st.recover_unbound_cache(false, 0), "outside Depths never counts");
        assert!(st.recover_unbound_cache(true, 1));
        let (phase, progress, mask) = st.unbound_to_save();
        let mut again = StartingQuestState::default();
        again.restore_unbound(phase, progress, mask);
        assert_eq!(again.unbound_phase, QuestPhase::Active);
        assert_eq!(again.unbound_progress, 1);
        assert!(!again.recover_unbound_cache(true, 1), "saved cache stays counted once");
        assert!(again.recover_unbound_cache(true, 0));
        assert!(again.recover_unbound_cache(true, 2));
        assert_eq!(again.unbound_phase, QuestPhase::ReadyToTurnIn);
        let (phase, progress, mask) = again.unbound_to_save();
        let mut ready = StartingQuestState::default();
        ready.restore_unbound(phase, progress, mask);
        assert_eq!(ready.unbound_phase, QuestPhase::ReadyToTurnIn);
        let mut gear = CraftedGear::default();
        assert!(matches!(ready.turn_in_unbound(Some(&mut gear), None, None, None), UnboundTurnIn::Completed { .. }));
        let (phase, progress, mask) = ready.unbound_to_save();
        let mut done = StartingQuestState::default();
        done.restore_unbound(phase, progress, mask);
        assert_eq!(done.unbound_phase, QuestPhase::AllCompleted, "completion persists, so no second claim");
        assert!(done.accept_unbound().is_none());
        let mut fresh = StartingQuestState::default();
        fresh.restore_unbound(None, None, None);
        assert_eq!(fresh.unbound_phase, QuestPhase::Available, "older saves load fresh");
        let mut bad = StartingQuestState::default();
        bad.restore_unbound(Some(1), Some(3), Some(0b1000_0001));
        assert_eq!(bad.unbound_progress, 1, "damaged save recounts from the mask");
        let mut bad_phase = StartingQuestState::default();
        bad_phase.restore_unbound(Some(200), Some(99), Some(255));
        assert_eq!(bad_phase.unbound_phase, QuestPhase::Available);
        assert_eq!(bad_phase.unbound_mask, 0);
    }

    #[test]
    fn ubq1_other_chains_stay_intact() {
        let st = StartingQuestState::default();
        assert_eq!(st.hud_tracker_line(PlaceId::Sanctuary).as_deref(), Some("Talk to Warden Vance (!)"));
        assert_eq!(st.hud_tracker_line(PlaceId::Heartwood).as_deref(), Some("Talk to Frame Steward (!)"));
        assert_eq!(st.hud_tracker_line(PlaceId::Depths).as_deref(), Some("Talk to Dominion Commander (!)"), "Iron Muster keeps the Depths tracker until done");
        assert_eq!(st.hud_tracker_line(PlaceId::StalactiteCity).as_deref(), Some("Talk to Frame Steward (!)"));
    }

    #[test]
    fn ubq1_journal_follows_progress_and_marks_done() {
        let mut st = StartingQuestState::default();
        let offer = st.unbound_journal_entry(PlaceId::Depths).unwrap();
        assert!(offer.starts_with("- Unbound Salvage\n"), "{offer}");
        assert_eq!(st.unbound_journal_entry(PlaceId::Sanctuary), None);
        assert!(st.accept_unbound().is_some());
        assert!(st.recover_unbound_cache(true, 0));
        let e = st.unbound_journal_entry(PlaceId::Sanctuary).unwrap();
        assert!(e.contains("Recover Depths salvage caches: 1/3"), "{e}");
        assert!(e.contains("Gives: +40 Smithing XP, Unbound Salvage Blade"), "{e}");
    }

    #[test]
    fn ubq1_now_card_tracker_is_short_ascii_and_uses_real_newline() {
        let mut st = StartingQuestState::default();
        let mut lines = vec![st.unbound_hud_tracker_line().unwrap()];
        assert!(st.accept_unbound().is_some());
        assert!(st.recover_unbound_cache(true, 0));
        lines.push(st.unbound_hud_tracker_line().unwrap());
        st.recover_unbound_cache(true, 1);
        st.recover_unbound_cache(true, 2);
        lines.push(st.unbound_hud_tracker_line().unwrap());
        for l in &lines {
            assert!(l.is_ascii() && !l.contains("\\n") && !l.contains('\n'), "{l}");
            assert!(l.chars().count() <= crate::abundance_journey_echo::CARD_LINE_MAX, "{l}");
        }
        let now = include_str!("climate_visible.rs");
        let start = now.find("} else if let Some(q) = unbound_quest_line {").expect("Unbound Now branch");
        let branch = &now[start..start + 120];
        assert!(branch.contains("format!(\"{line}\\n{q}\")"), "{branch}");
        assert!(!branch.contains("format!(\"{line}\\\\n{q}\")"), "literal backslash-n in the Unbound Now card: {branch}");
        let card = format!("Depths - Walk to a glow\n{}", lines[1]);
        assert!(!card.contains("\\n"));
        assert_eq!(card.lines().count(), 2);
    }

    #[test]
    fn ubq1_copy_is_ascii_canon_and_uses_no_held_names() {
        let q = unbound_quest();
        let z = unbound_zone();
        let copy: Vec<&str> = vec![
            q.title, q.lore, q.turn_in_lore, q.objective_label, q.reward.summary,
            z.zone_name, z.homeland_banner, z.giver_name, z.giver_title, REWARD_ITEM, KEEPER_DONE_LINE, CACHE_NAME,
        ];
        for s in &copy {
            assert!(s.is_ascii(), "non-ASCII copy: {s}");
            assert!(!s.contains('\n'), "{s}");
            for held in ["Salvage Compact", "Rustgate", "Broken-Blade", "Bladehold", "Severed Signal", "Quiet Hand"] {
                assert!(!s.contains(held), "held working name {held} in {s}");
            }
        }
        assert!(q.lore.contains("Vrendak the Unbound") && q.lore.contains("Abyssal Depths"));
        assert_eq!(z.giver_name, "Camp Keeper");
        let prod = include_str!("quest_unbound.rs").split("#[cfg(test)]").next().unwrap();
        assert!(prod.is_ascii(), "non-ASCII in added code");
        assert!(!prod.contains("#[allow("), "no new allow");
        for held in ["Salvage Compact", "Rustgate", "Broken-Blade", "Bladehold", "Severed Signal", "Quiet Hand"] {
            assert!(!prod.contains(held), "held working name {held}");
        }
    }

    #[test]
    fn ubq1_caches_survive_hunt_cleanup_and_keep_their_materials_non_brown() {
        let mut app = ubq_app(PlaceId::Depths);
        app.init_resource::<crate::combat_core::CombatState>()
            .init_resource::<crate::droid::DroidState>()
            .init_resource::<crate::mercy_harvest_nodes::NearbyMercyNode>();
        app.add_plugins(crate::hunt_skin::HuntSkinPlugin);
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f32(0.5)));
        app.update();
        let before: Vec<Entity> = app.world_mut().query_filtered::<Entity, With<UnboundSalvageCache>>().iter(app.world()).collect();
        assert_eq!(before.len(), 3);
        app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(CACHE_SPOTS[0][0], 0.9, CACHE_SPOTS[0][1]);
        for _ in 0..20 {
            app.update();
        }
        let after: Vec<Entity> = app.world_mut().query_filtered::<Entity, With<UnboundSalvageCache>>().iter(app.world()).collect();
        assert_eq!(after.len(), 3);
        for e in &before {
            assert!(after.contains(e), "hunt cleanup must neither remove nor respawn a salvage cache");
        }
        let world = app.world();
        let mats = world.resource::<Assets<StandardMaterial>>();
        for &e in &after {
            assert_eq!(world.get::<Transform>(e).unwrap().scale, Vec3::ONE);
            for child in descendants(world, e) {
                if let Some(m) = world.get::<MeshMaterial3d<StandardMaterial>>(child) {
                    let mat = mats.get(&m.0).expect("cache material");
                    let linear = mat.base_color.to_linear();
                    for shade in [0.55_f32, 0.72, 0.88, 1.0] {
                        let c = Color::linear_rgb(linear.red * shade, linear.green * shade, linear.blue * shade);
                        assert!(!crate::climate_plane::is_brown_beige_family(c), "cache colour {:?}", c.to_srgba());
                    }
                }
            }
        }
    }

    #[test]
    fn ubq1_caches_clear_of_camp_spawn_commander_lantern_and_veins_and_rest_on_ground() {
        let rail = crate::terrain::PLAY_HALF - 1.0;
        let camp = Vec2::from_array(crate::unbound_camp::CAMP_CENTER);
        let foot = Vec2::from_array(crate::unbound_camp::CAMP_HALF).length();
        for (i, [x, z]) in CACHE_SPOTS.iter().enumerate() {
            let at = Vec2::new(*x, *z);
            assert!(x.abs() + 0.7 < rail && z.abs() + 0.7 < rail, "cache {i} inside the rail");
            assert!(at.distance(camp) > foot + CACHE_REACH + 1.0, "cache {i} clear of the Unbound Camp");
            for (name, p) in [
                ("spawn", Vec2::new(0.0, 1.1)),
                ("Peace node", Vec2::ZERO),
                ("Dominion Commander", Vec2::from_array(crate::starting_quests::DEPTHS_QUEST_GIVER_SPOT)),
                ("Deep Lantern", Vec2::new(0.0, -7.4)),
            ] {
                assert!(at.distance(p) > CACHE_REACH + 3.0, "cache {i} too close to {name}");
            }
            for v in crate::depths_landing::VEIN_SPOTS {
                assert!(at.distance(Vec2::from_array(v)) > CACHE_REACH + crate::depths_landing::VEIN_USE_RADIUS + 1.0, "cache {i} vein");
            }
            assert!(at.distance(Vec2::from_array(KEEPER_SPOT)) > TALK_REACH + CACHE_REACH, "cache {i} keeper reach");
        }
        for (a, sa) in CACHE_SPOTS.iter().enumerate() {
            for sb in CACHE_SPOTS.iter().skip(a + 1) {
                assert!(Vec2::from_array(*sa).distance(Vec2::from_array(*sb)) > 2.0 * CACHE_REACH);
            }
        }
        // Every cache part rests on the ground or on the part below: nothing floats or sinks.
        let mut app = ubq_app(PlaceId::Depths);
        let world = app.world_mut();
        let roots: Vec<(Entity, usize)> = world
            .query::<(Entity, &UnboundSalvageCache)>()
            .iter(world)
            .map(|(e, c)| (e, c.index))
            .collect();
        assert_eq!(roots.len(), 3);
        let meshes = world.resource::<Assets<Mesh>>();
        for (root, idx) in roots {
            let root_tf = *world.get::<Transform>(root).unwrap();
            assert_eq!(root_tf.translation.y, 0.0);
            let mut lows = Vec::new();
            for e in descendants(world, root).into_iter().skip(1) {
                let Some(m) = world.get::<Mesh3d>(e) else { continue };
                let name = world.get::<Name>(e).map(|n| n.as_str().to_string()).unwrap_or_default();
                let tf = *world.get::<Transform>(e).unwrap();
                let mesh = meshes.get(&m.0).expect("mesh");
                let Some(bevy::mesh::VertexAttributeValues::Float32x3(pos)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else { panic!("positions") };
                let (mut lo, mut hi) = (f32::INFINITY, f32::NEG_INFINITY);
                for p in pos {
                    let w = root_tf.transform_point(tf.transform_point(Vec3::from_array(*p)));
                    lo = lo.min(w.y);
                    hi = hi.max(w.y);
                }
                lows.push((name, lo, hi));
            }
            assert_eq!(lows.len(), 4, "cache {idx} parts");
            let base = lows.iter().find(|p| p.0 == "UnboundSalvageCacheBase").unwrap();
            assert!(base.1.abs() < 1e-4, "cache {idx} base rests on the ground: {}", base.1);
            for (name, lo, _) in &lows {
                assert!(*lo >= -1e-4, "{name} sinks below the ground: {lo}");
            }
            // All eight corners of the rectangular crate body: four on the ground, four under the lid.
            for sx in [-1.0_f32, 1.0] {
                for sy in [0.0_f32, 1.0] {
                    for sz in [-1.0_f32, 1.0] {
                        let corner = root_tf.transform_point(Vec3::new(sx * CACHE_W * 0.5, sy * CACHE_BASE_H, sz * CACHE_D * 0.5));
                        let found = descendants(world, root).into_iter().any(|e| {
                            let is_base = world.get::<Name>(e).is_some_and(|n| n.as_str() == "UnboundSalvageCacheBase");
                            let (Some(m), Some(tf)) = (world.get::<Mesh3d>(e), world.get::<Transform>(e)) else { return false };
                            is_base && world.resource::<Assets<Mesh>>().get(&m.0).is_some_and(|mesh| {
                                matches!(mesh.attribute(Mesh::ATTRIBUTE_POSITION), Some(bevy::mesh::VertexAttributeValues::Float32x3(pos))
                                    if pos.iter().any(|p| root_tf.transform_point(tf.transform_point(Vec3::from_array(*p))).distance(corner) < 1e-4))
                            })
                        });
                        assert!(found, "cache {idx} crate corner {corner:?}");
                        if sy == 0.0 {
                            assert!(corner.y.abs() < 1e-4, "cache {idx} bottom corner on the ground");
                        }
                    }
                }
            }
            let lid = lows.iter().find(|p| p.0 == "UnboundSalvageCacheLid").unwrap();
            assert!((lid.1 - base.2).abs() < 1e-4, "lid sits flush on the base: {} vs {}", lid.1, base.2);
            let band = lows.iter().find(|p| p.0 == "UnboundSalvageCacheBand").unwrap();
            assert!(band.1 >= base.1 - 1e-4 && band.2 <= base.2 + 1e-4, "band sits on the base");
            let gem = lows.iter().find(|p| p.0 == "UnboundSalvageCacheGem").unwrap();
            assert!((gem.1 - lid.2).abs() < 1e-4, "gem sits flush on the lid: {} vs {}", gem.1, lid.2);
        }
    }

    /// INTENT-SEAM-1 pre/post golden reference for legacy Unbound reward turn-in.
    fn legacy_turn_in_unbound(
        st: &mut StartingQuestState,
        crafted: Option<&mut CraftedGear>,
        finds: Option<&FoundFinds>,
        plus: Option<&LootPlusState>,
        skills: Option<&mut crate::skill_xp::SkillXp>,
    ) -> UnboundTurnIn {
        if st.unbound_phase != QuestPhase::ReadyToTurnIn {
            return UnboundTurnIn::NotReady;
        }
        let Some(gear) = crafted else {
            return UnboundTurnIn::InventoryFull;
        };
        let already_owned = gear.count(REWARD_ITEM) > 0;
        if !already_owned && gear_inventory_full(finds, Some(gear), plus) {
            return UnboundTurnIn::InventoryFull;
        }
        if !already_owned {
            gear.add(REWARD_ITEM);
        }
        let q = unbound_quest();
        let reward = q.reward;
        let leveled = skills
            .and_then(|s| s.gain(reward.skill_index, reward.skill_xp))
            .map(|lvl| (reward.skill_index, lvl));
        st.unbound_phase = QuestPhase::AllCompleted;
        st.unbound_progress = q.target;
        st.unbound_mask = ALL_CACHES;
        UnboundTurnIn::Completed { leveled }
    }

    #[test]
    fn intent_seam_1_golden_turn_in_unbound_matches_legacy_and_is_idempotent() {
        for (phase, has_gear, fill_slots, already_owned, start_smithing_xp) in [
            (QuestPhase::Available, true, false, false, 0),
            (QuestPhase::Active, true, false, false, 0),
            (QuestPhase::AllCompleted, true, false, false, 0),
            (QuestPhase::ReadyToTurnIn, false, false, false, 0),
            (QuestPhase::ReadyToTurnIn, true, true, false, 0),
            (QuestPhase::ReadyToTurnIn, true, true, true, 0),
            (QuestPhase::ReadyToTurnIn, true, false, false, 0),
            (QuestPhase::ReadyToTurnIn, true, false, false, 70),
        ] {
            let mut old_st = StartingQuestState::default();
            let mut new_st = StartingQuestState::default();
            old_st.unbound_phase = phase;
            new_st.unbound_phase = phase;
            if matches!(phase, QuestPhase::ReadyToTurnIn | QuestPhase::AllCompleted) {
                old_st.unbound_progress = 3;
                new_st.unbound_progress = 3;
                old_st.unbound_mask = ALL_CACHES;
                new_st.unbound_mask = ALL_CACHES;
            }
            let mut finds = FoundFinds::default();
            if fill_slots {
                const FILL_NAMES: [&str; GEAR_ICON_SLOTS] = [
                    "Find 0", "Find 1", "Find 2", "Find 3", "Find 4", "Find 5",
                ];
                for name in FILL_NAMES {
                    finds.names.push(name);
                }
            }
            let mut old_gear = CraftedGear::default();
            let mut new_gear = CraftedGear::default();
            if already_owned {
                old_gear.add(REWARD_ITEM);
                new_gear.add(REWARD_ITEM);
            }
            let mut old_skills = crate::skill_xp::SkillXp::default();
            let mut new_skills = crate::skill_xp::SkillXp::default();
            old_skills.xp[SMITHING] = start_smithing_xp;
            new_skills.xp[SMITHING] = start_smithing_xp;

            let old_out = legacy_turn_in_unbound(
                &mut old_st,
                has_gear.then_some(&mut old_gear),
                Some(&finds),
                None,
                Some(&mut old_skills),
            );
            let new_out = new_st.turn_in_unbound(
                has_gear.then_some(&mut new_gear),
                Some(&finds),
                None,
                Some(&mut new_skills),
            );

            assert_eq!(new_out, old_out);
            assert_eq!(new_st.unbound_phase, old_st.unbound_phase);
            assert_eq!(new_st.unbound_progress, old_st.unbound_progress);
            assert_eq!(new_st.unbound_mask, old_st.unbound_mask);
            assert_eq!(new_gear.items, old_gear.items);
            assert_eq!(new_skills.xp, old_skills.xp);

            // Second claim must always be a no-op (idempotent).
            if matches!(new_out, UnboundTurnIn::Completed { .. }) {
                let xp_after = new_skills.xp[SMITHING];
                let items_after = new_gear.items.clone();
                assert_eq!(
                    new_st.turn_in_unbound(
                        Some(&mut new_gear),
                        Some(&finds),
                        None,
                        Some(&mut new_skills)
                    ),
                    UnboundTurnIn::NotReady
                );
                assert_eq!(new_skills.xp[SMITHING], xp_after);
                assert_eq!(new_gear.items, items_after);
            }
        }
    }
}
