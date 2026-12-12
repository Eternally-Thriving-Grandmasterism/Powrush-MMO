//! CARD HUD-EDIT-DATA-1 — step 4a of the UI layout epic.
//!
//! Q16: the saved HUD layout is its own file, [`HUD_LAYOUT_PATH`], through
//! [`crate::user_persist::read_named`] and [`crate::user_persist::write_named`].
//! `powrush_settings.json` keeps only `hud_preset`.
//!
//! Design §5. A failure never edits the file. [`load_hud_layout`] only reads.
//! user_persist alone owns the last-good `.bak` / `.tmp` rule. This module does
//! no file I/O of its own, and its tests drive the pure classify and serde
//! functions on raw strings. Nothing calls load or save yet. Step 4b wires
//! edit mode.

use serde::{Deserialize, Serialize};

use crate::user_persist::{read_named, write_named};

/// Cwd-relative name. [`crate::user_persist::persist_file_name`] stores the file
/// as `powrush_hud_layout.json` in the resolved user dir.
pub const HUD_LAYOUT_PATH: &str = "data/powrush_hud_layout.json";

/// Breaking changes to the save shape take a new schema string.
pub const HUD_LAYOUT_SCHEMA: &str = "powrush_hud_layout_v1";

/// §6.2 absolute width cap. The per-anchor floor is the anchor's coded width,
/// applied by the client. This cap is `min(640, window width − 32)`'s ceiling.
pub const HUD_LAYOUT_WIDTH_MAX: f32 = 640.0;

/// Preset ids §5 allows in `base`.
pub const HUD_LAYOUT_PRESETS: [&str; 3] = ["classic", "minimal", "management"];

/// Design §2.1 corners. Edge midpoints use `centre` on the free axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum HudLayoutCorner {
    TopLeft,
    TopCentre,
    TopRight,
    BottomLeft,
    BottomCentre,
    BottomRight,
}

/// One anchor override. Anchors absent from the list keep the preset.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HudLayoutAnchor {
    pub id: String,
    pub corner: HudLayoutCorner,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub hidden: bool,
}

/// Design §5 save shape.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HudLayoutFile {
    pub schema: String,
    pub registry_rev: u32,
    pub base: String,
    pub anchors: Vec<HudLayoutAnchor>,
}

impl HudLayoutFile {
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_json(raw: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(raw)
    }
}

/// Design §5 load outcomes F1–F5. The file is never rewritten.
#[derive(Clone, Debug, PartialEq)]
pub enum HudLayoutLoad {
    /// Parsed. The client still applies F4–F6 before anything is shown.
    Loaded(HudLayoutFile),
    /// F1. Missing or unreadable (`read_named` failed, including non-JSON).
    Missing,
    /// F2. JSON that is not this save shape.
    Parse,
    /// F3. Unknown or newer `schema`. The file is left as it was.
    Schema,
    /// F4. `registry_rev` is not the current rev. Overrides are dropped.
    /// `base` is a known preset.
    Stale { base: String },
    /// F5. Unknown anchor id or base, a non-finite number, or a width outside
    /// the §6.2 absolute cap. No partial apply. `base` is `Some` when the
    /// preset name is known; `None` means the caller uses classic.
    Refused { base: Option<String> },
}

/// Read [`HUD_LAYOUT_PATH`] and classify F1–F5. Does not write.
///
/// `current_rev` is the client's `HUD_REGISTRY_REV`. `known_anchor_ids` are
/// the anchor ids of `base` (step 4b passes the registry). This function does
/// not know coded widths; a width above [`HUD_LAYOUT_WIDTH_MAX`], below or
/// equal to zero, or non-finite is F5. The client refuses a width below the
/// anchor's coded width.
pub fn load_hud_layout(current_rev: u32, known_anchor_ids: &[&str]) -> HudLayoutLoad {
    classify_hud_layout_read(read_named(HUD_LAYOUT_PATH), current_rev, known_anchor_ids)
}

/// Classify the result of a read. `Err` (missing, or not JSON per
/// `read_named`) is F1; text goes to [`classify_hud_layout`]. Pure.
pub fn classify_hud_layout_read(
    read: std::io::Result<String>,
    current_rev: u32,
    known_anchor_ids: &[&str],
) -> HudLayoutLoad {
    match read {
        Ok(raw) => classify_hud_layout(&raw, current_rev, known_anchor_ids),
        Err(_) => HudLayoutLoad::Missing,
    }
}

/// Classify a save that already reads as text. Same F2–F5 rules as
/// [`load_hud_layout`]. Does not touch the disk.
pub fn classify_hud_layout(
    raw: &str,
    current_rev: u32,
    known_anchor_ids: &[&str],
) -> HudLayoutLoad {
    match HudLayoutFile::from_json(raw) {
        Ok(file) => classify_hud_layout_file(file, current_rev, known_anchor_ids),
        Err(_) => HudLayoutLoad::Parse,
    }
}

/// F3–F5 on a parsed file. JSON has no NaN, so a non-finite field is checked
/// here after parse. Does not touch the disk.
pub fn classify_hud_layout_file(
    file: HudLayoutFile,
    current_rev: u32,
    known_anchor_ids: &[&str],
) -> HudLayoutLoad {
    if file.schema != HUD_LAYOUT_SCHEMA {
        return HudLayoutLoad::Schema;
    }
    let base_known = known_preset(&file.base);
    if file.registry_rev != current_rev {
        if base_known {
            return HudLayoutLoad::Stale { base: file.base };
        }
        return HudLayoutLoad::Refused { base: None };
    }
    if !base_known {
        return HudLayoutLoad::Refused { base: None };
    }
    if anchors_refused(&file.anchors, known_anchor_ids) {
        return HudLayoutLoad::Refused {
            base: Some(file.base),
        };
    }
    HudLayoutLoad::Loaded(file)
}

/// [`HudLayoutFile::to_json`] then [`write_named`]. Step 4b will call this
/// from Save. Load does not.
pub fn save_hud_layout(file: &HudLayoutFile) -> std::io::Result<()> {
    let json = file
        .to_json()
        .map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?;
    write_named(HUD_LAYOUT_PATH, json)
}

fn known_preset(base: &str) -> bool {
    HUD_LAYOUT_PRESETS.contains(&base)
}

fn anchors_refused(anchors: &[HudLayoutAnchor], known_anchor_ids: &[&str]) -> bool {
    let mut seen: Vec<&str> = Vec::new();
    for anchor in anchors {
        if anchor.id.is_empty() || !known_anchor_ids.iter().any(|id| *id == anchor.id) {
            return true;
        }
        if seen.iter().any(|id| *id == anchor.id) {
            return true;
        }
        seen.push(anchor.id.as_str());
        if !anchor.x.is_finite() || !anchor.y.is_finite() || !anchor.width.is_finite() {
            return true;
        }
        if anchor.width <= 0.0 || anchor.width > HUD_LAYOUT_WIDTH_MAX {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Error, ErrorKind};

    fn sample() -> HudLayoutFile {
        HudLayoutFile {
            schema: HUD_LAYOUT_SCHEMA.into(),
            registry_rev: 1,
            base: "classic".into(),
            anchors: vec![HudLayoutAnchor {
                id: "PLACE_NAME".into(),
                corner: HudLayoutCorner::TopCentre,
                x: 0.0,
                y: 16.0,
                width: 280.0,
                hidden: false,
            }],
        }
    }

    #[test]
    fn load_f1_missing_or_unreadable_writes_nothing() {
        let missing = Err(Error::new(ErrorKind::NotFound, "no save"));
        assert_eq!(
            classify_hud_layout_read(missing, 1, &["PLACE_NAME"]),
            HudLayoutLoad::Missing
        );
        let unreadable = Err(Error::new(
            ErrorKind::InvalidData,
            "persist file is not json",
        ));
        assert_eq!(
            classify_hud_layout_read(unreadable, 1, &["PLACE_NAME"]),
            HudLayoutLoad::Missing
        );
        let json = sample().to_json().unwrap();
        assert_eq!(
            classify_hud_layout_read(Ok(json), 1, &["PLACE_NAME"]),
            HudLayoutLoad::Loaded(sample())
        );
    }

    #[test]
    fn load_f2_wrong_shape_is_parse_and_keeps_bytes() {
        let raw = r#"{"schema":"powrush_hud_layout_v1","registry_rev":1,"base":"classic","anchors":[{"id":"VOICE","corner":"top-center"}]}"#;
        assert_eq!(
            classify_hud_layout(raw, 1, &["VOICE"]),
            HudLayoutLoad::Parse
        );
        assert_eq!(
            classify_hud_layout("not-json", 1, &["VOICE"]),
            HudLayoutLoad::Parse
        );
    }

    #[test]
    fn load_f3_unknown_schema_keeps_file() {
        let raw =
            r#"{"schema":"powrush_hud_layout_v2","registry_rev":1,"base":"classic","anchors":[]}"#;
        assert_eq!(classify_hud_layout(raw, 1, &[]), HudLayoutLoad::Schema);
    }

    #[test]
    fn load_f4_stale_rev_drops_overrides() {
        let raw = r#"{"schema":"powrush_hud_layout_v1","registry_rev":99,"base":"minimal","anchors":[{"id":"NOPE","corner":"top-left","x":1,"y":1,"width":900,"hidden":true}]}"#;
        assert_eq!(
            classify_hud_layout(raw, 1, &["CORNER"]),
            HudLayoutLoad::Stale {
                base: "minimal".into(),
            }
        );
    }

    #[test]
    fn load_f5_refuses_unknown_base_id_width_and_non_finite() {
        let known = ["PLACE_NAME", "VOICE"];
        let unknown_base =
            r#"{"schema":"powrush_hud_layout_v1","registry_rev":1,"base":"compact","anchors":[]}"#;
        assert_eq!(
            classify_hud_layout(unknown_base, 1, &known),
            HudLayoutLoad::Refused { base: None }
        );

        let unknown_id = r#"{"schema":"powrush_hud_layout_v1","registry_rev":1,"base":"classic","anchors":[{"id":"NOPE","corner":"top-left","x":16,"y":16,"width":280,"hidden":false}]}"#;
        assert_eq!(
            classify_hud_layout(unknown_id, 1, &known),
            HudLayoutLoad::Refused {
                base: Some("classic".into()),
            }
        );

        let wide = r#"{"schema":"powrush_hud_layout_v1","registry_rev":1,"base":"classic","anchors":[{"id":"VOICE","corner":"bottom-right","x":16,"y":221,"width":641,"hidden":false}]}"#;
        assert_eq!(
            classify_hud_layout(wide, 1, &known),
            HudLayoutLoad::Refused {
                base: Some("classic".into()),
            }
        );

        let zero = r#"{"schema":"powrush_hud_layout_v1","registry_rev":1,"base":"classic","anchors":[{"id":"VOICE","corner":"bottom-right","x":16,"y":221,"width":0,"hidden":false}]}"#;
        assert_eq!(
            classify_hud_layout(zero, 1, &known),
            HudLayoutLoad::Refused {
                base: Some("classic".into()),
            }
        );

        let mut non_finite = sample();
        non_finite.anchors[0].x = f32::NAN;
        assert_eq!(
            classify_hud_layout_file(non_finite, 1, &known),
            HudLayoutLoad::Refused {
                base: Some("classic".into()),
            }
        );
        let mut infinite = sample();
        infinite.anchors[0].width = f32::INFINITY;
        assert_eq!(
            classify_hud_layout_file(infinite, 1, &known),
            HudLayoutLoad::Refused {
                base: Some("classic".into()),
            }
        );
    }

    #[test]
    fn save_round_trips_through_serde() {
        assert_eq!(HUD_LAYOUT_PATH, "data/powrush_hud_layout.json");
        assert_eq!(HUD_LAYOUT_SCHEMA, "powrush_hud_layout_v1");
        let file = sample();
        let json = file.to_json().unwrap();
        assert!(json.contains("\"schema\": \"powrush_hud_layout_v1\""));
        assert!(json.contains("\"corner\": \"top-centre\""));
        assert!(json.contains("\"registry_rev\": 1"));
        assert!(json.contains("\"base\": \"classic\""));
        let back = HudLayoutFile::from_json(&json).unwrap();
        assert_eq!(back, file);
        assert_eq!(
            classify_hud_layout(&json, 1, &["PLACE_NAME"]),
            HudLayoutLoad::Loaded(file)
        );
    }

    // HUD-LAYOUT-BOUNDS-1: boundary cover for the F1-F5 load checks. Tests only.

    const KNOWN: [&str; 3] = ["PLACE_NAME", "VOICE", "CORNER"];

    fn refused_classic() -> HudLayoutLoad {
        HudLayoutLoad::Refused {
            base: Some("classic".into()),
        }
    }

    fn with_width(width: f32) -> HudLayoutFile {
        let mut file = sample();
        file.anchors[0].width = width;
        file
    }

    fn anchor(id: &str) -> HudLayoutAnchor {
        HudLayoutAnchor {
            id: id.into(),
            corner: HudLayoutCorner::BottomRight,
            x: 16.0,
            y: 16.0,
            width: 200.0,
            hidden: false,
        }
    }

    #[test]
    fn hlb1_width_edges() {
        for ok in [HUD_LAYOUT_WIDTH_MAX, 639.99, 1.0, 0.001, f32::MIN_POSITIVE] {
            assert_eq!(
                classify_hud_layout_file(with_width(ok), 1, &KNOWN),
                HudLayoutLoad::Loaded(with_width(ok)),
                "width {ok}"
            );
        }
        let just_above = f32::from_bits(HUD_LAYOUT_WIDTH_MAX.to_bits() + 1);
        for bad in [0.0, -0.0, -1.0, just_above, 641.0, 1.0e9, f32::NEG_INFINITY] {
            assert_eq!(
                classify_hud_layout_file(with_width(bad), 1, &KNOWN),
                refused_classic(),
                "width {bad}"
            );
        }
    }

    #[test]
    fn hlb2_width_edges_through_json() {
        let raw = |w: &str| {
            format!(
                r#"{{"schema":"powrush_hud_layout_v1","registry_rev":1,"base":"classic","anchors":[{{"id":"VOICE","corner":"top-left","x":0,"y":0,"width":{w},"hidden":false}}]}}"#
            )
        };
        assert!(matches!(classify_hud_layout(&raw("640"), 1, &KNOWN), HudLayoutLoad::Loaded(_)));
        assert!(matches!(classify_hud_layout(&raw("640.0"), 1, &KNOWN), HudLayoutLoad::Loaded(_)));
        for bad in ["640.001", "0", "-0", "-280"] {
            assert_eq!(classify_hud_layout(&raw(bad), 1, &KNOWN), refused_classic(), "width {bad}");
        }
        assert_eq!(classify_hud_layout(&raw("null"), 1, &KNOWN), HudLayoutLoad::Parse);
        assert_eq!(classify_hud_layout(&raw("\"280\""), 1, &KNOWN), HudLayoutLoad::Parse);
    }

    #[test]
    fn hlb3_non_finite_x_y_width_are_refused() {
        for v in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            let mut x = sample();
            x.anchors[0].x = v;
            assert_eq!(classify_hud_layout_file(x, 1, &KNOWN), refused_classic(), "x {v}");
            let mut y = sample();
            y.anchors[0].y = v;
            assert_eq!(classify_hud_layout_file(y, 1, &KNOWN), refused_classic(), "y {v}");
            assert_eq!(classify_hud_layout_file(with_width(v), 1, &KNOWN), refused_classic(), "w {v}");
        }
    }

    #[test]
    fn hlb4_f32_overflow_in_json_reaches_f5_not_loaded() {
        // A JSON number past f32::MAX parses as infinity, so the post-parse
        // finite check is what refuses it.
        for field in ["x", "y", "width"] {
            let mut v = serde_json::to_value(sample()).unwrap();
            v["anchors"][0][field] = serde_json::json!(1.0e39);
            let out = classify_hud_layout(&v.to_string(), 1, &KNOWN);
            assert_eq!(out, refused_classic(), "{field} = 1e39");
        }
    }

    #[test]
    fn hlb5_unknown_fields_are_parse() {
        let mut top = serde_json::to_value(sample()).unwrap();
        top["extra"] = serde_json::json!(1);
        assert_eq!(classify_hud_layout(&top.to_string(), 1, &KNOWN), HudLayoutLoad::Parse);
        let mut inner = serde_json::to_value(sample()).unwrap();
        inner["anchors"][0]["z"] = serde_json::json!(1);
        assert_eq!(classify_hud_layout(&inner.to_string(), 1, &KNOWN), HudLayoutLoad::Parse);
        for field in ["schema", "registry_rev", "base", "anchors"] {
            let mut v = serde_json::to_value(sample()).unwrap();
            v.as_object_mut().unwrap().remove(field);
            assert_eq!(classify_hud_layout(&v.to_string(), 1, &KNOWN), HudLayoutLoad::Parse, "missing {field}");
        }
        for field in ["id", "corner", "x", "y", "width", "hidden"] {
            let mut v = serde_json::to_value(sample()).unwrap();
            v["anchors"][0].as_object_mut().unwrap().remove(field);
            assert_eq!(classify_hud_layout(&v.to_string(), 1, &KNOWN), HudLayoutLoad::Parse, "missing anchor {field}");
        }
    }

    #[test]
    fn hlb6_registry_rev_off_by_one_is_stale() {
        let at = |rev: u32| HudLayoutFile { registry_rev: rev, ..sample() };
        assert_eq!(classify_hud_layout_file(at(5), 5, &KNOWN), HudLayoutLoad::Loaded(at(5)));
        for (saved, current) in [(4, 5), (6, 5), (0, 1), (1, 0), (u32::MAX, 0), (0, u32::MAX)] {
            assert_eq!(
                classify_hud_layout_file(at(saved), current, &KNOWN),
                HudLayoutLoad::Stale { base: "classic".into() },
                "saved {saved} current {current}"
            );
        }
        assert_eq!(
            classify_hud_layout_file(at(u32::MAX), u32::MAX, &KNOWN),
            HudLayoutLoad::Loaded(at(u32::MAX))
        );
    }

    #[test]
    fn hlb7_registry_rev_out_of_u32_range_is_parse() {
        for bad in ["-1", "4294967296", "1.5", "\"1\"", "null"] {
            let raw = format!(
                r#"{{"schema":"powrush_hud_layout_v1","registry_rev":{bad},"base":"classic","anchors":[]}}"#
            );
            assert_eq!(classify_hud_layout(&raw, 1, &KNOWN), HudLayoutLoad::Parse, "rev {bad}");
        }
    }

    #[test]
    fn hlb8_check_order_schema_then_rev_then_base_then_anchors() {
        // Unknown schema wins over everything else.
        let all_bad = HudLayoutFile {
            schema: "powrush_hud_layout_v0".into(),
            registry_rev: 9,
            base: "compact".into(),
            anchors: vec![anchor("NOPE")],
        };
        assert_eq!(classify_hud_layout_file(all_bad, 1, &KNOWN), HudLayoutLoad::Schema);
        // Stale rev with a known base drops bad anchors without refusing.
        let stale = HudLayoutFile { registry_rev: 9, anchors: vec![anchor("NOPE")], ..sample() };
        assert_eq!(
            classify_hud_layout_file(stale, 1, &KNOWN),
            HudLayoutLoad::Stale { base: "classic".into() }
        );
        // Stale rev with an unknown base is refused with no base.
        let stale_unknown = HudLayoutFile { registry_rev: 9, base: "compact".into(), ..sample() };
        assert_eq!(
            classify_hud_layout_file(stale_unknown, 1, &KNOWN),
            HudLayoutLoad::Refused { base: None }
        );
        // Current rev, unknown base and bad anchor: refused with no base.
        let bad_base = HudLayoutFile { base: "compact".into(), anchors: vec![anchor("NOPE")], ..sample() };
        assert_eq!(
            classify_hud_layout_file(bad_base, 1, &KNOWN),
            HudLayoutLoad::Refused { base: None }
        );
    }

    #[test]
    fn hlb9_schema_and_base_are_exact_match() {
        for schema in ["Powrush_hud_layout_v1", "powrush_hud_layout_v1 ", "", "powrush_hud_layout"] {
            let file = HudLayoutFile { schema: schema.into(), ..sample() };
            assert_eq!(classify_hud_layout_file(file, 1, &KNOWN), HudLayoutLoad::Schema, "{schema:?}");
        }
        for base in HUD_LAYOUT_PRESETS {
            let file = HudLayoutFile { base: base.into(), ..sample() };
            assert_eq!(classify_hud_layout_file(file.clone(), 1, &KNOWN), HudLayoutLoad::Loaded(file));
        }
        for base in ["Classic", "classic ", "", "MINIMAL"] {
            let file = HudLayoutFile { base: base.into(), ..sample() };
            assert_eq!(
                classify_hud_layout_file(file, 1, &KNOWN),
                HudLayoutLoad::Refused { base: None },
                "{base:?}"
            );
        }
    }

    #[test]
    fn hlb10_anchor_id_rules() {
        let with = |anchors: Vec<HudLayoutAnchor>| HudLayoutFile { anchors, ..sample() };
        let empty = with(vec![]);
        assert_eq!(classify_hud_layout_file(empty.clone(), 1, &[]), HudLayoutLoad::Loaded(empty));
        let two = with(vec![anchor("VOICE"), anchor("CORNER")]);
        assert_eq!(classify_hud_layout_file(two.clone(), 1, &KNOWN), HudLayoutLoad::Loaded(two));
        assert_eq!(
            classify_hud_layout_file(with(vec![anchor("VOICE"), anchor("VOICE")]), 1, &KNOWN),
            refused_classic(),
            "duplicate id"
        );
        assert_eq!(
            classify_hud_layout_file(with(vec![anchor("")]), 1, &["", "VOICE"]),
            refused_classic(),
            "empty id even when listed"
        );
        assert_eq!(
            classify_hud_layout_file(with(vec![anchor("voice")]), 1, &KNOWN),
            refused_classic(),
            "ids are case-sensitive"
        );
        assert_eq!(
            classify_hud_layout_file(with(vec![anchor("VOICE")]), 1, &[]),
            refused_classic(),
            "no known ids"
        );
        let mut hidden_bad = anchor("VOICE");
        hidden_bad.hidden = true;
        hidden_bad.width = 0.0;
        assert_eq!(
            classify_hud_layout_file(with(vec![hidden_bad]), 1, &KNOWN),
            refused_classic(),
            "a hidden anchor is still checked"
        );
        // One bad anchor after good ones refuses the whole file (no partial apply).
        let mut late = anchor("CORNER");
        late.y = f32::NAN;
        assert_eq!(
            classify_hud_layout_file(with(vec![anchor("VOICE"), late]), 1, &KNOWN),
            refused_classic()
        );
    }

    #[test]
    fn hlb11_every_corner_round_trips_kebab_case() {
        let table = [
            (HudLayoutCorner::TopLeft, "top-left"),
            (HudLayoutCorner::TopCentre, "top-centre"),
            (HudLayoutCorner::TopRight, "top-right"),
            (HudLayoutCorner::BottomLeft, "bottom-left"),
            (HudLayoutCorner::BottomCentre, "bottom-centre"),
            (HudLayoutCorner::BottomRight, "bottom-right"),
        ];
        for (corner, name) in table {
            let json = serde_json::to_string(&corner).unwrap();
            assert_eq!(json, format!("\"{name}\""));
            assert_eq!(serde_json::from_str::<HudLayoutCorner>(&json).unwrap(), corner);
        }
        for bad in ["\"top-center\"", "\"TopLeft\"", "\"top_left\"", "\"\""] {
            assert!(serde_json::from_str::<HudLayoutCorner>(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn hlb12_loaded_file_re_saves_to_the_same_bytes() {
        let file = HudLayoutFile {
            anchors: vec![anchor("VOICE"), anchor("CORNER")],
            ..sample()
        };
        let once = file.to_json().unwrap();
        let HudLayoutLoad::Loaded(back) = classify_hud_layout(&once, 1, &KNOWN) else {
            panic!("did not load");
        };
        assert_eq!(back.to_json().unwrap(), once);
    }

    #[test]
    fn hlb13_read_ok_with_non_json_text_is_parse() {
        for raw in ["", " ", "{", "[]", "null"] {
            assert_eq!(
                classify_hud_layout_read(Ok(raw.into()), 1, &KNOWN),
                HudLayoutLoad::Parse,
                "{raw:?}"
            );
        }
    }
}
