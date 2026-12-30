/*!
 * Local Session Persist — v22.10.0
 *
 * Pool, climate, web, companion trust → data/powrush_local_session.json
 * Contact: info@Rathor.ai | Yoi ⚡
 */

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

use crate::companion_bond::CompanionBond;
use crate::difficulty::AreaDifficulty;
use crate::first_harvest_epiphany::FirstHarvestEpiphany;
use crate::harvest_feel::SoftRbePool;
use crate::human_inventory::HumanInventory;
use crate::living_ecology::PersistentWeb;
use crate::living_practice_loop::SoftPlayerRealm;
use crate::skill_xp::SkillXp;
#[cfg(test)] use crate::skill_xp::skills_on_load;
use crate::skill_xp::{skills_with_combat_on_load, COMBAT};
use crate::run_ledger::RunLedger;
use shared::save_schema::{self, LoadOrigin, SaveEnvelope, SaveLoadError, SaveWriteError};
use shared::sim_tick::{SimClock, SimRngBank};

const PERSIST_PATH: &str = "data/powrush_local_session.json";
const SESSION_SAVE_KIND: &str = "local_session";

fn default_session_schema() -> String {
    "powrush_local_session_v1".into()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SessionBlob {
    #[serde(default = "default_session_schema")]
    schema: String,
    vitality: f32,
    harmony: f32,
    joy: f32,
    harvests: u32,
    tends: u32,
    realm: Option<u8>,
    first_harvest_lived: bool,
    whisper_lived: bool,
    #[serde(default)]
    thread_strength: f32,
    #[serde(default)]
    companion_trust: f32,
    /// SKILL-XP-1. `None` = absent (old save), which seeds once on load.
    #[serde(default)]
    skills: Option<[u32; 4]>,
    /// COMBAT-CORE-1. `None` = absent (v1 save), which loads as 0.
    #[serde(default)]
    combat_xp: Option<u32>,
    /// COMBAT-XP-PACE-1. UTC day key of `combat_day_hits`; `None` (v1 save) loads as 0.
    #[serde(default)]
    combat_day: Option<u32>,
    /// COMBAT-XP-PACE-1. Paying combat hits that day; `None` (v1 save) loads as 0.
    #[serde(default)]
    combat_day_hits: Option<u32>,
    /// DIFFICULTY-TIERS-1. Default tier, per-area overrides and clears; `None` loads as Sheltered, no clears.
    #[serde(default)] difficulty: Option<u8>,
    #[serde(default)] area_difficulty: Option<[u8; 3]>,
    #[serde(default)] area_clears: Option<[u8; 3]>,
    /// RUN-LEDGER-1. Best clear rows per area and tier; any bad value loads as no ledger.
    #[serde(default, deserialize_with = "crate::run_ledger::lenient")] run_best: Option<crate::run_ledger::RunBestSave>,
    /// LEVEL-3-GOAL-1. Keys 2 and 3 kept open below Level 3 (grandfather rule); None, a save from before the card, keeps them.
    #[serde(default)] kit_keys_kept: Option<bool>,
    /// HUNT-SKIN-1. The satchel's Hide and Scrap, and Skinning XP; `None` (an older save) loads as 0.
    #[serde(default)] hide: Option<u32>,
    #[serde(default)] scrap: Option<u32>,
    #[serde(default)] skinning_xp: Option<u32>,
    /// ORE-VEIN-1. The Inventory's Ore and Mining XP; `None` (an older save) loads as 0.
    #[serde(default)] ore: Option<u32>,
    #[serde(default)] mining_xp: Option<u32>,
    /// FORGE-1. Smithing XP and crafted gear; `None` (an older save) loads as 0 / empty.
    #[serde(default)] smithing_xp: Option<u32>,
    #[serde(default)] crafted_gear: Option<Vec<String>>,
    #[serde(default)] equipped_crafted: Option<String>,
    /// LOOT-PLUS-1. +1/+2 drops and per-item Temper +N levels; `None` (an older save) loads as 0 / empty.
    #[serde(default)] plus1_drops: Option<u32>,
    #[serde(default)] plus2_drops: Option<u32>,
    #[serde(default)] gear_temper: Option<std::collections::BTreeMap<String, u8>>,
    /// SALVAGE-1. Salvaged Bandage supplies; `None` (an older save) loads as 0.
    #[serde(default)] bandages: Option<u32>,
    /// POWER-CELL-1. Power Cells held in Inventory; `None` (an older save) loads as 0.
    #[serde(default)] cells: Option<u32>,
    /// POWER-CELL-1 (retired). Legacy Heartwood Threshold Sentry kill counter; kept readable for old saves.
    #[serde(default)] threshold_sentry_kills: u32,
    /// POWER-CELL-2. Ever-rising eligible-kill ordinal for counter-hash Power Cell rolls.
    #[serde(default)] power_cell_roll_ordinal: Option<u64>,
    /// POWER-CELL-2. Hidden dry eligible-kill counter since last Power Cell drop (pity at 8).
    #[serde(default)] power_cell_dry_kills: Option<u32>,
    /// CELL-RACK-1. Power Cell Rack unlocked by a saved Threshold Sentry Vault full clear; `None` loads locked.
    #[serde(default)] cell_rack_unlocked: Option<bool>,
    /// CELL-RACK-1. Cells left in the Power Cell Rack; `None` loads 0.
    #[serde(default)] cell_rack_cells: Option<u32>,
    /// CELL-RACK-1. The current saved weekly clear has been credited with its one refill.
    #[serde(default)] cell_rack_refill_credited: Option<bool>,
    /// SANCTUARY-GUIDE-SYNC-1. Sanctuary questline progress and Mining Droid ownership; `None` loads fresh.
    #[serde(default)] sanctuary_quest_index: Option<usize>,
    #[serde(default)] sanctuary_quest_phase: Option<u8>,
    #[serde(default)] sanctuary_quest_progress: Option<u32>,
    #[serde(default)] sanctuary_quest_completed: Option<Vec<String>>,
    #[serde(default)] sanctuary_quest_mined: Option<bool>,
    #[serde(default)] sanctuary_quest_forged: Option<bool>,
    #[serde(default)] worker_droid_owned: Option<bool>,
    /// SANCTUARY-GUIDE-SYNC-1 r2. Pre-accept quest baselines; None (an older save) falls back safely.
    #[serde(default)] sanctuary_quest_tends_at_accept: Option<u32>,
    #[serde(default)] sanctuary_quest_ore_at_accept: Option<u32>,
    #[serde(default)] sanctuary_quest_mining_xp_at_accept: Option<u32>,
    #[serde(default)] sanctuary_quest_crafted_at_accept: Option<usize>,
    #[serde(default)] sanctuary_quest_smithing_xp_at_accept: Option<u32>,
    #[serde(default)] sanctuary_quest_predator_down_at_accept: Option<bool>,
    #[serde(default)] sanctuary_quest_sentry_down_at_accept: Option<bool>,
    /// QUEST-HEARTWOOD-1. Heartwood Calibration progress; None (an older save) loads fresh.
    #[serde(default)] heartwood_quest_phase: Option<u8>,
    #[serde(default)] heartwood_quest_progress: Option<u32>,
    #[serde(default)] heartwood_quest_tends_at_accept: Option<u32>,
    #[serde(default)] heartwood_quest_wards_at_accept: Option<u32>,
    /// QUEST-DEPTHS-1. Iron Muster progress; None (an older save) loads fresh.
    #[serde(default)] depths_quest_phase: Option<u8>,
    #[serde(default)] depths_quest_progress: Option<u32>,
    #[serde(default)] depths_quest_tends_at_accept: Option<u32>,
    #[serde(default)] depths_quest_wards_at_accept: Option<u32>,
    /// QUEST-THE-WELL-1. Prism Choir Stations progress; None (an older save) loads fresh.
    #[serde(default)] well_quest_phase: Option<u8>,
    #[serde(default)] well_quest_progress: Option<u32>,
    #[serde(default)] well_quest_stations: Option<u8>,
    /// QUEST-TAUN-1. Nexus Relay Beacons progress; None (an older save) loads fresh.
    #[serde(default)] taun_quest_phase: Option<u8>,
    #[serde(default)] taun_quest_progress: Option<u32>,
    #[serde(default)] taun_quest_beacons: Option<u8>,
    /// QUEST-TBS-1. Psionic Relay Nodes progress; None (an older save) loads fresh.
    #[serde(default)] tbs_quest_phase: Option<u8>,
    #[serde(default)] tbs_quest_progress: Option<u32>,
    #[serde(default)] tbs_quest_nodes: Option<u8>,
    /// QUEST-STALACTITE-1. Conduit Relay Check progress; None (an older save) loads fresh.
    #[serde(default)] stalactite_quest_phase: Option<u8>,
    #[serde(default)] stalactite_quest_progress: Option<u32>,
    #[serde(default)] stalactite_quest_stations: Option<u8>,
    /// UNBOUND-QUEST-1. Unbound Salvage progress; None (an older save) loads fresh.
    #[serde(default)] unbound_quest_phase: Option<u8>,
    #[serde(default)] unbound_quest_progress: Option<u32>,
    #[serde(default)] unbound_quest_caches: Option<u8>,
    /// INTENT-SEAM-1. Claimed quest reward ids for idempotent replay safety; None on older saves.
    #[serde(default)] claimed_rewards: Option<Vec<String>>,
    /// BLADEHOLD-1. Korrath Honor Fragments and unique blade claim; None (older save) loads 0 / false.
    #[serde(default)] korrath_honor_fragments: Option<u32>,
    #[serde(default)] bladehold_blade_claimed: Option<bool>,
    #[serde(default)] bladehold_pending_reward: Option<bool>,
    /// TIPS-OPT-IN-1. Gameplay tips preference; None (an older save) loads tips off.
    #[serde(default)] gameplay_tips_enabled: Option<bool>,
    /// TIPS-OPT-IN-1. Whether the first-launch Gameplay Tips card was answered.
    #[serde(default)] gameplay_tips_prompt_seen: Option<bool>,
}

impl Default for SessionBlob {
    fn default() -> Self {
        Self {
            schema: "powrush_local_session_v1".into(),
            vitality: 0.0,
            harmony: 0.0,
            joy: 0.0,
            harvests: 0,
            tends: 0,
            realm: Some(0),
            first_harvest_lived: false,
            whisper_lived: false,
            thread_strength: 0.28,
            companion_trust: 0.18,
            skills: None,
            combat_xp: None,
            combat_day: None,
            combat_day_hits: None,
            difficulty: None, area_difficulty: None, area_clears: None,
            run_best: None,
            kit_keys_kept: None,
            hide: None, scrap: None, skinning_xp: None,
            ore: None, mining_xp: None,
            smithing_xp: None, crafted_gear: None, equipped_crafted: None,
            plus1_drops: None, plus2_drops: None, gear_temper: None, bandages: None,
            cells: None, threshold_sentry_kills: 0,
            power_cell_roll_ordinal: None, power_cell_dry_kills: None,
            cell_rack_unlocked: None, cell_rack_cells: None, cell_rack_refill_credited: None,
            sanctuary_quest_index: None, sanctuary_quest_phase: None, sanctuary_quest_progress: None,
            sanctuary_quest_completed: None, sanctuary_quest_mined: None, sanctuary_quest_forged: None,
            worker_droid_owned: None,
            sanctuary_quest_tends_at_accept: None, sanctuary_quest_ore_at_accept: None,
            sanctuary_quest_mining_xp_at_accept: None, sanctuary_quest_crafted_at_accept: None,
            sanctuary_quest_smithing_xp_at_accept: None, sanctuary_quest_predator_down_at_accept: None,
            sanctuary_quest_sentry_down_at_accept: None,
            heartwood_quest_phase: None,
            heartwood_quest_progress: None,
            heartwood_quest_tends_at_accept: None,
            heartwood_quest_wards_at_accept: None,
            depths_quest_phase: None,
            depths_quest_progress: None,
            depths_quest_tends_at_accept: None,
            depths_quest_wards_at_accept: None,
            well_quest_phase: None,
            well_quest_progress: None,
            well_quest_stations: None,
            taun_quest_phase: None,
            taun_quest_progress: None,
            taun_quest_beacons: None,
            tbs_quest_phase: None,
            tbs_quest_progress: None,
            tbs_quest_nodes: None,
            stalactite_quest_phase: None,
            stalactite_quest_progress: None,
            stalactite_quest_stations: None,
            unbound_quest_phase: None,
            unbound_quest_progress: None,
            unbound_quest_caches: None,
            claimed_rewards: None,
            korrath_honor_fragments: None,
            bladehold_blade_claimed: None,
            bladehold_pending_reward: None,
            gameplay_tips_enabled: None,
            gameplay_tips_prompt_seen: None,
        }
    }
}

#[derive(Resource, Debug)]
pub struct LocalSessionPersist {
    pub loaded: bool,
    pub dirty: bool,
    pub whisper_lived: bool,
    last_saved: Option<String>,
    /// TIPS-OPT-IN-1. Last tips pair written to the session file.
    tips_saved: Option<(bool, bool)>,
    /// SAVE-SCHEMA-1. True when on-disk save has a newer schema_version than supported.
    refused_newer_version: bool,
}

impl Default for LocalSessionPersist {
    fn default() -> Self {
        Self {
            loaded: false,
            dirty: false,
            whisper_lived: false,
            last_saved: None,
            tips_saved: None,
            refused_newer_version: false,
        }
    }
}

fn persist_path() -> PathBuf {
    shared::user_persist::persist_path(PERSIST_PATH)
}

enum SessionLoadOutcome {
    Loaded(Box<SaveEnvelope<SessionBlob>>, LoadOrigin, usize),
    RefusedNewerVersion { found: u32, max_supported: u32 },
    Failed,
}

fn load_envelope_at(path: &Path) -> SessionLoadOutcome {
    match read_session_envelope_report(path) {
        out @ SessionLoadOutcome::Loaded(..) => out,
        out @ SessionLoadOutcome::RefusedNewerVersion { .. } => out,
        SessionLoadOutcome::Failed => {
            read_session_envelope_report(&path.with_extension("json.bak"))
        }
    }
}

#[cfg(test)]
fn load_blob_at(path: &Path) -> Option<SessionBlob> {
    match load_envelope_at(path) {
        SessionLoadOutcome::Loaded(env, _, _) => Some(env.payload),
        SessionLoadOutcome::RefusedNewerVersion { .. } | SessionLoadOutcome::Failed => None,
    }
}

#[cfg(test)]
fn read_session_blob(path: &Path) -> Option<SessionBlob> {
    read_session_blob_report(path).map(|(blob, _)| blob)
}

/// SESSION-LENIENT-1. The optional fields that load as absent when their saved value is the wrong
/// shape or out of range. The core fields (`schema`, the pool counters, `realm`, the two lived
/// flags) are not here: a bad one still fails the file, and the load falls back to `.bak`.
const LENIENT_KEYS: [&str; 68] = [
    "thread_strength", "companion_trust", "skills", "combat_xp", "combat_day", "combat_day_hits",
    "difficulty", "area_difficulty", "area_clears", "kit_keys_kept", "hide", "scrap", "skinning_xp", "ore", "mining_xp",
    "smithing_xp", "crafted_gear", "equipped_crafted", "plus1_drops", "plus2_drops", "gear_temper", "bandages",
    "sanctuary_quest_index", "sanctuary_quest_phase", "sanctuary_quest_progress", "sanctuary_quest_completed",
    "sanctuary_quest_mined", "sanctuary_quest_forged", "worker_droid_owned",
    "sanctuary_quest_tends_at_accept", "sanctuary_quest_ore_at_accept", "sanctuary_quest_mining_xp_at_accept",
    "sanctuary_quest_crafted_at_accept", "sanctuary_quest_smithing_xp_at_accept",
    "sanctuary_quest_predator_down_at_accept", "sanctuary_quest_sentry_down_at_accept",
    "heartwood_quest_phase", "heartwood_quest_progress",
    "heartwood_quest_tends_at_accept", "heartwood_quest_wards_at_accept",
    "depths_quest_phase", "depths_quest_progress",
    "depths_quest_tends_at_accept", "depths_quest_wards_at_accept",
    "well_quest_phase", "well_quest_progress", "well_quest_stations",
    "taun_quest_phase", "taun_quest_progress", "taun_quest_beacons",
    "tbs_quest_phase", "tbs_quest_progress", "tbs_quest_nodes",
    "stalactite_quest_phase", "stalactite_quest_progress", "stalactite_quest_stations",
    "unbound_quest_phase", "unbound_quest_progress", "unbound_quest_caches",
    "cells", "threshold_sentry_kills", "power_cell_roll_ordinal", "power_cell_dry_kills",
    "cell_rack_unlocked", "cell_rack_cells", "cell_rack_refill_credited",
    "gameplay_tips_enabled", "gameplay_tips_prompt_seen",
];

/// LEVEL-3-GOAL-1 grandfather rule: a save that does not say (written before the card) had keys 2 and 3, so it keeps them.
pub fn kit_keys_kept_on_load(saved: Option<bool>) -> bool { saved.unwrap_or(true) }

/// Reads a versioned SaveEnvelope (or migrates a legacy v0 save) with SESSION-LENIENT-1 recovery.
fn read_session_envelope_report(path: &Path) -> SessionLoadOutcome {
    let Ok(bytes) = fs::read(path) else {
        return SessionLoadOutcome::Failed;
    };
    match save_schema::load_envelope_from_bytes::<SessionBlob>(&bytes, SESSION_SAVE_KIND) {
        Ok(loaded) => SessionLoadOutcome::Loaded(Box::new(loaded.envelope), loaded.origin, 0),
        Err(SaveLoadError::NewerVersion {
            found,
            max_supported,
        }) => SessionLoadOutcome::RefusedNewerVersion {
            found,
            max_supported,
        },
        Err(SaveLoadError::PayloadDeserialize(_)) => {
            match session_envelope_keeping_good_fields(&bytes) {
                Some((env, origin, reset)) => SessionLoadOutcome::Loaded(Box::new(env), origin, reset),
                None => SessionLoadOutcome::Failed,
            }
        }
        Err(_) => SessionLoadOutcome::Failed,
    }
}

/// The blob and how many optional fields were reset (0 for a file that parses strictly).
fn read_session_blob_report(path: &Path) -> Option<(SessionBlob, usize)> {
    match read_session_envelope_report(path) {
        SessionLoadOutcome::Loaded(env, _, reset) => Some((env.payload, reset)),
        SessionLoadOutcome::RefusedNewerVersion { .. } | SessionLoadOutcome::Failed => None,
    }
}

/// Strict parse failed: keep every optional payload field whose own value parses, load each bad
/// optional field as absent. Not valid JSON, not an object, or a bad core field: None.
fn session_envelope_keeping_good_fields(
    bytes: &[u8],
) -> Option<(SaveEnvelope<SessionBlob>, LoadOrigin, usize)> {
    use serde_json::{Map, Value};
    let raw: Value = serde_json::from_slice(bytes).ok()?;
    let (mut migrated, origin) = save_schema::migrate_value(
        raw,
        SESSION_SAVE_KIND,
        save_schema::SAVE_SCHEMA_VERSION,
        save_schema::DEFAULT_MIGRATIONS,
    )
    .ok()?;
    let Value::Object(ref mut env_obj) = migrated else {
        return None;
    };
    let Some(Value::Object(mut fields)) = env_obj.remove("payload") else {
        return None;
    };
    let tried: Vec<(&str, Value)> = LENIENT_KEYS
        .iter()
        .filter_map(|k| fields.remove(*k).map(|v| (*k, v)))
        .collect();
    let mut reset = 0;
    for (key, value) in tried {
        let mut one: Map<String, Value> = fields.clone();
        one.insert(key.into(), value.clone());
        if serde_json::from_value::<SessionBlob>(Value::Object(one)).is_ok() {
            fields.insert(key.into(), value);
        } else {
            reset += 1;
        }
    }
    env_obj.insert("payload".to_string(), Value::Object(fields));
    serde_json::from_value::<SaveEnvelope<SessionBlob>>(migrated)
        .ok()
        .map(|env| (env, origin, reset))
}

/// True when the file parses with no field reset.
fn session_is_clean(path: &Path) -> bool {
    read_session_blob_report(path).is_some_and(|(_, reset)| reset == 0)
}

#[cfg(test)]
fn save_blob_at(path: &Path, blob: &SessionBlob) -> bool {
    let env = SaveEnvelope::new(
        SESSION_SAVE_KIND,
        SimClock::default(),
        SimRngBank::default(),
        blob.clone(),
    );
    save_envelope_at(path, &env)
}

fn save_envelope_at(path: &Path, envelope: &SaveEnvelope<SessionBlob>) -> bool {
    let Ok(json) = serde_json::to_string_pretty(envelope) else {
        return false;
    };
    match save_schema::guard_and_backup_before_write(path) {
        Ok(_) => {}
        Err(SaveWriteError::RefusedNewerVersion {
            found,
            max_supported,
        }) => {
            warn!(
                target: "powrush::session",
                found,
                max_supported,
                "refusing to overwrite newer local session schema version"
            );
            return false;
        }
        Err(e) => {
            warn!(target: "powrush::session", "local session pre-migration backup failed: {e}");
            return false;
        }
    }
    // A bad live file, or one that needed a field reset, must not replace the last good .bak.
    if session_is_clean(path) {
        let bak = path.with_extension("json.bak");
        if let Err(e) = fs::read(path).and_then(|b| shared::user_persist::replace_synced(&bak, &b)) {
            warn!(target: "powrush::session", "local session backup failed: {e}");
        }
    }
    if let Err(e) = shared::user_persist::replace_synced(path, json.as_bytes()) {
        warn!(target: "powrush::session", "local session write failed: {e}");
        return false;
    }
    true
}

pub struct LocalSessionPersistPlugin;

impl Plugin for LocalSessionPersistPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LocalSessionPersist>()
            .add_systems(Startup, load_local_session)
            .add_systems(Update, (mark_dirty, save_local_session))
            .add_systems(Update, crate::cell_rack::mark_rack_dirty.before(save_local_session));
    }
}

type GearMatsMut<'w> = (
    Option<ResMut<'w, crate::hunt_skin::Materials>>,
    Option<ResMut<'w, crate::hunt_skin::ThresholdSentryKills>>,
    Option<ResMut<'w, crate::hunt_skin::PowerCellRollState>>,
    Option<ResMut<'w, crate::forge::CraftedGear>>,
    Option<ResMut<'w, crate::loot_plus::LootPlusState>>,
    Option<ResMut<'w, crate::starting_quests::StartingQuestState>>,
    Option<ResMut<'w, crate::worker_droid::WorkerDroidState>>,
    Option<ResMut<'w, crate::bladehold::BladeholdState>>,
);
type GearMatsRef<'w> = (
    Option<Res<'w, crate::hunt_skin::Materials>>,
    Option<Res<'w, crate::hunt_skin::ThresholdSentryKills>>,
    Option<Res<'w, crate::hunt_skin::PowerCellRollState>>,
    Option<Res<'w, crate::forge::CraftedGear>>,
    Option<Res<'w, crate::loot_plus::LootPlusState>>,
    Option<Res<'w, crate::starting_quests::StartingQuestState>>,
    Option<Res<'w, crate::worker_droid::WorkerDroidState>>,
    Option<Res<'w, crate::bladehold::BladeholdState>>,
);
type SimTickMut<'w> = (
    Option<ResMut<'w, crate::sim_tick::SimClockRes>>,
    Option<ResMut<'w, crate::sim_tick::SimRngRes>>,
);
type SimTickRef<'w> = (
    Option<Res<'w, crate::sim_tick::SimClockRes>>,
    Option<Res<'w, crate::sim_tick::SimRngRes>>,
);

/// TIPS-OPT-IN-1. Apply the saved Gameplay Tips choice from the session file.
/// A session written before these fields existed leaves an explicit settings
/// choice alone, and otherwise keeps tips off with the prompt still pending.
pub fn apply_gameplay_tips_from_session(
    settings: &mut shared::local_settings::LocalSettings,
    enabled: Option<bool>,
    prompt_seen: Option<bool>,
) {
    match prompt_seen {
        Some(true) => settings.choose_gameplay_tips(enabled.unwrap_or(false)),
        Some(false) => settings.show_gameplay_tips = None,
        None => {
            if enabled == Some(true) {
                settings.choose_gameplay_tips(true);
            } else if enabled == Some(false) {
                settings.choose_gameplay_tips(false);
            }
        }
    }
}

fn load_local_session(
    mut persist: ResMut<LocalSessionPersist>,
    tips_settings: Option<ResMut<crate::local_settings::LocalSettingsState>>,
    mut pool: ResMut<SoftRbePool>,
    mut realm: ResMut<SoftPlayerRealm>,
    mut harvest: ResMut<FirstHarvestEpiphany>,
    mut inv: ResMut<HumanInventory>,
    mut web: ResMut<PersistentWeb>,
    mut bond: ResMut<CompanionBond>,
    skills: Option<ResMut<SkillXp>>,
    diff: Option<ResMut<AreaDifficulty>>,
    ledger: Option<ResMut<RunLedger>>,
    kit: Option<ResMut<crate::class_kits::KitState>>,
    (mut materials, mut sentry_kills, mut cell_rolls, mut crafted, loot_plus, quests, worker_droid, bladehold): GearMatsMut,
    (sim_clock, sim_rng): SimTickMut,
    mut cell_rack: Option<ResMut<crate::cell_rack::CellRackState>>,
) {
    if persist.loaded {
        return;
    }
    persist.loaded = true;
    let (envelope, origin) = match load_envelope_at(&persist_path()) {
        SessionLoadOutcome::Loaded(env, origin, _) => (*env, origin),
        SessionLoadOutcome::RefusedNewerVersion {
            found,
            max_supported,
        } => {
            warn!(
                target: "powrush::session",
                found,
                max_supported,
                "refusing local session save with newer schema_version; leaving file untouched"
            );
            persist.refused_newer_version = true;
            return;
        }
        SessionLoadOutcome::Failed => return,
    };
    let blob = envelope.payload;
    if !blob.schema.starts_with("powrush_local_session") {
        return;
    }
    if let Some(mut sc) = sim_clock {
        sc.clock = envelope.sim_clock;
    }
    if let Some(mut sr) = sim_rng {
        sr.bank = envelope.sim_rng;
    }
    pool.vitality = blob.vitality;
    pool.harmony = blob.harmony;
    pool.joy = blob.joy;
    pool.harvests = blob.harvests;
    pool.tends = blob.tends;
    realm.current = blob.realm.or(Some(0));
    harvest.first_harvest_lived = blob.first_harvest_lived;
    harvest.first_epiphany_lived = blob.first_harvest_lived;
    persist.whisper_lived = blob.whisper_lived;
    inv.last_seen_harvests = blob.harvests;
    web.thread_strength = blob.thread_strength.max(0.0);
    web.apply_decay_on_return();
    bond.trust = blob.companion_trust.clamp(0.0, 1.0);
    bond.mounted = false;
    if let Some(mut diff) = diff { *diff = AreaDifficulty::from_save(blob.difficulty, blob.area_difficulty, blob.area_clears); }
    if let (Some(mut l), Some(best)) = (ledger, blob.run_best) { l.best = best; }
    if let Some(mut k) = kit { k.keys_kept = kit_keys_kept_on_load(blob.kit_keys_kept); } // LEVEL-3-GOAL-1
    if let Some(m) = materials.as_mut() { **m = crate::hunt_skin::loaded_materials_with_cells(blob.hide, blob.scrap, blob.ore, blob.bandages, blob.cells); }
    if let Some(k) = sentry_kills.as_mut() { k.count = blob.threshold_sentry_kills; }
    if let Some(r) = cell_rolls.as_mut() {
        let (ord, dry) = shared::economy_intent::migrate_legacy_power_cell_state(
            blob.threshold_sentry_kills,
            blob.power_cell_roll_ordinal,
            blob.power_cell_dry_kills,
        );
        r.ordinal = ord;
        r.dry_kills = dry;
    }
    if let Some(k) = cell_rack.as_mut() {
        let (unlocked, cells, credited) = crate::cell_rack::loaded_rack(
            blob.cell_rack_unlocked,
            blob.cell_rack_cells,
            blob.cell_rack_refill_credited,
        );
        k.unlocked = unlocked;
        k.cells = cells;
        k.refill_credited = credited;
    }
    if let Some(g) = crafted.as_mut() { **g = crate::forge::CraftedGear::from_save(blob.crafted_gear, blob.equipped_crafted); }
    if let Some(mut p) = loot_plus { *p = crate::loot_plus::LootPlusState::from_save(blob.plus1_drops, blob.plus2_drops, blob.gear_temper); }
    let mut skills = skills;
    if let Some(skills) = skills.as_mut() {
        skills.xp = crate::skill_xp::with_smithing(crate::skill_xp::with_mining(crate::skill_xp::with_skinning(
            skills_with_combat_on_load(blob.skills, blob.combat_xp, blob.harvests, blob.tends), blob.skinning_xp), blob.mining_xp), blob.smithing_xp);
        (skills.combat_day, skills.combat_day_hits) = (blob.combat_day.unwrap_or(0), blob.combat_day_hits.unwrap_or(0));
    }
    if let Some(mut q) = quests {
        *q = crate::starting_quests::StartingQuestState::from_save(
            crate::starting_quests::SanctuaryQuestSave {
                quest_index: blob.sanctuary_quest_index,
                phase: blob.sanctuary_quest_phase,
                progress: blob.sanctuary_quest_progress,
                completed: blob.sanctuary_quest_completed,
                mined: blob.sanctuary_quest_mined,
                forged: blob.sanctuary_quest_forged,
                tends_at_accept: blob.sanctuary_quest_tends_at_accept,
                ore_at_accept: blob.sanctuary_quest_ore_at_accept,
                mining_xp_at_accept: blob.sanctuary_quest_mining_xp_at_accept,
                crafted_at_accept: blob.sanctuary_quest_crafted_at_accept,
                smithing_xp_at_accept: blob.sanctuary_quest_smithing_xp_at_accept,
                predator_down_at_accept: blob.sanctuary_quest_predator_down_at_accept,
                sentry_down_at_accept: blob.sanctuary_quest_sentry_down_at_accept,
            },
            materials.as_deref(),
            crafted.as_deref(),
            skills.as_deref(),
        );
        q.restore_heartwood(
            blob.heartwood_quest_phase,
            blob.heartwood_quest_progress,
            blob.heartwood_quest_tends_at_accept,
            blob.heartwood_quest_wards_at_accept,
        );
        q.restore_depths(
            blob.depths_quest_phase,
            blob.depths_quest_progress,
            blob.depths_quest_tends_at_accept,
            blob.depths_quest_wards_at_accept,
        );
        q.restore_well(
            blob.well_quest_phase,
            blob.well_quest_progress,
            blob.well_quest_stations,
        );
        q.restore_taun(
            blob.taun_quest_phase,
            blob.taun_quest_progress,
            blob.taun_quest_beacons,
        );
        q.restore_tbs(
            blob.tbs_quest_phase,
            blob.tbs_quest_progress,
            blob.tbs_quest_nodes,
        );
        q.restore_stalactite(
            blob.stalactite_quest_phase,
            blob.stalactite_quest_progress,
            blob.stalactite_quest_stations,
        );
        q.restore_unbound(
            blob.unbound_quest_phase,
            blob.unbound_quest_progress,
            blob.unbound_quest_caches,
        );
        q.restore_claimed_rewards(blob.claimed_rewards.clone());
    }
    if let Some(mut settings) = tips_settings {
        apply_gameplay_tips_from_session(&mut settings.inner, blob.gameplay_tips_enabled, blob.gameplay_tips_prompt_seen);
    }
    if let Some(mut wd) = worker_droid {
        wd.owned = blob.worker_droid_owned.unwrap_or(false);
        wd.deployed = false;
        wd.panel_open = false;
        wd.job = crate::worker_droid::DroidJob::IdleAtForge;
    }
    if let Some(mut bh) = bladehold {
        bh.restore(blob.korrath_honor_fragments, blob.bladehold_blade_claimed);
            bh.pending_reward = blob.bladehold_pending_reward.unwrap_or(false) && !bh.blade_claimed;
    }
    info!(
        target: "powrush::session",
        v = pool.vitality,
        trust = bond.trust,
        thread = web.thread_strength,
        migrated = origin.was_migrated(),
        "local session restored"
    );
}

fn mark_dirty(
    pool: Res<SoftRbePool>,
    realm: Res<SoftPlayerRealm>,
    harvest: Res<FirstHarvestEpiphany>,
    web: Res<PersistentWeb>,
    bond: Res<CompanionBond>,
    mut persist: ResMut<LocalSessionPersist>,
    ledger: Option<Res<RunLedger>>,
    tips_settings: Option<Res<crate::local_settings::LocalSettingsState>>,
    (materials, sentry_kills, cell_rolls, crafted, loot_plus, quests, worker_droid, bladehold): GearMatsRef,
) {
    if pool.is_changed()
        || realm.is_changed()
        || harvest.is_changed()
        || web.is_changed()
        || bond.is_changed()
        || ledger.as_ref().is_some_and(|l| l.is_changed())
        || materials.as_ref().is_some_and(|m| m.is_changed())
        || sentry_kills.as_ref().is_some_and(|k| k.is_changed())
        || cell_rolls.as_ref().is_some_and(|r| r.is_changed())
        || crafted.as_ref().is_some_and(|c| c.is_changed())
        || loot_plus.as_ref().is_some_and(|p| p.is_changed())
        || quests.as_ref().is_some_and(|q| q.is_changed())
        || worker_droid.as_ref().is_some_and(|d| d.is_changed())
        || bladehold.as_ref().is_some_and(|b| b.is_changed())
        || tips_settings.as_ref().is_some_and(|s| {
            persist.tips_saved != Some((s.inner.gameplay_tips_enabled(), !s.inner.gameplay_tips_choice_pending()))
        })
    {
        persist.dirty = true;
    }
}

fn save_local_session(
    mut persist: ResMut<LocalSessionPersist>,
    tips_settings: Option<Res<crate::local_settings::LocalSettingsState>>,
    pool: Res<SoftRbePool>,
    realm: Res<SoftPlayerRealm>,
    harvest: Res<FirstHarvestEpiphany>,
    web: Res<PersistentWeb>,
    bond: Res<CompanionBond>,
    skills: Option<Res<SkillXp>>,
    diff: Option<Res<AreaDifficulty>>,
    ledger: Option<Res<RunLedger>>,
    kit: Option<Res<crate::class_kits::KitState>>,
    (materials, sentry_kills, cell_rolls, crafted, loot_plus, quests, worker_droid, bladehold): GearMatsRef,
    (sim_clock, sim_rng): SimTickRef,
    cell_rack: Option<Res<crate::cell_rack::CellRackState>>,
) {
    if !persist.dirty || persist.refused_newer_version {
        return;
    }
    let saved = diff.map(|d| d.to_save());
    let qsaved = quests.as_ref().map(|q| q.to_save());
    let blob = SessionBlob {
        schema: "powrush_local_session_v1".into(),
        vitality: pool.vitality,
        harmony: pool.harmony,
        joy: pool.joy,
        harvests: pool.harvests,
        tends: pool.tends,
        realm: realm.current,
        first_harvest_lived: harvest.first_harvest_lived,
        whisper_lived: persist.whisper_lived,
        thread_strength: web.thread_strength,
        companion_trust: bond.trust,
        skills: skills.as_ref().map(|s| [s.xp[0], s.xp[1], s.xp[2], s.xp[3]]),
        combat_xp: skills.as_ref().map(|s| s.xp[COMBAT]),
        combat_day: skills.as_ref().map(|s| s.combat_day),
        combat_day_hits: skills.as_ref().map(|s| s.combat_day_hits),
        difficulty: saved.map(|s| s.0), area_difficulty: saved.map(|s| s.1), area_clears: saved.map(|s| s.2),
        run_best: ledger.as_ref().map(|l| l.best),
        kit_keys_kept: kit.as_ref().map(|k| k.keys_kept),
        hide: materials.as_ref().map(|m| m.hide),
        scrap: materials.as_ref().map(|m| m.scrap),
        ore: materials.as_ref().map(|m| m.ore),
        bandages: materials.as_ref().map(|m| m.bandages),
        cells: materials.as_ref().map(|m| m.cells),
        threshold_sentry_kills: sentry_kills.as_ref().map_or(0, |k| k.count),
        power_cell_roll_ordinal: cell_rolls.as_ref().map(|r| r.ordinal),
        power_cell_dry_kills: cell_rolls.as_ref().map(|r| r.dry_kills),
        cell_rack_unlocked: cell_rack.as_ref().map(|k| k.unlocked),
        cell_rack_cells: cell_rack.as_ref().map(|k| k.cells),
        cell_rack_refill_credited: cell_rack.as_ref().map(|k| k.refill_credited),
        sanctuary_quest_index: qsaved.as_ref().and_then(|q| q.quest_index),
        sanctuary_quest_phase: qsaved.as_ref().and_then(|q| q.phase),
        sanctuary_quest_progress: qsaved.as_ref().and_then(|q| q.progress),
        sanctuary_quest_completed: qsaved.as_ref().and_then(|q| q.completed.clone()),
        sanctuary_quest_mined: qsaved.as_ref().and_then(|q| q.mined),
        sanctuary_quest_forged: qsaved.as_ref().and_then(|q| q.forged),
        worker_droid_owned: worker_droid.as_ref().map(|d| d.owned),
        sanctuary_quest_tends_at_accept: qsaved.as_ref().and_then(|q| q.tends_at_accept),
        sanctuary_quest_ore_at_accept: qsaved.as_ref().and_then(|q| q.ore_at_accept),
        sanctuary_quest_mining_xp_at_accept: qsaved.as_ref().and_then(|q| q.mining_xp_at_accept),
        sanctuary_quest_crafted_at_accept: qsaved.as_ref().and_then(|q| q.crafted_at_accept),
        sanctuary_quest_smithing_xp_at_accept: qsaved.as_ref().and_then(|q| q.smithing_xp_at_accept),
        sanctuary_quest_predator_down_at_accept: qsaved.as_ref().and_then(|q| q.predator_down_at_accept),
        sanctuary_quest_sentry_down_at_accept: qsaved.as_ref().and_then(|q| q.sentry_down_at_accept),
        heartwood_quest_phase: quests.as_ref().and_then(|q| q.heartwood_to_save().0),
        heartwood_quest_progress: quests.as_ref().and_then(|q| q.heartwood_to_save().1),
        heartwood_quest_tends_at_accept: quests.as_ref().and_then(|q| q.heartwood_to_save().2),
        heartwood_quest_wards_at_accept: quests.as_ref().and_then(|q| q.heartwood_to_save().3),
        depths_quest_phase: quests.as_ref().and_then(|q| q.depths_to_save().0),
        depths_quest_progress: quests.as_ref().and_then(|q| q.depths_to_save().1),
        depths_quest_tends_at_accept: quests.as_ref().and_then(|q| q.depths_to_save().2),
        depths_quest_wards_at_accept: quests.as_ref().and_then(|q| q.depths_to_save().3),
        well_quest_phase: quests.as_ref().and_then(|q| q.well_to_save().0),
        well_quest_progress: quests.as_ref().and_then(|q| q.well_to_save().1),
        well_quest_stations: quests.as_ref().and_then(|q| q.well_to_save().2),
        taun_quest_phase: quests.as_ref().and_then(|q| q.taun_to_save().0),
        taun_quest_progress: quests.as_ref().and_then(|q| q.taun_to_save().1),
        taun_quest_beacons: quests.as_ref().and_then(|q| q.taun_to_save().2),
        tbs_quest_phase: quests.as_ref().and_then(|q| q.tbs_to_save().0),
        tbs_quest_progress: quests.as_ref().and_then(|q| q.tbs_to_save().1),
        tbs_quest_nodes: quests.as_ref().and_then(|q| q.tbs_to_save().2),
        stalactite_quest_phase: quests.as_ref().and_then(|q| q.stalactite_to_save().0),
        stalactite_quest_progress: quests.as_ref().and_then(|q| q.stalactite_to_save().1),
        stalactite_quest_stations: quests.as_ref().and_then(|q| q.stalactite_to_save().2),
        unbound_quest_phase: quests.as_ref().and_then(|q| q.unbound_to_save().0),
        unbound_quest_progress: quests.as_ref().and_then(|q| q.unbound_to_save().1),
        unbound_quest_caches: quests.as_ref().and_then(|q| q.unbound_to_save().2),
        claimed_rewards: quests.as_ref().and_then(|q| q.claimed_rewards_to_save()),
        korrath_honor_fragments: bladehold.as_ref().and_then(|b| b.to_save().0),
        bladehold_blade_claimed: bladehold.as_ref().and_then(|b| b.to_save().1),
        bladehold_pending_reward: bladehold.as_ref().map(|b| b.pending_reward),
        skinning_xp: skills.as_ref().map(|s| s.xp[crate::skill_xp::SKINNING]),
        mining_xp: skills.as_ref().map(|s| s.xp[crate::skill_xp::MINING]),
        smithing_xp: skills.as_ref().map(|s| s.xp[crate::skill_xp::SMITHING]),
        crafted_gear: crafted.as_ref().filter(|c| !c.items.is_empty()).map(|c| c.items.clone()),
        equipped_crafted: crafted.as_ref().and_then(|c| c.equipped_name().map(str::to_string)),
        plus1_drops: loot_plus.as_ref().map(|p| p.plus1_drops),
        plus2_drops: loot_plus.as_ref().map(|p| p.plus2_drops),
        gear_temper: loot_plus.as_ref().and_then(|p| p.saved_temper()),
        gameplay_tips_enabled: tips_settings.as_ref().map(|s| s.inner.gameplay_tips_enabled()),
        gameplay_tips_prompt_seen: tips_settings.as_ref().map(|s| !s.inner.gameplay_tips_choice_pending()),
    };
    persist.dirty = false;
    let tips_pair = (
        blob.gameplay_tips_enabled.unwrap_or(false),
        blob.gameplay_tips_prompt_seen.unwrap_or(false),
    );
    let envelope = SaveEnvelope::new(
        SESSION_SAVE_KIND,
        sim_clock.as_ref().map_or_else(SimClock::default, |s| s.clock.clone()),
        sim_rng.as_ref().map_or_else(SimRngBank::default, |r| r.bank.clone()),
        blob,
    );
    let Ok(json) = serde_json::to_string_pretty(&envelope) else { return };
    if persist.last_saved.as_deref() == Some(json.as_str()) { return; }
    if save_envelope_at(&persist_path(), &envelope) {
        persist.last_saved = Some(json);
        persist.tips_saved = Some(tips_pair);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    #[test]
    fn missing_run_best_loads_empty_ledger() {
        let temp = TempSession::new("run-best");
        fs::write(&temp.path, r#"{"schema":"powrush_local_session_v1","vitality":1.0,"harmony":0.0,"joy":0.0,"harvests":0,"tends":0,"realm":0,"first_harvest_lived":false,"whisper_lived":false}"#).unwrap();
        assert_eq!(load_blob_at(&temp.path).unwrap().run_best, None, "missing field loads an empty ledger");
    }
    #[test]
    fn garbage_run_best_keeps_the_rest_of_the_session() {
        let temp = TempSession::new("run-best-garbage");
        fs::write(&temp.path, r#"{"schema":"powrush_local_session_v1","vitality":3.0,"harmony":0.0,"joy":0.0,"harvests":2,"tends":0,"realm":0,"first_harvest_lived":true,"whisper_lived":false,"difficulty":2,"run_best":"x"}"#).unwrap();
        let g = load_blob_at(&temp.path).expect("a garbage ledger keeps the session");
        assert_eq!((g.vitality, g.harvests, g.first_harvest_lived, g.difficulty, g.run_best), (3.0, 2, true, Some(2), None));
    }
    #[test]
    fn run_best_round_trips() {
        let temp = TempSession::new("run-best-rt");
        let mut best = [[[0; 3]; 4]; 3];
        best[1][2] = [41_250, 30, 4];
        save_blob_at(&temp.path, &SessionBlob { run_best: Some(best), ..Default::default() });
        let b = load_blob_at(&temp.path).unwrap();
        assert_eq!((b.schema.as_str(), b.run_best), ("powrush_local_session_v1", Some(best)));
    }

    #[test]
    fn v1_save_loads_with_skills_kept_and_combat_zero() {
        let temp = TempSession::new("v1-combat");
        let mut v1 = serde_json::to_value(SessionBlob { vitality: 4.0, ..Default::default() }).unwrap();
        v1.as_object_mut().unwrap().remove("combat_xp");
        v1["skills"] = serde_json::json!([5, 6, 7, 8]);
        fs::write(&temp.path, v1.to_string()).unwrap();
        let a = load_blob_at(&temp.path).expect("v1 save must not reset the session");
        assert!((a.vitality - 4.0).abs() < 0.001 && a.combat_xp.is_none());
        assert_eq!(skills_with_combat_on_load(a.skills, a.combat_xp, 3, 2), [5, 6, 7, 8, 0]);
    }

    #[test]
    fn combat_xp_round_trips_and_back_compat_both_ways() {
        let temp = TempSession::new("combat-rt");
        let b = SessionBlob { skills: Some([1, 2, 3, 4]), combat_xp: Some(42), ..Default::default() };
        save_blob_at(&temp.path, &b);
        let a = load_blob_at(&temp.path).unwrap();
        assert_eq!((a.skills, a.combat_xp), (Some([1, 2, 3, 4]), Some(42)));
        assert_eq!(skills_with_combat_on_load(a.skills, a.combat_xp, 0, 0)[COMBAT], 42);
        // `skills` stays 4 wide for older builds; unknown fields are ignored on load.
        let mut json = serde_json::to_value(&a).unwrap();
        assert_eq!(json["skills"].as_array().map(Vec::len), Some(4));
        json["later_field"] = 1.into();
        let later: SessionBlob = serde_json::from_value(json).unwrap();
        assert_eq!(later.combat_xp, Some(42));
    }

    #[test]
    fn v1_save_loads_sheltered_and_difficulty_round_trips() {
        use crate::difficulty::DifficultyTier::*;
        let temp = TempSession::new("difficulty");
        fs::write(&temp.path, r#"{"schema":"powrush_local_session_v1","vitality":1.0,"harmony":0.0,"joy":0.0,"harvests":0,"tends":0,"realm":0,"first_harvest_lived":false,"whisper_lived":false}"#).unwrap();
        let a = load_blob_at(&temp.path).unwrap();
        assert_eq!(AreaDifficulty::from_save(a.difficulty, a.area_difficulty, a.area_clears), AreaDifficulty::default());
        let d = AreaDifficulty { default: Steady, area: [None, Some(Sworn), None], clears: [1, 3, 1], ..Default::default() };
        let (t, ar, c) = d.to_save();
        save_blob_at(&temp.path, &SessionBlob { difficulty: Some(t), area_difficulty: Some(ar), area_clears: Some(c), ..Default::default() });
        let b = load_blob_at(&temp.path).unwrap();
        assert_eq!((b.schema.as_str(), AreaDifficulty::from_save(b.difficulty, b.area_difficulty, b.area_clears)), ("powrush_local_session_v1", d));
    }

    #[test]
    fn old_save_loads_no_area_difficulty_marks() {
        let temp = TempSession::new("tier_marks");
        fs::write(&temp.path, r#"{"schema":"powrush_local_session_v1","vitality":1.0,"harmony":0.0,"joy":0.0,"harvests":0,"tends":0,"realm":0,"first_harvest_lived":false,"whisper_lived":false,"area_clears":[1,3,1]}"#).unwrap();
        let a = load_blob_at(&temp.path).unwrap();
        assert_eq!(AreaDifficulty::from_save(a.difficulty, a.area_difficulty, a.area_clears).marks(), [None; 3]);
        let d = AreaDifficulty { clears: [0, 4, 9], ..Default::default() };
        save_blob_at(&temp.path, &SessionBlob { area_clears: Some(d.to_save().2), ..Default::default() });
        let b = load_blob_at(&temp.path).unwrap();
        assert_eq!(AreaDifficulty::from_save(b.difficulty, b.area_difficulty, b.area_clears).marks(), d.marks());
        assert_eq!((b.schema.as_str(), d.marks()[1].map(|m| m.line())), ("powrush_local_session_v1", Some("area difficulty mark: Sworn".into())));
    }

    #[test]
    fn blob_keeps_trust() {
        let blob = SessionBlob {
            companion_trust: 0.62,
            thread_strength: 0.4,
            ..Default::default()
        };
        let json = serde_json::to_string(&blob).unwrap();
        let back: SessionBlob = serde_json::from_str(&json).unwrap();
        assert!((back.companion_trust - 0.62).abs() < 0.01);
    }

    /// FORGE-1 FG1-P1 — Smithing xp and crafted gear round-trip; an ORE-VEIN-1 save without them loads 0 XP and no crafted gear.
    #[test]
    fn fg1_p1_smithing_and_crafted_gear_round_trip_and_older_saves_load_zero() {
        let temp = TempSession::new("fg1-rt");
        let b = SessionBlob {
            skills: Some([1, 2, 3, 4]),
            hide: Some(2),
            ore: Some(3),
            mining_xp: Some(30),
            smithing_xp: Some(40),
            crafted_gear: Some(vec![crate::forge::FORGED_BLADE.into()]),
            equipped_crafted: Some(crate::forge::FORGED_BLADE.into()),
            ..Default::default()
        };
        save_blob_at(&temp.path, &b);
        let a = load_blob_at(&temp.path).unwrap();
        assert_eq!((a.smithing_xp, a.crafted_gear.as_deref(), a.equipped_crafted.as_deref()), (Some(40), Some(&[crate::forge::FORGED_BLADE.to_string()][..]), Some(crate::forge::FORGED_BLADE)));
        let g = crate::forge::CraftedGear::from_save(a.crafted_gear.clone(), a.equipped_crafted.clone());
        assert_eq!(g.equipped_name(), Some(crate::forge::FORGED_BLADE));
        let seven = crate::skill_xp::with_mining(crate::skill_xp::with_skinning(skills_with_combat_on_load(a.skills, a.combat_xp, 0, 0), a.skinning_xp), a.mining_xp);
        assert_eq!(crate::skill_xp::with_smithing(seven, a.smithing_xp)[crate::skill_xp::SMITHING], 40);
        let mut json = serde_json::to_value(&a).unwrap();
        for k in ["smithing_xp", "crafted_gear", "equipped_crafted"] { json.as_object_mut().unwrap().remove(k); }
        let old: SessionBlob = serde_json::from_value(json).unwrap();
        assert_eq!(crate::forge::CraftedGear::from_save(old.crafted_gear, old.equipped_crafted), crate::forge::CraftedGear::default());
        assert_eq!(crate::skill_xp::with_smithing(seven, old.smithing_xp)[crate::skill_xp::SMITHING], 0);
    }

    /// ORE-VEIN-1 OV1-P1 — ore and Mining xp round-trip; a HUNT-SKIN-1 save (hide, scrap, skinning_xp, no ore) and an older save
    /// without them load Ore 0 and Mining 0, and keep their Hide, Scrap and Skinning.
    #[test]
    fn ov1_p1_ore_and_mining_round_trip_and_older_saves_load_zero() {
        let temp = TempSession::new("ov1-rt");
        let b = SessionBlob { skills: Some([1, 2, 3, 4]), hide: Some(7), scrap: Some(2), skinning_xp: Some(45), ore: Some(5), mining_xp: Some(60), ..Default::default() };
        save_blob_at(&temp.path, &b);
        let a = load_blob_at(&temp.path).unwrap();
        assert_eq!((a.ore, a.mining_xp, a.hide, a.scrap), (Some(5), Some(60), Some(7), Some(2)));
        assert_eq!(crate::hunt_skin::loaded_materials_with_ore(a.hide, a.scrap, a.ore), crate::hunt_skin::Materials { hide: 7, scrap: 2, ore: 5, bandages: 0, cells: 0 });
        let six = crate::skill_xp::with_skinning(skills_with_combat_on_load(a.skills, a.combat_xp, 0, 0), a.skinning_xp);
        assert_eq!(crate::skill_xp::with_mining(six, a.mining_xp)[crate::skill_xp::MINING], 60);
        let mut json = serde_json::to_value(&a).unwrap();
        for k in ["ore", "mining_xp"] { json.as_object_mut().unwrap().remove(k); }
        let hs: SessionBlob = serde_json::from_value(json.clone()).unwrap();
        assert_eq!(crate::hunt_skin::loaded_materials_with_ore(hs.hide, hs.scrap, hs.ore), crate::hunt_skin::Materials { hide: 7, scrap: 2, ore: 0, bandages: 0, cells: 0 }, "HUNT-SKIN-1 save: Ore 0, Hide and Scrap kept");
        let six = crate::skill_xp::with_skinning(skills_with_combat_on_load(hs.skills, hs.combat_xp, 0, 0), hs.skinning_xp);
        assert_eq!((six[crate::skill_xp::SKINNING], crate::skill_xp::with_mining(six, hs.mining_xp)[crate::skill_xp::MINING]), (45, 0));
        for k in ["hide", "scrap", "skinning_xp"] { json.as_object_mut().unwrap().remove(k); }
        let old: SessionBlob = serde_json::from_value(json).unwrap();
        assert_eq!(crate::hunt_skin::loaded_materials_with_ore(old.hide, old.scrap, old.ore), crate::hunt_skin::Materials::default(), "older save: no materials");
        assert_eq!(crate::hunt_skin::loaded_materials_with_ore(None, None, Some(crate::hunt_skin::MATERIAL_CAP + 3)).ore, crate::hunt_skin::MATERIAL_CAP, "held to the cap");
    }

    /// HUNT-SKIN-1 HS1-P1 — hide, scrap and Skinning xp round-trip; an older save without them loads zeros.
    #[test]
    fn hs1_p1_materials_and_skinning_round_trip_and_older_saves_load_zero() {
        let temp = TempSession::new("hs1-rt");
        let b = SessionBlob { skills: Some([1, 2, 3, 4]), hide: Some(7), scrap: Some(2), skinning_xp: Some(45), ..Default::default() };
        save_blob_at(&temp.path, &b);
        let a = load_blob_at(&temp.path).unwrap();
        assert_eq!((a.hide, a.scrap, a.skinning_xp), (Some(7), Some(2), Some(45)));
        assert_eq!(crate::hunt_skin::loaded_materials(a.hide, a.scrap), crate::hunt_skin::Materials { hide: 7, scrap: 2, ore: 0, bandages: 0, cells: 0 });
        assert_eq!(crate::skill_xp::with_skinning(skills_with_combat_on_load(a.skills, a.combat_xp, 0, 0), a.skinning_xp)[crate::skill_xp::SKINNING], 45);
        let mut json = serde_json::to_value(&a).unwrap();
        for k in ["hide", "scrap", "skinning_xp"] { json.as_object_mut().unwrap().remove(k); }
        let old: SessionBlob = serde_json::from_value(json).unwrap();
        assert_eq!(crate::hunt_skin::loaded_materials(old.hide, old.scrap), crate::hunt_skin::Materials::default(), "older save: no materials");
        assert_eq!(crate::skill_xp::with_skinning(skills_with_combat_on_load(old.skills, old.combat_xp, 0, 0), old.skinning_xp)[crate::skill_xp::SKINNING], 0);
    }

    struct TempSession {
        dir: PathBuf,
        path: PathBuf,
    }

    impl TempSession {
        fn new(label: &str) -> Self {
            static SEQ: AtomicU64 = AtomicU64::new(0);
            let n = SEQ.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir().join(format!(
                "powrush-save-atomic-{label}-{}-{n}",
                std::process::id()
            ));
            fs::create_dir_all(&dir).expect("temp session dir");
            let path = dir.join("powrush_local_session.json");
            Self { dir, path }
        }
    }

    impl Drop for TempSession {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.dir);
        }
    }

    fn blob_with_trust(trust: f32) -> SessionBlob {
        SessionBlob {
            companion_trust: trust,
            ..Default::default()
        }
    }

    fn trust_near(blob: &SessionBlob, trust: f32) -> bool {
        (blob.companion_trust - trust).abs() < 0.001
    }

    #[test]
    fn corrupt_main_loads_last_good_bak() {
        let temp = TempSession::new("recover");
        let blob = blob_with_trust(0.62);
        save_blob_at(&temp.path, &blob);
        let bak = temp.path.with_extension("json.bak");
        let tmp = temp.path.with_extension("json.tmp");
        assert!(!bak.exists(), "first save has no prior good file to snapshot");
        assert!(!tmp.exists());
        // Second save copies the live good file to `.bak` before replacing it.
        save_blob_at(&temp.path, &blob);
        assert!(bak.is_file());
        assert!(!tmp.exists());
        fs::write(&temp.path, b"not-a-session").unwrap();
        let loaded = load_blob_at(&temp.path).expect("last good bak");
        assert!(trust_near(&loaded, 0.62));
        let bak_blob = read_session_blob(&bak).expect("bak envelope");
        assert!(trust_near(&bak_blob, loaded.companion_trust));
    }

    #[test]
    fn corrupt_main_is_never_promoted_to_bak() {
        let fresh = TempSession::new("nopromote-fresh");
        fs::write(&fresh.path, b"CORRUPT-MAIN").unwrap();
        save_blob_at(&fresh.path, &blob_with_trust(0.41));
        assert!(
            !fresh.path.with_extension("json.bak").exists(),
            "corrupt main must not become .bak"
        );
        assert!(!fresh.path.with_extension("json.tmp").exists());
        let loaded = load_blob_at(&fresh.path).expect("new good main");
        assert!(trust_near(&loaded, 0.41));

        let kept = TempSession::new("nopromote-kept");
        let good = blob_with_trust(0.62);
        save_blob_at(&kept.path, &good);
        save_blob_at(&kept.path, &good);
        let bak = kept.path.with_extension("json.bak");
        let bak_before = fs::read(&bak).unwrap();
        fs::write(&kept.path, b"CORRUPT-MAIN").unwrap();
        save_blob_at(&kept.path, &blob_with_trust(0.41));
        let bak_after = fs::read(&bak).unwrap();
        assert_eq!(bak_before, bak_after);
        assert!(!bak_after.windows(b"CORRUPT-MAIN".len()).any(|w| w == b"CORRUPT-MAIN"));
        let bak_blob: SessionBlob =
            save_schema::load_envelope_from_bytes(&bak_after, SESSION_SAVE_KIND)
                .expect("bak envelope")
                .envelope
                .payload;
        assert!(trust_near(&bak_blob, 0.62));
        let main_blob = load_blob_at(&kept.path).unwrap();
        assert!(trust_near(&main_blob, 0.41));
        assert!(!kept.path.with_extension("json.tmp").exists());
    }

    #[cfg(unix)]
    #[test]
    fn persist_audit_session_bak_is_replaced_not_written_through() {
        let temp = TempSession::new("bak-link");
        save_blob_at(&temp.path, &blob_with_trust(0.62));
        let (bak, witness, prev) = (temp.path.with_extension("json.bak"), temp.dir.join("witness"), fs::read(&temp.path).unwrap());
        fs::write(&witness, b"WITNESS").unwrap();
        fs::hard_link(&witness, &bak).unwrap();
        save_blob_at(&temp.path, &blob_with_trust(0.41));
        assert_eq!(fs::read(&witness).unwrap(), b"WITNESS", ".bak written through in place");
        assert_eq!(fs::read(&bak).unwrap(), prev);
        assert!(trust_near(&load_blob_at(&temp.path).unwrap(), 0.41));
        assert!(!temp.path.with_extension("json.tmp").exists() && !temp.path.with_extension("json.bak.tmp").exists());
    }

    /// SESSION-SAVE-RATE-1: per-frame `ResMut` writers (harvest_feel.rs:150-151,
    /// skirmish_well.rs:169) must not rewrite an unchanged session.
    #[test]
    fn session_save_rate_idle_frames_write_nothing() {
        struct Env(Option<std::ffi::OsString>, PathBuf);
        impl Drop for Env {
            fn drop(&mut self) {
                let key = shared::user_persist::USER_DIR_OVERRIDE_ENV;
                match self.0.take() { Some(v) => std::env::set_var(key, v), None => std::env::remove_var(key) }
                let _ = fs::remove_dir_all(&self.1);
            }
        }
        let _lock = crate::test_env::lock();
        let dir = std::env::temp_dir().join(format!("powrush-save-rate-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let env = Env(std::env::var_os(shared::user_persist::USER_DIR_OVERRIDE_ENV), dir.clone());
        std::env::set_var(shared::user_persist::USER_DIR_OVERRIDE_ENV, &env.1);
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, LocalSessionPersistPlugin))
            .init_resource::<SoftRbePool>().init_resource::<SoftPlayerRealm>()
            .init_resource::<FirstHarvestEpiphany>().init_resource::<HumanInventory>()
            .init_resource::<PersistentWeb>().init_resource::<CompanionBond>()
            .add_systems(Update, (
                |mut p: ResMut<SoftRbePool>| p.tick_juice(0.016),
                |mut e: ResMut<FirstHarvestEpiphany>| e.well_in_reach = false,
            ));
        crate::test_env::single_thread(&mut app);
        for _ in 0..3 { app.update(); }
        let live = dir.join("powrush_local_session.json");
        assert!(live.is_file(), "settle frames save the session once");
        fs::remove_file(&live).unwrap();
        for _ in 0..30 { app.update(); }
        assert!(!live.exists(), "idle frames rewrote an unchanged session");
        app.world_mut().resource_mut::<CompanionBond>().trust = 0.5;
        app.update();
        assert!(live.is_file(), "a real change still saves on the next frame");
    }

    #[test]
    fn good_save_leaves_no_json_tmp() {
        let temp = TempSession::new("notmp");
        save_blob_at(&temp.path, &blob_with_trust(0.5));
        assert!(temp.path.is_file());
        assert!(!temp.path.with_extension("json.tmp").exists());
        save_blob_at(&temp.path, &blob_with_trust(0.77));
        assert!(!temp.path.with_extension("json.tmp").exists());
        let loaded = load_blob_at(&temp.path).unwrap();
        assert!(trust_near(&loaded, 0.77));
    }

    #[test]
    fn old_blob_seeds_skills_once_and_round_trips() {
        use crate::skill_xp::{XP_PER_GATHER as G, XP_PER_TEND as T};
        let temp = TempSession::new("skills");
        let mut b = SessionBlob::default();
        (b.harvests, b.tends) = (3, 2);
        let mut old = serde_json::to_value(b).unwrap();
        old.as_object_mut().unwrap().remove("skills");
        fs::write(&temp.path, old.to_string()).unwrap();
        let loaded = load_blob_at(&temp.path).unwrap();
        assert!(loaded.skills.is_none() && loaded.schema == "powrush_local_session_v1");
        let seeded = skills_on_load(loaded.skills, loaded.harvests, loaded.tends);
        assert_eq!(seeded, [3 * G, 2 * T, 0, 0]);
        // Field now present: counters grow, a second load must not re-seed.
        let kept = [seeded[0], seeded[1], 7, 0];
        let mut b = loaded;
        (b.harvests, b.tends, b.skills) = (9, 9, Some(kept));
        save_blob_at(&temp.path, &b);
        let a = load_blob_at(&temp.path).unwrap();
        assert_eq!(skills_on_load(a.skills, a.harvests, a.tends), kept);
    }

    #[test]
    fn combat_day_and_hits_round_trip() {
        let temp = TempSession::new("combat-day");
        let b = SessionBlob { combat_day: Some(20_400), combat_day_hits: Some(17), ..Default::default() };
        save_blob_at(&temp.path, &b);
        let a = load_blob_at(&temp.path).unwrap();
        assert_eq!((a.combat_day, a.combat_day_hits), (Some(20_400), Some(17)));
        assert_eq!(a.schema, "powrush_local_session_v1");
    }

    #[test]
    fn v1_save_without_day_fields_loads_as_zero_hits() {
        let temp = TempSession::new("combat-day-v1");
        let mut v1 = serde_json::to_value(SessionBlob { combat_xp: Some(30), ..Default::default() }).unwrap();
        v1.as_object_mut().unwrap().remove("combat_day");
        v1.as_object_mut().unwrap().remove("combat_day_hits");
        fs::write(&temp.path, v1.to_string()).unwrap();
        let a = load_blob_at(&temp.path).expect("v1 save must not reset the session");
        assert_eq!((a.combat_day.unwrap_or(0), a.combat_day_hits.unwrap_or(0)), (0, 0));
        assert_eq!(a.combat_xp, Some(30));
    }

    /// X3 stand-in for `combat_fire`: the same land, `fire_line` and `set_pulse` as combat_core :644-660.
    #[test]
    fn paying_hit_marks_the_session_dirty() {
        use crate::combat_core::{fire_line, land_hit_crossing, set_pulse, CombatState};
        let mut app = App::new();
        app.init_resource::<SoftRbePool>()
            .init_resource::<SoftPlayerRealm>()
            .init_resource::<FirstHarvestEpiphany>()
            .init_resource::<PersistentWeb>()
            .init_resource::<CompanionBond>()
            .init_resource::<LocalSessionPersist>()
            .add_systems(Update, mark_dirty);
        app.update();
        app.update();
        app.world_mut().resource_mut::<LocalSessionPersist>().dirty = false;
        app.update();
        assert!(!app.world().resource::<LocalSessionPersist>().dirty, "quiet frame stays clean");
        let (mut c, mut s) = (CombatState::default(), SkillXp::default());
        let (hit, level) = land_hit_crossing(&mut c, &mut s, true);
        assert!(hit && s.combat_day_hits == 1);
        let line = fire_line(shared::hex_travel::PlaceId::Heartwood, &c, hit, s.xp[COMBAT], level).unwrap();
        set_pulse(&mut app.world_mut().resource_mut::<FirstHarvestEpiphany>(), line, 4.2);
        app.update();
        assert!(app.world().resource::<LocalSessionPersist>().dirty, "a paying hit is saved");
    }

    /// SAVE-FIXTURE-1: session bytes as the playable-preview tag (11c577ef) wrote them load through the real reader with
    /// progress kept; fields added since the tag load as absent.
    #[test]
    fn save_fixture_1_playable_preview_session_loads() {
        let temp = TempSession::new("save-fixture-1");
        fs::write(&temp.path, include_str!("../../tests/fixtures/save-preview/data/powrush_local_session.json")).unwrap();
        let a = load_blob_at(&temp.path).expect("playable-preview session must not reset");
        assert_eq!((a.schema.as_str(), a.vitality, a.harmony, a.joy, a.harvests, a.tends, a.realm), ("powrush_local_session_v1", 4.5, 2.25, 1.5, 7, 3, Some(1)));
        assert_eq!((a.first_harvest_lived, a.whisper_lived, a.thread_strength, a.companion_trust), (true, true, 0.5, 0.75));
        assert_eq!((a.skills, a.combat_xp, a.combat_day, a.combat_day_hits), (None, None, None, None));
        assert_eq!((a.difficulty, a.area_difficulty, a.area_clears, a.run_best.is_none()), (None, None, None, true));
    }

    const SS_CORE: &str = r#""schema":"powrush_local_session_v1","vitality":2.0,"harmony":0.0,"joy":0.0,"harvests":9,"tends":4,"realm":1,"first_harvest_lived":true,"whisper_lived":true"#;
    const SS_GOOD: [(&str, &str); 9] = [
        ("thread_strength", "0.5"), ("companion_trust", "0.75"), ("skills", "[1,2,3,4]"), ("combat_xp", "42"), ("combat_day", "20000"),
        ("combat_day_hits", "7"), ("difficulty", "2"), ("area_difficulty", "[1,2,3]"), ("area_clears", "[4,5,6]"),
    ];
    /// A session file with every optional field good, except the `(key, value)` swaps given.
    fn ss_file(bad: &[(&str, &str)]) -> String {
        let opt: Vec<String> = SS_GOOD.iter().map(|(k, v)| format!("\"{k}\":{}", bad.iter().find(|b| b.0 == *k).map_or(*v, |b| b.1))).collect();
        format!("{{{SS_CORE},{}}}", opt.join(","))
    }
    fn ss_absent(key: &str) -> serde_json::Value {
        if key == "thread_strength" || key == "companion_trust" { 0.0.into() } else { serde_json::Value::Null }
    }

    /// LEVEL-3-GOAL-1 L3G-P1 — the grandfather rule on a real load: a Level 2 save from before the card (no field, or a bad value) or one
    /// that kept the keys loads with keys 2 and 3 open; one that says it did not keep them loads shut. The next save writes the field.
    #[test]
    fn l3g_p1_a_loaded_level_two_save_with_the_keys_keeps_them() {
        use crate::class_kits::{KeyAction, KitState};
        struct Env(Option<std::ffi::OsString>, PathBuf);
        impl Drop for Env {
            fn drop(&mut self) {
                let key = shared::user_persist::USER_DIR_OVERRIDE_ENV;
                match self.0.take() { Some(v) => std::env::set_var(key, v), None => std::env::remove_var(key) }
                let _ = fs::remove_dir_all(&self.1);
            }
        }
        let _lock = crate::test_env::lock();
        let dir = std::env::temp_dir().join(format!("powrush-l3g-p1-{}", std::process::id()));
        let env = Env(std::env::var_os(shared::user_persist::USER_DIR_OVERRIDE_ENV), dir.clone());
        std::env::set_var(shared::user_persist::USER_DIR_OVERRIDE_ENV, &env.1);
        let l2 = crate::skill_xp::xp_for_level(2);
        for (field, kept) in [("", true), (",\"kit_keys_kept\":true", true), (",\"kit_keys_kept\":false", false), (",\"kit_keys_kept\":\"x\"", true)] {
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            let live = dir.join("powrush_local_session.json");
            fs::write(&live, format!("{{{SS_CORE},\"combat_xp\":{l2}{field}}}")).unwrap();
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, LocalSessionPersistPlugin))
                .init_resource::<SoftRbePool>().init_resource::<SoftPlayerRealm>()
                .init_resource::<FirstHarvestEpiphany>().init_resource::<HumanInventory>()
                .init_resource::<PersistentWeb>().init_resource::<CompanionBond>()
                .init_resource::<SkillXp>().init_resource::<KitState>()
                .add_systems(Update, crate::class_kits::sync_key_level);
            crate::test_env::single_thread(&mut app);
            app.update();
            app.update();
            assert_eq!(crate::skill_xp::level_for_xp(app.world().resource::<SkillXp>().xp[COMBAT]), 2, "{field}");
            let keys = app.world().resource::<KitState>().keys();
            let want = if kept { [KeyAction::Plate, KeyAction::Wall] } else { [KeyAction::Empty, KeyAction::Empty] };
            assert_eq!([keys[1], keys[2]], want, "{field}");
            app.world_mut().resource_mut::<CompanionBond>().trust = 0.5;
            app.update();
            let saved: serde_json::Value = serde_json::from_slice(&fs::read(&live).unwrap()).unwrap();
            assert_eq!(saved["payload"]["kit_keys_kept"], serde_json::Value::Bool(kept), "{field}");
        }
        drop(env);
    }

    /// HUNT-SKIN-1 HS1-P2 — on a real load and save: a session with hide, scrap and skinning xp loads them into the live resources, and
    /// the next save writes them back (a change to the materials dirties the save); a session without them loads zeros.
    #[test]
    fn hs1_p2_a_loaded_session_restores_the_materials_and_the_next_save_writes_them() {
        struct Env(Option<std::ffi::OsString>, PathBuf);
        impl Drop for Env {
            fn drop(&mut self) {
                let key = shared::user_persist::USER_DIR_OVERRIDE_ENV;
                match self.0.take() { Some(v) => std::env::set_var(key, v), None => std::env::remove_var(key) }
                let _ = fs::remove_dir_all(&self.1);
            }
        }
        let _lock = crate::test_env::lock();
        let dir = std::env::temp_dir().join(format!("powrush-hs1-p2-{}", std::process::id()));
        let env = Env(std::env::var_os(shared::user_persist::USER_DIR_OVERRIDE_ENV), dir.clone());
        std::env::set_var(shared::user_persist::USER_DIR_OVERRIDE_ENV, &env.1);
        for (field, want) in [(",\"hide\":4,\"scrap\":2,\"skinning_xp\":30", (4, 2, 30)), ("", (0, 0, 0))] {
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            let live = dir.join("powrush_local_session.json");
            fs::write(&live, format!("{{{SS_CORE}{field}}}")).unwrap();
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, LocalSessionPersistPlugin))
                .init_resource::<SoftRbePool>().init_resource::<SoftPlayerRealm>()
                .init_resource::<FirstHarvestEpiphany>().init_resource::<HumanInventory>()
                .init_resource::<PersistentWeb>().init_resource::<CompanionBond>()
                .init_resource::<SkillXp>().init_resource::<crate::hunt_skin::Materials>();
            crate::test_env::single_thread(&mut app);
            app.update();
            app.update();
            let m = *app.world().resource::<crate::hunt_skin::Materials>();
            assert_eq!((m.hide, m.scrap, app.world().resource::<SkillXp>().xp[crate::skill_xp::SKINNING]), want, "{field}");
            app.world_mut().resource_mut::<crate::hunt_skin::Materials>().hide = 9;
            app.update();
            app.update();
            let saved: serde_json::Value = serde_json::from_slice(&fs::read(&live).unwrap()).unwrap();
            assert_eq!((saved["payload"]["hide"].as_u64(), saved["payload"]["scrap"].as_u64(), saved["payload"]["skinning_xp"].as_u64()), (Some(9), Some(u64::from(want.1)), Some(u64::from(want.2))), "{field}");
        }
        drop(env);
    }

    /// SESSION-LENIENT-1 (SS1): one bad optional value loads as absent; every other field is kept.
    #[test]
    fn ss1_one_bad_optional_field_keeps_the_rest_of_the_session() {
        let temp = TempSession::new("ss1");
        fs::write(&temp.path, ss_file(&[])).unwrap();
        let (good, reset) = read_session_blob_report(&temp.path).expect("a good file loads");
        assert_eq!(reset, 0, "a clean file resets nothing");
        assert_eq!((good.vitality, good.harvests, good.tends, good.realm, good.skills, good.combat_xp, good.difficulty), (2.0, 9, 4, Some(1), Some([1, 2, 3, 4]), Some(42), Some(2)));
        for (key, bad) in [
            ("thread_strength", "\"hot\""), ("companion_trust", "[1]"), ("skills", "\"x\""), ("skills", "[1,2,3]"), ("combat_xp", "-5"),
            ("combat_day", "1.5"), ("combat_day_hits", "\"many\""), ("difficulty", "300"), ("area_difficulty", "[1,2]"),
            ("area_difficulty", "{}"), ("area_clears", "[1,2,300]"),
        ] {
            fs::write(&temp.path, ss_file(&[(key, bad)])).unwrap();
            let (blob, reset) = read_session_blob_report(&temp.path).unwrap_or_else(|| panic!("{key}={bad} must keep the session"));
            let mut want = serde_json::to_value(&good).unwrap();
            want[key] = ss_absent(key);
            assert_eq!((reset, serde_json::to_value(&blob).unwrap()), (1, want), "{key}={bad}");
        }
    }

    /// SS2: every optional field bad at once still loads the core session, and the loader's own
    /// fallbacks apply (Sheltered, no clears, skills re-seeded from the counters).
    #[test]
    fn ss2_every_optional_field_bad_loads_the_core_session() {
        use crate::skill_xp::{XP_PER_GATHER as G, XP_PER_TEND as T};
        let temp = TempSession::new("ss2");
        let all: Vec<(&str, &str)> = SS_GOOD.iter().map(|(k, _)| (*k, "\"junk\"")).collect();
        fs::write(&temp.path, ss_file(&all).replace("\"whisper_lived\":true", "\"whisper_lived\":true,\"run_best\":\"x\"")).unwrap();
        let (b, reset) = read_session_blob_report(&temp.path).expect("optional damage never fails the file");
        assert_eq!(reset, 9, "run_best has its own reader and is not counted");
        assert_eq!((b.vitality, b.harvests, b.tends, b.realm, b.first_harvest_lived, b.whisper_lived, b.run_best), (2.0, 9, 4, Some(1), true, true, None));
        assert_eq!((b.thread_strength, b.companion_trust, b.skills, b.combat_xp, b.combat_day, b.combat_day_hits), (0.0, 0.0, None, None, None, None));
        assert_eq!(AreaDifficulty::from_save(b.difficulty, b.area_difficulty, b.area_clears), AreaDifficulty::default());
        assert_eq!(skills_with_combat_on_load(b.skills, b.combat_xp, b.harvests, b.tends), [9 * G, 4 * T, 0, 0, 0]);
        assert_eq!(load_blob_at(&temp.path).map(|b| b.harvests), Some(9), "the live file wins over a missing .bak");
    }

    /// SS3: damage to a core field, or to the JSON itself, is not leniently skipped: the live file
    /// fails and the load falls back to `.bak`.
    #[test]
    fn ss3_core_or_syntax_damage_still_fails_the_file() {
        let temp = TempSession::new("ss3");
        for text in [
            ss_file(&[]).replace("\"harvests\":9", "\"harvests\":\"x\""),
            ss_file(&[]).replace("\"vitality\":2.0", "\"vitality\":null"),
            ss_file(&[]).replace("\"first_harvest_lived\":true,", ""),
            ss_file(&[("skills", "\"x\"")]).replace("\"harvests\":9", "\"harvests\":-1"),
            format!("{{{SS_CORE},\"skills\":tru,\"combat_xp\":1}}"),
            ss_file(&[]).replace("\"combat_xp\":42", "\"combat_xp\" 42"),
            ss_file(&[])[..60].to_string(),
            "[]".into(), "null".into(), "\"x\"".into(),
        ] {
            fs::write(&temp.path, &text).unwrap();
            assert!(read_session_blob_report(&temp.path).is_none(), "must fail: {text}");
        }
        save_blob_at(&temp.path, &blob_with_trust(0.62));
        save_blob_at(&temp.path, &blob_with_trust(0.62));
        fs::write(&temp.path, ss_file(&[("skills", "\"x\"")]).replace("\"harvests\":9", "\"harvests\":\"x\"")).unwrap();
        assert!(trust_near(&load_blob_at(&temp.path).expect("last good bak"), 0.62), "a bad core field falls back to the last good copy");
    }

    /// SS4: a live file that needed a field reset is loaded, but never promoted over the last good `.bak`.
    #[test]
    fn ss4_a_reset_file_does_not_replace_the_good_bak() {
        let temp = TempSession::new("ss4");
        save_blob_at(&temp.path, &blob_with_trust(0.62));
        save_blob_at(&temp.path, &blob_with_trust(0.62));
        let bak = temp.path.with_extension("json.bak");
        let good_bak = fs::read(&bak).unwrap();
        fs::write(&temp.path, ss_file(&[("skills", "\"x\"")])).unwrap();
        assert!(!session_is_clean(&temp.path) && read_session_blob(&temp.path).is_some());
        save_blob_at(&temp.path, &blob_with_trust(0.41));
        assert_eq!(fs::read(&bak).unwrap(), good_bak, "the reset file was promoted over the good .bak");
        assert!(trust_near(&load_blob_at(&temp.path).unwrap(), 0.41));
        save_blob_at(&temp.path, &blob_with_trust(0.5));
        assert!(trust_near(&read_session_blob(&bak).unwrap(), 0.41), "a clean live file is still snapshotted");
    }

    /// SS5: the real boot read. A bad `difficulty` and a bad `combat_xp` cost only themselves.
    #[test]
    fn ss5_boot_load_keeps_progress_when_one_optional_field_is_bad() {
        struct Env(Option<std::ffi::OsString>, PathBuf);
        impl Drop for Env {
            fn drop(&mut self) {
                let key = shared::user_persist::USER_DIR_OVERRIDE_ENV;
                match self.0.take() { Some(v) => std::env::set_var(key, v), None => std::env::remove_var(key) }
                let _ = fs::remove_dir_all(&self.1);
            }
        }
        let _lock = crate::test_env::lock();
        let dir = std::env::temp_dir().join(format!("powrush-ss5-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let env = Env(std::env::var_os(shared::user_persist::USER_DIR_OVERRIDE_ENV), dir.clone());
        std::env::set_var(shared::user_persist::USER_DIR_OVERRIDE_ENV, &env.1);
        fs::write(dir.join("powrush_local_session.json"), ss_file(&[("difficulty", "300"), ("combat_xp", "\"x\"")])).unwrap();
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, LocalSessionPersistPlugin))
            .init_resource::<SoftRbePool>().init_resource::<SoftPlayerRealm>()
            .init_resource::<FirstHarvestEpiphany>().init_resource::<HumanInventory>()
            .init_resource::<PersistentWeb>().init_resource::<CompanionBond>()
            .init_resource::<SkillXp>().init_resource::<AreaDifficulty>();
        crate::test_env::single_thread(&mut app);
        app.update();
        let w = app.world();
        assert_eq!((w.resource::<SoftRbePool>().harvests, w.resource::<SoftRbePool>().tends, w.resource::<CompanionBond>().trust), (9, 4, 0.75));
        assert_eq!(w.resource::<SkillXp>().xp, [1, 2, 3, 4, 0, 0, 0, 0], "skills kept, the bad combat_xp loads as 0 (and no Skinning yet)");
        assert_eq!(*w.resource::<AreaDifficulty>(), AreaDifficulty::from_save(None, Some([1, 2, 3]), Some([4, 5, 6])), "the bad default tier is Sheltered; area marks and clears kept");
    }

    /// LOOT-PLUS-1 — plus1_drops, plus2_drops, and gear_temper roundtrip cleanly in powrush_local_session.json,
    /// older saves load as 0 / empty, and malformed optional fields reset leniently without losing the session.
    #[test]
    fn lp1_loot_plus_roundtrips_and_old_save_loads_zero() {
        let temp = TempSession::new("lp1-rt");
        let mut temper = std::collections::BTreeMap::new();
        temper.insert(crate::forge::FORGED_BLADE.to_string(), 3);
        save_blob_at(&temp.path, &SessionBlob {
            plus1_drops: Some(2),
            plus2_drops: Some(1),
            gear_temper: Some(temper.clone()),
            ..Default::default()
        });
        let loaded = load_blob_at(&temp.path).unwrap();
        let state = crate::loot_plus::LootPlusState::from_save(loaded.plus1_drops, loaded.plus2_drops, loaded.gear_temper);
        assert_eq!((state.plus1_drops, state.plus2_drops, state.temper_of(crate::forge::FORGED_BLADE)), (2, 1, 3));

        // Older save without LOOT-PLUS-1 fields loads cleanly at 0 / empty
        fs::write(&temp.path, r#"{"schema":"powrush_local_session_v1","vitality":1.0,"harmony":0.0,"joy":0.0,"harvests":1,"tends":1,"realm":0,"first_harvest_lived":true,"whisper_lived":true}"#).unwrap();
        let old = load_blob_at(&temp.path).unwrap();
        let old_state = crate::loot_plus::LootPlusState::from_save(old.plus1_drops, old.plus2_drops, old.gear_temper);
        assert_eq!(old_state, crate::loot_plus::LootPlusState::default());

        // Malformed gear_temper resets leniently while keeping core session
        fs::write(&temp.path, r#"{"schema":"powrush_local_session_v1","vitality":2.0,"harmony":0.0,"joy":0.0,"harvests":4,"tends":2,"realm":0,"first_harvest_lived":true,"whisper_lived":true,"plus1_drops":5,"gear_temper":"bad"}"#).unwrap();
        let (bad, reset) = read_session_blob_report(&temp.path).unwrap();
        assert_eq!((reset, bad.harvests, bad.plus1_drops, bad.gear_temper), (1, 4, Some(5), None));
    }

    /// SALVAGE-1 SV1-P1 — salvaged Bandages persist cleanly and older saves without `bandages` load 0.
    #[test]
    fn sv1_bandages_roundtrip_and_old_save_loads_zero() {
        let temp = TempSession::new("sv1-rt");
        save_blob_at(&temp.path, &SessionBlob {
            hide: Some(2),
            scrap: Some(4),
            ore: Some(1),
            bandages: Some(3),
            ..Default::default()
        });
        let loaded = load_blob_at(&temp.path).unwrap();
        let mats = crate::hunt_skin::loaded_materials_full(loaded.hide, loaded.scrap, loaded.ore, loaded.bandages);
        assert_eq!(mats, crate::hunt_skin::Materials { hide: 2, scrap: 4, ore: 1, bandages: 3, cells: 0 });

        // Older save without `bandages` loads cleanly at 0 while preserving Hide/Scrap/Ore.
        fs::write(&temp.path, r#"{"schema":"powrush_local_session_v1","vitality":1.0,"harmony":0.0,"joy":0.0,"harvests":1,"tends":1,"realm":0,"first_harvest_lived":true,"whisper_lived":true,"hide":2,"scrap":4,"ore":1}"#).unwrap();
        let old = load_blob_at(&temp.path).unwrap();
        let old_mats = crate::hunt_skin::loaded_materials_full(old.hide, old.scrap, old.ore, old.bandages);
        assert_eq!(old_mats, crate::hunt_skin::Materials { hide: 2, scrap: 4, ore: 1, bandages: 0, cells: 0 });
    }

    /// BANDAGE-USE-1 — using a Bandage mutates Materials, marks LocalSessionPersist dirty,
    /// and persists the decremented Bandage count into powrush_local_session.json.
    #[test]
    fn bu1_bandage_use_marks_dirty_and_persists_decremented_count() {
        let mut mats = crate::hunt_skin::Materials { bandages: 2, ..Default::default() };
        let mut combat = crate::combat_core::CombatState { player_taken: 75, ..Default::default() };
        let out = crate::salvage::use_bandage(&mut mats, &mut combat);
        assert_eq!(out, crate::salvage::BandageOutcome::Healed { actual: 60, hp_after: 185 });
        assert_eq!(mats.bandages, 1);

        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<SoftRbePool>()
            .init_resource::<SoftPlayerRealm>()
            .init_resource::<FirstHarvestEpiphany>()
            .init_resource::<PersistentWeb>()
            .init_resource::<CompanionBond>()
            .init_resource::<LocalSessionPersist>()
            .insert_resource(mats)
            .add_systems(Update, mark_dirty);
        app.update();
        app.world_mut().resource_mut::<LocalSessionPersist>().dirty = false;
        let used = crate::salvage::use_bandage(
            &mut app.world_mut().resource_mut::<crate::hunt_skin::Materials>(),
            &mut combat,
        );
        assert_eq!(used, crate::salvage::BandageOutcome::Healed { actual: 15, hp_after: 200 });
        app.update();
        assert!(app.world().resource::<LocalSessionPersist>().dirty, "consuming a Bandage must mark session dirty");

        let temp = TempSession::new("bu1-bandage");
        save_blob_at(&temp.path, &SessionBlob {
            bandages: Some(app.world().resource::<crate::hunt_skin::Materials>().bandages),
            ..Default::default()
        });
        let loaded = load_blob_at(&temp.path).unwrap();
        assert_eq!(loaded.bandages, Some(0));
    }

    /// SANCTUARY-GUIDE-SYNC-1 — Sanctuary quest progress and Mining Droid ownership round-trip cleanly,
    /// restoring mid-quest progress and keeping the owned droid safely stowed on reload.
    #[test]
    fn sgs1_persist_roundtrip_quests_and_droid() {
        let temp = TempSession::new("sgs1-rt");
        let mut q = crate::starting_quests::StartingQuestState::default();
        let mut mats = crate::hunt_skin::Materials::default();
        let mut gear = crate::forge::CraftedGear::default();
        let mut skills = SkillXp::default();
        q.accept_current(0, Some(&mats), Some(&gear), Some(&skills), None, None).unwrap();
        q.sync_progress(3, Some(&mats), Some(&gear), Some(&skills), None, None);
        q.complete_current(Some(&mut mats), Some(&mut gear), Some(&mut skills)).unwrap();
        q.accept_current(3, Some(&mats), Some(&gear), Some(&skills), None, None).unwrap();
        mats.ore += 1;
        q.sync_progress(3, Some(&mats), Some(&gear), Some(&skills), None, None);
        let saved = q.to_save();

        save_blob_at(&temp.path, &SessionBlob {
            ore: Some(mats.ore),
            sanctuary_quest_index: saved.quest_index,
            sanctuary_quest_phase: saved.phase,
            sanctuary_quest_progress: saved.progress,
            sanctuary_quest_completed: saved.completed.clone(),
            sanctuary_quest_mined: saved.mined,
            sanctuary_quest_forged: saved.forged,
            worker_droid_owned: Some(true),
            ..Default::default()
        });
        let loaded = load_blob_at(&temp.path).unwrap();
        assert_eq!(loaded.worker_droid_owned, Some(true));
        let restored = crate::starting_quests::StartingQuestState::from_save(
            crate::starting_quests::SanctuaryQuestSave {
                quest_index: loaded.sanctuary_quest_index,
                phase: loaded.sanctuary_quest_phase,
                progress: loaded.sanctuary_quest_progress,
                completed: loaded.sanctuary_quest_completed,
                mined: loaded.sanctuary_quest_mined,
                forged: loaded.sanctuary_quest_forged,
                ..Default::default()
            },
            Some(&mats),
            Some(&gear),
            Some(&skills),
        );
        assert_eq!(restored.quest_index, 1);
        assert_eq!(restored.phase, crate::starting_quests::QuestPhase::Active);
        assert_eq!(restored.progress, 1);
        assert_eq!(restored.completed_ids, vec!["sanctuary_lights"]);
        assert!(restored.mined_in_quest && !restored.forged_in_quest);
    }

    /// SANCTUARY-GUIDE-SYNC-1 — pre-Merge-69 save JSON without quest or droid fields loads cleanly
    /// with default Available quest 0 and unowned droid.
    #[test]
    fn sgs1_legacy_save_without_quest_or_droid_fields_loads_cleanly() {
        let temp = TempSession::new("sgs1-legacy");
        fs::write(
            &temp.path,
            r#"{"schema":"powrush_local_session_v1","vitality":5.0,"harmony":1.0,"joy":0.5,"harvests":3,"tends":3,"realm":0,"first_harvest_lived":true,"whisper_lived":true}"#,
        ).unwrap();
        let loaded = load_blob_at(&temp.path).expect("legacy save must load cleanly");
        assert_eq!(loaded.sanctuary_quest_index, None);
        assert_eq!(loaded.worker_droid_owned, None);
        let restored = crate::starting_quests::StartingQuestState::from_save(
            crate::starting_quests::SanctuaryQuestSave {
                quest_index: loaded.sanctuary_quest_index,
                phase: loaded.sanctuary_quest_phase,
                progress: loaded.sanctuary_quest_progress,
                completed: loaded.sanctuary_quest_completed,
                mined: loaded.sanctuary_quest_mined,
                forged: loaded.sanctuary_quest_forged,
                ..Default::default()
            },
            None, None, None,
        );
        assert_eq!(restored.quest_index, 0);
        assert_eq!(restored.phase, crate::starting_quests::QuestPhase::Available);
        assert_eq!(restored.progress, 0);
        assert!(restored.completed_ids.is_empty());
    }

    /// SANCTUARY-GUIDE-SYNC-1 r2 (Clerk RETURN 7888367486): save/reload through the real session file keeps
    /// every pre-accept baseline, so pre-accept tends (Quest 1), ore/blade (Quest 2) and an already-down
    /// predator or Threshold Sentry (Quest 3) still do not advance the quest after reload; post-load work does.
    #[test]
    fn sgs1_reload_preserves_pre_accept_baselines_for_q1_q2_q3() {
        use crate::starting_quests::{QuestPhase, StartingQuestState};
        let roundtrip = |label: &str, q: &StartingQuestState| -> StartingQuestState {
            let temp = TempSession::new(label);
            let s = q.to_save();
            save_blob_at(&temp.path, &SessionBlob {
                sanctuary_quest_index: s.quest_index, sanctuary_quest_phase: s.phase, sanctuary_quest_progress: s.progress,
                sanctuary_quest_completed: s.completed.clone(), sanctuary_quest_mined: s.mined, sanctuary_quest_forged: s.forged,
                sanctuary_quest_tends_at_accept: s.tends_at_accept, sanctuary_quest_ore_at_accept: s.ore_at_accept,
                sanctuary_quest_mining_xp_at_accept: s.mining_xp_at_accept, sanctuary_quest_crafted_at_accept: s.crafted_at_accept,
                sanctuary_quest_smithing_xp_at_accept: s.smithing_xp_at_accept,
                sanctuary_quest_predator_down_at_accept: s.predator_down_at_accept, sanctuary_quest_sentry_down_at_accept: s.sentry_down_at_accept,
                ..Default::default()
            });
            let l = load_blob_at(&temp.path).expect("saved session loads");
            StartingQuestState::from_save(crate::starting_quests::SanctuaryQuestSave {
                quest_index: l.sanctuary_quest_index, phase: l.sanctuary_quest_phase, progress: l.sanctuary_quest_progress,
                completed: l.sanctuary_quest_completed, mined: l.sanctuary_quest_mined, forged: l.sanctuary_quest_forged,
                tends_at_accept: l.sanctuary_quest_tends_at_accept, ore_at_accept: l.sanctuary_quest_ore_at_accept,
                mining_xp_at_accept: l.sanctuary_quest_mining_xp_at_accept, crafted_at_accept: l.sanctuary_quest_crafted_at_accept,
                smithing_xp_at_accept: l.sanctuary_quest_smithing_xp_at_accept,
                predator_down_at_accept: l.sanctuary_quest_predator_down_at_accept, sentry_down_at_accept: l.sanctuary_quest_sentry_down_at_accept,
            }, None, None, None)
        };

        // Quest 1: 2 pre-accept tends, accept (0/3), 1 post-accept tend (1/3), save, reload; tends restored to 3.
        let mats = crate::hunt_skin::Materials::default();
        let gear = crate::forge::CraftedGear::default();
        let skills = SkillXp::default();
        let up = crate::combat_core::CombatState::default();
        let sd = crate::droid::DroidState::default();
        let mut q1 = StartingQuestState::default();
        q1.accept_current(2, Some(&mats), Some(&gear), Some(&skills), Some(&up), Some(&sd)).unwrap();
        q1.sync_progress(3, Some(&mats), Some(&gear), Some(&skills), Some(&up), Some(&sd));
        assert_eq!((q1.progress, q1.phase), (1, QuestPhase::Active));
        let mut r1 = roundtrip("sgs1-r2-q1", &q1);
        r1.sync_progress(3, Some(&mats), Some(&gear), Some(&skills), Some(&up), Some(&sd));
        assert_eq!((r1.progress, r1.phase), (1, QuestPhase::Active), "reload keeps the 1 post-accept tend and adds no pre-accept tend");
        let mut fresh1 = StartingQuestState::default();
        fresh1.accept_current(2, Some(&mats), Some(&gear), Some(&skills), Some(&up), Some(&sd)).unwrap();
        let mut rf1 = roundtrip("sgs1-r2-q1-zero", &fresh1);
        rf1.sync_progress(2, Some(&mats), Some(&gear), Some(&skills), Some(&up), Some(&sd));
        assert_eq!((rf1.progress, rf1.phase), (0, QuestPhase::Active), "pre-accept tends do not advance Quest 1 after reload");
        rf1.sync_progress(3, Some(&mats), Some(&gear), Some(&skills), Some(&up), Some(&sd));
        assert_eq!((rf1.progress, rf1.phase), (1, QuestPhase::Active), "one new tend after reload -> 1/3");

        // Quest 2: pre-accept ore, Mining XP, blade and Smithing XP; accept, save, reload, tick -> still 0.
        let mut q = StartingQuestState::default();
        let mut m2 = crate::hunt_skin::Materials { ore: 3, ..Default::default() };
        let mut g2 = crate::forge::CraftedGear::default();
        g2.add(crate::forge::FORGED_BLADE);
        let mut s2 = SkillXp::default();
        s2.xp[crate::skill_xp::MINING] = 20;
        s2.xp[crate::skill_xp::SMITHING] = 20;
        for _ in 0..1 {
            q.accept_current(0, Some(&m2), Some(&g2), Some(&s2), Some(&up), Some(&sd)).unwrap();
            q.sync_progress(3, Some(&m2), Some(&g2), Some(&s2), Some(&up), Some(&sd));
            q.complete_current(Some(&mut m2), Some(&mut g2), Some(&mut s2)).unwrap();
        }
        q.accept_current(3, Some(&m2), Some(&g2), Some(&s2), Some(&up), Some(&sd)).unwrap();
        assert_eq!(q.current_quest().unwrap().id, "ore_and_steel");
        let mut r2 = roundtrip("sgs1-r2-q2", &q);
        r2.sync_progress(3, Some(&m2), Some(&g2), Some(&s2), Some(&up), Some(&sd));
        assert_eq!((r2.progress, r2.phase), (0, QuestPhase::Active), "pre-accept ore/blade do not advance Quest 2 after reload");
        m2.ore += 1;
        r2.sync_progress(3, Some(&m2), Some(&g2), Some(&s2), Some(&up), Some(&sd));
        assert_eq!((r2.progress, r2.phase), (1, QuestPhase::Active), "ore mined after reload counts");
        g2.add(crate::forge::FORGED_BLADE);
        r2.sync_progress(3, Some(&m2), Some(&g2), Some(&s2), Some(&up), Some(&sd));
        assert_eq!((r2.progress, r2.phase), (2, QuestPhase::ReadyToTurnIn), "blade forged after reload counts");

        // Quest 3: predator and Sentry already down at accept; reload keeps them uncredited.
        let mut q3 = r2.clone();
        q3.complete_current(Some(&mut m2), Some(&mut g2), Some(&mut s2)).unwrap();
        assert_eq!(q3.current_quest().unwrap().id, "edge_of_the_reach");
        let down = crate::combat_core::CombatState { predator_taken: crate::combat_core::HEALTH, ..Default::default() };
        let sentry_down = crate::droid::DroidState { taken: crate::combat_core::HEALTH, ..Default::default() };
        q3.accept_current(3, Some(&m2), Some(&g2), Some(&s2), Some(&down), Some(&sentry_down)).unwrap();
        let mut r3 = roundtrip("sgs1-r2-q3", &q3);
        r3.sync_progress(3, Some(&m2), Some(&g2), Some(&s2), Some(&down), Some(&sentry_down));
        assert_eq!((r3.progress, r3.phase), (0, QuestPhase::Active), "already-down foes do not complete Quest 3 after reload");
        r3.sync_progress(3, Some(&m2), Some(&g2), Some(&s2), Some(&up), Some(&sd));
        assert_eq!((r3.progress, r3.phase), (0, QuestPhase::Active), "foes back up: still 0/1");
        r3.sync_progress(3, Some(&m2), Some(&g2), Some(&s2), Some(&up), Some(&sentry_down));
        assert_eq!((r3.progress, r3.phase), (1, QuestPhase::ReadyToTurnIn), "a freshly downed Sentry after reload completes Quest 3");
        let mut r3b = roundtrip("sgs1-r2-q3b", &q3);
        r3b.sync_progress(3, Some(&m2), Some(&g2), Some(&s2), Some(&up), Some(&sd));
        r3b.sync_progress(3, Some(&m2), Some(&g2), Some(&s2), Some(&down), Some(&sd));
        assert_eq!((r3b.progress, r3b.phase), (1, QuestPhase::ReadyToTurnIn), "a freshly downed predator after reload completes Quest 3");
    }

    /// SAVE-SCHEMA-1 pre/post golden: the exact same player state saved by old code
    /// (flat legacy SessionBlob JSON) and by new code (versioned SaveEnvelope) loads
    /// to identical in-game resource state.
    #[test]
    fn save_schema_1_pre_post_golden_legacy_vs_envelope_identical_state() {
        struct Env(Option<std::ffi::OsString>, PathBuf);
        impl Drop for Env {
            fn drop(&mut self) {
                let key = shared::user_persist::USER_DIR_OVERRIDE_ENV;
                match self.0.take() {
                    Some(v) => std::env::set_var(key, v),
                    None => std::env::remove_var(key),
                }
                let _ = fs::remove_dir_all(&self.1);
            }
        }
        let _lock = crate::test_env::lock();
        let dir = std::env::temp_dir().join(format!("powrush-ss1-golden-{}", std::process::id()));
        let env = Env(
            std::env::var_os(shared::user_persist::USER_DIR_OVERRIDE_ENV),
            dir.clone(),
        );
        std::env::set_var(shared::user_persist::USER_DIR_OVERRIDE_ENV, &env.1);

        let blob = SessionBlob {
            vitality: 7.5,
            harmony: 4.25,
            joy: 2.5,
            harvests: 14,
            tends: 6,
            realm: Some(2),
            first_harvest_lived: true,
            whisper_lived: true,
            thread_strength: 0.72,
            companion_trust: 0.85,
            skills: Some([120, 80, 40, 20]),
            combat_xp: Some(55),
            combat_day: Some(20450),
            combat_day_hits: Some(3),
            hide: Some(8),
            scrap: Some(12),
            ore: Some(9),
            bandages: Some(4),
            skinning_xp: Some(35),
            mining_xp: Some(45),
            smithing_xp: Some(25),
            korrath_honor_fragments: Some(2),
            bladehold_blade_claimed: Some(true),
            ..Default::default()
        };

        let boot_and_snapshot = |raw_bytes: &[u8]| {
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            let live = dir.join("powrush_local_session.json");
            fs::write(&live, raw_bytes).unwrap();
            let mut app = App::new();
            app.add_plugins((
                MinimalPlugins,
                crate::sim_tick::SimTickPlugin,
                LocalSessionPersistPlugin,
            ))
            .init_resource::<SoftRbePool>()
            .init_resource::<SoftPlayerRealm>()
            .init_resource::<FirstHarvestEpiphany>()
            .init_resource::<HumanInventory>()
            .init_resource::<PersistentWeb>()
            .init_resource::<CompanionBond>()
            .init_resource::<SkillXp>()
            .init_resource::<crate::hunt_skin::Materials>()
            .init_resource::<crate::bladehold::BladeholdState>();
            crate::test_env::single_thread(&mut app);
            app.update();
            let w = app.world();
            let pool = w.resource::<SoftRbePool>();
            let realm = w.resource::<SoftPlayerRealm>();
            let harv = w.resource::<FirstHarvestEpiphany>();
            let web = w.resource::<PersistentWeb>();
            let bond = w.resource::<CompanionBond>();
            let skills = w.resource::<SkillXp>();
            let mats = *w.resource::<crate::hunt_skin::Materials>();
            let bh = w.resource::<crate::bladehold::BladeholdState>();
            let persist = w.resource::<LocalSessionPersist>();
            (
                (pool.vitality, pool.harmony, pool.joy, pool.harvests, pool.tends),
                realm.current,
                (harv.first_harvest_lived, persist.whisper_lived),
                (web.thread_strength, bond.trust),
                (skills.xp, skills.combat_day, skills.combat_day_hits),
                (mats.hide, mats.scrap, mats.ore, mats.bandages),
                (bh.honor_fragments, bh.blade_claimed),
            )
        };

        // Pre: flat legacy SessionBlob JSON (old code format).
        let legacy_json = serde_json::to_vec_pretty(&blob).unwrap();
        let pre_state = boot_and_snapshot(&legacy_json);

        // Post: versioned SaveEnvelope JSON (new code format).
        let envelope = SaveEnvelope::new(
            SESSION_SAVE_KIND,
            SimClock::default(),
            SimRngBank::default(),
            blob,
        );
        let envelope_json = serde_json::to_vec_pretty(&envelope).unwrap();
        let post_state = boot_and_snapshot(&envelope_json);

        assert_eq!(pre_state, post_state, "legacy and envelope saves must load to identical in-game state");
        drop(env);
    }

    /// SAVE-SCHEMA-1 golden fixtures load losslessly through the real session loader.
    #[test]
    fn save_schema_1_golden_fixtures_load_via_session_loader() {
        let temp = TempSession::new("ss1-fixtures");

        fs::write(
            &temp.path,
            include_bytes!("../../tests/fixtures/save-schema-1/legacy_schema_string.json"),
        )
        .unwrap();
        let a = load_blob_at(&temp.path).expect("legacy schema string fixture");
        assert_eq!(a.schema, "powrush_local_session_v1");
        assert!((a.vitality - 6.5).abs() < 1e-6);
        assert_eq!((a.harvests, a.tends, a.realm), (11, 4, Some(1)));
        assert_eq!((a.hide, a.scrap, a.ore, a.bandages), (Some(5), Some(9), Some(7), Some(3)));

        fs::write(
            &temp.path,
            include_bytes!("../../tests/fixtures/save-schema-1/legacy_unversioned.json"),
        )
        .unwrap();
        let b = load_blob_at(&temp.path).expect("legacy unversioned fixture");
        assert_eq!(b.schema, "powrush_local_session_v1");
        assert!((b.vitality - 3.25).abs() < 1e-6);
        assert_eq!((b.harvests, b.tends, b.realm), (5, 2, Some(0)));
    }

    /// SAVE-SCHEMA-1: save -> load -> save yields identical bytes and preserves SimClock + SimRngBank.
    #[test]
    fn save_schema_1_envelope_roundtrip_and_sim_tick_continuity() {
        let temp = TempSession::new("ss1-roundtrip");
        let mut clock = SimClock::default();
        clock.step_micros(225_000); // 4 ticks + 25_000 us
        let mut rng = SimRngBank::new(0x0102_0304_0506_0708);
        let _ = rng.stream("loot").next_u64();
        let _ = rng.stream("combat").next_u64();

        let mut expected_rng = rng.clone();
        let want_loot = expected_rng.stream("loot").next_u64();
        let want_combat = expected_rng.stream("combat").next_u64();

        let env = SaveEnvelope::new(SESSION_SAVE_KIND, clock, rng, blob_with_trust(0.77));
        assert!(save_envelope_at(&temp.path, &env));
        let bytes_first = fs::read(&temp.path).unwrap();

        let loaded = match load_envelope_at(&temp.path) {
            SessionLoadOutcome::Loaded(e, origin, 0) => {
                assert_eq!(origin, LoadOrigin::CurrentEnvelope);
                *e
            }
            _ => panic!("expected clean Loaded envelope"),
        };
        assert_eq!(loaded.sim_clock.tick(), 4);
        assert_eq!(loaded.sim_clock.accumulator_micros(), 25_000);

        assert!(save_envelope_at(&temp.path, &loaded));
        let bytes_second = fs::read(&temp.path).unwrap();
        assert_eq!(bytes_first, bytes_second, "save -> load -> save must produce identical bytes");

        let mut resumed_rng = loaded.sim_rng;
        assert_eq!(resumed_rng.stream("loot").next_u64(), want_loot);
        assert_eq!(resumed_rng.stream("combat").next_u64(), want_combat);
    }

    /// SAVE-SCHEMA-1: SimClockRes and SimRngRes round-trip through real Bevy App save and reload.
    #[test]
    fn save_schema_1_sim_clock_and_rng_survive_app_save_load() {
        struct Env(Option<std::ffi::OsString>, PathBuf);
        impl Drop for Env {
            fn drop(&mut self) {
                let key = shared::user_persist::USER_DIR_OVERRIDE_ENV;
                match self.0.take() {
                    Some(v) => std::env::set_var(key, v),
                    None => std::env::remove_var(key),
                }
                let _ = fs::remove_dir_all(&self.1);
            }
        }
        let _lock = crate::test_env::lock();
        let dir = std::env::temp_dir().join(format!("powrush-ss1-sim-app-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let env = Env(
            std::env::var_os(shared::user_persist::USER_DIR_OVERRIDE_ENV),
            dir.clone(),
        );
        std::env::set_var(shared::user_persist::USER_DIR_OVERRIDE_ENV, &env.1);

        let (saved_tick, saved_accum, want_loot, want_combat) = {
            let mut app = App::new();
            app.add_plugins((
                MinimalPlugins,
                crate::sim_tick::SimTickPlugin,
                LocalSessionPersistPlugin,
            ))
            .init_resource::<SoftRbePool>()
            .init_resource::<SoftPlayerRealm>()
            .init_resource::<FirstHarvestEpiphany>()
            .init_resource::<HumanInventory>()
            .init_resource::<PersistentWeb>()
            .init_resource::<CompanionBond>();
            crate::test_env::single_thread(&mut app);
            app.update();
            app.world_mut()
                .resource_mut::<crate::sim_tick::SimClockRes>()
                .clock
                .step_micros(325_000); // 6 ticks + 25_000 us
            let mut rng_clone = {
                let mut r = app
                    .world_mut()
                    .resource_mut::<crate::sim_tick::SimRngRes>();
                let _ = r.bank.stream("loot").next_u64();
                let _ = r.bank.stream("combat").next_u64();
                r.bank.clone()
            };
            let wl = rng_clone.stream("loot").next_u64();
            let wc = rng_clone.stream("combat").next_u64();
            app.world_mut().resource_mut::<SoftRbePool>().harvests = 9;
            app.update();
            app.update();
            let sc = &app.world().resource::<crate::sim_tick::SimClockRes>().clock;
            (sc.tick(), sc.accumulator_micros(), wl, wc)
        };

        let mut app2 = App::new();
        app2.add_plugins((
            MinimalPlugins,
            crate::sim_tick::SimTickPlugin,
            LocalSessionPersistPlugin,
        ))
        .init_resource::<SoftRbePool>()
        .init_resource::<SoftPlayerRealm>()
        .init_resource::<FirstHarvestEpiphany>()
        .init_resource::<HumanInventory>()
        .init_resource::<PersistentWeb>()
        .init_resource::<CompanionBond>();
        crate::test_env::single_thread(&mut app2);
        app2.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::ZERO,
        ));
        app2.update();

        let sc2 = &app2.world().resource::<crate::sim_tick::SimClockRes>().clock;
        assert_eq!(sc2.tick(), saved_tick);
        assert_eq!(sc2.accumulator_micros(), saved_accum);
        let mut sr2 = app2
            .world_mut()
            .resource_mut::<crate::sim_tick::SimRngRes>();
        assert_eq!(sr2.bank.stream("loot").next_u64(), want_loot);
        assert_eq!(sr2.bank.stream("combat").next_u64(), want_combat);
        drop(env);
    }

    /// SAVE-SCHEMA-1: future-version save is refused on load and never overwritten on save.
    #[test]
    fn save_schema_1_future_version_refused_and_file_untouched() {
        struct Env(Option<std::ffi::OsString>, PathBuf);
        impl Drop for Env {
            fn drop(&mut self) {
                let key = shared::user_persist::USER_DIR_OVERRIDE_ENV;
                match self.0.take() {
                    Some(v) => std::env::set_var(key, v),
                    None => std::env::remove_var(key),
                }
                let _ = fs::remove_dir_all(&self.1);
            }
        }
        let _lock = crate::test_env::lock();
        let dir = std::env::temp_dir().join(format!("powrush-ss1-future-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let env = Env(
            std::env::var_os(shared::user_persist::USER_DIR_OVERRIDE_ENV),
            dir.clone(),
        );
        std::env::set_var(shared::user_persist::USER_DIR_OVERRIDE_ENV, &env.1);

        let live = dir.join("powrush_local_session.json");
        let future_bytes = include_bytes!("../../tests/fixtures/save-schema-1/future_v99.json");
        fs::write(&live, future_bytes).unwrap();

        assert!(matches!(
            load_envelope_at(&live),
            SessionLoadOutcome::RefusedNewerVersion {
                found: 99,
                max_supported: 1
            }
        ));
        assert!(!save_blob_at(&live, &blob_with_trust(0.5)));
        assert_eq!(fs::read(&live).unwrap(), future_bytes);

        let mut app = App::new();
        app.add_plugins((MinimalPlugins, LocalSessionPersistPlugin))
            .init_resource::<SoftRbePool>()
            .init_resource::<SoftPlayerRealm>()
            .init_resource::<FirstHarvestEpiphany>()
            .init_resource::<HumanInventory>()
            .init_resource::<PersistentWeb>()
            .init_resource::<CompanionBond>();
        crate::test_env::single_thread(&mut app);
        app.update();
        assert!(app.world().resource::<LocalSessionPersist>().refused_newer_version);
        app.world_mut().resource_mut::<SoftRbePool>().harvests = 123;
        app.update();
        app.update();
        assert_eq!(
            fs::read(&live).unwrap(),
            future_bytes,
            "future-version save must remain byte-for-byte untouched after app updates"
        );
        drop(env);
    }

    /// SAVE-SCHEMA-1: legacy v0 backup (<name>.v0.bak) is written before first migration overwrite.
    #[test]
    fn save_schema_1_legacy_v0_backup_written_before_migration_overwrite() {
        let temp = TempSession::new("ss1-v0-bak");
        let legacy_bytes =
            include_bytes!("../../tests/fixtures/save-schema-1/legacy_schema_string.json");
        fs::write(&temp.path, legacy_bytes).unwrap();

        let v0_bak = save_schema::legacy_backup_path(&temp.path, 0);
        assert!(!v0_bak.exists(), "no v0 backup before migration save");

        let mut blob = load_blob_at(&temp.path).expect("load legacy");
        blob.harvests = 42;
        assert!(save_blob_at(&temp.path, &blob));

        assert!(v0_bak.is_file(), "v0 backup must be written before first migration overwrite");
        assert_eq!(
            fs::read(&v0_bak).unwrap(),
            legacy_bytes,
            "v0 backup must match original legacy file bytes"
        );
        let live_json: serde_json::Value =
            serde_json::from_slice(&fs::read(&temp.path).unwrap()).unwrap();
        assert_eq!(live_json["format"], save_schema::SAVE_ENVELOPE_FORMAT);
        assert_eq!(live_json["schema_version"], save_schema::SAVE_SCHEMA_VERSION);
        assert_eq!(live_json["payload"]["harvests"], 42);

        // Subsequent save must not overwrite the original v0 backup.
        blob.harvests = 77;
        assert!(save_blob_at(&temp.path, &blob));
        assert_eq!(fs::read(&v0_bak).unwrap(), legacy_bytes);
    }

    /// INTENT-SEAM-1: Unbound reward claim persists through SAVE-SCHEMA-1 envelope and blocks replay.
    #[test]
    fn intent_seam_1_unbound_claim_persists_and_blocks_replay() {
        let temp = TempSession::new("is1-unbound-replay");
        let mut st = crate::starting_quests::StartingQuestState::default();
        st.accept_unbound();
        for i in 0..3 {
            assert!(st.recover_unbound_cache(true, i));
        }
        let mut gear = crate::forge::CraftedGear::default();
        let mut skills = SkillXp::default();

        assert!(matches!(
            st.turn_in_unbound(Some(&mut gear), None, None, Some(&mut skills)),
            crate::quest_unbound::UnboundTurnIn::Completed { .. }
        ));
        assert_eq!(gear.count(crate::quest_unbound::REWARD_ITEM), 1);
        assert_eq!(skills.xp[crate::skill_xp::SMITHING], 40);

        let (phase, progress, mask) = st.unbound_to_save();
        let blob = SessionBlob {
            unbound_quest_phase: phase,
            unbound_quest_progress: progress,
            unbound_quest_caches: mask,
            claimed_rewards: st.claimed_rewards_to_save(),
            smithing_xp: Some(skills.xp[crate::skill_xp::SMITHING]),
            crafted_gear: Some(gear.items.clone()),
            ..SessionBlob::default()
        };
        assert!(save_blob_at(&temp.path, &blob));

        let loaded = load_blob_at(&temp.path).expect("reload save envelope");
        assert!(
            loaded
                .claimed_rewards
                .as_ref()
                .is_some_and(|v| v.contains(&"reward:unbound-salvage".to_string())),
            "claimed_rewards must survive SAVE-SCHEMA-1 round-trip"
        );

        let mut restored = crate::starting_quests::StartingQuestState::default();
        restored.restore_unbound(
            loaded.unbound_quest_phase,
            loaded.unbound_quest_progress,
            loaded.unbound_quest_caches,
        );
        restored.restore_claimed_rewards(loaded.claimed_rewards.clone());

        // Even if phase is forced back to ReadyToTurnIn, persisted claimed_rewards blocks replay.
        restored.unbound_phase = crate::starting_quests::QuestPhase::ReadyToTurnIn;
        assert_eq!(
            restored.turn_in_unbound(Some(&mut gear), None, None, Some(&mut skills)),
            crate::quest_unbound::UnboundTurnIn::NotReady
        );
        assert_eq!(gear.count(crate::quest_unbound::REWARD_ITEM), 1);
        assert_eq!(skills.xp[crate::skill_xp::SMITHING], 40);

        // Old save without claimed_rewards (phase = 3) still loads cleanly and blocks replay.
        let mut legacy_restored = crate::starting_quests::StartingQuestState::default();
        legacy_restored.restore_unbound(Some(3), Some(3), Some(0b111));
        legacy_restored.restore_claimed_rewards(None);
        legacy_restored.unbound_phase = crate::starting_quests::QuestPhase::ReadyToTurnIn;
        assert_eq!(
            legacy_restored.turn_in_unbound(Some(&mut gear), None, None, Some(&mut skills)),
            crate::quest_unbound::UnboundTurnIn::NotReady
        );
    }

    #[test]
    fn pc1_save_reload_mid_count_never_replays_or_skips_and_old_saves_default_zero() {
        use shared::economy_intent::{
            migrate_legacy_power_cell_state, PowerCellRollOutcome, PowerCellSource,
        };
        const FIXED_SEED: u64 = 0x2026_1229_0000_0002;
        let temp = TempSession::new("pc2-mid-stream");

        // 1. Pre-PC1 old save without cells, threshold_sentry_kills, or power_cell_roll_* loads as 0.
        let legacy_json = r#"{"vitality":1.0,"harmony":1.0,"joy":1.0,"harvests":2,"tends":1,"realm":1,"first_harvest_lived":true,"whisper_lived":true,"hide":2,"scrap":4,"ore":1,"bandages":1}"#;
        fs::write(&temp.path, legacy_json).expect("write legacy save");
        let old = load_blob_at(&temp.path).expect("load legacy save");
        let old_mats = crate::hunt_skin::loaded_materials_with_cells(
            old.hide,
            old.scrap,
            old.ore,
            old.bandages,
            old.cells,
        );
        assert_eq!(old_mats.cells, 0, "old save loads with 0 cells");
        assert_eq!(old.threshold_sentry_kills, 0, "old save loads with 0 sentry kills");
        assert_eq!(
            migrate_legacy_power_cell_state(
                old.threshold_sentry_kills,
                old.power_cell_roll_ordinal,
                old.power_cell_dry_kills,
            ),
            (0, 0)
        );

        // 2. Legacy POWER-CELL-1 save with threshold_sentry_kills = 3 migrates to (ordinal=3, dry=3).
        let pc1_json = r#"{"vitality":1.0,"harmony":1.0,"joy":1.0,"harvests":2,"tends":1,"realm":1,"first_harvest_lived":true,"whisper_lived":true,"cells":1,"threshold_sentry_kills":3}"#;
        fs::write(&temp.path, pc1_json).expect("write pc1 save");
        let pc1 = load_blob_at(&temp.path).expect("load pc1 save");
        assert_eq!(pc1.cells, Some(1));
        assert_eq!(pc1.threshold_sentry_kills, 3);
        assert_eq!(pc1.power_cell_roll_ordinal, None);
        assert_eq!(pc1.power_cell_dry_kills, None);
        assert_eq!(
            migrate_legacy_power_cell_state(
                pc1.threshold_sentry_kills,
                pc1.power_cell_roll_ordinal,
                pc1.power_cell_dry_kills,
            ),
            (3, 3)
        );

        // 3. Mid-stream save/reload across 24 kills (saving at kill 5 and kill 9) neither replays nor skips.
        let mut mats = crate::hunt_skin::Materials::default();
        let mut rolls = crate::hunt_skin::PowerCellRollState::default();
        let mut seq = String::new();
        for step in 1..=24u64 {
            let out = crate::hunt_skin::roll_power_cell_drop(
                &mut mats,
                &mut rolls,
                PowerCellSource::ThresholdSentry,
                FIXED_SEED,
            );
            seq.push(match out {
                PowerCellRollOutcome::Dropped => 'D',
                PowerCellRollOutcome::Missed => '.',
                PowerCellRollOutcome::CapRefused => 'C',
            });
            if step == 5 || step == 9 {
                let blob = SessionBlob {
                    cells: Some(mats.cells),
                    power_cell_roll_ordinal: Some(rolls.ordinal),
                    power_cell_dry_kills: Some(rolls.dry_kills),
                    ..SessionBlob::default()
                };
                assert!(save_blob_at(&temp.path, &blob));
                let reloaded = load_blob_at(&temp.path).expect("reload mid-stream");
                mats = crate::hunt_skin::loaded_materials_with_cells(
                    reloaded.hide,
                    reloaded.scrap,
                    reloaded.ore,
                    reloaded.bandages,
                    reloaded.cells,
                );
                let (ord, dry) = migrate_legacy_power_cell_state(
                    reloaded.threshold_sentry_kills,
                    reloaded.power_cell_roll_ordinal,
                    reloaded.power_cell_dry_kills,
                );
                rolls = crate::hunt_skin::PowerCellRollState { ordinal: ord, dry_kills: dry };
                assert_eq!(rolls.ordinal, step);
            }
        }
        assert_eq!(seq, "........DD..D...D...D.DD");
        assert_eq!((rolls.ordinal, rolls.dry_kills, mats.cells), (24, 0, 7));
    }

    #[test]
    fn pc1_every_sentry_kill_step_marks_save_dirty() {
        use shared::economy_intent::{PowerCellRollOutcome, PowerCellSource, MATERIAL_CAP};

        let mut app = App::new();
        app.insert_resource(SoftRbePool::default())
            .insert_resource(SoftPlayerRealm::default())
            .insert_resource(FirstHarvestEpiphany::default())
            .insert_resource(PersistentWeb::default())
            .insert_resource(CompanionBond::default())
            .insert_resource(crate::hunt_skin::Materials::default())
            .insert_resource(crate::hunt_skin::ThresholdSentryKills::default())
            .insert_resource(crate::hunt_skin::PowerCellRollState::default())
            .insert_resource(LocalSessionPersist {
                loaded: true,
                dirty: false,
                ..LocalSessionPersist::default()
            })
            .add_systems(Update, mark_dirty);

        app.update();
        app.world_mut().resource_mut::<LocalSessionPersist>().dirty = false;

        // Steps 1..=8 on DEFAULT_WORLD_SEED include 7 misses and 1 drop; every step marks dirty.
        for step in 1..=8u64 {
            {
                let mut mats = *app.world().resource::<crate::hunt_skin::Materials>();
                let mut rolls = *app.world().resource::<crate::hunt_skin::PowerCellRollState>();
                let _ = crate::hunt_skin::roll_power_cell_drop(
                    &mut mats,
                    &mut rolls,
                    PowerCellSource::ThresholdSentry,
                    shared::sim_tick::DEFAULT_WORLD_SEED,
                );
                *app.world_mut().resource_mut::<crate::hunt_skin::Materials>() = mats;
                *app.world_mut().resource_mut::<crate::hunt_skin::PowerCellRollState>() = rolls;
            }
            app.update();
            assert!(
                app.world().resource::<LocalSessionPersist>().dirty,
                "roll step {step} must mark save dirty"
            );
            app.world_mut().resource_mut::<LocalSessionPersist>().dirty = false;
        }

        // Cap-refused roll also marks save dirty because ordinal advances.
        app.world_mut().resource_mut::<crate::hunt_skin::Materials>().cells = MATERIAL_CAP;
        *app.world_mut().resource_mut::<crate::hunt_skin::PowerCellRollState>() =
            crate::hunt_skin::PowerCellRollState { ordinal: 7, dry_kills: 7 };
        app.update();
        app.world_mut().resource_mut::<LocalSessionPersist>().dirty = false;
        {
            let mut mats = *app.world().resource::<crate::hunt_skin::Materials>();
            let mut rolls = *app.world().resource::<crate::hunt_skin::PowerCellRollState>();
            let out = crate::hunt_skin::roll_power_cell_drop(
                &mut mats,
                &mut rolls,
                PowerCellSource::ThresholdSentry,
                shared::sim_tick::DEFAULT_WORLD_SEED,
            );
            assert_eq!(out, PowerCellRollOutcome::CapRefused);
            assert_eq!(rolls.ordinal, 8);
            *app.world_mut().resource_mut::<crate::hunt_skin::Materials>() = mats;
            *app.world_mut().resource_mut::<crate::hunt_skin::PowerCellRollState>() = rolls;
        }
        app.update();
        assert!(
            app.world().resource::<LocalSessionPersist>().dirty,
            "cap-refused roll must mark save dirty"
        );
    }

    #[test]
    fn intent_seam_2_salvage_and_equip_moves_mark_save_dirty() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(SoftRbePool::default())
            .insert_resource(SoftPlayerRealm::default())
            .insert_resource(FirstHarvestEpiphany::default())
            .insert_resource(PersistentWeb::default())
            .insert_resource(CompanionBond::default())
            .insert_resource(crate::hunt_skin::Materials::default())
            .insert_resource(crate::forge::CraftedGear::default())
            .insert_resource(crate::loot_plus::LootPlusState::default())
            .insert_resource(LocalSessionPersist {
                loaded: true,
                dirty: false,
                ..LocalSessionPersist::default()
            })
            .add_systems(Update, mark_dirty);

        {
            let mut g = app.world_mut().resource_mut::<crate::forge::CraftedGear>();
            g.add(crate::forge::FORGED_BLADE);
        }
        app.update();
        app.world_mut().resource_mut::<LocalSessionPersist>().dirty = false;

        // Equip move via cycle_all_equipped marks save dirty.
        {
            let mut g = app.world_mut().resource_mut::<crate::forge::CraftedGear>();
            assert!(crate::human_inventory::cycle_all_equipped(None, Some(&mut g)));
        }
        app.update();
        assert!(app.world().resource::<LocalSessionPersist>().dirty);
        app.world_mut().resource_mut::<LocalSessionPersist>().dirty = false;

        // Salvage via execute_salvage marks save dirty.
        {
            let mut g = app.world_mut().resource_mut::<crate::forge::CraftedGear>().clone();
            let mut m = *app.world().resource::<crate::hunt_skin::Materials>();
            let target = crate::salvage::SalvageTarget::Crafted {
                name: crate::forge::FORGED_BLADE.into(),
                temper: 0,
                equipped: true,
            };
            let out = crate::salvage::execute_salvage(&target, Some(&mut g), None, None, &mut m);
            assert_eq!(
                out,
                crate::salvage::SalvageOutcome::Salvaged(crate::salvage::SalvageYield {
                    scrap: 1,
                    bandages: 1
                })
            );
            *app.world_mut().resource_mut::<crate::forge::CraftedGear>() = g;
            *app.world_mut().resource_mut::<crate::hunt_skin::Materials>() = m;
        }
        app.update();
        assert!(app.world().resource::<LocalSessionPersist>().dirty);
    }

    /// POWER-CELL-2: a saved ordinal at u64::MAX wraps to 0 without panicking, and the real
    /// persistence systems load it, mark that roll dirty, save it and load the wrapped value.
    #[test]
    fn pc2_saved_ordinal_u64_max_wraps_to_zero_and_marks_save_dirty() {
        use crate::hunt_skin::{Materials, PowerCellRollState};
        use bevy::ecs::system::RunSystemOnce;
        use shared::economy_intent::{PowerCellRollOutcome, PowerCellSource};

        struct Env(Option<std::ffi::OsString>, PathBuf);
        impl Drop for Env {
            fn drop(&mut self) {
                let key = shared::user_persist::USER_DIR_OVERRIDE_ENV;
                match self.0.take() {
                    Some(v) => std::env::set_var(key, v),
                    None => std::env::remove_var(key),
                }
                let _ = fs::remove_dir_all(&self.1);
            }
        }
        fn session_app() -> App {
            let mut app = App::new();
            app.add_plugins(MinimalPlugins)
                .init_resource::<LocalSessionPersist>()
                .init_resource::<SoftRbePool>()
                .init_resource::<SoftPlayerRealm>()
                .init_resource::<FirstHarvestEpiphany>()
                .init_resource::<HumanInventory>()
                .init_resource::<PersistentWeb>()
                .init_resource::<CompanionBond>()
                .init_resource::<Materials>()
                .init_resource::<PowerCellRollState>()
                .add_systems(Startup, load_local_session)
                .add_systems(Update, mark_dirty);
            crate::test_env::single_thread(&mut app);
            app
        }

        let _lock = crate::test_env::lock();
        let dir = std::env::temp_dir().join(format!("powrush-pc2-wrap-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp session dir");
        let env = Env(std::env::var_os(shared::user_persist::USER_DIR_OVERRIDE_ENV), dir.clone());
        std::env::set_var(shared::user_persist::USER_DIR_OVERRIDE_ENV, &env.1);
        let live = persist_path();
        assert_eq!(live, dir.join("powrush_local_session.json"));

        // DEFAULT_WORLD_SEED at ordinal u64::MAX: Heartwood and Rival rolls drop; the arena
        // Sentry roll misses. The miss changes no material, so only the roll state can dirty it.
        for (source, want, want_cells, want_dry) in [
            (PowerCellSource::ThresholdSentry, PowerCellRollOutcome::Dropped, 3, 0),
            (PowerCellSource::ArenaThresholdSentry, PowerCellRollOutcome::Missed, 2, 3),
            (PowerCellSource::ArenaRivalDefender, PowerCellRollOutcome::Dropped, 3, 0),
        ] {
            let blob = SessionBlob {
                cells: Some(2),
                power_cell_roll_ordinal: Some(u64::MAX),
                power_cell_dry_kills: Some(2),
                ..SessionBlob::default()
            };
            assert!(save_blob_at(&live, &blob));

            let mut app = session_app();
            app.update();
            app.update();
            app.world_mut().resource_mut::<LocalSessionPersist>().dirty = false;
            app.update();
            assert!(!app.world().resource::<LocalSessionPersist>().dirty, "quiet frame stays clean");
            assert_eq!(
                *app.world().resource::<PowerCellRollState>(),
                PowerCellRollState { ordinal: u64::MAX, dry_kills: 2 }
            );
            let mut mats = *app.world().resource::<Materials>();
            assert_eq!(mats.cells, 2);

            let rolled = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let mut rolls = app.world_mut().resource_mut::<PowerCellRollState>();
                crate::hunt_skin::roll_power_cell_drop(
                    &mut mats,
                    &mut rolls,
                    source,
                    shared::sim_tick::DEFAULT_WORLD_SEED,
                )
            }));
            let outcome = rolled.expect("rolling at u64::MAX must not panic");
            assert_eq!(outcome, want, "{source:?}");
            assert_eq!(
                *app.world().resource::<PowerCellRollState>(),
                PowerCellRollState { ordinal: 0, dry_kills: want_dry },
                "{source:?}"
            );
            assert_eq!(mats.cells, want_cells, "{source:?}");

            // Only PowerCellRollState is stored before this frame, so the dirty flag proves
            // mark_dirty sees the wrapped roll state itself.
            app.update();
            assert!(
                app.world().resource::<LocalSessionPersist>().dirty,
                "{source:?}: wrapped roll must mark save dirty"
            );

            *app.world_mut().resource_mut::<Materials>() = mats;
            app.world_mut()
                .run_system_once(save_local_session)
                .expect("save_local_session runs");
            let saved = load_blob_at(&live).expect("read saved wrapped roll");
            assert_eq!(saved.power_cell_roll_ordinal, Some(0), "{source:?}");
            assert_eq!(saved.power_cell_dry_kills, Some(want_dry), "{source:?}");
            assert_eq!(saved.cells, Some(want_cells), "{source:?}");

            let mut reloaded = session_app();
            reloaded.update();
            assert_eq!(
                *reloaded.world().resource::<PowerCellRollState>(),
                PowerCellRollState { ordinal: 0, dry_kills: want_dry },
                "{source:?}"
            );
            assert_eq!(reloaded.world().resource::<Materials>().cells, want_cells);
        }
        drop(env);
    }

    #[test]
    fn cr1_old_save_loads_locked_with_empty_rack_and_reload_mid_drain_does_not_dupe() {
        use crate::cell_rack::{drain_one, sync_rack, CellRackState, DrainOutcome};
        use crate::endgame_loop::{EndgameState, ExpeditionId};
        use crate::hunt_skin::Materials;
        use bevy::ecs::system::RunSystemOnce;

        struct Env(Option<std::ffi::OsString>, PathBuf);
        impl Drop for Env {
            fn drop(&mut self) {
                let key = shared::user_persist::USER_DIR_OVERRIDE_ENV;
                match self.0.take() {
                    Some(v) => std::env::set_var(key, v),
                    None => std::env::remove_var(key),
                }
                let _ = fs::remove_dir_all(&self.1);
            }
        }
        fn session_app() -> App {
            let mut app = App::new();
            app.add_plugins(MinimalPlugins)
                .init_resource::<LocalSessionPersist>()
                .init_resource::<SoftRbePool>()
                .init_resource::<SoftPlayerRealm>()
                .init_resource::<FirstHarvestEpiphany>()
                .init_resource::<HumanInventory>()
                .init_resource::<PersistentWeb>()
                .init_resource::<CompanionBond>()
                .init_resource::<Materials>()
                .init_resource::<CellRackState>()
                .add_systems(Startup, load_local_session)
                .add_systems(Update, (mark_dirty, crate::cell_rack::mark_rack_dirty).chain());
            crate::test_env::single_thread(&mut app);
            app
        }
        fn rack(app: &App) -> (bool, u32, bool) {
            let r = app.world().resource::<CellRackState>();
            (r.unlocked, r.cells, r.refill_credited)
        }

        let _lock = crate::test_env::lock();
        let dir = std::env::temp_dir().join(format!("powrush-cr1-rack-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp session dir");
        let env = Env(std::env::var_os(shared::user_persist::USER_DIR_OVERRIDE_ENV), dir.clone());
        std::env::set_var(shared::user_persist::USER_DIR_OVERRIDE_ENV, &env.1);
        let live = persist_path();

        // Old save: written before CELL-RACK-1, with no rack keys, even after a Vault clear.
        let old = SessionBlob { cells: Some(4), ..SessionBlob::default() };
        assert!(save_blob_at(&live, &old));
        // Strip the rack keys so the file is byte-for-byte an older save without them.
        let mut v: serde_json::Value = serde_json::from_str(&fs::read_to_string(&live).unwrap()).unwrap();
        fn strip(v: &mut serde_json::Value) {
            if let Some(o) = v.as_object_mut() {
                o.retain(|k, _| !k.starts_with("cell_rack"));
                for (_, c) in o.iter_mut() { strip(c); }
            }
        }
        strip(&mut v);
        fs::write(&live, serde_json::to_string(&v).unwrap()).unwrap();
        assert!(!fs::read_to_string(&live).unwrap().contains("cell_rack"), "old save has no rack keys");
        let mut app = session_app();
        app.update();
        assert_eq!(rack(&app), (false, 0, false), "old save loads locked with 0 in the rack");
        assert_eq!(app.world().resource::<Materials>().cells, 4);
        // The saved Vault full clear then unlocks it once, through the existing expedition state.
        let mut eg = EndgameState::default();
        let mut g = crate::guild_group::GroupState::default();
        eg.complete_expedition(ExpeditionId::ThresholdSentryVault, &mut g, 1_700_000_000);
        let p = eg.expeditions[ExpeditionId::ThresholdSentryVault.index()];
        {
            let mut r = app.world_mut().resource_mut::<CellRackState>();
            sync_rack(&mut r, p.total_clears, p.weekly_cleared);
        }
        assert_eq!(rack(&app), (true, 10, true));
        app.update();
        assert!(app.world().resource::<LocalSessionPersist>().dirty, "unlock marks the save dirty");

        // Mid-drain: 3 cells drained, saved, reloaded.
        for _ in 0..3 {
            let mut r = *app.world().resource::<CellRackState>();
            let mut m = *app.world().resource::<Materials>();
            assert_eq!(drain_one(&mut r, &mut m), DrainOutcome::Drained);
            *app.world_mut().resource_mut::<CellRackState>() = r;
            *app.world_mut().resource_mut::<Materials>() = m;
        }
        assert_eq!(rack(&app), (true, 7, true));
        assert_eq!(app.world().resource::<Materials>().cells, 7);
        app.world_mut().resource_mut::<LocalSessionPersist>().dirty = true;
        app.world_mut().run_system_once(save_local_session).expect("save runs");
        let saved = load_blob_at(&live).expect("read saved rack");
        assert_eq!((saved.cell_rack_unlocked, saved.cell_rack_cells, saved.cell_rack_refill_credited), (Some(true), Some(7), Some(true)));
        assert_eq!(saved.cells, Some(7));

        for _ in 0..2 {
            let mut reloaded = session_app();
            reloaded.update();
            assert_eq!(rack(&reloaded), (true, 7, true), "reload keeps the mid-drain rack");
            assert_eq!(reloaded.world().resource::<Materials>().cells, 7, "reload does not replay or dupe");
            // Syncing again with the same saved weekly clear changes nothing.
            let mut r = *reloaded.world().resource::<CellRackState>();
            sync_rack(&mut r, p.total_clears, p.weekly_cleared);
            assert_eq!((r.unlocked, r.cells), (true, 7));
        }
        drop(env);
    }
}
