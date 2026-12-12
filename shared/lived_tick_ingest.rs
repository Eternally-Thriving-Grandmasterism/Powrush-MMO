//! L3 — optional lived-tick ingest for Ra-Thor (v23.2.53)
//!
//! Versioned snapshot the lattice may read later. **Off by default.**
//! Env: `POWRUSH_INGEST=off` (default) · `on` / `1` / `true` to enable.
//! When off, write helpers no-op — default boot never calls a hard write path.
//! Soft-fail I/O only. No Ra-Thor path dep. Contact: info@Rathor.ai

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

use crate::climate_node::{LivedHour, LIVED_HOUR_V};
use crate::house_name::{HouseName, UNNAMED};
use crate::hour_two::HourTwoPack;
use crate::shard_climate::{ShardClimate, SHARD_CLIMATE_V};
use crate::shard_standing::{ShardStanding, SHARD_STANDING_V};
use crate::week_audit::{WeekAudit, WEEK_AUDIT_V};

/// Ra-Thor-facing lived tick. Same path docs already name for lattice read.
pub const LIVED_TICK_INGEST_PATH: &str = "data/powrush_lived_tick.json";
pub const HOUR_TWO_DISK: &str = "data/powrush_hour_two.json";
pub const SCHEMA: &str = "powrush_lived_tick_v1";
/// SAVE-VERSION-3. The `<N>` in `SCHEMA` this build writes. A newer `<N>` on disk is refused.
pub const SCHEMA_V: u32 = 1;

/// Env flag. Default off — Mode B offline stays quiet for lattice ingest.
pub fn ingest_enabled() -> bool {
    match std::env::var("POWRUSH_INGEST") {
        Ok(v) => {
            let t = v.trim().to_ascii_lowercase();
            matches!(t.as_str(), "on" | "1" | "true" | "yes")
        }
        Err(_) => false,
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct HourFlags {
    #[serde(default)]
    pub hour_two_held: bool,
    #[serde(default)]
    pub hour_three_held: bool,
    #[serde(default)]
    pub satchel_count: u32,
    #[serde(default)]
    pub flow: u32,
    #[serde(default)]
    pub reserve: u32,
}

/// Versioned composite tick — house · climate · standing · week · hour flags.
/// Nested `hour` keeps Mode B resume when ingest owns the file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LivedTickIngest {
    pub schema: String,
    pub house_id: String,
    pub house_name: String,
    pub climate: ShardClimate,
    pub standing: ShardStanding,
    pub week: WeekAudit,
    pub hour_flags: HourFlags,
    /// Nested LivedHour so Continuity still loads when ingest wrote the file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hour: Option<LivedHour>,
}

impl Default for LivedTickIngest {
    fn default() -> Self {
        Self {
            schema: SCHEMA.into(),
            house_id: "local-hex".into(),
            house_name: UNNAMED.into(),
            climate: ShardClimate::default(),
            standing: ShardStanding::default(),
            week: WeekAudit::default(),
            hour_flags: HourFlags::default(),
            hour: None,
        }
    }
}

impl LivedTickIngest {
    pub fn from_parts(
        house: &HouseName,
        climate: &ShardClimate,
        standing: &ShardStanding,
        week: &WeekAudit,
        hour: &LivedHour,
        hour_two_held: bool,
        hour_three_held: bool,
    ) -> Self {
        let house_id = if climate.hex_id.trim().is_empty() {
            "local-hex".into()
        } else {
            climate.hex_id.clone()
        };
        Self {
            schema: SCHEMA.into(),
            house_id,
            house_name: house.display_name().to_string(),
            climate: climate.clone(),
            standing: standing.clone(),
            week: week.clone(),
            hour_flags: HourFlags {
                hour_two_held,
                hour_three_held,
                satchel_count: hour.satchel.count() as u32,
                flow: hour.allocation.flow,
                reserve: hour.allocation.reserve,
            },
            hour: Some(hour.clone()),
        }
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_json(raw: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str::<Self>(raw)?.migrate()
    }

    /// SAVE-VERSION-3, extended by SAVE-VERSION-5 and SAVE-VERSION-7. Nested week, hour, standing and climate take their own v0 → v1 step; a newer schema or nested stamp is refused.
    fn migrate(mut self) -> Result<Self, serde_json::Error> {
        if schema_number(&self.schema).is_some_and(|n| n > SCHEMA_V) {
            return Err(serde::de::Error::custom("lived tick schema is newer than this build"));
        }
        self.week = self.week.migrate()?;
        self.hour = self.hour.map(LivedHour::migrate).transpose()?;
        self.standing = self.standing.migrate()?;
        self.climate = self.climate.migrate()?;
        Ok(self)
    }

    /// SAVE-VERSION-3, extended by SAVE-VERSION-5 and SAVE-VERSION-7. True when `raw` carries a schema, week, hour, standing or climate stamp newer than this build. Do not write over it.
    pub fn stamp_is_newer(raw: &str) -> bool {
        let Ok(j) = serde_json::from_str::<serde_json::Value>(raw) else { return false };
        let nested = |key: &str, now: u16| j.get(key).and_then(|n| n.get("v")?.as_u64()).is_some_and(|v| v > u64::from(now));
        j.get("schema").and_then(|s| schema_number(s.as_str()?)).is_some_and(|n| n > SCHEMA_V)
            || nested("week", WEEK_AUDIT_V)
            || nested("hour", LIVED_HOUR_V)
            || nested("standing", SHARD_STANDING_V)
            || nested("climate", SHARD_CLIMATE_V)
    }
}

fn schema_number(schema: &str) -> Option<u32> {
    schema.strip_prefix("powrush_lived_tick_v")?.parse().ok()
}

fn soft_hour_flags() -> (bool, bool) {
    let Ok(raw) = crate::user_persist::read_named(HOUR_TWO_DISK) else {
        return (false, false);
    };
    let pack = HourTwoPack::from_json(&raw);
    (pack.complete, pack.hour_three_complete)
}

/// Soft-write lattice tick when ingest is on. No-op when off. Never panics.
pub fn soft_write_if_enabled(
    climate: &ShardClimate,
    standing: &ShardStanding,
    week: &WeekAudit,
    hour: &LivedHour,
) -> bool {
    if !ingest_enabled() {
        return false;
    }
    let house = HouseName::load_or_default();
    let (h2, h3) = soft_hour_flags();
    let tick = LivedTickIngest::from_parts(&house, climate, standing, week, hour, h2, h3);
    soft_write_tick(&tick)
}

/// Soft-write a prepared tick (tests / explicit path). Soft-fail I/O.
pub fn soft_write_tick(tick: &LivedTickIngest) -> bool {
    match tick.to_json() {
        Ok(json) => crate::user_persist::write_named(LIVED_TICK_INGEST_PATH, json).is_ok(),
        Err(_) => false,
    }
}

/// Soft-write to an explicit path (unit tests; does not consult the flag).
pub fn soft_write_tick_to(path: &Path, tick: &LivedTickIngest) -> bool {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    match tick.to_json() {
        Ok(json) => fs::write(path, json).is_ok(),
        Err(_) => false,
    }
}

/// Write only when flag is on, to an explicit path (tests for flag gating).
pub fn soft_write_if_enabled_to(
    path: &Path,
    climate: &ShardClimate,
    standing: &ShardStanding,
    week: &WeekAudit,
    hour: &LivedHour,
    house: &HouseName,
    hour_two_held: bool,
    hour_three_held: bool,
) -> bool {
    if !ingest_enabled() {
        return false;
    }
    let tick = LivedTickIngest::from_parts(
        house,
        climate,
        standing,
        week,
        hour,
        hour_two_held,
        hour_three_held,
    );
    soft_write_tick_to(path, &tick)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::house_name::HouseName;
    use std::sync::Mutex;

    // Env mutation is process-global — serialize flag tests.
    static ENV_LOCK: Mutex<()> = Mutex::new(());

    /// INGEST-ENV-GUARD-1 — holds the prior `POWRUSH_INGEST`; drop restores it, also on a panic.
    struct IngestEnvRestore(Option<String>);
    impl Drop for IngestEnvRestore { fn drop(&mut self) { match self.0.take() { Some(v) => std::env::set_var("POWRUSH_INGEST", v), None => std::env::remove_var("POWRUSH_INGEST") } } }
    /// INGEST-DIR-GUARD-1 — owns a test scratch dir; drop removes it, also on a panic.
    struct IngestScratch(std::path::PathBuf);
    impl Drop for IngestScratch { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }

    fn with_ingest_env(val: Option<&str>, f: impl FnOnce()) {
        let _g = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let _restore = IngestEnvRestore(std::env::var("POWRUSH_INGEST").ok());
        match val {
            Some(v) => std::env::set_var("POWRUSH_INGEST", v),
            None => std::env::remove_var("POWRUSH_INGEST"),
        }
        f();
    }

    #[test]
    fn default_flag_is_off() {
        with_ingest_env(None, || {
            assert!(!ingest_enabled());
        });
        with_ingest_env(Some("off"), || {
            assert!(!ingest_enabled());
        });
        with_ingest_env(Some("0"), || {
            assert!(!ingest_enabled());
        });
    }

    #[test]
    fn flag_on_variants() {
        for v in ["on", "1", "true", "TRUE", "yes"] {
            with_ingest_env(Some(v), || {
                assert!(ingest_enabled(), "expected on for {v}");
            });
        }
    }

    #[test]
    fn default_off_writes_nothing() {
        with_ingest_env(None, || {
            let dir = std::env::temp_dir().join(format!(
                "powrush_ingest_off_{}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&dir);
            let _scratch = IngestScratch(dir.clone());
            fs::create_dir_all(&dir).unwrap();
            let path = dir.join("powrush_lived_tick.json");
            let house = HouseName::default();
            let wrote = soft_write_if_enabled_to(
                &path,
                &ShardClimate::default(),
                &ShardStanding::default(),
                &WeekAudit::default(),
                &LivedHour::new_demo(),
                &house,
                false,
                false,
            );
            assert!(!wrote);
            assert!(!path.exists(), "default off must not create tick file");
        });
    }

    #[test]
    fn when_on_tick_json_round_trips_key_fields() {
        with_ingest_env(Some("on"), || {
            let dir = std::env::temp_dir().join(format!(
                "powrush_ingest_on_{}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&dir);
            let _scratch = IngestScratch(dir.clone());
            fs::create_dir_all(&dir).unwrap();
            let path = dir.join("powrush_lived_tick.json");

            let mut house = HouseName::default();
            house.confirm("Keep Yard");
            let mut climate = ShardClimate::default();
            climate.harmony = 0.77;
            climate.stress = 0.22;
            climate.tons_moved = 3;
            climate.restored_count = 2;
            climate.hex_id = "hex-keep".into();
            let mut standing = ShardStanding::default();
            standing.declared_lethal = true;
            standing.peace = 0.4;
            let mut week = WeekAudit::default();
            week.sync_from_climate(3, 2);
            let hour = LivedHour::new_demo();

            let wrote = soft_write_if_enabled_to(
                &path,
                &climate,
                &standing,
                &week,
                &hour,
                &house,
                true,
                false,
            );
            assert!(wrote);
            let raw = fs::read_to_string(&path).expect("tick written");
            let loaded = LivedTickIngest::from_json(&raw).expect("parse tick");
            assert_eq!(loaded.schema, SCHEMA);
            assert_eq!(loaded.house_name, "Keep Yard");
            assert_eq!(loaded.house_id, "hex-keep");
            assert!((loaded.climate.harmony - 0.77).abs() < f32::EPSILON);
            assert!((loaded.climate.stress - 0.22).abs() < f32::EPSILON);
            assert_eq!(loaded.climate.tons_moved, 3);
            assert_eq!(loaded.climate.restored_count, 2);
            assert!(loaded.standing.declared_lethal);
            assert_eq!(loaded.week.tons_moved, 3);
            assert_eq!(loaded.week.restored_count, 2);
            assert!(loaded.hour_flags.hour_two_held);
            assert!(!loaded.hour_flags.hour_three_held);
            assert!(loaded.hour.is_some());
        });
    }

    #[test]
    fn path_matches_lattice_suggestion() {
        assert_eq!(LIVED_TICK_INGEST_PATH, "data/powrush_lived_tick.json");
    }

    // LIVED-TICK-MIGRATE-TESTS-1: save-version, from_parts and soft-write edge cases.
    // Tests only; none of these touch POWRUSH_INGEST, so they need no ENV_LOCK.

    fn sample_tick() -> LivedTickIngest {
        let mut house = HouseName::default();
        house.confirm("Keep Yard");
        let climate = ShardClimate { hex_id: "hex-lti".into(), ..ShardClimate::default() };
        LivedTickIngest::from_parts(
            &house,
            &climate,
            &ShardStanding::default(),
            &WeekAudit::default(),
            &LivedHour::new_demo(),
            true,
            false,
        )
    }

    fn sample_value() -> serde_json::Value {
        serde_json::to_value(sample_tick()).unwrap()
    }

    fn scratch(tag: &str) -> IngestScratch {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("powrush_lti_{tag}_{}_{nanos}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        IngestScratch(dir)
    }

    #[test]
    fn lti1_default_tick_shape_and_round_trip() {
        let d = LivedTickIngest::default();
        assert_eq!(d.schema, SCHEMA);
        assert_eq!(schema_number(&d.schema), Some(SCHEMA_V));
        assert_eq!(d.house_id, "local-hex");
        assert_eq!(d.house_name, UNNAMED);
        assert_eq!(d.hour_flags, HourFlags::default());
        assert!(d.hour.is_none());
        assert_eq!(d.climate.v, SHARD_CLIMATE_V);
        assert_eq!(d.standing.v, SHARD_STANDING_V);
        assert_eq!(d.week.v, WEEK_AUDIT_V);
        let json = d.to_json().unwrap();
        assert!(!json.contains("\"hour\":"), "None hour is skipped");
        assert!(!LivedTickIngest::stamp_is_newer(&json));
        let back = LivedTickIngest::from_json(&json).unwrap();
        assert_eq!(back.to_json().unwrap(), json, "second save writes the same bytes");
    }

    #[test]
    fn lti2_from_parts_copies_parts_and_hour_flags() {
        let hour = LivedHour::new_demo();
        let t = sample_tick();
        assert_eq!(t.schema, SCHEMA);
        assert_eq!(t.house_id, "hex-lti");
        assert_eq!(t.house_name, "Keep Yard");
        assert_eq!(t.climate.hex_id, "hex-lti");
        assert!(t.hour_flags.hour_two_held);
        assert!(!t.hour_flags.hour_three_held);
        assert_eq!(t.hour_flags.satchel_count as usize, hour.satchel.count());
        assert_eq!(t.hour_flags.flow, hour.allocation.flow);
        assert_eq!(t.hour_flags.reserve, hour.allocation.reserve);
        assert_eq!(
            serde_json::to_value(t.hour.as_ref().unwrap()).unwrap(),
            serde_json::to_value(&hour).unwrap()
        );
    }

    #[test]
    fn lti3_blank_hex_id_falls_back_to_local_hex() {
        for hex in ["", " ", "\t\n "] {
            let climate = ShardClimate { hex_id: hex.into(), ..ShardClimate::default() };
            let t = LivedTickIngest::from_parts(
                &HouseName::default(),
                &climate,
                &ShardStanding::default(),
                &WeekAudit::default(),
                &LivedHour::new_demo(),
                false,
                true,
            );
            assert_eq!(t.house_id, "local-hex", "hex {hex:?}");
            assert_eq!(t.climate.hex_id, hex, "the climate itself is copied as is");
            assert_eq!(t.house_name, UNNAMED);
        }
        // A padded but non-blank id is kept exactly, padding included.
        let climate = ShardClimate { hex_id: " hex-7 ".into(), ..ShardClimate::default() };
        let t = LivedTickIngest::from_parts(
            &HouseName::default(),
            &climate,
            &ShardStanding::default(),
            &WeekAudit::default(),
            &LivedHour::new_demo(),
            false,
            false,
        );
        assert_eq!(t.house_id, " hex-7 ");
    }

    #[test]
    fn lti4_schema_number_parse() {
        assert_eq!(schema_number("powrush_lived_tick_v1"), Some(1));
        assert_eq!(schema_number("powrush_lived_tick_v0"), Some(0));
        assert_eq!(schema_number("powrush_lived_tick_v12"), Some(12));
        for bad in ["", "powrush_lived_tick_v", "powrush_lived_tick_vx", "powrush_lived_tick_v-1", "Powrush_lived_tick_v1", "powrush_lived_tick_1"] {
            assert_eq!(schema_number(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn lti5_newer_schema_is_refused_and_flagged() {
        for (schema, newer) in [
            ("powrush_lived_tick_v0", false),
            ("powrush_lived_tick_v1", false),
            ("powrush_lived_tick_v2", true),
            ("powrush_lived_tick_v9", true),
        ] {
            let mut v = sample_value();
            v["schema"] = serde_json::json!(schema);
            let raw = v.to_string();
            assert_eq!(LivedTickIngest::stamp_is_newer(&raw), newer, "{schema}");
            assert_eq!(LivedTickIngest::from_json(&raw).is_err(), newer, "{schema}");
        }
    }

    #[test]
    fn lti6_each_nested_stamp_is_refused_when_newer() {
        for (key, now) in [
            ("week", WEEK_AUDIT_V),
            ("hour", LIVED_HOUR_V),
            ("standing", SHARD_STANDING_V),
            ("climate", SHARD_CLIMATE_V),
        ] {
            let mut v = sample_value();
            v[key]["v"] = serde_json::json!(now + 1);
            let raw = v.to_string();
            assert!(LivedTickIngest::stamp_is_newer(&raw), "{key} newer not flagged");
            assert!(LivedTickIngest::from_json(&raw).is_err(), "{key} newer loaded");

            let mut v = sample_value();
            v[key]["v"] = serde_json::json!(now);
            let raw = v.to_string();
            assert!(!LivedTickIngest::stamp_is_newer(&raw), "{key} current flagged");
            assert!(LivedTickIngest::from_json(&raw).is_ok(), "{key} current refused");
        }
    }

    #[test]
    fn lti7_absent_nested_stamps_migrate_to_current() {
        let mut v = sample_value();
        for key in ["week", "hour", "standing", "climate"] {
            v[key].as_object_mut().unwrap().remove("v");
        }
        let raw = v.to_string();
        assert!(!LivedTickIngest::stamp_is_newer(&raw));
        let t = LivedTickIngest::from_json(&raw).unwrap();
        assert_eq!(t.week.v, WEEK_AUDIT_V);
        assert_eq!(t.standing.v, SHARD_STANDING_V);
        assert_eq!(t.climate.v, SHARD_CLIMATE_V);
        assert_eq!(t.hour.as_ref().unwrap().v, LIVED_HOUR_V);
        // An explicit v0 migrates the same way.
        let mut v = sample_value();
        v["week"]["v"] = serde_json::json!(0);
        assert_eq!(LivedTickIngest::from_json(&v.to_string()).unwrap().week.v, WEEK_AUDIT_V);
    }

    #[test]
    fn lti8_missing_hour_loads_as_none_and_is_not_newer() {
        let mut v = sample_value();
        v.as_object_mut().unwrap().remove("hour");
        let raw = v.to_string();
        assert!(!LivedTickIngest::stamp_is_newer(&raw));
        assert!(LivedTickIngest::from_json(&raw).unwrap().hour.is_none());
        // hour_flags fields all default when absent.
        let mut v = sample_value();
        v["hour_flags"] = serde_json::json!({});
        let t = LivedTickIngest::from_json(&v.to_string()).unwrap();
        assert_eq!(t.hour_flags, HourFlags::default());
    }

    #[test]
    fn lti9_stamp_is_newer_is_false_on_unreadable_input() {
        for raw in ["", "{", "[]", "null", "42", "\"powrush_lived_tick_v9\""] {
            assert!(!LivedTickIngest::stamp_is_newer(raw), "{raw:?}");
        }
        // Wrong types for the stamp fields read as "not newer".
        let mut v = sample_value();
        v["schema"] = serde_json::json!(9);
        v["week"]["v"] = serde_json::json!("9");
        assert!(!LivedTickIngest::stamp_is_newer(&v.to_string()));
    }

    #[test]
    fn lti10_malformed_tick_json_is_an_error_not_a_panic() {
        for raw in ["", "{", "null", "[]", "{}"] {
            assert!(LivedTickIngest::from_json(raw).is_err(), "{raw:?}");
        }
        for key in ["schema", "house_id", "house_name", "climate", "standing", "week", "hour_flags"] {
            let mut v = sample_value();
            v.as_object_mut().unwrap().remove(key);
            assert!(LivedTickIngest::from_json(&v.to_string()).is_err(), "missing {key}");
        }
        let mut v = sample_value();
        v["hour_flags"]["flow"] = serde_json::json!(-1);
        assert!(LivedTickIngest::from_json(&v.to_string()).is_err(), "negative flow");
    }

    #[test]
    fn lti11_from_parts_tick_round_trips_byte_stable() {
        let t = sample_tick();
        let once = t.to_json().unwrap();
        assert!(!LivedTickIngest::stamp_is_newer(&once));
        let back = LivedTickIngest::from_json(&once).unwrap();
        assert_eq!(back.to_json().unwrap(), once);
    }

    #[test]
    fn lti12_soft_write_tick_to_creates_parents_and_fails_softly() {
        let dir = scratch("write");
        let path = dir.0.join("a").join("b").join("tick.json");
        assert!(soft_write_tick_to(&path, &sample_tick()));
        let back = LivedTickIngest::from_json(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(back.house_id, "hex-lti");
        // Parent is a regular file: false, no panic, the file is untouched.
        let blocker = dir.0.join("blocker");
        fs::write(&blocker, "keep").unwrap();
        assert!(!soft_write_tick_to(&blocker.join("tick.json"), &sample_tick()));
        assert_eq!(fs::read_to_string(&blocker).unwrap(), "keep");
        // Target is a directory: false.
        let as_dir = dir.0.join("as_dir");
        fs::create_dir_all(&as_dir).unwrap();
        assert!(!soft_write_tick_to(&as_dir, &sample_tick()));
    }
}
