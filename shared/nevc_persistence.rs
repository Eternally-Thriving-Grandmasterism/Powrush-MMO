// shared/nevc_persistence.rs
// Phase 7 — NEVC Persistence & Session Continuity
//
// Durable record for per-player Net Eternal Valence Contribution.
// Survives restarts and reconnects while keeping Compassion-gate recovery open.
//
// AG-SML v1.0 | PATSAGi Councils | info@Rathor.ai
// Thunder locked in. Yoi ⚡

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

use crate::nevc_adapter::ContributionClass;

/// Minimal durable NEVC record per player.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NevcPlayerRecord {
    pub player_id: u64,
    /// Running score (mean of discrete samples).
    pub score: f64,
    pub class: ContributionClass,
    pub sample_count: usize,
    /// Unix seconds of last update.
    pub last_updated: u64,
}

impl NevcPlayerRecord {
    pub fn new(player_id: u64) -> Self {
        Self {
            player_id,
            score: 0.0,
            class: ContributionClass::ZombiePartition,
            sample_count: 0,
            last_updated: now_secs(),
        }
    }

    pub fn is_contributor(&self) -> bool {
        self.class.is_contributor()
    }

    /// Apply a new sample score into the running mean and refresh class.
    pub fn absorb_sample(&mut self, sample_score: f64) {
        let n = self.sample_count as f64;
        self.score = if n == 0.0 {
            sample_score
        } else {
            (self.score * n + sample_score) / (n + 1.0)
        };
        self.sample_count += 1;
        self.class = ContributionClass::from_score(self.score);
        self.last_updated = now_secs();
    }
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// In-memory store of durable records with optional sovereign file backend.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct NevcPersistenceStore {
    pub records: std::collections::HashMap<u64, NevcPlayerRecord>,
}

impl NevcPersistenceStore {
    pub fn new() -> Self {
        Self {
            records: std::collections::HashMap::new(),
        }
    }

    pub fn get(&self, player_id: u64) -> Option<&NevcPlayerRecord> {
        self.records.get(&player_id)
    }

    pub fn get_mut(&mut self, player_id: u64) -> &mut NevcPlayerRecord {
        self.records
            .entry(player_id)
            .or_insert_with(|| NevcPlayerRecord::new(player_id))
    }

    pub fn class_of(&self, player_id: u64) -> ContributionClass {
        self.records
            .get(&player_id)
            .map(|r| r.class)
            .unwrap_or(ContributionClass::ZombiePartition)
    }

    pub fn absorb(&mut self, player_id: u64, sample_score: f64) -> &NevcPlayerRecord {
        let rec = self.get_mut(player_id);
        rec.absorb_sample(sample_score);
        rec
    }

    /// Sovereign-mode JSON file path helper.
    pub fn default_path() -> PathBuf {
        PathBuf::from("data/nevc_persistence.json")
    }

    pub fn save_to_file(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        fs::write(path, json).map_err(|e| e.to_string())
    }

    pub fn load_from_file(path: &Path) -> Result<Self, String> {
        if !path.exists() {
            return Ok(Self::new());
        }
        let data = fs::read_to_string(path).map_err(|e| e.to_string())?;
        serde_json::from_str(&data).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn absorb_positive_becomes_contributor() {
        let mut store = NevcPersistenceStore::new();
        store.absorb(1, 0.8);
        assert!(store.class_of(1).is_contributor());
        assert_eq!(store.get(1).unwrap().sample_count, 1);
    }

    #[test]
    fn absorb_negative_stays_zombie() {
        let mut store = NevcPersistenceStore::new();
        store.absorb(2, -1.5);
        assert!(!store.class_of(2).is_contributor());
    }

    #[test]
    fn running_mean_updates() {
        let mut store = NevcPersistenceStore::new();
        store.absorb(3, 1.0);
        store.absorb(3, 0.0);
        let rec = store.get(3).unwrap();
        assert_eq!(rec.sample_count, 2);
        assert!((rec.score - 0.5).abs() < 1e-9);
    }

    // NEVC-PERSIST-TESTS-1: round-trip, corruption and edge-case cover. Tests only.

    /// Fresh scratch dir under the OS temp dir; removed by the caller.
    fn scratch(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!(
            "powrush-npt1-{tag}-{}-{nanos}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn same_record(a: &NevcPlayerRecord, b: &NevcPlayerRecord) {
        assert_eq!(a.player_id, b.player_id);
        assert_eq!(a.score.to_bits(), b.score.to_bits(), "score {} vs {}", a.score, b.score);
        assert_eq!(a.class, b.class);
        assert_eq!(a.sample_count, b.sample_count);
        assert_eq!(a.last_updated, b.last_updated);
    }

    fn same_store(a: &NevcPersistenceStore, b: &NevcPersistenceStore) {
        assert_eq!(a.records.len(), b.records.len());
        for (id, rec) in &a.records {
            same_record(rec, b.records.get(id).expect("record kept"));
        }
    }

    fn sample_store() -> NevcPersistenceStore {
        let mut store = NevcPersistenceStore::new();
        store.absorb(0, 0.5);
        store.absorb(7, -1.25);
        store.absorb(7, 0.25);
        store.absorb(u64::MAX, 2.0);
        store
    }

    #[test]
    fn npt1_new_record_defaults() {
        let before = now_secs();
        let rec = NevcPlayerRecord::new(42);
        let after = now_secs();
        assert_eq!(rec.player_id, 42);
        assert_eq!(rec.score, 0.0);
        assert_eq!(rec.class, ContributionClass::ZombiePartition);
        assert!(!rec.is_contributor());
        assert_eq!(rec.sample_count, 0);
        assert!(before <= rec.last_updated && rec.last_updated <= after);
    }

    #[test]
    fn npt2_first_sample_is_taken_exactly_and_class_follows_the_sign() {
        for (sample, contributor) in [
            (0.0, false),
            (-0.0, false),
            (f64::MIN_POSITIVE, true),
            (1.0e-12, true),
            (-1.0e-12, false),
            (0.8, true),
            (-1.5, false),
        ] {
            let mut rec = NevcPlayerRecord::new(1);
            rec.absorb_sample(sample);
            assert_eq!(rec.score.to_bits(), sample.to_bits(), "sample {sample}");
            assert_eq!(rec.sample_count, 1);
            assert_eq!(rec.is_contributor(), contributor, "sample {sample}");
        }
    }

    #[test]
    fn npt3_running_mean_and_class_flip() {
        let mut rec = NevcPlayerRecord::new(1);
        rec.absorb_sample(1.0);
        assert!(rec.is_contributor());
        rec.absorb_sample(-3.0); // mean -1.0
        assert_eq!(rec.score, -1.0);
        assert!(!rec.is_contributor());
        rec.absorb_sample(2.0); // (-1.0 * 2 + 2.0) / 3 = 0.0 -> not a contributor
        assert_eq!(rec.score, 0.0);
        assert!(!rec.is_contributor());
        rec.absorb_sample(4.0); // (0.0 * 3 + 4.0) / 4 = 1.0
        assert_eq!(rec.score, 1.0);
        assert!(rec.is_contributor());
        assert_eq!(rec.sample_count, 4);
    }

    #[test]
    fn npt4_mean_is_order_independent_for_exact_values() {
        let samples = [0.5, -0.25, 1.0, 0.75];
        let mut a = NevcPlayerRecord::new(1);
        let mut b = NevcPlayerRecord::new(1);
        for s in samples {
            a.absorb_sample(s);
        }
        for s in samples.iter().rev() {
            b.absorb_sample(*s);
        }
        assert_eq!(a.score, 0.5);
        assert_eq!(b.score, 0.5);
        assert_eq!(a.class, b.class);
    }

    #[test]
    fn npt5_last_updated_never_goes_backwards() {
        let mut rec = NevcPlayerRecord::new(1);
        let first = rec.last_updated;
        rec.absorb_sample(0.1);
        assert!(rec.last_updated >= first);
    }

    #[test]
    fn npt6_reads_do_not_insert_and_get_mut_does() {
        let mut store = NevcPersistenceStore::new();
        assert!(store.get(9).is_none());
        assert_eq!(store.class_of(9), ContributionClass::ZombiePartition);
        assert!(store.records.is_empty(), "get and class_of do not insert");
        let rec = store.get_mut(9);
        assert_eq!(rec.player_id, 9);
        assert_eq!(rec.sample_count, 0);
        assert_eq!(store.records.len(), 1);
        store.get_mut(9).sample_count = 3;
        assert_eq!(store.get_mut(9).sample_count, 3, "get_mut keeps an existing record");
        assert_eq!(store.records.len(), 1);
    }

    #[test]
    fn npt7_absorb_touches_only_its_own_player() {
        let mut store = NevcPersistenceStore::new();
        store.absorb(1, 1.0);
        store.absorb(2, -1.0);
        store.absorb(1, 0.0);
        assert_eq!(store.get(1).unwrap().sample_count, 2);
        assert_eq!(store.get(2).unwrap().sample_count, 1);
        assert_eq!(store.get(2).unwrap().score, -1.0);
        assert_eq!(store.records.len(), 2);
        let returned = store.absorb(3, 0.4);
        assert_eq!(returned.player_id, 3);
        assert_eq!(returned.sample_count, 1);
    }

    #[test]
    fn npt8_default_is_empty_and_default_path_is_pinned() {
        assert!(NevcPersistenceStore::default().records.is_empty());
        assert!(NevcPersistenceStore::new().records.is_empty());
        assert_eq!(
            NevcPersistenceStore::default_path(),
            PathBuf::from("data/nevc_persistence.json")
        );
    }

    #[test]
    fn npt9_store_json_round_trip_keeps_every_record() {
        let store = sample_store();
        let json = serde_json::to_string(&store).unwrap();
        // u64 map keys are written as JSON strings, including the extremes.
        assert!(json.contains("\"0\":"));
        assert!(json.contains("\"18446744073709551615\":"));
        let back: NevcPersistenceStore = serde_json::from_str(&json).unwrap();
        same_store(&store, &back);
    }

    #[test]
    fn npt10_file_round_trip_creates_parents_and_overwrites() {
        let dir = scratch("roundtrip");
        let path = dir.join("a").join("b").join("nevc.json");
        let store = sample_store();
        store.save_to_file(&path).unwrap();
        let back = NevcPersistenceStore::load_from_file(&path).unwrap();
        same_store(&store, &back);
        // A second save replaces the first; it does not merge.
        let mut smaller = NevcPersistenceStore::new();
        smaller.absorb(5, 0.5);
        smaller.save_to_file(&path).unwrap();
        let back = NevcPersistenceStore::load_from_file(&path).unwrap();
        same_store(&smaller, &back);
        // Saving what was loaded keeps the content.
        back.save_to_file(&path).unwrap();
        same_store(&smaller, &NevcPersistenceStore::load_from_file(&path).unwrap());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn npt11_missing_file_loads_empty_and_creates_nothing() {
        let dir = scratch("missing");
        let path = dir.join("nope").join("nevc.json");
        let store = NevcPersistenceStore::load_from_file(&path).unwrap();
        assert!(store.records.is_empty());
        assert!(!path.exists());
        assert!(!dir.join("nope").exists());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn npt12_corrupt_files_are_errors_not_panics() {
        let dir = scratch("corrupt");
        let good = serde_json::to_string_pretty(&sample_store()).unwrap();
        let truncated = good[..good.len() / 2].to_string();
        let cases = [
            "".to_string(),
            " ".to_string(),
            "{".to_string(),
            "null".to_string(),
            "[]".to_string(),
            "{}".to_string(),
            truncated,
            r#"{"records":{"1":{"player_id":1,"score":0.5,"class":"Hero","sample_count":1,"last_updated":0}}}"#.to_string(),
            r#"{"records":{"1":{"player_id":1,"score":0.5,"class":"ZombiePartition","sample_count":1}}}"#.to_string(),
            r#"{"records":{"-1":{"player_id":1,"score":0.5,"class":"ZombiePartition","sample_count":1,"last_updated":0}}}"#.to_string(),
            r#"{"records":{"1":{"player_id":1,"score":null,"class":"ZombiePartition","sample_count":1,"last_updated":0}}}"#.to_string(),
            r#"{"records":{"1":{"player_id":1,"score":0.5,"class":"ZombiePartition","sample_count":-1,"last_updated":0}}}"#.to_string(),
        ];
        for (i, raw) in cases.iter().enumerate() {
            let path = dir.join(format!("case{i}.json"));
            fs::write(&path, raw).unwrap();
            assert!(
                NevcPersistenceStore::load_from_file(&path).is_err(),
                "case {i} loaded: {raw:?}"
            );
            assert_eq!(&fs::read_to_string(&path).unwrap(), raw, "load never rewrites");
        }
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn npt13_unknown_extra_fields_are_ignored_on_load() {
        let raw = r#"{"records":{"4":{"player_id":4,"score":0.5,"class":"ActiveEternalContributor","sample_count":2,"last_updated":10,"future":1}},"version":2}"#;
        let store: NevcPersistenceStore = serde_json::from_str(raw).unwrap();
        let rec = store.get(4).unwrap();
        assert_eq!(rec.sample_count, 2);
        assert_eq!(rec.last_updated, 10);
        assert!(rec.is_contributor());
    }

    #[test]
    fn npt14_directory_paths_are_errors_not_panics() {
        let dir = scratch("dirs");
        // Loading a directory is an error.
        assert!(NevcPersistenceStore::load_from_file(&dir).is_err());
        // Saving below a regular file cannot make the parent; the file is untouched.
        let blocker = dir.join("blocker");
        fs::write(&blocker, "keep").unwrap();
        let err = sample_store().save_to_file(&blocker.join("nevc.json"));
        assert!(err.is_err());
        assert_eq!(fs::read_to_string(&blocker).unwrap(), "keep");
        // Saving onto an existing directory path is an error.
        let target = dir.join("is_a_dir");
        fs::create_dir_all(&target).unwrap();
        assert!(sample_store().save_to_file(&target).is_err());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn npt15_loaded_record_keeps_absorbing_from_where_it_left_off() {
        // Restart / reconnect: the running mean continues across a save and load.
        let dir = scratch("continue");
        let path = dir.join("nevc.json");
        let mut store = NevcPersistenceStore::new();
        store.absorb(1, 1.0);
        store.absorb(1, 0.0);
        store.save_to_file(&path).unwrap();
        let mut back = NevcPersistenceStore::load_from_file(&path).unwrap();
        back.absorb(1, 2.0); // (0.5 * 2 + 2.0) / 3 = 1.0
        let rec = back.get(1).unwrap();
        assert_eq!(rec.sample_count, 3);
        assert_eq!(rec.score, 1.0);
        assert!(rec.is_contributor());
        fs::remove_dir_all(&dir).unwrap();
    }
}
