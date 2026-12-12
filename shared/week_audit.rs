//! Phase S — week audit preview (v23.2.39)
//!
//! Week score = tons + restored. Local clock only. No kills.
//! Contact: info@Rathor.ai

use serde::{Deserialize, Serialize};

/// SAVE-VERSION-1. Stamp this build writes as `"v"`. No `"v"` on disk is v0 (tag-era file).
pub const WEEK_AUDIT_V: u16 = 1;

/// Local week bucket. Ra-Thor may read; it does not write.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WeekAudit {
    /// SAVE-VERSION-1. Absent reads as 0 (v0); `from_json` migrates it to `WEEK_AUDIT_V`.
    #[serde(default)] pub v: u16,
    /// Local calendar week key (YYYY-Www or day bucket)
    pub week_id: String,
    pub tons_moved: u32,
    pub restored_count: u32,
    pub updated_at: u64,
}

impl Default for WeekAudit {
    fn default() -> Self {
        Self {
            v: WEEK_AUDIT_V,
            week_id: "local-week".into(),
            tons_moved: 0,
            restored_count: 0,
            updated_at: 0,
        }
    }
}

impl WeekAudit {
    pub fn sync_from_climate(&mut self, tons: u32, restored: u32) {
        self.tons_moved = tons;
        self.restored_count = restored;
        self.updated_at = self.updated_at.saturating_add(1);
    }

    /// One honest yard slab. Not a war HUD.
    /// Deliberately "this week" — the House bill face lives in pause_ledger_face
    /// as "House week" so a stranger can tell bill from yard.
    pub fn slab_line(&self) -> String {
        let (tons, restored) = self.tons_and_restored();
        format!("this week · {tons} tons · {restored} restored")
    }

    /// Score legs only — tons + restored. Never kills, gold, or Market.
    pub fn tons_and_restored(&self) -> (u32, u32) {
        (self.tons_moved, self.restored_count)
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_json(raw: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str::<Self>(raw)?.migrate()
    }

    /// SAVE-VERSION-1. v0 → v1 is stamp-only: v1 is the v0 fields plus `v`. A newer stamp is refused.
    pub(crate) fn migrate(mut self) -> Result<Self, serde_json::Error> {
        match self.v {
            0 => self.v = 1,
            WEEK_AUDIT_V => {}
            _ => return Err(serde::de::Error::custom("week audit stamp is newer than this build")),
        }
        Ok(self)
    }

    /// SAVE-VERSION-1. True when `raw` carries a stamp newer than this build. Do not write over it.
    pub fn stamp_is_newer(raw: &str) -> bool {
        serde_json::from_str::<serde_json::Value>(raw).ok().and_then(|j| j.get("v")?.as_u64()).is_some_and(|v| v > u64::from(WEEK_AUDIT_V))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slab_names_tons_and_restored() {
        let mut w = WeekAudit::default();
        w.sync_from_climate(3, 2);
        let line = w.slab_line();
        assert!(line.contains("3 tons"));
        assert!(line.contains("2 restored"));
        assert!(line.starts_with("this week"));
        assert_eq!(w.tons_and_restored(), (3, 2));
        let low = line.to_lowercase();
        assert!(!low.contains("kill"));
        assert!(!low.contains("gold"));
        assert!(!low.contains("market"));
        assert!(!low.contains("price"));
        assert!(!low.contains("sell"));
    }

    #[test]
    fn json_roundtrip() {
        let mut w = WeekAudit::default();
        w.sync_from_climate(1, 4);
        let loaded = WeekAudit::from_json(&w.to_json().unwrap()).unwrap();
        assert_eq!(loaded.tons_moved, 1);
        assert_eq!(loaded.restored_count, 4);
    }
    fn wa_raw(v: Option<&str>) -> String {
        let stamp = v.map(|v| format!("\"v\":{v},")).unwrap_or_default();
        format!("{{{stamp}\"week_id\":\"2026-W50\",\"tons_moved\":7,\"restored_count\":3,\"updated_at\":11}}")
    }

    /// wa1: the default is stamped v1, names the local week, and starts at zero.
    #[test]
    fn wa1_default_shape() {
        let w = WeekAudit::default();
        assert_eq!(w.v, WEEK_AUDIT_V);
        assert_eq!(WEEK_AUDIT_V, 1);
        assert_eq!(w.week_id, "local-week");
        assert_eq!((w.tons_moved, w.restored_count, w.updated_at), (0, 0, 0));
        assert_eq!(w.tons_and_restored(), (0, 0));
        assert_eq!(w.slab_line(), "this week · 0 tons · 0 restored");
    }

    /// wa2: `sync_from_climate` replaces both legs (it does not add), leaves the
    /// week id and stamp alone, and bumps `updated_at` by one, saturating at the top.
    #[test]
    fn wa2_sync_replaces_legs_and_saturates_clock() {
        let mut w = WeekAudit::default();
        w.sync_from_climate(10, 4);
        w.sync_from_climate(2, 1);
        assert_eq!(w.tons_and_restored(), (2, 1));
        assert_eq!(w.updated_at, 2);
        assert_eq!((w.v, w.week_id.as_str()), (WEEK_AUDIT_V, "local-week"));
        w.sync_from_climate(u32::MAX, u32::MAX);
        assert_eq!(w.tons_and_restored(), (u32::MAX, u32::MAX));
        assert_eq!(w.slab_line(), format!("this week · {} tons · {} restored", u32::MAX, u32::MAX));
        w.updated_at = u64::MAX - 1;
        w.sync_from_climate(0, 0);
        assert_eq!(w.updated_at, u64::MAX);
        w.sync_from_climate(0, 0);
        assert_eq!(w.updated_at, u64::MAX);
        assert_eq!(w.slab_line(), "this week · 0 tons · 0 restored");
    }

    /// wa3: the round trip is byte-stable, and the written file carries `"v": 1`.
    #[test]
    fn wa3_round_trip_is_byte_stable_and_stamped() {
        let mut w = WeekAudit { week_id: "2026-W50".into(), ..WeekAudit::default() };
        w.sync_from_climate(7, 3);
        let raw = w.to_json().unwrap();
        let back = WeekAudit::from_json(&raw).unwrap();
        assert_eq!(back, w);
        assert_eq!(back.to_json().unwrap(), raw);
        let j: serde_json::Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(j["v"], 1);
        assert!(!WeekAudit::stamp_is_newer(&raw));
    }

    /// wa4: a v0 file (no `"v"`, or `"v": 0`) loads, keeps every field, and is
    /// migrated to v1 in memory; a v1 file loads unchanged.
    #[test]
    fn wa4_v0_and_v1_load_and_migrate() {
        for stamp in [None, Some("0"), Some("1")] {
            let raw = wa_raw(stamp);
            let w = WeekAudit::from_json(&raw).unwrap_or_else(|e| panic!("{stamp:?}: {e}"));
            assert_eq!(w.v, WEEK_AUDIT_V, "{stamp:?}");
            assert_eq!(w.week_id, "2026-W50");
            assert_eq!((w.tons_moved, w.restored_count, w.updated_at), (7, 3, 11));
            assert!(!WeekAudit::stamp_is_newer(&raw), "{stamp:?}");
        }
    }

    /// wa5: a newer stamp is refused by `from_json` and flagged by `stamp_is_newer`,
    /// so a caller can avoid writing over it. This holds past the u16 range too.
    #[test]
    fn wa5_newer_stamp_refused_and_flagged() {
        for stamp in ["2", "9", "65535", "65536", "18446744073709551615"] {
            let raw = wa_raw(Some(stamp));
            assert!(WeekAudit::from_json(&raw).is_err(), "{stamp}");
            assert!(WeekAudit::stamp_is_newer(&raw), "{stamp}");
        }
        let err = WeekAudit::from_json(&wa_raw(Some("2"))).unwrap_err().to_string();
        assert!(err.contains("newer than this build"), "{err}");
    }

    /// wa6: `stamp_is_newer` is false on anything it cannot read as an unsigned
    /// stamp: unreadable JSON, non-objects, and negative, fractional, string, bool
    /// or null stamps. `from_json` refuses all of these as malformed instead.
    #[test]
    fn wa6_odd_stamps_are_not_newer_and_do_not_load() {
        for raw in ["", "not json", "[]", "7", "\"v\"", "null"] {
            assert!(!WeekAudit::stamp_is_newer(raw), "{raw:?}");
            assert!(WeekAudit::from_json(raw).is_err(), "{raw:?}");
        }
        for stamp in ["-1", "1.5", "\"2\"", "true", "null", "{}"] {
            let raw = wa_raw(Some(stamp));
            assert!(!WeekAudit::stamp_is_newer(&raw), "{stamp}");
            assert!(WeekAudit::from_json(&raw).is_err(), "{stamp}");
        }
    }

    /// wa7: every field except `v` is required; negative or over-range counters
    /// are errors, not panics; unknown fields are ignored.
    #[test]
    fn wa7_required_fields_ranges_and_unknown_fields() {
        let full = serde_json::json!({
            "v": 1, "week_id": "w", "tons_moved": 1, "restored_count": 2, "updated_at": 3
        });
        for key in ["week_id", "tons_moved", "restored_count", "updated_at"] {
            let mut j = full.clone();
            j.as_object_mut().unwrap().remove(key);
            assert!(WeekAudit::from_json(&j.to_string()).is_err(), "missing {key}");
        }
        for (key, bad) in [
            ("tons_moved", serde_json::json!(-1)),
            ("restored_count", serde_json::json!(4_294_967_296_u64)),
            ("updated_at", serde_json::json!(-5)),
            ("week_id", serde_json::json!(9)),
        ] {
            let mut j = full.clone();
            j[key] = bad;
            assert!(WeekAudit::from_json(&j.to_string()).is_err(), "{key}");
        }
        let mut j = full.clone();
        j["kills"] = serde_json::json!(99);
        j["gold"] = serde_json::json!(5);
        let w = WeekAudit::from_json(&j.to_string()).unwrap();
        assert_eq!(w.tons_and_restored(), (1, 2));
        assert!(!w.to_json().unwrap().contains("kills"));
        assert!(!w.to_json().unwrap().contains("gold"));
    }

    /// wa8: `migrate` directly: 0 becomes 1, 1 stays 1, anything above is an error.
    #[test]
    fn wa8_migrate_direct() {
        for (v, want) in [(0_u16, Some(1_u16)), (1, Some(1)), (2, None), (u16::MAX, None)] {
            let w = WeekAudit { v, ..WeekAudit::default() };
            assert_eq!(w.migrate().ok().map(|w| w.v), want, "v {v}");
        }
    }

    /// wa9: the slab line is exactly the "this week" yard copy, and the week id
    /// never appears in it.
    #[test]
    fn wa9_slab_line_exact_and_week_id_hidden() {
        let mut w = WeekAudit { week_id: "2026-W50 secret".into(), ..WeekAudit::default() };
        w.sync_from_climate(12, 1);
        assert_eq!(w.slab_line(), "this week · 12 tons · 1 restored");
        assert!(!w.slab_line().contains("2026-W50"));
        assert!(!w.slab_line().starts_with("House week"));
    }
}
