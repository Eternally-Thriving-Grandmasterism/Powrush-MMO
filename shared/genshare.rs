//! GenShare Method A + Method B — L0 disk recipe (offline, no socket)
//!
//! Persist grove seed story beside house/climate:
//! `powrush_genshare.jsonl` in the OS user-data dir (or `POWRUSH_USER_DIR`).
//! Cwd `data/powrush_genshare.jsonl` is adopt-only.
//! Recipe = seed story so a peer can rebuild the same yard.
//!
//! Method B (paste / USB): human handoff of the same envelope. Applying a
//! ledger/dress payload requires explicit confirm and must not fire mid-WASD.
//! Cite `docs/GENSHARE.md` Method B. CARD F4-GENSHARE-ADOPT-CONSENT.
//! Never stream glTF / mesh floods. Never bind / dial. Dress = seal+heritage
//! caption only — no combat stats. Prefer with Method D (optional climate
//! piggyback fields). Title Online stays grey. Contact: info@Rathor.ai

use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

use crate::powrush_gen::{climate_epoch, grove_seed_from, id_from_str};

/// L0 offline recipe path (append-only JSONL).
pub const GENSHARE_PATH: &str = "data/powrush_genshare.jsonl";

/// Envelope version for Method A JSONL rows.
pub const GENSHARE_V: u16 = 1;

/// GenShare recipe envelope — seed story, not triangles.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GenShare {
    pub v: u16,
    /// House display id used in house⊕hex match (local offline writer).
    #[serde(default)]
    pub house: String,
    pub hex: String,
    pub epoch: u64,
    pub seed_u64: u64,
    /// Hex digest of climate truth used at write time (integrity / match).
    pub climate_digest: String,
    /// Seal + heritage caption only — no combat stats / +take / +STR.
    pub dress: String,
}

impl GenShare {
    /// Build envelope from lived house/hex/climate feel + dress caption.
    /// Seed is the same grove seed G0 uses (`grove_seed_from`).
    pub fn build(
        house: &str,
        hex: &str,
        epoch: u64,
        seed_u64: u64,
        harmony: f32,
        stress: f32,
        dress: &str,
    ) -> Self {
        Self {
            v: GENSHARE_V,
            house: house.to_string(),
            hex: hex.to_string(),
            epoch,
            seed_u64,
            climate_digest: climate_digest_hex(harmony, stress, hex),
            dress: dress.to_string(),
        }
    }

    /// Convenience: compute epoch + seed from harmony/stress, then build.
    pub fn from_lived(
        house: &str,
        hex: &str,
        harmony: f32,
        stress: f32,
        dress: &str,
    ) -> Self {
        let epoch = climate_epoch(harmony, stress);
        let seed_u64 = grove_seed_from(house, hex, harmony, stress);
        Self::build(house, hex, epoch, seed_u64, harmony, stress, dress)
    }

    pub fn to_json_line(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }

    pub fn from_json_line(raw: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(raw.trim())
    }
}

/// FNV-style hex digest of climate feel + hex id (integrity string, not padded theatre).
pub fn climate_digest_hex(harmony: f32, stress: f32, hex: &str) -> String {
    let mut h = id_from_str(hex);
    // Quantize floats so tiny noise does not churn the digest string.
    let hq = (harmony.clamp(0.0, 1.0) * 1000.0).round() as u64;
    let sq = (stress.clamp(0.0, 1.0) * 1000.0).round() as u64;
    h ^= hq.wrapping_mul(0x9e3779b97f4a7c15);
    h = h.rotate_left(13).wrapping_mul(0xbf58476d1ce4e5b9);
    h ^= sq.wrapping_mul(0x94d049bb133111eb);
    h = h.rotate_left(17).wrapping_mul(0x94d049bb133111eb);
    format!("{h:016x}")
}

/// Soft-fail append one JSON line to `path` (creates parent `data/` as needed).
pub fn append_genshare_at(path: &Path, row: &GenShare) -> bool {
    let Ok(line) = row.to_json_line() else {
        return false;
    };
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let Ok(mut f) = OpenOptions::new().create(true).append(true).open(path) else {
        return false;
    };
    writeln!(f, "{line}").is_ok()
}

/// Append one JSON line to the resolved user-dir [`GENSHARE_PATH`]. Soft-fail.
pub fn append_genshare(row: &GenShare) -> bool {
    append_genshare_at(&crate::user_persist::persist_path(GENSHARE_PATH), row)
}

/// Parse all valid GenShare rows from JSONL text (skips blank / corrupt lines).
pub fn parse_genshare_jsonl(raw: &str) -> Vec<GenShare> {
    raw.lines()
        .filter_map(|line| {
            let t = line.trim();
            if t.is_empty() {
                return None;
            }
            GenShare::from_json_line(t).ok()
        })
        .collect()
}

fn house_matches(row_house: &str, want_house: Option<&str>) -> bool {
    match want_house {
        None => true,
        Some(w) => {
            let a = row_house.trim();
            let b = w.trim();
            a.eq_ignore_ascii_case(b)
        }
    }
}

/// Load best matching row from JSONL text.
///
/// - Prefer last row matching `house` ⊕ `hex` (when `house` is Some).
/// - Else latest row for `hex`.
/// - On same hex, newer `epoch` wins — never merge two seeds.
pub fn load_best_from_jsonl(raw: &str, hex: &str, house: Option<&str>) -> Option<GenShare> {
    let rows = parse_genshare_jsonl(raw);
    let hex_t = hex.trim();
    if hex_t.is_empty() {
        return None;
    }

    // First pass: house⊕hex matches (file order; later + higher epoch wins).
    let mut best_house: Option<GenShare> = None;
    for row in &rows {
        if row.hex.trim() != hex_t {
            continue;
        }
        if !house_matches(&row.house, house) {
            continue;
        }
        // When house filter is set, require house match; when None, all hex rows compete below.
        if house.is_some() {
            best_house = Some(match best_house {
                None => row.clone(),
                Some(prev) => {
                    if row.epoch >= prev.epoch {
                        row.clone()
                    } else {
                        prev
                    }
                }
            });
        }
    }
    if best_house.is_some() {
        return best_house;
    }

    // Fallback: latest for hex (newer epoch wins; later equal-epoch line wins).
    let mut best: Option<GenShare> = None;
    for row in rows {
        if row.hex.trim() != hex_t {
            continue;
        }
        best = Some(match best {
            None => row,
            Some(prev) => {
                if row.epoch >= prev.epoch {
                    row
                } else {
                    prev
                }
            }
        });
    }
    best
}

/// Soft-fail load from path. See [`load_best_from_jsonl`].
pub fn load_genshare_at(path: &Path, hex: &str, house: Option<&str>) -> Option<GenShare> {
    let raw = fs::read_to_string(path).ok()?;
    load_best_from_jsonl(&raw, hex, house)
}

/// Soft-fail load from the resolved user-dir [`GENSHARE_PATH`].
pub fn load_genshare(hex: &str, house: Option<&str>) -> Option<GenShare> {
    load_genshare_at(&crate::user_persist::persist_path(GENSHARE_PATH), hex, house)
}

/// Method B handoff seat: paste buffer or USB file text. Offline. No socket.
/// Cite `docs/GENSHARE.md` Method B.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MethodBHandoff {
    Paste,
    Usb,
}

/// Why Method B did not apply a ledger/dress payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MethodBRefuse {
    /// Paste/USB text is not a GenShare recipe.
    BadPayload,
    /// Explicit confirm is required before applying ledger/dress.
    NeedsConfirm,
    /// Never adopt while the player is in active WASD locomotion.
    MidWasd,
}

/// Parse paste/USB text into a GenShare recipe without applying it.
/// JSON line or JSONL: last valid row wins (one seed, never merge).
pub fn parse_method_b_payload(raw: &str) -> Result<GenShare, MethodBRefuse> {
    parse_genshare_jsonl(raw)
        .into_iter()
        .next_back()
        .ok_or(MethodBRefuse::BadPayload)
}

/// Method B adopt gate (`docs/GENSHARE.md` Method B).
///
/// Paste/USB payload applies only after **explicit confirm**, and **never**
/// while the player is in active WASD locomotion. Staging a paste is not
/// adopt. Does not bind, listen, or light Title Online.
pub fn try_adopt_method_b(
    handoff: MethodBHandoff,
    raw: &str,
    confirmed: bool,
    mid_wasd: bool,
) -> Result<GenShare, MethodBRefuse> {
    let payload = match handoff {
        MethodBHandoff::Paste | MethodBHandoff::Usb => parse_method_b_payload(raw)?,
    };
    if mid_wasd {
        return Err(MethodBRefuse::MidWasd);
    }
    if !confirmed {
        return Err(MethodBRefuse::NeedsConfirm);
    }
    Ok(payload)
}

/// Apply Method B to an L0 ledger path only after the adopt gate passes.
/// Soft-fail append (same as Method A). Does not write on refuse.
pub fn apply_method_b_at(
    path: &Path,
    handoff: MethodBHandoff,
    raw: &str,
    confirmed: bool,
    mid_wasd: bool,
) -> Result<GenShare, MethodBRefuse> {
    let row = try_adopt_method_b(handoff, raw, confirmed, mid_wasd)?;
    let _ = append_genshare_at(path, &row);
    Ok(row)
}

/// Resolve seed for scatter: prefer persisted GenShare seed for house⊕hex,
/// else compute local grove seed. Returns `(seed, from_disk)`.
pub fn resolve_grove_seed(
    house: &str,
    hex: &str,
    harmony: f32,
    stress: f32,
    path: Option<&Path>,
) -> (u64, bool) {
    let owned = path
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| crate::user_persist::persist_path(GENSHARE_PATH));
    if let Some(row) = load_genshare_at(&owned, hex, Some(house)) {
        return (row.seed_u64, true);
    }
    // Hex-only fallback (house absent on older rows).
    if let Some(row) = load_genshare_at(&owned, hex, None) {
        return (row.seed_u64, true);
    }
    (grove_seed_from(house, hex, harmony, stress), false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn tmp_path(tag: &str) -> std::path::PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        std::env::temp_dir().join(format!("powrush_genshare_{tag}_{nanos}.jsonl"))
    }

    #[test]
    fn path_const_beside_house_climate() {
        assert_eq!(GENSHARE_PATH, "data/powrush_genshare.jsonl");
        assert!(GENSHARE_PATH.starts_with("data/powrush_"));
    }

    #[test]
    fn roundtrip_json_line() {
        let g = GenShare::from_lived(
            "Unnamed House",
            "local-hex",
            0.55,
            0.15,
            "Seal · Well · human",
        );
        let line = g.to_json_line().unwrap();
        let back = GenShare::from_json_line(&line).unwrap();
        assert_eq!(g, back);
        assert_eq!(back.v, GENSHARE_V);
        assert!(!back.climate_digest.is_empty());
        assert!(!back.dress.contains("+take"));
        assert!(!back.dress.contains("+STR"));
    }

    #[test]
    fn append_and_load_house_hex_match() {
        let path = tmp_path("append");
        let _ = fs::remove_file(&path);
        let a = GenShare::build(
            "Peace",
            "hex-a",
            3,
            0x1111,
            0.5,
            0.2,
            "Seal · Grove",
        );
        let b = GenShare::build(
            "Other",
            "hex-a",
            5,
            0x2222,
            0.6,
            0.1,
            "Seal · Ember",
        );
        assert!(append_genshare_at(&path, &a));
        assert!(append_genshare_at(&path, &b));
        let hit = load_genshare_at(&path, "hex-a", Some("Peace")).unwrap();
        assert_eq!(hit.seed_u64, 0x1111);
        assert_eq!(hit.house, "Peace");
        let latest = load_genshare_at(&path, "hex-a", None).unwrap();
        // Newer epoch wins on same hex when house filter absent.
        assert_eq!(latest.seed_u64, 0x2222);
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn newer_epoch_wins_never_merge_seeds() {
        let path = tmp_path("epoch");
        let _ = fs::remove_file(&path);
        let old = GenShare::build("H", "hx", 1, 0xaaaa, 0.4, 0.3, "");
        let new = GenShare::build("H", "hx", 4, 0xbbbb, 0.7, 0.1, "Seal · Well");
        assert!(append_genshare_at(&path, &old));
        assert!(append_genshare_at(&path, &new));
        // Older epoch rewritten later must not beat newer epoch.
        let old_again = GenShare::build("H", "hx", 2, 0xcccc, 0.4, 0.3, "");
        assert!(append_genshare_at(&path, &old_again));
        let best = load_genshare_at(&path, "hx", Some("H")).unwrap();
        assert_eq!(best.seed_u64, 0xbbbb);
        assert_eq!(best.epoch, 4);
        // Never average / merge — one seed only.
        assert_ne!(best.seed_u64, (0xaaaa + 0xbbbb) / 2);
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn resolve_prefers_disk_seed() {
        let path = tmp_path("resolve");
        let _ = fs::remove_file(&path);
        let row = GenShare::build(
            "Unnamed House",
            "local-hex",
            9,
            0xdeadbeef,
            0.55,
            0.15,
            "",
        );
        assert!(append_genshare_at(&path, &row));
        let (seed, from_disk) =
            resolve_grove_seed("Unnamed House", "local-hex", 0.55, 0.15, Some(&path));
        assert!(from_disk);
        assert_eq!(seed, 0xdeadbeef);
        let (local, from_disk2) =
            resolve_grove_seed("Fresh House", "brand-new-hex", 0.55, 0.15, Some(&path));
        assert!(!from_disk2);
        assert_eq!(
            local,
            grove_seed_from("Fresh House", "brand-new-hex", 0.55, 0.15)
        );
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn from_lived_seed_matches_grove_seed_from() {
        let g = GenShare::from_lived("Yard", "hx-1", 0.55, 0.15, "Seal · none");
        assert_eq!(g.seed_u64, grove_seed_from("Yard", "hx-1", 0.55, 0.15));
        assert_eq!(g.epoch, climate_epoch(0.55, 0.15));
    }

    fn method_b_line() -> (GenShare, String) {
        let g = GenShare::build(
            "Peace",
            "hex-b",
            3,
            0xbeef,
            0.5,
            0.2,
            "Seal · Grove",
        );
        let line = g.to_json_line().unwrap();
        (g, line)
    }

    #[test]
    fn method_b_paste_without_confirm_does_not_adopt() {
        let (g, line) = method_b_line();
        let err = try_adopt_method_b(MethodBHandoff::Paste, &line, false, false).unwrap_err();
        assert_eq!(err, MethodBRefuse::NeedsConfirm);
        // Staging a paste is not apply — seed must not leak as adopted.
        assert_eq!(g.seed_u64, 0xbeef);
    }

    #[test]
    fn method_b_usb_without_confirm_does_not_adopt() {
        let (_g, line) = method_b_line();
        let err = try_adopt_method_b(MethodBHandoff::Usb, &line, false, false).unwrap_err();
        assert_eq!(err, MethodBRefuse::NeedsConfirm);
    }

    #[test]
    fn method_b_confirm_adopts_when_not_mid_wasd() {
        let (g, line) = method_b_line();
        let adopted =
            try_adopt_method_b(MethodBHandoff::Paste, &line, true, false).unwrap();
        assert_eq!(adopted.seed_u64, g.seed_u64);
        assert_eq!(adopted.dress, "Seal · Grove");
        assert!(!adopted.dress.contains("+take"));
        assert!(!adopted.dress.contains("+STR"));
    }

    #[test]
    fn method_b_never_adopts_mid_wasd_even_with_confirm() {
        let (_g, line) = method_b_line();
        let err = try_adopt_method_b(MethodBHandoff::Usb, &line, true, true).unwrap_err();
        assert_eq!(err, MethodBRefuse::MidWasd);
        let err_paste =
            try_adopt_method_b(MethodBHandoff::Paste, &line, true, true).unwrap_err();
        assert_eq!(err_paste, MethodBRefuse::MidWasd);
    }

    #[test]
    fn method_b_bad_payload_refuses_before_confirm() {
        assert_eq!(
            try_adopt_method_b(MethodBHandoff::Paste, "not-a-recipe", true, false),
            Err(MethodBRefuse::BadPayload)
        );
        assert_eq!(
            parse_method_b_payload("   \n"),
            Err(MethodBRefuse::BadPayload)
        );
    }

    #[test]
    fn method_b_apply_writes_ledger_only_after_confirm_not_mid_wasd() {
        let path = tmp_path("method_b");
        let _ = fs::remove_file(&path);
        let (g, line) = method_b_line();

        assert_eq!(
            apply_method_b_at(&path, MethodBHandoff::Usb, &line, false, false),
            Err(MethodBRefuse::NeedsConfirm)
        );
        assert!(
            !path.exists()
                || fs::read_to_string(&path)
                    .map(|s| s.trim().is_empty())
                    .unwrap_or(true)
        );

        assert_eq!(
            apply_method_b_at(&path, MethodBHandoff::Usb, &line, true, true),
            Err(MethodBRefuse::MidWasd)
        );
        assert!(
            !path.exists()
                || fs::read_to_string(&path)
                    .map(|s| s.trim().is_empty())
                    .unwrap_or(true)
        );

        let applied =
            apply_method_b_at(&path, MethodBHandoff::Usb, &line, true, false).unwrap();
        assert_eq!(applied.seed_u64, g.seed_u64);
        let loaded = load_genshare_at(&path, "hex-b", Some("Peace")).unwrap();
        assert_eq!(loaded.seed_u64, 0xbeef);
        assert_eq!(loaded.dress, "Seal · Grove");
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn method_b_adopt_keeps_title_online_grey() {
        let (_g, line) = method_b_line();
        let adopted =
            try_adopt_method_b(MethodBHandoff::Paste, &line, true, false).unwrap();
        assert_eq!(adopted.v, GENSHARE_V);
        assert_eq!(
            crate::net_mode::NetMode::default(),
            crate::net_mode::NetMode::Offline
        );
        assert!(!crate::net_mode::NetMode::default().title_online_enabled());
        assert!(!crate::net_mode::NetMode::Online.title_online_enabled());
        assert!(!crate::net_mode::NetMode::Online.server_unparked());
    }

    // GENSHARE-EDGE-TESTS-1: envelope shape, digest snapshots and quantizing, JSONL
    // parsing, best-row selection, the Method B gate order and the disk paths. Tests
    // only; every disk test uses its own unique temp file or dir and cleans up. No test
    // touches the process env or the user dir.

    fn uniq(tag: &str) -> std::path::PathBuf {
        use std::sync::atomic::{AtomicU32, Ordering};
        static N: AtomicU32 = AtomicU32::new(0);
        std::env::temp_dir().join(format!(
            "powrush_gse_{tag}_{}_{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ))
    }

    fn row(house: &str, hex: &str, epoch: u64, seed: u64) -> GenShare {
        GenShare::build(house, hex, epoch, seed, 0.5, 0.5, "d")
    }

    fn jsonl(rows: &[GenShare]) -> String {
        rows.iter()
            .map(|r| r.to_json_line().unwrap())
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// GS1: envelope fields, wire keys, required and optional keys.
    #[test]
    fn gs1_envelope_build_wire_and_required_keys() {
        assert_eq!(GENSHARE_V, 1);
        let g = GenShare::build("Y", "h", 2, u64::MAX, 0.5, 0.5, "d");
        assert_eq!(
            (
                g.v,
                g.house.as_str(),
                g.hex.as_str(),
                g.epoch,
                g.seed_u64,
                g.dress.as_str()
            ),
            (1, "Y", "h", 2, u64::MAX, "d")
        );
        assert_eq!(g.climate_digest, climate_digest_hex(0.5, 0.5, "h"));
        let asym = GenShare::build("Y", "h", 2, 1, 0.8, 0.2, "d");
        assert_eq!(asym.climate_digest, climate_digest_hex(0.8, 0.2, "h"));
        assert_ne!(asym.climate_digest, climate_digest_hex(0.2, 0.8, "h"));
        let line = g.to_json_line().unwrap();
        assert_eq!(
            line,
            r#"{"v":1,"house":"Y","hex":"h","epoch":2,"seed_u64":18446744073709551615,"climate_digest":"e5a97aa3419b91d4","dress":"d"}"#
        );
        assert!(!line.contains('\n'));
        assert_eq!(GenShare::from_json_line(&line).unwrap(), g);
        assert_eq!(
            GenShare::from_json_line(&format!("  {line}\r\n")).unwrap(),
            g
        );
        // from_lived is build over the lived epoch and seed.
        let l = GenShare::from_lived("Yard", "hx", 0.8, 0.2, "Seal · Well");
        assert_eq!(
            l,
            GenShare::build(
                "Yard",
                "hx",
                climate_epoch(0.8, 0.2),
                grove_seed_from("Yard", "hx", 0.8, 0.2),
                0.8,
                0.2,
                "Seal · Well"
            )
        );
        // `house` is optional on read; every other key is required; unknown keys are ignored.
        let j: serde_json::Value = serde_json::from_str(&line).unwrap();
        assert_eq!(j.as_object().unwrap().len(), 7);
        let mut no_house = j.clone();
        no_house.as_object_mut().unwrap().remove("house");
        assert_eq!(
            GenShare::from_json_line(&no_house.to_string())
                .unwrap()
                .house,
            ""
        );
        for k in ["v", "hex", "epoch", "seed_u64", "climate_digest", "dress"] {
            let mut m = j.clone();
            m.as_object_mut().unwrap().remove(k);
            assert!(GenShare::from_json_line(&m.to_string()).is_err(), "{k}");
        }
        let mut extra = j.clone();
        extra["future"] = serde_json::json!(1);
        assert_eq!(GenShare::from_json_line(&extra.to_string()).unwrap(), g);
        for bad in ["", "{}", "[]", "not json", "{\"v\":1}"] {
            assert!(GenShare::from_json_line(bad).is_err(), "{bad:?}");
        }
    }

    /// GS2: digest snapshots, 16 lowercase hex chars, quantizing and clamps.
    #[test]
    fn gs2_climate_digest_snapshots_and_quantizing() {
        assert_eq!(climate_digest_hex(0.0, 0.0, ""), "a6f74e7d05533ba5");
        assert_eq!(
            climate_digest_hex(0.55, 0.15, "local-hex"),
            "8118585d5be8bd65"
        );
        assert_eq!(climate_digest_hex(1.0, 1.0, "hx"), "68b056655008ff04");
        for (h, s, hex) in [(0.0, 0.0, ""), (0.3, 0.9, "a"), (1.0, 0.0, "zzz")] {
            let d = climate_digest_hex(h, s, hex);
            assert_eq!(d.len(), 16);
            assert!(
                d.chars()
                    .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)),
                "{d}"
            );
        }
        // A digest that starts with 0 keeps its zero padding.
        let z = climate_digest_hex(0.024, 0.5, "h");
        assert_eq!(z, "0f3f09e0b4aec0d8");
        assert_eq!(z.len(), 16);
        // Quantized to 1/1000: noise under half a step is the same digest.
        let base = climate_digest_hex(0.5, 0.25, "h");
        assert_eq!(climate_digest_hex(0.5004, 0.25, "h"), base);
        assert_eq!(climate_digest_hex(0.5, 0.2504, "h"), base);
        assert_ne!(climate_digest_hex(0.5006, 0.25, "h"), base);
        assert_ne!(climate_digest_hex(0.5, 0.2506, "h"), base);
        // Out of range clamps; each input matters and harmony/stress are not symmetric.
        assert_eq!(
            climate_digest_hex(-5.0, 9.0, "h"),
            climate_digest_hex(0.0, 1.0, "h")
        );
        assert_eq!(
            climate_digest_hex(9.0, -5.0, "h"),
            climate_digest_hex(1.0, 0.0, "h")
        );
        assert_ne!(
            climate_digest_hex(0.2, 0.7, "h"),
            climate_digest_hex(0.7, 0.2, "h")
        );
        assert_ne!(
            climate_digest_hex(0.5, 0.5, "h"),
            climate_digest_hex(0.5, 0.5, "H")
        );
        assert_ne!(
            climate_digest_hex(0.5, 0.5, "h"),
            climate_digest_hex(0.5, 0.5, "h ")
        );
    }

    /// GS3: JSONL parsing skips blank, corrupt and foreign lines and keeps order.
    #[test]
    fn gs3_parse_jsonl_skips_bad_lines_and_keeps_order() {
        let a = row("A", "h", 1, 1);
        let b = row("B", "h", 2, 2);
        assert!(parse_genshare_jsonl("").is_empty());
        assert!(parse_genshare_jsonl("\n  \n\t\n").is_empty());
        assert!(parse_genshare_jsonl("garbage\n{}\n[1]\n{\"v\":1}").is_empty());
        let raw = format!(
            "\n{}\r\ngarbage\n   \n  {}  \n{{\"v\":1,\"hex\":3}}\n",
            a.to_json_line().unwrap(),
            b.to_json_line().unwrap()
        );
        assert_eq!(parse_genshare_jsonl(&raw), vec![a.clone(), b.clone()]);
        assert_eq!(
            parse_genshare_jsonl(&jsonl(&[b.clone(), a.clone()])),
            vec![b, a]
        );
    }

    /// GS4: best-row selection: house filter, fallback, epoch and tie rules.
    #[test]
    fn gs4_load_best_selection_rules() {
        let raw = jsonl(&[
            row("Oak", "h1", 3, 31),
            row("Elm", "h1", 5, 51),
            row("oak ", "h1", 3, 32),
            row("Oak", "h1", 2, 21),
            row("Oak", "h2", 9, 91),
        ]);
        let seed = |hex: &str, house: Option<&str>| {
            load_best_from_jsonl(&raw, hex, house).map(|r| r.seed_u64)
        };
        // House filter is trim and ASCII-case-insensitive; epoch wins, ties go to the later line.
        assert_eq!(seed("h1", Some("Oak")), Some(32));
        assert_eq!(seed("h1", Some(" OAK")), Some(32));
        assert_eq!(seed("h1", Some("elm")), Some(51));
        // No house: highest epoch for the hex across all houses.
        assert_eq!(seed("h1", None), Some(51));
        assert_eq!(seed("h2", None), Some(91));
        // A house with no rows on that hex falls back to the hex's best row.
        assert_eq!(seed("h1", Some("Ash")), Some(51));
        assert_eq!(seed("h2", Some("Ash")), Some(91));
        // Unknown hex, empty hex and wrong case are None; the hex is trimmed.
        assert_eq!(seed("h3", None), None);
        let blank = jsonl(&[row("A", "", 1, 5), row("A", "  ", 2, 6)]);
        assert_eq!(load_best_from_jsonl(&blank, "", None), None);
        assert_eq!(load_best_from_jsonl(&blank, "  ", Some("A")), None);
        assert_eq!(seed("", None), None);
        assert_eq!(seed("  ", Some("Oak")), None);
        assert_eq!(seed("H1", None), None);
        assert_eq!(seed("  h1 ", Some("Oak")), Some(32));
        assert_eq!(load_best_from_jsonl("", "h1", None), None);
        // A stored hex with padding still matches a clean ask.
        let padded = jsonl(&[row("A", " h ", 1, 7)]);
        assert_eq!(
            load_best_from_jsonl(&padded, "h", None).unwrap().seed_u64,
            7
        );
        // The padded row still wins the house pass over a higher-epoch clean row of another house.
        let mixed = jsonl(&[row("A", " h ", 1, 7), row("B", "h", 5, 8)]);
        assert_eq!(
            load_best_from_jsonl(&mixed, "h", Some("A"))
                .unwrap()
                .seed_u64,
            7
        );
        assert_eq!(
            load_best_from_jsonl(&mixed, "h", Some("B"))
                .unwrap()
                .seed_u64,
            8
        );
        assert_eq!(load_best_from_jsonl(&mixed, "h", None).unwrap().seed_u64, 8);
        // A later row with a lower epoch never replaces a higher one.
        let rows = jsonl(&[row("A", "h", 9, 1), row("A", "h", 4, 2)]);
        assert_eq!(
            load_best_from_jsonl(&rows, "h", Some("A"))
                .unwrap()
                .seed_u64,
            1
        );
        assert_eq!(load_best_from_jsonl(&rows, "h", None).unwrap().seed_u64, 1);
        // Equal epoch: the later line wins in both passes.
        let tie = jsonl(&[row("A", "h", 4, 1), row("A", "h", 4, 2)]);
        assert_eq!(
            load_best_from_jsonl(&tie, "h", Some("A")).unwrap().seed_u64,
            2
        );
        assert_eq!(load_best_from_jsonl(&tie, "h", None).unwrap().seed_u64, 2);
        // Seeds are never merged: the result is exactly one stored row.
        let got = load_best_from_jsonl(&raw, "h1", Some("Oak")).unwrap();
        assert!(parse_genshare_jsonl(&raw).contains(&got));
    }

    /// GS5: Method B gate order, last-row-wins payloads and the Paste/Usb parity.
    #[test]
    fn gs5_method_b_gate_order_and_payloads() {
        let a = row("A", "hb", 1, 1);
        let b = row("B", "hb", 2, 2);
        let line = |g: &GenShare| g.to_json_line().unwrap();
        assert_eq!(parse_method_b_payload(""), Err(MethodBRefuse::BadPayload));
        assert_eq!(
            parse_method_b_payload("   \n"),
            Err(MethodBRefuse::BadPayload)
        );
        assert_eq!(
            parse_method_b_payload("hello"),
            Err(MethodBRefuse::BadPayload)
        );
        assert_eq!(parse_method_b_payload("{}"), Err(MethodBRefuse::BadPayload));
        assert_eq!(parse_method_b_payload(&line(&a)), Ok(a.clone()));
        // Last valid row wins, trailing garbage is skipped, order is file order.
        let multi = format!("{}\n{}\nlast words", line(&a), line(&b));
        assert_eq!(parse_method_b_payload(&multi), Ok(b.clone()));
        let swapped = format!("{}\n{}\n", line(&b), line(&a));
        assert_eq!(parse_method_b_payload(&swapped), Ok(a.clone()));
        // Gate order: bad payload, then mid-WASD, then confirm. Same for Paste and Usb.
        for handoff in [MethodBHandoff::Paste, MethodBHandoff::Usb] {
            let l = line(&a);
            for (raw, confirmed, wasd, want) in [
                ("junk", false, false, Err(MethodBRefuse::BadPayload)),
                ("junk", true, true, Err(MethodBRefuse::BadPayload)),
                ("", true, false, Err(MethodBRefuse::BadPayload)),
                (l.as_str(), false, true, Err(MethodBRefuse::MidWasd)),
                (l.as_str(), true, true, Err(MethodBRefuse::MidWasd)),
                (l.as_str(), false, false, Err(MethodBRefuse::NeedsConfirm)),
                (l.as_str(), true, false, Ok(a.clone())),
            ] {
                assert_eq!(
                    try_adopt_method_b(handoff, raw, confirmed, wasd),
                    want,
                    "{handoff:?} {raw:?} confirm {confirmed} wasd {wasd}"
                );
            }
        }
    }

    /// GS6: append and load on disk, the Method B write gate and the seed resolver.
    #[test]
    fn gs6_disk_append_method_b_write_gate_and_resolver() {
        let dir = uniq("dir");
        let path = dir.join("nested").join("g.jsonl");
        let a = row("Oak", "hx", 3, 111);
        // Append creates parent dirs, adds one line each time, never rewrites.
        assert!(append_genshare_at(&path, &a));
        let b = row("Oak", "hx", 5, 222);
        assert!(append_genshare_at(&path, &b));
        let text = fs::read_to_string(&path).unwrap();
        assert_eq!(
            text,
            format!(
                "{}\n{}\n",
                a.to_json_line().unwrap(),
                b.to_json_line().unwrap()
            )
        );
        assert_eq!(load_genshare_at(&path, "hx", Some("Oak")), Some(b.clone()));
        assert_eq!(load_genshare_at(&path, "other", None), None);
        assert_eq!(
            load_genshare_at(&dir.join("missing.jsonl"), "hx", None),
            None
        );
        // A directory in place of the file soft-fails.
        assert!(!append_genshare_at(&dir, &a));
        assert_eq!(load_genshare_at(&dir, "hx", None), None);
        // Resolver: disk seed for the house, hex fallback for another house, else the local seed.
        assert_eq!(
            resolve_grove_seed("Oak", "hx", 0.5, 0.5, Some(&path)),
            (222, true)
        );
        assert_eq!(
            resolve_grove_seed("oak", "hx", 0.5, 0.5, Some(&path)),
            (222, true)
        );
        assert_eq!(
            resolve_grove_seed("Elm", "hx", 0.5, 0.5, Some(&path)),
            (222, true)
        );
        assert_eq!(
            resolve_grove_seed("Oak", "hy", 0.5, 0.5, Some(&path)),
            (grove_seed_from("Oak", "hy", 0.5, 0.5), false)
        );
        // The house pass picks that house's own row even when another house has a newer one.
        assert!(append_genshare_at(&path, &row("Elm", "hx", 9, 999)));
        assert_eq!(
            resolve_grove_seed("Oak", "hx", 0.5, 0.5, Some(&path)),
            (222, true)
        );
        assert_eq!(
            resolve_grove_seed("Elm", "hx", 0.5, 0.5, Some(&path)),
            (999, true)
        );
        assert_eq!(
            resolve_grove_seed("Ash", "hx", 0.5, 0.5, Some(&path)),
            (999, true)
        );
        let gone = dir.join("gone.jsonl");
        assert_eq!(
            resolve_grove_seed("Oak", "hx", 0.2, 0.9, Some(&gone)),
            (grove_seed_from("Oak", "hx", 0.2, 0.9), false)
        );
        // Method B writes only after the gate passes; a refusal leaves no file at all.
        let mb = dir.join("mb.jsonl");
        let l = a.to_json_line().unwrap();
        for (raw, confirmed, wasd, want) in [
            ("junk", true, false, MethodBRefuse::BadPayload),
            (l.as_str(), true, true, MethodBRefuse::MidWasd),
            (l.as_str(), false, false, MethodBRefuse::NeedsConfirm),
        ] {
            assert_eq!(
                apply_method_b_at(&mb, MethodBHandoff::Paste, raw, confirmed, wasd),
                Err(want)
            );
            assert!(!mb.exists(), "{want:?} must not create the ledger");
        }
        assert_eq!(
            apply_method_b_at(&mb, MethodBHandoff::Usb, &l, true, false),
            Ok(a.clone())
        );
        assert_eq!(fs::read_to_string(&mb).unwrap(), format!("{l}\n"));
        assert_eq!(
            apply_method_b_at(&mb, MethodBHandoff::Paste, &l, true, false),
            Ok(a)
        );
        assert_eq!(
            fs::read_to_string(&mb).unwrap().lines().count(),
            2,
            "adopting twice appends twice"
        );
        fs::remove_dir_all(&dir).ok();
    }
}
