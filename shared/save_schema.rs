//! SAVE-SCHEMA-1: canonical versioned save envelope and migration chain.
//!
//! Second authority-seam card from docs/NET_CANON.md and docs/SYSTEMS_SPINE.md section 14.
//! Pure Rust in `shared/` with no Bevy dependency.
//!
//! Chosen version style:
//! - Top-level envelope `SaveEnvelope<T>` with `format: "powrush.save"`,
//!   monotonic integer `schema_version: u32` (current: `SAVE_SCHEMA_VERSION = 1`),
//!   optional `kind: String`, SIM-TICK-1 `sim_clock: SimClock` and
//!   `sim_rng: SimRngBank`, and domain `payload: T`.
//! - Step-by-step migration chain (`vN -> vN+1`) over `serde_json::Value`.
//! - Lossless detection and v0 -> v1 migration of all four existing legacy
//!   save formats written by the client today:
//!     1. `schema: String` (e.g. `"powrush_local_session_v1"`)
//!     2. `v: u16` / integer `v` (e.g. `"v": 1`)
//!     3. `schema: u32` / integer `schema` (e.g. `"schema": 1`)
//!     4. Unversioned JSON object (no top-level version marker)
//! - Refusal of any `schema_version > SAVE_SCHEMA_VERSION` with a clear error,
//!   leaving the file untouched.
//! - Backup-before-migration helper writing `<name>.v<from>.bak` before the
//!   first migration overwrite of a legacy or older-version save file.

use std::ffi::OsString;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::sim_tick::{SimClock, SimRngBank};

/// Canonical format marker for versioned save envelopes.
pub const SAVE_ENVELOPE_FORMAT: &str = "powrush.save";

/// Current canonical save envelope schema version.
pub const SAVE_SCHEMA_VERSION: u32 = 1;

/// Versioned save envelope carrying simulation clock, RNG bank, and domain payload.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SaveEnvelope<T> {
    /// Format identifier (`SAVE_ENVELOPE_FORMAT`).
    pub format: String,
    /// Monotonic integer schema version (current: `SAVE_SCHEMA_VERSION`).
    pub schema_version: u32,
    /// Logical save kind (for example `"local_session"`).
    #[serde(default)]
    pub kind: String,
    /// SIM-TICK-1 fixed simulation clock state.
    #[serde(default)]
    pub sim_clock: SimClock,
    /// SIM-TICK-1 seeded deterministic RNG bank state.
    #[serde(default)]
    pub sim_rng: SimRngBank,
    /// Domain-specific save payload.
    pub payload: T,
}

impl<T> SaveEnvelope<T> {
    /// Constructs a current-version save envelope.
    pub fn new(
        kind: impl Into<String>,
        sim_clock: SimClock,
        sim_rng: SimRngBank,
        payload: T,
    ) -> Self {
        Self {
            format: SAVE_ENVELOPE_FORMAT.to_string(),
            schema_version: SAVE_SCHEMA_VERSION,
            kind: kind.into(),
            sim_clock,
            sim_rng,
            payload,
        }
    }
}

/// Legacy pre-envelope JSON save formats recognized by the shared loader.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LegacyFormat {
    /// Top-level `"schema"` string (e.g. `"powrush_local_session_v1"`).
    SchemaString(String),
    /// Top-level `"v"` integer (e.g. `"v": 1`).
    IntegerV(u64),
    /// Top-level `"schema"` integer (e.g. `"schema": 1`).
    IntegerSchema(u64),
    /// JSON object with no top-level version marker.
    Unversioned,
}

/// Provenance of a loaded save envelope.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadOrigin {
    /// Loaded directly from a current-version canonical envelope.
    CurrentEnvelope,
    /// Migrated from an older canonical envelope version.
    MigratedEnvelope { from_version: u32 },
    /// Migrated from a pre-envelope legacy save (treated as version 0).
    MigratedLegacy(LegacyFormat),
}

impl LoadOrigin {
    /// Returns true if the loaded file was migrated from an older or legacy format.
    pub fn was_migrated(&self) -> bool {
        !matches!(self, Self::CurrentEnvelope)
    }

    /// Returns the source schema version (0 for pre-envelope legacy saves).
    pub fn source_version(&self) -> u32 {
        match self {
            Self::CurrentEnvelope => SAVE_SCHEMA_VERSION,
            Self::MigratedEnvelope { from_version } => *from_version,
            Self::MigratedLegacy(_) => 0,
        }
    }
}

/// Result of inspecting a save file's version header without deserializing its payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveVersionInfo {
    /// Canonical envelope with an integer `schema_version`.
    Envelope { version: u32 },
    /// Pre-envelope legacy save (schema version 0).
    Legacy(LegacyFormat),
}

/// Result of loading and migrating a save file through the shared loader.
#[derive(Debug, Clone, PartialEq)]
pub struct LoadedSave<T> {
    pub envelope: SaveEnvelope<T>,
    pub origin: LoadOrigin,
}

/// Errors returned by the versioned save loader and migration chain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveLoadError {
    /// Input bytes were not valid JSON.
    InvalidJson(String),
    /// Root JSON value was not a JSON object.
    InvalidJsonObject,
    /// Save carries a `schema_version` newer than `max_supported`.
    NewerVersion { found: u32, max_supported: u32 },
    /// Envelope had a missing or non-integer `schema_version`.
    InvalidVersion(String),
    /// Migration chain lacked a `from -> to` step.
    MissingMigration { from: u32, to: u32 },
    /// A migration step rejected the input shape.
    MigrationFailed {
        from: u32,
        to: u32,
        reason: String,
    },
    /// Migrated envelope failed to deserialize into `SaveEnvelope<T>`.
    PayloadDeserialize(String),
}

impl fmt::Display for SaveLoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidJson(e) => write!(f, "invalid save JSON: {e}"),
            Self::InvalidJsonObject => write!(f, "save root must be a JSON object"),
            Self::NewerVersion {
                found,
                max_supported,
            } => write!(
                f,
                "save schema_version {found} is newer than max supported version {max_supported}; refusing to load or overwrite"
            ),
            Self::InvalidVersion(reason) => write!(f, "invalid save schema_version: {reason}"),
            Self::MissingMigration { from, to } => {
                write!(f, "missing save migration step v{from} -> v{to}")
            }
            Self::MigrationFailed { from, to, reason } => {
                write!(f, "save migration v{from} -> v{to} failed: {reason}")
            }
            Self::PayloadDeserialize(e) => write!(f, "failed to deserialize save payload: {e}"),
        }
    }
}

impl std::error::Error for SaveLoadError {}

/// Errors returned when writing a save envelope with legacy backup and version guard.
#[derive(Debug)]
pub enum SaveWriteError {
    /// Refused to overwrite an existing file with a newer schema version.
    RefusedNewerVersion { found: u32, max_supported: u32 },
    /// Failed to serialize the save envelope to JSON.
    Serialize(String),
    /// Failed to create the pre-migration backup copy.
    BackupIo { path: PathBuf, error: std::io::Error },
    /// Failed to write the new save file.
    WriteIo { path: PathBuf, error: std::io::Error },
}

impl fmt::Display for SaveWriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RefusedNewerVersion {
                found,
                max_supported,
            } => write!(
                f,
                "refusing to overwrite save with newer schema_version {found} (max supported {max_supported})"
            ),
            Self::Serialize(e) => write!(f, "failed to serialize save envelope: {e}"),
            Self::BackupIo { path, error } => {
                write!(f, "failed to write pre-migration backup {}: {error}", path.display())
            }
            Self::WriteIo { path, error } => {
                write!(f, "failed to write save file {}: {error}", path.display())
            }
        }
    }
}

impl std::error::Error for SaveWriteError {}

/// One step in a forward migration chain (`vN -> vN+1`).
pub type MigrateFn = fn(Value, &str) -> Result<Value, SaveLoadError>;

/// Registered migration step from `from_version` to `to_version`.
#[derive(Debug, Clone, Copy)]
pub struct MigrationStep {
    pub from_version: u32,
    pub to_version: u32,
    pub apply: MigrateFn,
}

/// Built-in v0 -> v1 migration: wraps any legacy JSON object losslessly into a
/// v1 `SaveEnvelope` with default `SimClock` and `SimRngBank`.
pub fn migrate_v0_to_v1(raw: Value, kind: &str) -> Result<Value, SaveLoadError> {
    let Value::Object(obj) = raw else {
        return Err(SaveLoadError::InvalidJsonObject);
    };
    let payload = if obj.get("format").and_then(Value::as_str) == Some(SAVE_ENVELOPE_FORMAT)
        && obj.contains_key("payload")
    {
        obj.get("payload").cloned().unwrap_or(Value::Object(Map::new()))
    } else {
        Value::Object(obj)
    };
    let sim_clock = serde_json::to_value(SimClock::default()).map_err(|e| {
        SaveLoadError::MigrationFailed {
            from: 0,
            to: 1,
            reason: e.to_string(),
        }
    })?;
    let sim_rng = serde_json::to_value(SimRngBank::default()).map_err(|e| {
        SaveLoadError::MigrationFailed {
            from: 0,
            to: 1,
            reason: e.to_string(),
        }
    })?;

    let mut env = Map::new();
    env.insert("format".to_string(), Value::String(SAVE_ENVELOPE_FORMAT.to_string()));
    env.insert("schema_version".to_string(), Value::from(1u32));
    env.insert("kind".to_string(), Value::String(kind.to_string()));
    env.insert("sim_clock".to_string(), sim_clock);
    env.insert("sim_rng".to_string(), sim_rng);
    env.insert("payload".to_string(), payload);
    Ok(Value::Object(env))
}

/// Default built-in migration chain from v0 up to `SAVE_SCHEMA_VERSION`.
pub const DEFAULT_MIGRATIONS: &[MigrationStep] = &[MigrationStep {
    from_version: 0,
    to_version: 1,
    apply: migrate_v0_to_v1,
}];

fn parse_schema_version_value(v: &Value) -> Result<u32, SaveLoadError> {
    let Some(n) = v.as_u64() else {
        return Err(SaveLoadError::InvalidVersion(format!(
            "expected unsigned integer, got {v}"
        )));
    };
    u32::try_from(n).map_err(|_| {
        SaveLoadError::InvalidVersion(format!("schema_version {n} overflows u32"))
    })
}

/// Detects which legacy pre-envelope format a JSON object uses.
pub fn detect_legacy_format(obj: &Map<String, Value>) -> LegacyFormat {
    if let Some(schema) = obj.get("schema") {
        if let Some(s) = schema.as_str() {
            return LegacyFormat::SchemaString(s.to_string());
        }
        if let Some(n) = schema.as_u64() {
            return LegacyFormat::IntegerSchema(n);
        }
    }
    if let Some(v) = obj.get("v").and_then(Value::as_u64) {
        return LegacyFormat::IntegerV(v);
    }
    LegacyFormat::Unversioned
}

/// Inspects a parsed JSON value to determine its version or legacy format,
/// rejecting versions newer than `max_supported`.
pub fn inspect_value_version(
    value: &Value,
    max_supported: u32,
) -> Result<SaveVersionInfo, SaveLoadError> {
    let Value::Object(obj) = value else {
        return Err(SaveLoadError::InvalidJsonObject);
    };
    let is_canonical_format =
        obj.get("format").and_then(Value::as_str) == Some(SAVE_ENVELOPE_FORMAT);
    if is_canonical_format || obj.contains_key("schema_version") {
        let Some(ver_val) = obj.get("schema_version") else {
            return Err(SaveLoadError::InvalidVersion(
                "missing schema_version on powrush.save envelope".to_string(),
            ));
        };
        let version = parse_schema_version_value(ver_val)?;
        if version > max_supported {
            return Err(SaveLoadError::NewerVersion {
                found: version,
                max_supported,
            });
        }
        return Ok(SaveVersionInfo::Envelope { version });
    }
    Ok(SaveVersionInfo::Legacy(detect_legacy_format(obj)))
}

/// Inspects raw JSON bytes to determine version or legacy format, rejecting
/// versions newer than `SAVE_SCHEMA_VERSION`.
pub fn inspect_bytes_version(bytes: &[u8]) -> Result<SaveVersionInfo, SaveLoadError> {
    let value: Value =
        serde_json::from_slice(bytes).map_err(|e| SaveLoadError::InvalidJson(e.to_string()))?;
    inspect_value_version(&value, SAVE_SCHEMA_VERSION)
}

/// Runs the `vN -> vN+1` migration chain over a JSON value up to `target_version`.
pub fn migrate_value(
    value: Value,
    kind: &str,
    target_version: u32,
    steps: &[MigrationStep],
) -> Result<(Value, LoadOrigin), SaveLoadError> {
    let info = inspect_value_version(&value, target_version)?;
    let (mut current_version, origin) = match info {
        SaveVersionInfo::Envelope { version } if version == target_version => {
            return Ok((value, LoadOrigin::CurrentEnvelope));
        }
        SaveVersionInfo::Envelope { version } => {
            (version, LoadOrigin::MigratedEnvelope { from_version: version })
        }
        SaveVersionInfo::Legacy(fmt) => (0, LoadOrigin::MigratedLegacy(fmt)),
    };

    let mut current = value;
    while current_version < target_version {
        let next_version = current_version + 1;
        let Some(step) = steps
            .iter()
            .find(|s| s.from_version == current_version && s.to_version == next_version)
        else {
            return Err(SaveLoadError::MissingMigration {
                from: current_version,
                to: next_version,
            });
        };
        current = (step.apply)(current, kind)?;
        current_version = next_version;
    }

    Ok((current, origin))
}

/// Loads and migrates a save envelope from raw JSON bytes using the built-in
/// migration chain up to `SAVE_SCHEMA_VERSION`.
pub fn load_envelope_from_bytes<T: DeserializeOwned>(
    bytes: &[u8],
    kind: &str,
) -> Result<LoadedSave<T>, SaveLoadError> {
    let value: Value =
        serde_json::from_slice(bytes).map_err(|e| SaveLoadError::InvalidJson(e.to_string()))?;
    load_envelope_from_value(value, kind)
}

/// Loads and migrates a save envelope from a parsed `serde_json::Value`.
pub fn load_envelope_from_value<T: DeserializeOwned>(
    value: Value,
    kind: &str,
) -> Result<LoadedSave<T>, SaveLoadError> {
    let (migrated, origin) =
        migrate_value(value, kind, SAVE_SCHEMA_VERSION, DEFAULT_MIGRATIONS)?;
    let envelope: SaveEnvelope<T> = serde_json::from_value(migrated)
        .map_err(|e| SaveLoadError::PayloadDeserialize(e.to_string()))?;
    Ok(LoadedSave { envelope, origin })
}

/// Returns the pre-migration backup path next to `path`, e.g. `<name>.v0.bak`.
pub fn legacy_backup_path(path: &Path, from_version: u32) -> PathBuf {
    let mut os = OsString::from(path.as_os_str());
    os.push(format!(".v{from_version}.bak"));
    PathBuf::from(os)
}

/// Writes the pre-migration backup copy `<path>.v<from_version>.bak` if it does
/// not already exist, so the original pre-migration bytes are never lost.
pub fn ensure_legacy_backup(
    path: &Path,
    original_bytes: &[u8],
    from_version: u32,
) -> Result<PathBuf, SaveWriteError> {
    let bak_path = legacy_backup_path(path, from_version);
    if !bak_path.exists() {
        crate::user_persist::replace_synced(&bak_path, original_bytes).map_err(|error| {
            SaveWriteError::BackupIo {
                path: bak_path.clone(),
                error,
            }
        })?;
    }
    Ok(bak_path)
}

/// Checks an existing file on disk before overwriting:
/// - Refuses if the existing file has a newer `schema_version`.
/// - Writes `<path>.v<from>.bak` before the first overwrite of any legacy (v0)
///   or older envelope version.
pub fn guard_and_backup_before_write(path: &Path) -> Result<Option<PathBuf>, SaveWriteError> {
    let Ok(existing) = fs::read(path) else {
        return Ok(None);
    };
    match inspect_bytes_version(&existing) {
        Err(SaveLoadError::NewerVersion {
            found,
            max_supported,
        }) => Err(SaveWriteError::RefusedNewerVersion {
            found,
            max_supported,
        }),
        Ok(SaveVersionInfo::Legacy(_)) => {
            ensure_legacy_backup(path, &existing, 0).map(Some)
        }
        Ok(SaveVersionInfo::Envelope { version }) if version < SAVE_SCHEMA_VERSION => {
            ensure_legacy_backup(path, &existing, version).map(Some)
        }
        Ok(SaveVersionInfo::Envelope { .. }) | Err(_) => Ok(None),
    }
}

/// Writes a `SaveEnvelope<T>` to `path` after running `guard_and_backup_before_write`.
pub fn save_envelope_to_path<T: Serialize>(
    path: &Path,
    envelope: &SaveEnvelope<T>,
) -> Result<(), SaveWriteError> {
    guard_and_backup_before_write(path)?;
    let json = serde_json::to_string_pretty(envelope)
        .map_err(|e| SaveWriteError::Serialize(e.to_string()))?;
    crate::user_persist::replace_synced(path, json.as_bytes()).map_err(|error| {
        SaveWriteError::WriteIo {
            path: path.to_path_buf(),
            error,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEST_SEQ: AtomicU64 = AtomicU64::new(0);

    struct TempDir {
        dir: PathBuf,
    }

    impl TempDir {
        fn new(label: &str) -> Self {
            let n = TEST_SEQ.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir().join(format!(
                "powrush-save-schema-test-{label}-{}-{n}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).expect("create temp dir");
            Self { dir }
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.dir);
        }
    }

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    struct SampleSessionPayload {
        #[serde(default)]
        schema: String,
        vitality: f32,
        harvests: u32,
        #[serde(default)]
        tends: u32,
    }

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    struct SampleWellswornPayload {
        v: u16,
        rank: String,
    }

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    struct SampleWoodPayload {
        schema: u32,
        revision: u64,
        tree: u64,
        stand: String,
    }

    #[test]
    fn ss1_golden_fixture_legacy_schema_string_migrates_losslessly() {
        let raw = include_bytes!("../tests/fixtures/save-schema-1/legacy_schema_string.json");
        let loaded: LoadedSave<SampleSessionPayload> =
            load_envelope_from_bytes(raw, "local_session").expect("load legacy schema string");
        assert_eq!(
            loaded.origin,
            LoadOrigin::MigratedLegacy(LegacyFormat::SchemaString(
                "powrush_local_session_v1".to_string()
            ))
        );
        assert_eq!(loaded.envelope.format, SAVE_ENVELOPE_FORMAT);
        assert_eq!(loaded.envelope.schema_version, SAVE_SCHEMA_VERSION);
        assert_eq!(loaded.envelope.kind, "local_session");
        assert_eq!(loaded.envelope.sim_clock, SimClock::default());
        assert_eq!(loaded.envelope.sim_rng, SimRngBank::default());
        assert_eq!(loaded.envelope.payload.schema, "powrush_local_session_v1");
        assert!((loaded.envelope.payload.vitality - 6.5).abs() < 1e-6);
        assert_eq!(loaded.envelope.payload.harvests, 11);
        assert_eq!(loaded.envelope.payload.tends, 4);
    }

    #[test]
    fn ss1_golden_fixture_legacy_unversioned_migrates_losslessly() {
        let raw = include_bytes!("../tests/fixtures/save-schema-1/legacy_unversioned.json");
        let loaded: LoadedSave<SampleSessionPayload> =
            load_envelope_from_bytes(raw, "local_session").expect("load legacy unversioned");
        assert_eq!(
            loaded.origin,
            LoadOrigin::MigratedLegacy(LegacyFormat::Unversioned)
        );
        assert_eq!(loaded.envelope.schema_version, SAVE_SCHEMA_VERSION);
        assert!((loaded.envelope.payload.vitality - 3.25).abs() < 1e-6);
        assert_eq!(loaded.envelope.payload.harvests, 5);
        assert_eq!(loaded.envelope.payload.tends, 2);
    }

    #[test]
    fn ss1_golden_fixture_legacy_v_u16_migrates_losslessly() {
        let raw = include_bytes!("../tests/fixtures/save-schema-1/legacy_v_u16.json");
        let loaded: LoadedSave<SampleWellswornPayload> =
            load_envelope_from_bytes(raw, "wellsworn").expect("load legacy v u16");
        assert_eq!(
            loaded.origin,
            LoadOrigin::MigratedLegacy(LegacyFormat::IntegerV(1))
        );
        assert_eq!(loaded.envelope.schema_version, SAVE_SCHEMA_VERSION);
        assert_eq!(loaded.envelope.payload.v, 1);
        assert_eq!(loaded.envelope.payload.rank, "Sworn");
    }

    #[test]
    fn ss1_golden_fixture_legacy_schema_u32_migrates_losslessly() {
        let raw = include_bytes!("../tests/fixtures/save-schema-1/legacy_schema_u32.json");
        let loaded: LoadedSave<SampleWoodPayload> =
            load_envelope_from_bytes(raw, "wood_expedition").expect("load legacy schema u32");
        assert_eq!(
            loaded.origin,
            LoadOrigin::MigratedLegacy(LegacyFormat::IntegerSchema(1))
        );
        assert_eq!(loaded.envelope.schema_version, SAVE_SCHEMA_VERSION);
        assert_eq!(loaded.envelope.payload.schema, 1);
        assert_eq!(loaded.envelope.payload.revision, 14);
        assert_eq!(loaded.envelope.payload.tree, 0);
        assert_eq!(loaded.envelope.payload.stand, "Standing");
    }

    #[test]
    fn ss1_future_version_fixture_is_refused_and_file_untouched() {
        let temp = TempDir::new("future");
        let path = temp.dir.join("powrush_local_session.json");
        let raw = include_bytes!("../tests/fixtures/save-schema-1/future_v99.json");
        fs::write(&path, raw).expect("write future fixture");

        let err = load_envelope_from_bytes::<Value>(raw, "local_session")
            .expect_err("future version must be refused");
        assert_eq!(
            err,
            SaveLoadError::NewerVersion {
                found: 99,
                max_supported: SAVE_SCHEMA_VERSION,
            }
        );

        let env = SaveEnvelope::new(
            "local_session",
            SimClock::default(),
            SimRngBank::default(),
            SampleSessionPayload {
                schema: "powrush_local_session_v1".to_string(),
                vitality: 1.0,
                harvests: 1,
                tends: 1,
            },
        );
        let write_err = save_envelope_to_path(&path, &env)
            .expect_err("must refuse overwriting future version file");
        assert!(matches!(
            write_err,
            SaveWriteError::RefusedNewerVersion {
                found: 99,
                max_supported: SAVE_SCHEMA_VERSION
            }
        ));
        assert_eq!(
            fs::read(&path).expect("read after refusal"),
            raw,
            "future version file must remain byte-for-byte untouched"
        );
        assert!(
            !legacy_backup_path(&path, 0).exists(),
            "future refusal must not create a v0 backup"
        );
    }

    #[test]
    fn ss1_roundtrip_sim_clock_and_rng_continue_identically() {
        let mut clock = SimClock::default();
        clock.step_micros(175_000); // 3 ticks + 25_000 us accumulator
        assert_eq!(clock.tick(), 3);
        assert_eq!(clock.accumulator_micros(), 25_000);

        let mut rng = SimRngBank::new(0x1234_5678_9ABC_DEF0);
        let _ = rng.stream("loot").next_u64();
        let _ = rng.stream("loot").next_u64();
        let _ = rng.stream("combat").next_u64();

        // Snapshot expected next draws before saving.
        let mut expected_rng = rng.clone();
        let expect_loot = [
            expected_rng.stream("loot").next_u64(),
            expected_rng.stream("loot").next_u64(),
        ];
        let expect_combat = expected_rng.stream("combat").next_u64();

        let env = SaveEnvelope::new(
            "local_session",
            clock,
            rng,
            SampleSessionPayload {
                schema: "powrush_local_session_v1".to_string(),
                vitality: 8.0,
                harvests: 12,
                tends: 7,
            },
        );

        let bytes1 = serde_json::to_string_pretty(&env).expect("serialize 1");
        let loaded: LoadedSave<SampleSessionPayload> =
            load_envelope_from_bytes(bytes1.as_bytes(), "local_session").expect("reload");
        assert_eq!(loaded.origin, LoadOrigin::CurrentEnvelope);
        assert_eq!(loaded.envelope, env);

        let bytes2 = serde_json::to_string_pretty(&loaded.envelope).expect("serialize 2");
        assert_eq!(bytes1, bytes2, "save -> load -> save must yield identical bytes");

        let mut resumed_rng = loaded.envelope.sim_rng;
        assert_eq!(
            [
                resumed_rng.stream("loot").next_u64(),
                resumed_rng.stream("loot").next_u64()
            ],
            expect_loot
        );
        assert_eq!(resumed_rng.stream("combat").next_u64(), expect_combat);
    }

    #[test]
    fn ss1_legacy_backup_written_before_first_migration_save_and_preserved() {
        let temp = TempDir::new("legacy-bak");
        let path = temp.dir.join("powrush_local_session.json");
        let legacy_raw = include_bytes!("../tests/fixtures/save-schema-1/legacy_schema_string.json");
        fs::write(&path, legacy_raw).expect("write legacy save");

        let loaded: LoadedSave<SampleSessionPayload> =
            load_envelope_from_bytes(legacy_raw, "local_session").expect("load legacy");
        save_envelope_to_path(&path, &loaded.envelope).expect("migration save");

        let v0_bak = legacy_backup_path(&path, 0);
        assert!(v0_bak.is_file(), "v0 backup must be written before overwrite");
        assert_eq!(
            fs::read(&v0_bak).expect("read v0 bak"),
            legacy_raw,
            "v0 backup must match original legacy bytes"
        );

        // Second save must not clobber the v0 backup.
        let mut updated = loaded.envelope;
        updated.payload.harvests = 99;
        save_envelope_to_path(&path, &updated).expect("second save");
        assert_eq!(
            fs::read(&v0_bak).expect("read v0 bak after second save"),
            legacy_raw,
            "v0 backup must remain the original pre-migration bytes"
        );
    }

    #[test]
    fn ss1_multi_hop_migration_chain_v0_to_v1_to_v2() {
        fn migrate_v1_to_v2(mut v: Value, _kind: &str) -> Result<Value, SaveLoadError> {
            let Value::Object(ref mut obj) = v else {
                return Err(SaveLoadError::InvalidJsonObject);
            };
            obj.insert("schema_version".to_string(), Value::from(2u32));
            if let Some(Value::Object(ref mut p)) = obj.get_mut("payload") {
                p.insert("migrated_to_v2".to_string(), Value::Bool(true));
            }
            Ok(v)
        }

        let steps = [
            MigrationStep {
                from_version: 0,
                to_version: 1,
                apply: migrate_v0_to_v1,
            },
            MigrationStep {
                from_version: 1,
                to_version: 2,
                apply: migrate_v1_to_v2,
            },
        ];

        let raw: Value = serde_json::json!({ "harvests": 3 });
        let (out, origin) =
            migrate_value(raw, "local_session", 2, &steps).expect("v0 -> v1 -> v2");
        assert_eq!(origin, LoadOrigin::MigratedLegacy(LegacyFormat::Unversioned));
        assert_eq!(out["schema_version"], 2);
        assert_eq!(out["payload"]["harvests"], 3);
        assert_eq!(out["payload"]["migrated_to_v2"], true);
    }
}
