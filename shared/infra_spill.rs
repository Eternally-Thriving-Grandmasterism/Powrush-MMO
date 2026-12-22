//! Infra offline + spill — Slice 5 (v23.2.9)
//!
//! Climate spill is the witness. I-code evidence pack is readable state,
//! not a method. Does not teach real infra attack.
//! Local graph. Contact: info@Rathor.ai

use serde::{Deserialize, Serialize};

use crate::space_law::HexFlag;
use crate::vertical_factory::FactoryNodeKind;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum InfraLife {
    Ghost,
    Live,
    Starved,
    Offline,
    StainedLive,
    Dismantle,
}

impl InfraLife {
    pub fn label(self) -> &'static str {
        match self {
            InfraLife::Ghost => "Ghost",
            InfraLife::Live => "Live",
            InfraLife::Starved => "Starved",
            InfraLife::Offline => "Offline",
            InfraLife::StainedLive => "Stained",
            InfraLife::Dismantle => "Dismantle",
        }
    }
}

/// I-codes only this slice. H/C/F/X stay on the Ledger (Slice 6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OffenseCode {
    I1,
    I2,
}

impl OffenseCode {
    pub fn label(self) -> &'static str {
        match self {
            OffenseCode::I1 => "I1",
            OffenseCode::I2 => "I2",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EvidencePack {
    pub code: OffenseCode,
    pub node: FactoryNodeKind,
    pub spill: bool,
    pub hash: String,
}

impl EvidencePack {
    pub fn offline_spill(node: FactoryNodeKind) -> Self {
        let code = OffenseCode::I2;
        Self {
            code,
            node,
            spill: true,
            hash: evidence_hash(code, node, true),
        }
    }

    /// Fields the bridge may export. No method, no payload, no tradecraft.
    pub fn bridge_fields(&self) -> Vec<(&'static str, String)> {
        vec![
            ("code", self.code.label().into()),
            ("node", self.node.label().into()),
            ("spill", if self.spill { "1" } else { "0" }.into()),
            ("hash", self.hash.clone()),
        ]
    }

    pub fn line(&self) -> String {
        format!(
            "{} {} · {} · spill {} · pack {}",
            self.code.label(),
            self.node.label(),
            "Offline",
            if self.spill { "visible" } else { "none" },
            &self.hash[..8.min(self.hash.len())]
        )
    }
}

fn evidence_hash(code: OffenseCode, node: FactoryNodeKind, spill: bool) -> String {
    let s = format!("{}|{}|{}", code.label(), node.label(), spill as u8);
    format!("{:016x}", fnv64(s.as_bytes()))
}

fn fnv64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in bytes {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct InfraWitness {
    pub life: Option<InfraLife>,
    pub pack: Option<EvidencePack>,
    pub last_line: String,
    pub seen: bool,
}

impl InfraWitness {
    pub fn ensure_offline_extractor(&mut self) {
        if self.pack.is_some() {
            return;
        }
        self.life = Some(InfraLife::Offline);
        self.pack = Some(EvidencePack::offline_spill(FactoryNodeKind::Extractor));
        self.last_line = self.slab_line();
    }

    pub fn slab_line(&self) -> String {
        match &self.pack {
            Some(p) => format!(
                "Extractor {} · spill on the ground · {}",
                self.life.map(InfraLife::label).unwrap_or("Offline"),
                p.line()
            ),
            None => "No spill on this yard".into(),
        }
    }

    pub fn visible_on(&self, hex: HexFlag) -> bool {
        hex.industry_live() && self.pack.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offline_extractor_has_visible_spill() {
        let mut w = InfraWitness::default();
        w.ensure_offline_extractor();
        let p = w.pack.as_ref().unwrap();
        assert_eq!(p.code, OffenseCode::I2);
        assert!(p.spill);
        assert_eq!(w.life, Some(InfraLife::Offline));
        assert!(w.visible_on(HexFlag::Frontier));
        assert!(!w.visible_on(HexFlag::Peace));
    }

    #[test]
    fn evidence_hash_is_stable() {
        let a = EvidencePack::offline_spill(FactoryNodeKind::Extractor);
        let b = EvidencePack::offline_spill(FactoryNodeKind::Extractor);
        assert_eq!(a.hash, b.hash);
        assert_eq!(a.hash.len(), 16);
    }

    #[test]
    fn pack_has_no_method_fields() {
        let p = EvidencePack::offline_spill(FactoryNodeKind::Extractor);
        let keys: Vec<_> = p.bridge_fields().into_iter().map(|(k, _)| k).collect();
        assert_eq!(keys, ["code", "node", "spill", "hash"]);
        let blob = format!("{p:?}");
        for banned in ["exploit", "payload", "cve", "port scan", "how to"] {
            assert!(!blob.to_lowercase().contains(banned));
        }
    }

    const IS_LIVES: [InfraLife; 6] = [InfraLife::Ghost, InfraLife::Live, InfraLife::Starved, InfraLife::Offline, InfraLife::StainedLive, InfraLife::Dismantle];
    const IS_NODES: [FactoryNodeKind; 3] = [FactoryNodeKind::Extractor, FactoryNodeKind::Depot, FactoryNodeKind::Hauler];
    const IS_HEXES: [HexFlag; 4] = [HexFlag::Peace, HexFlag::Frontier, HexFlag::War, HexFlag::ContestableCharter];

    fn is_pack(code: OffenseCode, node: FactoryNodeKind, spill: bool) -> EvidencePack {
        EvidencePack { code, node, spill, hash: evidence_hash(code, node, spill) }
    }

    /// is1: the evidence hash is FNV-1a 64 over `code|node|spill` in 16 lower
    /// hex digits. Pinned to values computed by hand outside the crate, so a
    /// changed seed, prime, separator or field order fails. Every (code, node,
    /// spill) gives its own hash.
    #[test]
    fn is1_evidence_hash_known_values_and_distinct() {
        assert_eq!(fnv64(b""), 0xcbf29ce484222325);
        assert_eq!(fnv64(b"a"), 0xaf63dc4c8601ec8c);
        for (code, node, spill, want) in [
            (OffenseCode::I2, FactoryNodeKind::Extractor, true, "849c23f0880d2f9d"),
            (OffenseCode::I2, FactoryNodeKind::Extractor, false, "849c22f0880d2dea"),
            (OffenseCode::I1, FactoryNodeKind::Depot, true, "10cb6d7f43a242ba"),
            (OffenseCode::I2, FactoryNodeKind::Hauler, true, "d02638514b203864"),
            (OffenseCode::I1, FactoryNodeKind::Extractor, false, "8059cdeae7a9dccb"),
        ] {
            assert_eq!(evidence_hash(code, node, spill), want, "{code:?} {node:?} {spill}");
        }
        let mut seen = std::collections::BTreeSet::new();
        for code in [OffenseCode::I1, OffenseCode::I2] {
            for node in IS_NODES {
                for spill in [false, true] {
                    let h = evidence_hash(code, node, spill);
                    assert_eq!(h.len(), 16);
                    assert!(h.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)), "{h}");
                    assert!(seen.insert(h), "collision at {code:?} {node:?} {spill}");
                }
            }
        }
        assert_eq!(seen.len(), 12);
    }

    /// is2: the offline spill pack is I2 with spill true for any node, carries
    /// its own hash, and the bridge exports exactly code/node/spill/hash with
    /// the label words and "1"/"0" for spill.
    #[test]
    fn is2_offline_pack_and_bridge_fields() {
        for node in IS_NODES {
            let p = EvidencePack::offline_spill(node);
            assert_eq!((p.code, p.node, p.spill), (OffenseCode::I2, node, true));
            assert_eq!(p.hash, evidence_hash(OffenseCode::I2, node, true));
            assert_eq!(
                p.bridge_fields(),
                vec![("code", "I2".to_string()), ("node", node.label().to_string()), ("spill", "1".to_string()), ("hash", p.hash.clone())]
            );
        }
        let quiet = is_pack(OffenseCode::I1, FactoryNodeKind::Depot, false);
        let f = quiet.bridge_fields();
        assert_eq!((f[0].1.as_str(), f[1].1.as_str(), f[2].1.as_str()), ("I1", "depot", "0"));
    }

    /// is3: the pack line. Words and order are fixed; spill reads visible or
    /// none; only the first 8 characters of the hash show, and a short hash
    /// (down to empty) shows whole.
    #[test]
    fn is3_pack_line_shape_and_hash_prefix() {
        let p = EvidencePack::offline_spill(FactoryNodeKind::Extractor);
        assert_eq!(p.line(), "I2 extractor · Offline · spill visible · pack 849c23f0");
        let quiet = is_pack(OffenseCode::I1, FactoryNodeKind::Hauler, false);
        assert_eq!(quiet.line(), format!("I1 hauler · Offline · spill none · pack {}", &quiet.hash[..8]));
        for (hash, shown) in [("", ""), ("a", "a"), ("1234567", "1234567"), ("12345678", "12345678"), ("123456789", "12345678")] {
            let p = EvidencePack { hash: hash.into(), ..EvidencePack::offline_spill(FactoryNodeKind::Depot) };
            assert_eq!(p.line(), format!("I2 depot · Offline · spill visible · pack {shown}"), "{hash:?}");
        }
    }

    /// is4: labels. `StainedLive` reads "Stained" (its serde name stays the
    /// variant name); the other five labels are their variant names; the two
    /// offense codes label as I1 and I2; the six lives are distinct.
    #[test]
    fn is4_labels_and_serde_names() {
        assert_eq!(IS_LIVES.map(InfraLife::label), ["Ghost", "Live", "Starved", "Offline", "Stained", "Dismantle"]);
        assert_eq!([OffenseCode::I1, OffenseCode::I2].map(OffenseCode::label), ["I1", "I2"]);
        assert_eq!(serde_json::to_string(&InfraLife::StainedLive).unwrap(), "\"StainedLive\"");
        for l in IS_LIVES {
            let back: InfraLife = serde_json::from_str(&serde_json::to_string(&l).unwrap()).unwrap();
            assert_eq!(back, l);
        }
        for bad in ["\"live\"", "\"Stained\"", "\"\"", "0"] {
            assert!(serde_json::from_str::<InfraLife>(bad).is_err(), "{bad}");
        }
        for bad in ["\"I3\"", "\"i1\"", "\"I0\"", "\"\""] {
            assert!(serde_json::from_str::<OffenseCode>(bad).is_err(), "{bad}");
        }
    }

    /// is5: `ensure_offline_extractor` plants once. On an empty witness it sets
    /// Offline, the extractor pack and the slab line as `last_line`, and leaves
    /// `seen` alone; with a pack already there it changes nothing at all, even
    /// when the pack is another node or the life is something else.
    #[test]
    fn is5_ensure_plants_once_and_never_overwrites() {
        let mut w = InfraWitness::default();
        w.ensure_offline_extractor();
        assert_eq!(w.life, Some(InfraLife::Offline));
        assert_eq!(w.pack, Some(EvidencePack::offline_spill(FactoryNodeKind::Extractor)));
        assert_eq!(w.last_line, "Extractor Offline · spill on the ground · I2 extractor · Offline · spill visible · pack 849c23f0");
        assert_eq!(w.last_line, w.slab_line());
        assert!(!w.seen);

        let mut seen = InfraWitness { seen: true, ..Default::default() };
        seen.ensure_offline_extractor();
        assert!(seen.seen, "seen is not touched");

        let before = InfraWitness {
            life: Some(InfraLife::Starved),
            pack: Some(is_pack(OffenseCode::I1, FactoryNodeKind::Hauler, false)),
            last_line: "kept".into(),
            seen: true,
        };
        let mut w = before.clone();
        w.ensure_offline_extractor();
        assert_eq!(w, before);
        let mut again = InfraWitness::default();
        again.ensure_offline_extractor();
        let planted = again.clone();
        again.ensure_offline_extractor();
        assert_eq!(again, planted, "second call is a no-op");
    }

    /// is6: `slab_line`. No pack reads "No spill on this yard" whatever the
    /// life; with a pack it names the life label (Offline when the life is
    /// None) and embeds the pack line.
    #[test]
    fn is6_slab_line() {
        for life in std::iter::once(None).chain(IS_LIVES.map(Some)) {
            let w = InfraWitness { life, ..Default::default() };
            assert_eq!(w.slab_line(), "No spill on this yard", "{life:?}");
        }
        let pack = EvidencePack::offline_spill(FactoryNodeKind::Extractor);
        let mut w = InfraWitness { pack: Some(pack.clone()), ..Default::default() };
        assert_eq!(w.slab_line(), format!("Extractor Offline · spill on the ground · {}", pack.line()), "life None reads Offline");
        for life in IS_LIVES {
            w.life = Some(life);
            assert_eq!(w.slab_line(), format!("Extractor {} · spill on the ground · {}", life.label(), pack.line()), "{life:?}");
        }
    }

    /// is7: `visible_on` needs a pack and an industry hex: Peace never shows;
    /// Frontier, War and Contestable do; no pack shows nowhere; life and
    /// `seen` do not matter.
    #[test]
    fn is7_visible_on_needs_pack_and_industry_hex() {
        let none = InfraWitness::default();
        let mut with = InfraWitness::default();
        with.ensure_offline_extractor();
        for (hex, shown) in IS_HEXES.into_iter().zip([false, true, true, true]) {
            assert!(!none.visible_on(hex), "no pack on {hex:?}");
            assert_eq!(with.visible_on(hex), shown, "{hex:?}");
            for life in [None, Some(InfraLife::Ghost), Some(InfraLife::Dismantle)] {
                let w = InfraWitness { life, seen: true, ..with.clone() };
                assert_eq!(w.visible_on(hex), shown, "{hex:?} {life:?}");
            }
        }
    }

    /// is8: serde. The default witness writes the pinned shape and round-trips;
    /// a planted one round-trips byte-stable; `life` and `pack` may be absent
    /// (read as None) while `last_line` and `seen` are required; a pack needs
    /// all four fields and refuses unknown codes and nodes.
    #[test]
    fn is8_serde_shape_optional_and_required() {
        let raw = serde_json::to_string(&InfraWitness::default()).unwrap();
        assert_eq!(raw, r#"{"life":null,"pack":null,"last_line":"","seen":false}"#);
        assert_eq!(serde_json::from_str::<InfraWitness>(&raw).unwrap(), InfraWitness::default());
        assert_eq!(serde_json::from_str::<InfraWitness>(r#"{"last_line":"","seen":false}"#).unwrap(), InfraWitness::default());

        let mut w = InfraWitness::default();
        w.ensure_offline_extractor();
        w.seen = true;
        let raw = serde_json::to_string(&w).unwrap();
        let back: InfraWitness = serde_json::from_str(&raw).unwrap();
        assert_eq!(back, w);
        assert_eq!(serde_json::to_string(&back).unwrap(), raw);
        let full: serde_json::Value = serde_json::from_str(&raw).unwrap();
        for key in ["last_line", "seen"] {
            let mut j = full.clone();
            j.as_object_mut().unwrap().remove(key);
            assert!(serde_json::from_value::<InfraWitness>(j).is_err(), "missing {key}");
        }
        for key in ["code", "node", "spill", "hash"] {
            let mut j = full.clone();
            j["pack"].as_object_mut().unwrap().remove(key);
            assert!(serde_json::from_value::<InfraWitness>(j).is_err(), "missing pack.{key}");
        }
        let mut j = full.clone();
        j["pack"]["code"] = serde_json::json!("I3");
        assert!(serde_json::from_value::<InfraWitness>(j).is_err());
        let mut j = full;
        j["pack"]["node"] = serde_json::json!("extractor");
        assert!(serde_json::from_value::<InfraWitness>(j).is_err());
    }
}
