//! Space law — Slice 0 hour-sacred stubs (v23.2.4) + hour-two door (v23.2.28)
//!
//! Peace hour: Warrant Weight is silent 0. Charter skin (Tab/G/L/Q)
//! is dead until `charter_id` AND a non-Peace hex exist.
//! After a first-hour allocate, Tab steps the ridge (Frontier visitor).
//! Q founds the local House. Formula is stored; UI never shows it.
//! Contact: info@Rathor.ai

use serde::{Deserialize, Serialize};

/// Hex flags. Industry and Ledger only where flagged.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum HexFlag {
    #[default]
    Peace,
    Frontier,
    War,
    ContestableCharter,
}

impl HexFlag {
    pub fn charter_jurisdiction(self) -> bool {
        !matches!(self, HexFlag::Peace)
    }

    pub fn industry_live(self) -> bool {
        self.charter_jurisdiction()
    }

    pub fn ledger_live(self) -> bool {
        self.charter_jurisdiction()
    }

    /// Contestable is an opt-in, never the Peace default.
    pub fn contestable(self) -> bool {
        matches!(self, HexFlag::ContestableCharter)
    }

    pub fn label(self) -> &'static str {
        match self {
            HexFlag::Peace => "Peace",
            HexFlag::Frontier => "Frontier",
            HexFlag::War => "War",
            HexFlag::ContestableCharter => "Contestable",
        }
    }
}

/// Company kinds. Independent Earth Coalition = Human default (Patchwork firm).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum CharterKind {
    House,
    CoOp,
    Circle,
    GroveCharter,
    ResonanceLodge,
    #[default]
    PatchworkFirm,
    BroodCompany,
    ChoirAtelier,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WarrantBand {
    Clean,
    Cited,
    Wanted,
    OpenWarrant,
    Attainted,
}

impl WarrantBand {
    pub fn from_weight(w: f32) -> Self {
        if w < 15.0 {
            WarrantBand::Clean
        } else if w < 35.0 {
            WarrantBand::Cited
        } else if w < 65.0 {
            WarrantBand::Wanted
        } else if w < 90.0 {
            WarrantBand::OpenWarrant
        } else {
            WarrantBand::Attainted
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            WarrantBand::Clean => "Clean",
            WarrantBand::Cited => "Cited",
            WarrantBand::Wanted => "Wanted",
            WarrantBand::OpenWarrant => "Open Warrant",
            WarrantBand::Attainted => "Attainted",
        }
    }
}

/// Offense accumulators. Live W is 0 in Peace (silent stub).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WarrantWeight {
    pub h: f32,
    pub i: f32,
    pub c: f32,
    pub f: f32,
    pub x: f32,
    pub repair: f32,
    pub return_cargo: f32,
    pub council: f32,
    pub tend_spill: f32,
}

impl Default for WarrantWeight {
    fn default() -> Self {
        Self {
            h: 0.0,
            i: 0.0,
            c: 0.0,
            f: 0.0,
            x: 0.0,
            repair: 0.0,
            return_cargo: 0.0,
            council: 0.0,
            tend_spill: 0.0,
        }
    }
}

impl WarrantWeight {
    /// Sealed formula. UI shows band, never this.
    pub fn raw(&self) -> f32 {
        let v = 0.55 * self.h
            + 0.80 * self.i
            + 1.10 * self.c
            + 1.40 * self.f
            + 2.00 * self.x
            - 0.40 * self.repair
            - 0.35 * self.return_cargo
            - 0.25 * self.council
            - 0.20 * self.tend_spill;
        v.max(0.0)
    }

    /// Peace hour: always 0. Logout does not wipe components; Peace hides them.
    pub fn live(&self, hex: HexFlag) -> f32 {
        if hex == HexFlag::Peace {
            0.0
        } else {
            self.raw()
        }
    }

    pub fn band(&self, hex: HexFlag) -> WarrantBand {
        WarrantBand::from_weight(self.live(hex))
    }
}

/// Session the hour and later Charter skin both read.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpaceSession {
    pub charter_id: Option<String>,
    pub hex: HexFlag,
    pub kind: CharterKind,
    pub warrant: WarrantWeight,
}

impl Default for SpaceSession {
    fn default() -> Self {
        Self {
            charter_id: None,
            hex: HexFlag::Peace,
            kind: CharterKind::PatchworkFirm,
            warrant: WarrantWeight::default(),
        }
    }
}

impl SpaceSession {
    /// Tab / G / L / Q. Both charter_id and a non-Peace hex.
    pub fn charter_skin_live(&self) -> bool {
        self.charter_id.is_some() && self.hex.charter_jurisdiction()
    }

    pub fn warrant_live(&self) -> f32 {
        self.warrant.live(self.hex)
    }

    pub fn peace_visitor_on_frontier(&self) -> bool {
        self.charter_id.is_none() && self.hex.charter_jurisdiction()
    }

    /// First-hour allocate (flow or reserve) opens the Charter door. Not a tend.
    pub fn hour_two_door_ready(flow: u32, reserve: u32) -> bool {
        flow + reserve > 0
    }

    /// Tab after allocate. Steps the ridge as a Peace visitor. Q still founds.
    pub fn take_frontier_ridge(&mut self) -> bool {
        if self.hex != HexFlag::Peace {
            return false;
        }
        self.hex = HexFlag::Frontier;
        true
    }

    pub fn hour_two_line(&self, door_ready: bool) -> &'static str {
        if self.charter_skin_live() {
            "Frontier · L Ledger · Q House"
        } else if self.peace_visitor_on_frontier() {
            "Not your charter · Q plant a House stake"
        } else if door_ready {
            "Tab Charter — the ridge is open"
        } else {
            "Peace · tend then allocate"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn peace_warrant_is_silent_zero() {
        let mut w = WarrantWeight::default();
        w.h = 40.0;
        w.i = 10.0;
        assert!(w.raw() > 0.0);
        assert_eq!(w.live(HexFlag::Peace), 0.0);
        assert_eq!(w.band(HexFlag::Peace), WarrantBand::Clean);
    }

    #[test]
    fn frontier_warrant_can_cite() {
        let mut w = WarrantWeight::default();
        w.i = 40.0;
        assert!(w.live(HexFlag::Frontier) > 15.0);
        assert_eq!(w.band(HexFlag::Frontier), WarrantBand::Cited);
    }

    #[test]
    fn charter_skin_needs_id_and_frontier() {
        let mut s = SpaceSession::default();
        assert!(!s.charter_skin_live());
        s.charter_id = Some("iec-1".into());
        assert!(!s.charter_skin_live());
        s.hex = HexFlag::Frontier;
        assert!(s.charter_skin_live());
        s.charter_id = None;
        assert!(s.peace_visitor_on_frontier());
        assert!(!s.charter_skin_live());
    }

    #[test]
    fn default_hour_is_peace_patchwork() {
        let s = SpaceSession::default();
        assert_eq!(s.hex, HexFlag::Peace);
        assert_eq!(s.kind, CharterKind::PatchworkFirm);
        assert_eq!(s.warrant_live(), 0.0);
    }

    #[test]
    fn contestable_is_opt_in_not_peace_default() {
        let s = SpaceSession::default();
        assert!(!s.hex.contestable());
        assert!(!s.hex.industry_live());
        assert!(!s.hex.ledger_live());
        assert_eq!(s.hex.label(), "Peace");
        let f = HexFlag::ContestableCharter;
        assert!(f.contestable());
        assert!(f.industry_live());
        assert_eq!(f.label(), "Contestable");
    }

    #[test]
    fn allocate_opens_door_tend_does_not() {
        assert!(!SpaceSession::hour_two_door_ready(0, 0));
        assert!(SpaceSession::hour_two_door_ready(1, 0));
        assert!(SpaceSession::hour_two_door_ready(0, 1));
    }

    #[test]
    fn tab_steps_ridge_q_still_founds() {
        let mut s = SpaceSession::default();
        assert_eq!(s.hour_two_line(true), "Tab Charter — the ridge is open");
        assert!(s.take_frontier_ridge());
        assert!(s.peace_visitor_on_frontier());
        assert!(!s.charter_skin_live());
        assert_eq!(s.hex, HexFlag::Frontier);
        assert_eq!(s.hour_two_line(true), "Not your charter · Q plant a House stake");
        assert!(!s.take_frontier_ridge());
        s.charter_id = Some("house-local".into());
        s.kind = CharterKind::House;
        assert!(s.charter_skin_live());
        assert_eq!(s.hour_two_line(true), "Frontier · L Ledger · Q House");
    }

    // RSIL-SESSION-TESTS-2: round-trip and edge-case cover for the session and charter
    // types rsil-identity persists. Tests only; they pin current behaviour and numbers.

    const ALL_HEX: [HexFlag; 4] = [
        HexFlag::Peace,
        HexFlag::Frontier,
        HexFlag::War,
        HexFlag::ContestableCharter,
    ];

    const ALL_KIND: [CharterKind; 8] = [
        CharterKind::House,
        CharterKind::CoOp,
        CharterKind::Circle,
        CharterKind::GroveCharter,
        CharterKind::ResonanceLodge,
        CharterKind::PatchworkFirm,
        CharterKind::BroodCompany,
        CharterKind::ChoirAtelier,
    ];

    const ALL_BAND: [WarrantBand; 5] = [
        WarrantBand::Clean,
        WarrantBand::Cited,
        WarrantBand::Wanted,
        WarrantBand::OpenWarrant,
        WarrantBand::Attainted,
    ];

    #[test]
    fn rst2_s1_hex_flag_serde_names_and_round_trip() {
        let names = ["\"Peace\"", "\"Frontier\"", "\"War\"", "\"ContestableCharter\""];
        for (hex, name) in ALL_HEX.iter().zip(names) {
            assert_eq!(serde_json::to_string(hex).unwrap(), name);
            assert_eq!(serde_json::from_str::<HexFlag>(name).unwrap(), *hex);
        }
        assert_eq!(HexFlag::default(), HexFlag::Peace);
    }

    #[test]
    fn rst2_s2_charter_kind_serde_names_and_round_trip() {
        let names = [
            "House",
            "CoOp",
            "Circle",
            "GroveCharter",
            "ResonanceLodge",
            "PatchworkFirm",
            "BroodCompany",
            "ChoirAtelier",
        ];
        for (kind, name) in ALL_KIND.iter().zip(names) {
            let json = serde_json::to_string(kind).unwrap();
            assert_eq!(json, format!("\"{name}\""));
            assert_eq!(serde_json::from_str::<CharterKind>(&json).unwrap(), *kind);
        }
        assert_eq!(CharterKind::default(), CharterKind::PatchworkFirm);
    }

    #[test]
    fn rst2_s3_warrant_band_round_trip_and_labels() {
        let labels = ["Clean", "Cited", "Wanted", "Open Warrant", "Attainted"];
        for (band, label) in ALL_BAND.iter().zip(labels) {
            let json = serde_json::to_string(band).unwrap();
            assert_eq!(serde_json::from_str::<WarrantBand>(&json).unwrap(), *band);
            assert_eq!(band.label(), label);
        }
    }

    #[test]
    fn rst2_s4_unknown_or_mistyped_enum_values_are_errors() {
        for bad in ["\"peace\"", "\"Contestable\"", "\"\"", "0", "null"] {
            assert!(serde_json::from_str::<HexFlag>(bad).is_err(), "hex accepted {bad}");
        }
        for bad in ["\"house\"", "\"Patchwork\"", "\"\"", "5", "null"] {
            assert!(serde_json::from_str::<CharterKind>(bad).is_err(), "kind accepted {bad}");
        }
        assert!(serde_json::from_str::<WarrantBand>("\"Open Warrant\"").is_err());
    }

    #[test]
    fn rst2_s5_hex_flag_jurisdiction_table() {
        // (hex, jurisdiction/industry/ledger, contestable, label)
        let table = [
            (HexFlag::Peace, false, false, "Peace"),
            (HexFlag::Frontier, true, false, "Frontier"),
            (HexFlag::War, true, false, "War"),
            (HexFlag::ContestableCharter, true, true, "Contestable"),
        ];
        for (hex, live, contestable, label) in table {
            assert_eq!(hex.charter_jurisdiction(), live, "{hex:?}");
            assert_eq!(hex.industry_live(), live, "{hex:?}");
            assert_eq!(hex.ledger_live(), live, "{hex:?}");
            assert_eq!(hex.contestable(), contestable, "{hex:?}");
            assert_eq!(hex.label(), label);
        }
    }

    #[test]
    fn rst2_s6_band_thresholds_are_pinned_at_each_edge() {
        let table = [
            (0.0, WarrantBand::Clean),
            (14.99, WarrantBand::Clean),
            (15.0, WarrantBand::Cited),
            (34.99, WarrantBand::Cited),
            (35.0, WarrantBand::Wanted),
            (64.99, WarrantBand::Wanted),
            (65.0, WarrantBand::OpenWarrant),
            (89.99, WarrantBand::OpenWarrant),
            (90.0, WarrantBand::Attainted),
            (1.0e9, WarrantBand::Attainted),
            (f32::INFINITY, WarrantBand::Attainted),
            (-5.0, WarrantBand::Clean),
            (f32::NEG_INFINITY, WarrantBand::Clean),
        ];
        for (w, band) in table {
            assert_eq!(WarrantBand::from_weight(w), band, "w = {w}");
        }
    }

    #[test]
    fn rst2_s7_default_weight_is_all_zero() {
        let w = WarrantWeight::default();
        assert_eq!(w.raw(), 0.0);
        for hex in ALL_HEX {
            assert_eq!(w.live(hex), 0.0);
            assert_eq!(w.band(hex), WarrantBand::Clean);
        }
    }

    #[test]
    fn rst2_s8_raw_never_goes_below_zero() {
        let w = WarrantWeight {
            h: 1.0,
            repair: 100.0,
            return_cargo: 100.0,
            council: 100.0,
            tend_spill: 100.0,
            ..WarrantWeight::default()
        };
        assert_eq!(w.raw(), 0.0, "credits beyond offences clamp to zero");
        let neg = WarrantWeight { x: -50.0, ..WarrantWeight::default() };
        assert_eq!(neg.raw(), 0.0, "a negative offence cannot push W below zero");
        let nan = WarrantWeight { i: f32::NAN, ..WarrantWeight::default() };
        assert_eq!(nan.raw(), 0.0, "f32::max drops a NaN sum to zero");
        assert_eq!(nan.band(HexFlag::War), WarrantBand::Clean);
    }

    #[test]
    fn rst2_s9_live_matches_raw_off_peace_and_is_zero_in_peace() {
        let w = WarrantWeight { h: 10.0, i: 10.0, c: 10.0, f: 10.0, x: 10.0, ..WarrantWeight::default() };
        for hex in ALL_HEX {
            let want = if hex == HexFlag::Peace { 0.0 } else { w.raw() };
            assert_eq!(w.live(hex), want, "{hex:?}");
            assert_eq!(w.band(hex), WarrantBand::from_weight(want), "{hex:?}");
        }
    }

    #[test]
    fn rst2_s10_session_json_round_trip_is_lossless_and_stable() {
        for hex in ALL_HEX {
            for kind in ALL_KIND {
                let mut s = SpaceSession {
                    charter_id: Some(format!("{kind:?}-{hex:?}")),
                    hex,
                    kind,
                    ..SpaceSession::default()
                };
                s.warrant.h = 1.5;
                s.warrant.tend_spill = 0.25;
                let once = serde_json::to_string(&s).unwrap();
                let back: SpaceSession = serde_json::from_str(&once).unwrap();
                assert_eq!(back, s);
                assert_eq!(serde_json::to_string(&back).unwrap(), once);
            }
        }
        let d = SpaceSession::default();
        let back: SpaceSession = serde_json::from_str(&serde_json::to_string(&d).unwrap()).unwrap();
        assert_eq!(back, d);
        assert_eq!(back.charter_id, None);
    }

    #[test]
    fn rst2_s11_warrant_weight_json_has_the_nine_fields() {
        let json = serde_json::to_value(WarrantWeight::default()).unwrap();
        let mut keys: Vec<&str> = json.as_object().unwrap().keys().map(|k| k.as_str()).collect();
        keys.sort_unstable();
        assert_eq!(
            keys,
            ["c", "council", "f", "h", "i", "repair", "return_cargo", "tend_spill", "x"]
        );
        let back: WarrantWeight = serde_json::from_value(json).unwrap();
        assert_eq!(back, WarrantWeight::default());
    }

    #[test]
    fn rst2_s12_malformed_session_json_is_an_error_not_a_panic() {
        for bad in ["", "{", "null", "[]", "{}"] {
            assert!(serde_json::from_str::<SpaceSession>(bad).is_err(), "accepted {bad:?}");
        }
        let good = serde_json::to_value(SpaceSession::default()).unwrap();
        for field in ["hex", "kind", "warrant"] {
            let mut v = good.clone();
            v.as_object_mut().unwrap().remove(field);
            assert!(serde_json::from_value::<SpaceSession>(v).is_err(), "missing {field} accepted");
        }
        let mut v = good;
        v["hex"] = serde_json::json!("Nowhere");
        assert!(serde_json::from_value::<SpaceSession>(v).is_err());
    }

    #[test]
    fn rst2_s13_take_frontier_ridge_only_moves_from_peace() {
        for hex in [HexFlag::Frontier, HexFlag::War, HexFlag::ContestableCharter] {
            let mut s = SpaceSession { hex, ..SpaceSession::default() };
            let before = s.clone();
            assert!(!s.take_frontier_ridge(), "{hex:?}");
            assert_eq!(s, before, "a refused step changes nothing");
        }
        let mut s = SpaceSession::default();
        s.warrant.i = 7.0;
        s.charter_id = Some("iec-1".into());
        assert!(s.take_frontier_ridge());
        assert_eq!(s.hex, HexFlag::Frontier);
        assert_eq!(s.charter_id.as_deref(), Some("iec-1"), "the step keeps the charter");
        assert_eq!(s.warrant.i, 7.0, "the step keeps the warrant");
        assert!(!s.take_frontier_ridge(), "a second Tab is a no-op");
    }

    #[test]
    fn rst2_s14_hour_two_line_full_table() {
        let mut s = SpaceSession::default();
        assert_eq!(s.hour_two_line(false), "Peace · tend then allocate");
        assert_eq!(s.hour_two_line(true), "Tab Charter — the ridge is open");
        s.charter_id = Some("iec-1".into()); // a charter in Peace is not the skin
        assert!(!s.charter_skin_live());
        assert!(!s.peace_visitor_on_frontier());
        assert_eq!(s.hour_two_line(false), "Peace · tend then allocate");
        for hex in [HexFlag::Frontier, HexFlag::War, HexFlag::ContestableCharter] {
            let skin = SpaceSession { charter_id: Some("iec-1".into()), hex, ..SpaceSession::default() };
            assert_eq!(skin.hour_two_line(false), "Frontier · L Ledger · Q House", "{hex:?}");
            let visitor = SpaceSession { hex, ..SpaceSession::default() };
            assert_eq!(visitor.hour_two_line(false), "Not your charter · Q plant a House stake", "{hex:?}");
        }
    }

    #[test]
    fn rst2_s15_door_ready_with_one_large_side() {
        assert!(SpaceSession::hour_two_door_ready(u32::MAX, 0));
        assert!(SpaceSession::hour_two_door_ready(0, u32::MAX));
    }

    #[test]
    fn rst2_s16_session_warrant_live_follows_the_hex() {
        let mut s = SpaceSession::default();
        s.warrant.i = 50.0;
        assert_eq!(s.warrant_live(), 0.0);
        for hex in [HexFlag::Frontier, HexFlag::War, HexFlag::ContestableCharter] {
            s.hex = hex;
            assert_eq!(s.warrant_live(), s.warrant.raw(), "{hex:?}");
        }
    }
}
