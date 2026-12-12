/*!
 * Lived Sim Bridge — v23.1.0
 *
 * Discrete action lines append to `data/powrush_lived_events.jsonl`.
 * Session persist (`LivedHour` / ingest overlay) owns
 * `data/powrush_lived_tick.json` via LivedHourBind::persist.
 * Do not 1Hz-dump a different telemetry schema onto that path —
 * Continue cannot resume it.
 * Contact: info@Rathor.ai | Yoi ⚡
 */

use bevy::prelude::*;
use serde::Serialize;
use std::io::Write;

use shared::climate_node::LivedHour;
use shared::lived_tick_ingest::LivedTickIngest;

const TICK_PATH: &str = "data/powrush_lived_tick.json";
const EVENTS_PATH: &str = "data/powrush_lived_events.jsonl";
const PERIOD: f32 = 1.0;

#[cfg(test)]
#[derive(Serialize)]
struct LivedTick {
    schema: &'static str,
    lineage_classic: &'static str,
    lineage_sim: &'static str,
    vitality: f32,
    harmony: f32,
    joy: f32,
    harvests: u32,
    tends: u32,
    realm: Option<u8>,
    flow_band: &'static str,
    flow_chain: f32,
    inhaling: bool,
    pocket: u32,
    first_harvest_lived: bool,
    elapsed: f64,
}

#[derive(Serialize)]
struct LivedEvent {
    schema: &'static str,
    session_id: u64,
    tick: f64,
    action: &'static str,
    outcome: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    valence: Option<f32>,
}

/// Session persist owns `powrush_lived_tick.json`. A 1Hz sim dump is a
/// different schema (`LivedTick` without `nodes`/`satchel`/`allocation`)
/// and Continue falls back to `LivedHour::new_demo()`.
pub fn sim_telemetry_may_overwrite_session_tick() -> bool {
    false
}

/// Resume path used by `LivedHourBind::load_or_demo` — hour blob or ingest overlay.
pub fn resumable_hour_from_tick_raw(raw: &str) -> Option<LivedHour> {
    if let Ok(tick) = LivedTickIngest::from_json(raw) {
        if let Some(hour) = tick.hour {
            return Some(hour);
        }
    }
    LivedHour::from_json(raw).ok()
}

#[derive(Resource, Debug)]
pub struct LivedSimBridge {
    accum: f32,
    pub session_id: u64,
}

impl Default for LivedSimBridge {
    fn default() -> Self {
        let session_id = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(1);
        Self {
            accum: 0.0,
            session_id,
        }
    }
}

/// Append one discrete human action for Ra-Thor / lattice read (off by default ingest).
/// LIVED-EVENT-WARN-1. True when the line was appended. False when it did not serialize or the append failed
/// (a `warn!` line, never player text). Callers may ignore it.
pub fn emit_lived_event(
    session_id: u64,
    tick: f64,
    action: &'static str,
    outcome: impl Into<String>,
    valence: Option<f32>,
) -> bool {
    let event = LivedEvent {
        schema: "powrush_lived_event_v1",
        session_id,
        tick,
        action,
        outcome: outcome.into(),
        valence,
    };
    let Ok(line) = serde_json::to_string(&event) else {
        return false;
    };
    let path = shared::user_persist::persist_path(EVENTS_PATH);
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let appended = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .and_then(|mut file| writeln!(file, "{line}"));
    match appended {
        Ok(()) => true,
        Err(e) => {
            warn!(target: "powrush::lived", "lived event append failed: {e}");
            false
        }
    }
}

/// Peace E take/tend → lived-hour satchel + climate persist + discrete event.
pub fn sync_lived_hour_use(
    bind: Option<&mut crate::lived_hour_bind::LivedHourBind>,
    bridge: Option<&LivedSimBridge>,
    now: f64,
    action: &'static str,
    valence: Option<f32>,
) {
    let Some(bind) = bind else {
        return;
    };
    let result = bind.tend_nearest();
    let (outcome, emit_valence) = match &result {
        shared::climate_node::TendResult::Taken { item } => (
            format!("tended node {}", item.node_id),
            valence,
        ),
        shared::climate_node::TendResult::NoTake { reason } => ((*reason).to_string(), None),
    };
    if let Some(bridge) = bridge {
        emit_lived_event(bridge.session_id, now, action, outcome, emit_valence);
    }
}

pub struct LivedSimBridgePlugin;

impl Plugin for LivedSimBridgePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LivedSimBridge>()
            .add_systems(Update, write_lived_tick);
    }
}

fn write_lived_tick(time: Res<Time>, mut bridge: ResMut<LivedSimBridge>) {
    bridge.accum += time.delta_secs();
    if bridge.accum < PERIOD {
        return;
    }
    bridge.accum = 0.0;
    // Continuity: LivedHourBind::persist owns TICK_PATH.
    // Discrete take / tend / allocate already append EVENTS_PATH.
    if sim_telemetry_may_overwrite_session_tick() {
        return;
    }
    let _ = TICK_PATH;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_telemetry() -> String {
        serde_json::to_string_pretty(&LivedTick {
            schema: "powrush_lived_tick_v1",
            lineage_classic: "Human",
            lineage_sim: "Terran",
            vitality: 1.2,
            harmony: 0.4,
            joy: 0.1,
            harvests: 1,
            tends: 1,
            realm: Some(0),
            flow_band: "flow",
            flow_chain: 0.0,
            inhaling: false,
            pocket: 0,
            first_harvest_lived: true,
            elapsed: 12.0,
        })
        .unwrap()
    }

    #[test]
    fn event_schema_carries_session_action_outcome_valence() {
        let event = LivedEvent {
            schema: "powrush_lived_event_v1",
            session_id: 42,
            tick: 1.5,
            action: "take",
            outcome: "tended node 1".into(),
            valence: Some(1.2),
        };
        let json = serde_json::to_string(&event).unwrap();
        assert!(json.contains("\"session_id\":42"));
        assert!(json.contains("\"action\":\"take\""));
        assert!(json.contains("\"outcome\":\"tended node 1\""));
        assert!(json.contains("\"valence\":1.2"));
    }

    #[test]
    fn one_hz_sim_tick_must_not_clobber_session_persist() {
        assert!(!sim_telemetry_may_overwrite_session_tick());
        assert_eq!(TICK_PATH, crate::lived_hour_bind::LIVED_TICK_PATH);
        assert_eq!(TICK_PATH, shared::lived_tick_ingest::LIVED_TICK_INGEST_PATH);
    }

    #[test]
    fn lived_hour_blob_resumes_satchel() {
        let mut hour = LivedHour::new_demo();
        assert!(matches!(
            hour.tend(1),
            shared::climate_node::TendResult::Taken { .. }
        ));
        assert_eq!(hour.satchel.count(), 1);
        let json = hour.to_json().unwrap();
        let loaded = resumable_hour_from_tick_raw(&json).expect("hour blob");
        assert_eq!(loaded.satchel.count(), 1);
        assert_eq!(loaded.allocation.flow, 0);
    }

    #[test]
    fn lived_hour_blob_resumes_banked_reserve() {
        let mut hour = LivedHour::new_demo();
        assert!(matches!(
            hour.tend(1),
            shared::climate_node::TendResult::Taken { .. }
        ));
        assert!(hour.allocate(shared::climate_node::AllocKind::Reserve));
        let json = hour.to_json().unwrap();
        let loaded = resumable_hour_from_tick_raw(&json).expect("hour blob");
        assert_eq!(loaded.allocation.reserve, 1);
        assert_eq!(loaded.satchel.count(), 0);
        let line = loaded.allocation.reserve_bank_line().expect("banked");
        assert!(line.contains("Reserve 1"));
        assert!(!line.contains("0.0"));
    }

    #[test]
    fn sim_telemetry_is_not_resumable_and_would_drop_satchel() {
        let telemetry = sample_telemetry();
        assert!(
            resumable_hour_from_tick_raw(&telemetry).is_none(),
            "1Hz LivedTick dump must not parse as Continuity"
        );
        assert!(LivedHour::from_json(&telemetry).is_err());
    }

    /// LEW1 — `emit_lived_event` says whether the event line was appended: true after a write, false when the file
    /// could not be opened (the failure is logged, not shown to the player).
    #[test]
    fn lew1_emit_lived_event_reports_whether_it_wrote() {
        let tmp = std::env::temp_dir().join(format!("powrush-lew1-{}", std::process::id()));
        let key = shared::user_persist::USER_DIR_OVERRIDE_ENV;
        let _env = crate::test_env::lock();
        let prev = std::env::var(key).ok();
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            std::env::set_var(key, tmp.join("ok"));
            let wrote = emit_lived_event(7, 1.0, "take", "ok", None);
            let lines = std::fs::read_to_string(shared::user_persist::persist_path(EVENTS_PATH)).unwrap_or_default().lines().count();
            let blocker = tmp.join("blocker");
            std::fs::write(&blocker, b"a file, not a dir").unwrap();
            std::env::set_var(key, blocker.join("sub"));
            let failed = emit_lived_event(7, 2.0, "tend", "ok", None);
            (wrote, lines, failed)
        }));
        match prev { Some(v) => std::env::set_var(key, v), None => std::env::remove_var(key) }
        let _ = std::fs::remove_dir_all(&tmp);
        let (wrote, lines, failed) = ran.unwrap();
        assert!(wrote && lines == 1, "a good dir appends one line");
        assert!(!failed, "a dir that cannot be made means no line");
    }

    /// CARD LIVED-SIM-BRIDGE-EDGE-TESTS-1 — `sync_lived_hour_use`, `emit_lived_event` lines,
    /// `resumable_hour_from_tick_raw` and the 1 Hz `write_lived_tick` gate.
    mod lsb1 {
        use super::super::*;
        use crate::lived_hour_bind::LivedHourBind;
        use shared::climate_node::TendResult;
        use std::time::Duration;

        /// Runs `f` with the user dir pointed at a scratch dir, under the crate's env lock, then restores it.
        fn scratch<R>(tag: &str, f: impl FnOnce(&std::path::Path) -> R) -> R {
            let tmp = std::env::temp_dir().join(format!("powrush-lsb1-{tag}-{}", std::process::id()));
            let key = shared::user_persist::USER_DIR_OVERRIDE_ENV;
            let _env = crate::test_env::lock();
            let prev = std::env::var(key).ok();
            let _ = std::fs::remove_dir_all(&tmp);
            std::fs::create_dir_all(&tmp).unwrap();
            std::env::set_var(key, &tmp);
            let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(&tmp)));
            match prev { Some(v) => std::env::set_var(key, v), None => std::env::remove_var(key) }
            let _ = std::fs::remove_dir_all(&tmp);
            ran.unwrap()
        }
        fn events() -> Vec<serde_json::Value> {
            std::fs::read_to_string(shared::user_persist::persist_path(EVENTS_PATH))
                .unwrap_or_default()
                .lines()
                .map(|l| serde_json::from_str(l).unwrap())
                .collect()
        }
        fn bind() -> LivedHourBind {
            LivedHourBind {
                hour: LivedHour::new_demo(),
                climate: shared::shard_climate::ShardClimate::default(),
                standing: shared::shard_standing::ShardStanding::default(),
                week: shared::week_audit::WeekAudit::default(),
                last_line: String::new(),
                guidance_hidden: false,
                focus_id: None,
                climate_slab: None,
            }
        }
        fn bridge(id: u64) -> LivedSimBridge { LivedSimBridge { accum: 0.0, session_id: id } }

        #[test]
        fn lsb1_emit_appends_one_json_line_per_call_in_order() {
            scratch("emit", |_| {
                assert!(emit_lived_event(9, 1.5, "take", "first", Some(0.5)));
                assert!(emit_lived_event(9, 2.5, "tend", String::from("second"), None));
                let lines = events();
                assert_eq!(lines.len(), 2, "one line per call, appended");
                assert_eq!(lines[0]["schema"], "powrush_lived_event_v1");
                assert_eq!((lines[0]["session_id"].as_u64(), lines[0]["tick"].as_f64()), (Some(9), Some(1.5)));
                assert_eq!((lines[0]["action"].as_str(), lines[0]["outcome"].as_str()), (Some("take"), Some("first")));
                assert_eq!(lines[0]["valence"].as_f64(), Some(0.5));
                assert_eq!((lines[1]["action"].as_str(), lines[1]["outcome"].as_str()), (Some("tend"), Some("second")));
                assert!(lines[1].get("valence").is_none(), "no valence means no key at all");
            });
        }

        #[test]
        fn lsb1_sync_without_a_bind_does_nothing() {
            scratch("nobind", |_| {
                sync_lived_hour_use(None, Some(&bridge(5)), 3.0, "take", Some(1.0));
                assert!(events().is_empty(), "no bind: no event");
            });
        }

        #[test]
        fn lsb1_sync_take_fills_the_satchel_and_logs_the_tended_node() {
            scratch("take", |_| {
                let mut b = bind();
                let want = b.nearest_glow_id().expect("demo hour has nodes");
                sync_lived_hour_use(Some(&mut b), Some(&bridge(77)), 12.25, "take", Some(1.2));
                assert_eq!(b.hour.satchel.count(), 1, "the take lands in the satchel");
                assert_eq!(b.last_line, format!("tended node {want}"));
                let lines = events();
                assert_eq!(lines.len(), 1);
                assert_eq!(lines[0]["session_id"].as_u64(), Some(77));
                assert_eq!(lines[0]["tick"].as_f64(), Some(12.25));
                assert_eq!(lines[0]["action"], "take");
                assert_eq!(lines[0]["outcome"], format!("tended node {want}"));
                assert!((lines[0]["valence"].as_f64().unwrap() - 1.2).abs() < 1e-6, "the caller's valence rides a take");
            });
        }

        #[test]
        fn lsb1_sync_refusal_logs_the_reason_without_valence() {
            scratch("refuse", |_| {
                let mut b = bind();
                b.focus_id = Some(3);
                sync_lived_hour_use(Some(&mut b), Some(&bridge(1)), 4.0, "tend", Some(0.9));
                b.focus_id = Some(99);
                sync_lived_hour_use(Some(&mut b), Some(&bridge(1)), 5.0, "take", Some(0.9));
                assert_eq!(b.hour.satchel.count(), 0, "a refusal adds nothing");
                let lines = events();
                assert_eq!(lines.len(), 2, "a refusal is still logged");
                assert_eq!((lines[0]["action"].as_str(), lines[0]["outcome"].as_str()), (Some("tend"), Some("no glow")), "an idle node");
                assert_eq!((lines[1]["action"].as_str(), lines[1]["outcome"].as_str()), (Some("take"), Some("no such node")), "an unknown node");
                assert!(lines.iter().all(|l| l.get("valence").is_none()), "a refusal never carries valence");
                assert_eq!(b.last_line, "no such node");
            });
        }

        #[test]
        fn lsb1_sync_second_tend_on_a_tended_node_is_tired() {
            scratch("tired", |_| {
                let mut b = bind();
                b.focus_id = Some(1);
                sync_lived_hour_use(Some(&mut b), Some(&bridge(2)), 1.0, "take", Some(1.0));
                sync_lived_hour_use(Some(&mut b), Some(&bridge(2)), 2.0, "take", Some(1.0));
                assert_eq!(b.hour.satchel.count(), 1, "only the first take lands");
                let lines = events();
                assert_eq!(lines.len(), 2);
                assert_eq!(lines[0]["outcome"], "tended node 1");
                assert_eq!(lines[1]["outcome"], "node is tired — rest it or allocate flow");
                assert!(lines[0].get("valence").is_some() && lines[1].get("valence").is_none());
            });
        }

        #[test]
        fn lsb1_sync_without_a_bridge_still_tends_and_writes_no_event() {
            scratch("nobridge", |_| {
                let mut b = bind();
                sync_lived_hour_use(Some(&mut b), None, 1.0, "take", Some(1.0));
                assert_eq!(b.hour.satchel.count(), 1, "the take still lands");
                assert!(events().is_empty(), "no bridge: no event line");
            });
        }

        #[test]
        fn lsb1_resume_prefers_the_nested_hour_of_an_ingest_tick() {
            let mut hour = LivedHour::new_demo();
            assert!(matches!(hour.tend(1), TendResult::Taken { .. }));
            let tick = LivedTickIngest { hour: Some(hour), ..Default::default() };
            let raw = serde_json::to_string(&tick).unwrap();
            let loaded = resumable_hour_from_tick_raw(&raw).expect("ingest tick with a nested hour resumes");
            assert_eq!(loaded.satchel.count(), 1, "the nested hour is the one returned");
        }

        #[test]
        fn lsb1_resume_refuses_ingest_without_hour_and_garbage() {
            let bare = serde_json::to_string(&LivedTickIngest::default()).unwrap();
            assert!(resumable_hour_from_tick_raw(&bare).is_none(), "an ingest tick with no hour has nothing to resume");
            assert!(resumable_hour_from_tick_raw("").is_none());
            assert!(resumable_hour_from_tick_raw("not json").is_none());
            assert!(resumable_hour_from_tick_raw("{}").is_none());
        }

        #[test]
        fn lsb1_bridge_default_starts_empty_with_a_session_id() {
            let b = LivedSimBridge::default();
            assert_eq!(b.accum, 0.0);
            assert!(b.session_id > 1, "session id is the wall-clock millis, not the 1 fallback");
        }

        #[test]
        fn lsb1_one_hz_gate_accumulates_then_resets_and_writes_nothing() {
            scratch("gate", |_| {
                let mut app = App::new();
                app.insert_resource(Time::<()>::default());
                app.insert_resource(bridge(3));
                app.add_systems(Update, write_lived_tick);
                app.world_mut().resource_mut::<Time>().advance_by(Duration::from_millis(400));
                app.update();
                let accum = |app: &App| app.world().resource::<LivedSimBridge>().accum;
                assert!((accum(&app) - 0.4).abs() < 1e-5, "first 0.4 s accumulates");
                app.update();
                assert!((accum(&app) - 0.8).abs() < 1e-5, "0.8 s: still under the period");
                app.update();
                assert_eq!(accum(&app), 0.0, "1.2 s crosses the period and resets");
                app.update();
                assert!((accum(&app) - 0.4).abs() < 1e-5, "counting starts over from zero, not from the overshoot");
                assert!(!std::path::Path::new(&shared::user_persist::persist_path(TICK_PATH)).exists(), "the 1 Hz gate never writes the tick file");
                assert!(events().is_empty());
            });
        }

        #[test]
        fn lsb1_plugin_registers_the_bridge_and_the_gate() {
            let mut app = App::new();
            app.insert_resource(Time::<()>::default());
            app.add_plugins(LivedSimBridgePlugin);
            assert!(app.world().get_resource::<LivedSimBridge>().is_some(), "plugin inits the bridge");
            app.world_mut().resource_mut::<Time>().advance_by(Duration::from_millis(250));
            app.update();
            assert!((app.world().resource::<LivedSimBridge>().accum - 0.25).abs() < 1e-5, "plugin schedules write_lived_tick on Update");
        }
    }

    /// LEAD-TESTS-1 helper. Runs `f` on this thread under a scoped subscriber and counts WARN events for `target`.
    fn lt1_warns<R>(target: &'static str, f: impl FnOnce() -> R) -> (R, usize) {
        struct Count(&'static str, std::sync::Arc<std::sync::atomic::AtomicUsize>);
        impl tracing::Subscriber for Count {
            fn enabled(&self, meta: &tracing::Metadata<'_>) -> bool {
                *meta.level() == tracing::Level::WARN && meta.target() == self.0
            }
            fn new_span(&self, _span: &tracing::span::Attributes<'_>) -> tracing::span::Id {
                tracing::span::Id::from_u64(1)
            }
            fn record(&self, _span: &tracing::span::Id, _values: &tracing::span::Record<'_>) {}
            fn record_follows_from(&self, _span: &tracing::span::Id, _follows: &tracing::span::Id) {}
            fn event(&self, event: &tracing::Event<'_>) {
                if self.enabled(event.metadata()) {
                    self.1.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                }
            }
            fn enter(&self, _span: &tracing::span::Id) {}
            fn exit(&self, _span: &tracing::span::Id) {}
        }
        let n = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let r = tracing::subscriber::with_default(Count(target, std::sync::Arc::clone(&n)), f);
        (r, n.load(std::sync::atomic::Ordering::Relaxed))
    }

    /// LEAD-TESTS-1 (Lead add-on; AMEND-137 gaps `lived_sim_bridge.rs:119` and `:123`). A write that fails after the
    /// file opens is a failed append, and a failed append logs exactly one `powrush::lived` warning; a good one logs
    /// none. Linux only (`/dev/full` takes the open and refuses the write).
    #[cfg(target_os = "linux")]
    #[test]
    fn lt1_a_write_that_fails_after_open_is_false_and_warns_once() {
        if !std::path::Path::new("/dev/full").exists() {
            return;
        }
        let tmp = std::env::temp_dir().join(format!("powrush-lt1-lsb-{}", std::process::id()));
        let key = shared::user_persist::USER_DIR_OVERRIDE_ENV;
        let _env = crate::test_env::lock();
        let prev = std::env::var(key).ok();
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            std::env::set_var(key, tmp.join("ok"));
            let good = lt1_warns("powrush::lived", || emit_lived_event(7, 1.0, "take", "ok", None));
            let path = shared::user_persist::persist_path(EVENTS_PATH);
            std::fs::remove_file(&path).unwrap();
            std::os::unix::fs::symlink("/dev/full", &path).unwrap();
            let full = lt1_warns("powrush::lived", || emit_lived_event(7, 2.0, "tend", "ok", None));
            (good, full)
        }));
        match prev { Some(v) => std::env::set_var(key, v), None => std::env::remove_var(key) }
        let _ = std::fs::remove_dir_all(&tmp);
        let (good, full) = ran.unwrap();
        assert_eq!(good, (true, 0), "a good append is true and logs nothing");
        assert_eq!(full, (false, 1), "a write that fails after the open is false and logs one warning");
    }
}
