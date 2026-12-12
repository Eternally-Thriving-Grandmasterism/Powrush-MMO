//! shared/climate_node.rs
//! First-hour climate node + satchel + allocate.
//! Hands only: WASD / E / I / H / R. No server. No currency.
//! AG-SML — Autonomicity Games Inc. | info@Rathor.ai

use serde::{Deserialize, Serialize};

/// Visible node states a human can learn without a manifesto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NodeState {
    Idle,
    Glowing,
    Tended,
    Resting,
    Stressed,
}

impl NodeState {
    pub fn label(self) -> &'static str {
        match self {
            NodeState::Idle => "Idle",
            NodeState::Glowing => "Glowing",
            NodeState::Tended => "Tended",
            NodeState::Resting => "Resting",
            NodeState::Stressed => "Stressed",
        }
    }

    /// One-line hand hint. Not a manifesto.
    pub fn hand_hint(self) -> &'static str {
        match self {
            NodeState::Idle => "no glow yet",
            NodeState::Glowing => "E tend",
            NodeState::Tended => "let it breathe · R 1 flow",
            NodeState::Resting => "R 1 flow restores",
            NodeState::Stressed => "only take faded it · R 1 flow",
        }
    }

    pub fn glow_mul(self) -> f32 {
        match self {
            NodeState::Idle => 0.28,
            NodeState::Glowing => 1.0,
            NodeState::Tended => 0.72,
            NodeState::Resting => 0.38,
            NodeState::Stressed => 0.16,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AllocKind {
    Flow,
    Reserve,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TendResult {
    Taken { item: ClimateTake },
    NoTake { reason: &'static str },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClimateTake {
    pub node_id: u32,
    pub kind: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClimateNode {
    pub id: u32,
    pub state: NodeState,
    /// 0.0 restored … 1.0 exhausted. First hour only needs this one number.
    pub fatigue: f32,
}

impl ClimateNode {
    pub fn glowing(id: u32) -> Self {
        Self {
            id,
            state: NodeState::Glowing,
            fatigue: 0.0,
        }
    }

    pub fn tend(&mut self) -> TendResult {
        match self.state {
            NodeState::Glowing => {
                self.fatigue = (self.fatigue + 0.25).clamp(0.0, 1.0);
                self.state = if self.fatigue >= 0.75 {
                    NodeState::Resting
                } else {
                    NodeState::Tended
                };
                TendResult::Taken {
                    item: ClimateTake {
                        node_id: self.id,
                        kind: "tend".to_string(),
                    },
                }
            }
            NodeState::Tended => {
                self.fatigue = (self.fatigue + 0.35).clamp(0.0, 1.0);
                self.state = if self.fatigue >= 0.75 {
                    NodeState::Stressed
                } else {
                    NodeState::Resting
                };
                TendResult::NoTake {
                    reason: "node is tired — rest it or allocate flow",
                }
            }
            NodeState::Resting | NodeState::Stressed => TendResult::NoTake {
                reason: "node is resting",
            },
            NodeState::Idle => TendResult::NoTake {
                reason: "no glow",
            },
        }
    }

    pub fn tick(&mut self) {
        match self.state {
            NodeState::Tended => {
                self.fatigue = (self.fatigue - 0.05).clamp(0.0, 1.0);
                if self.fatigue <= 0.15 {
                    self.state = NodeState::Glowing;
                }
            }
            NodeState::Resting => {
                self.fatigue = (self.fatigue - 0.03).clamp(0.0, 1.0);
                if self.fatigue <= 0.20 {
                    self.state = NodeState::Glowing;
                }
            }
            NodeState::Stressed => {
                self.fatigue = (self.fatigue - 0.01).clamp(0.0, 1.0);
                if self.fatigue <= 0.45 {
                    self.state = NodeState::Resting;
                }
            }
            NodeState::Idle | NodeState::Glowing => {}
        }
    }

    pub fn restore_from_flow(&mut self) {
        self.fatigue = (self.fatigue - 0.40).clamp(0.0, 1.0);
        self.state = if self.fatigue <= 0.20 {
            NodeState::Glowing
        } else {
            NodeState::Resting
        };
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Satchel {
    pub takes: Vec<ClimateTake>,
}

impl Satchel {
    pub fn push(&mut self, take: ClimateTake) {
        self.takes.push(take);
    }

    pub fn is_empty(&self) -> bool {
        self.takes.is_empty()
    }

    pub fn count(&self) -> usize {
        self.takes.len()
    }

    pub fn spend_one(&mut self) -> bool {
        self.takes.pop().is_some()
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Allocation {
    pub flow: u32,
    pub reserve: u32,
}

impl Allocation {
    pub fn apply(&mut self, kind: AllocKind, satchel: &mut Satchel) -> bool {
        if !satchel.spend_one() {
            return false;
        }
        match kind {
            AllocKind::Flow => self.flow += 1,
            AllocKind::Reserve => self.reserve += 1,
        }
        true
    }

    pub fn spend_reserve(&mut self) -> bool {
        if self.reserve == 0 {
            return false;
        }
        self.reserve -= 1;
        true
    }

    /// Honest banked confirm after R+2. None when Reserve did not land.
    /// Never a "−0.0" spend-down — the stranger must see a held count.
    pub fn reserve_bank_line(&self) -> Option<String> {
        if self.reserve == 0 {
            None
        } else {
            Some(format!("Reserve {} · repair-rights held", self.reserve))
        }
    }
}

/// SAVE-VERSION-2. Stamp this build writes as `"v"`. No `"v"` on disk is v0 (tag-era file).
pub const LIVED_HOUR_V: u16 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LivedHour {
    /// SAVE-VERSION-2. Absent reads as 0 (v0); `from_json` migrates it to `LIVED_HOUR_V`.
    #[serde(default)] pub v: u16,
    pub nodes: Vec<ClimateNode>,
    pub satchel: Satchel,
    pub allocation: Allocation,
}

impl LivedHour {
    pub fn new_demo() -> Self {
        Self {
            v: LIVED_HOUR_V,
            nodes: vec![
                ClimateNode::glowing(1),
                ClimateNode::glowing(2),
                ClimateNode {
                    id: 3,
                    state: NodeState::Idle,
                    fatigue: 0.0,
                },
            ],
            satchel: Satchel::default(),
            allocation: Allocation::default(),
        }
    }

    pub fn tend(&mut self, node_id: u32) -> TendResult {
        match self.nodes.iter_mut().find(|n| n.id == node_id) {
            Some(node) => {
                let result = node.tend();
                if let TendResult::Taken { item } = &result {
                    self.satchel.push(item.clone());
                }
                result
            }
            None => TendResult::NoTake {
                reason: "no such node",
            },
        }
    }

    pub fn allocate(&mut self, kind: AllocKind) -> bool {
        if !self.allocation.apply(kind, &mut self.satchel) {
            return false;
        }
        if kind == AllocKind::Flow {
            if let Some(tired) = self
                .nodes
                .iter_mut()
                .find(|n| matches!(n.state, NodeState::Resting | NodeState::Stressed))
            {
                tired.restore_from_flow();
            }
        }
        true
    }

    pub fn tick(&mut self) {
        for node in &mut self.nodes {
            node.tick();
        }
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_json(s: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str::<Self>(s)?.migrate()
    }

    /// SAVE-VERSION-2. v0 → v1 is stamp-only: v1 is the v0 fields plus `v`. A newer stamp is refused.
    pub(crate) fn migrate(mut self) -> Result<Self, serde_json::Error> {
        match self.v {
            0 => self.v = 1,
            LIVED_HOUR_V => {}
            _ => return Err(serde::de::Error::custom("lived hour stamp is newer than this build")),
        }
        Ok(self)
    }

    /// SAVE-VERSION-2. True when `raw` carries a stamp newer than this build. Do not write over it.
    pub fn stamp_is_newer(raw: &str) -> bool {
        serde_json::from_str::<serde_json::Value>(raw).ok().and_then(|j| j.get("v")?.as_u64()).is_some_and(|v| v > u64::from(LIVED_HOUR_V))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_tend_takes() {
        let mut hour = LivedHour::new_demo();
        match hour.tend(1) {
            TendResult::Taken { item } => assert_eq!(item.node_id, 1),
            other => panic!("expected take, got {other:?}"),
        }
        assert_eq!(hour.satchel.count(), 1);
        assert_eq!(hour.nodes[0].state, NodeState::Tended);
    }

    #[test]
    fn extract_only_stresses() {
        let mut hour = LivedHour::new_demo();
        let _ = hour.tend(1);
        let second = hour.tend(1);
        assert!(matches!(second, TendResult::NoTake { .. }));
        assert!(matches!(
            hour.nodes[0].state,
            NodeState::Resting | NodeState::Stressed
        ));
    }

    #[test]
    fn flow_restores_tired_node() {
        let mut hour = LivedHour::new_demo();
        let _ = hour.tend(1);
        let _ = hour.tend(1);
        assert!(hour.allocate(AllocKind::Flow));
        assert_eq!(hour.satchel.count(), 0);
        assert_eq!(hour.allocation.flow, 1);
        assert!(matches!(
            hour.nodes[0].state,
            NodeState::Glowing | NodeState::Resting
        ));
    }

    #[test]
    fn reserve_does_not_spend_the_field() {
        let mut hour = LivedHour::new_demo();
        let _ = hour.tend(1);
        let before = hour.nodes[0].fatigue;
        assert!(hour.allocate(AllocKind::Reserve));
        assert_eq!(hour.allocation.reserve, 1);
        assert_eq!(hour.nodes[0].fatigue, before);
    }

    #[test]
    fn allocate_empty_satchel_fails() {
        let mut hour = LivedHour::new_demo();
        assert!(!hour.allocate(AllocKind::Flow));
    }

    #[test]
    fn json_roundtrip() {
        let mut hour = LivedHour::new_demo();
        let _ = hour.tend(1);
        let json = hour.to_json().unwrap();
        let restored = LivedHour::from_json(&json).unwrap();
        assert_eq!(restored.satchel.count(), 1);
        assert_eq!(restored.nodes[0].state, NodeState::Tended);
    }

    #[test]
    fn labels_are_one_word() {
        assert_eq!(NodeState::Glowing.label(), "Glowing");
        assert!(NodeState::Stressed.hand_hint().contains("flow"));
        assert!(NodeState::Glowing.glow_mul() > NodeState::Idle.glow_mul());
    }

    #[test]
    fn reserve_banks_repair_rights_and_roundtrips() {
        let mut hour = LivedHour::new_demo();
        assert!(hour.allocation.reserve_bank_line().is_none());
        let _ = hour.tend(1);
        assert!(hour.allocate(AllocKind::Reserve));
        assert_eq!(hour.allocation.reserve, 1);
        let line = hour.allocation.reserve_bank_line().expect("banked");
        assert!(line.contains("Reserve 1"));
        assert!(line.contains("repair-rights"));
        assert!(!line.contains("0.0"));
        let json = hour.to_json().unwrap();
        let restored = LivedHour::from_json(&json).unwrap();
        assert_eq!(restored.allocation.reserve, 1);
        assert_eq!(
            restored.allocation.reserve_bank_line(),
            hour.allocation.reserve_bank_line()
        );
    }

    #[test]
    fn empty_satchel_refuses_reserve_bank() {
        let mut hour = LivedHour::new_demo();
        assert!(!hour.allocate(AllocKind::Reserve));
        assert_eq!(hour.allocation.reserve, 0);
        assert!(hour.allocation.reserve_bank_line().is_none());
    }

    const CN_STATES: [NodeState; 5] = [NodeState::Idle, NodeState::Glowing, NodeState::Tended, NodeState::Resting, NodeState::Stressed];

    fn cn_raw(v: &str) -> String {
        let stamp = if v.is_empty() { String::new() } else { format!(r#","v":{v}"#) };
        format!(r#"{{"nodes":[{{"id":1,"state":"Tended","fatigue":0.25}}],"satchel":{{"takes":[{{"node_id":1,"kind":"tend"}}]}},"allocation":{{"flow":2,"reserve":3}}{stamp}}}"#)
    }

    fn cn_node(state: NodeState, fatigue: f32) -> ClimateNode {
        ClimateNode { id: 7, state, fatigue }
    }

    /// cn1: save stamp. No `v` (a tag-era v0 file) and `v: 0` migrate to v1 and
    /// keep every field; v1 loads as is; every newer stamp is refused by
    /// `from_json`; a stamp that is not a u16 is a parse error. What this build
    /// writes carries `"v": 1` and reloads identical.
    #[test]
    fn cn1_from_json_migrates_v0_keeps_v1_refuses_newer() {
        for v in ["", "0", "1"] {
            let h = LivedHour::from_json(&cn_raw(v)).unwrap_or_else(|e| panic!("v {v:?}: {e}"));
            assert_eq!(h.v, LIVED_HOUR_V, "v {v:?}");
            assert_eq!((h.nodes.len(), h.nodes[0].state, h.nodes[0].fatigue), (1, NodeState::Tended, 0.25), "v {v:?}");
            assert_eq!((h.satchel.count(), h.allocation.flow, h.allocation.reserve), (1, 2, 3), "v {v:?}");
        }
        for v in ["2", "3", "65535"] {
            let err = LivedHour::from_json(&cn_raw(v)).unwrap_err().to_string();
            assert!(err.contains("newer than this build"), "v {v}: {err}");
        }
        for v in ["65536", "-1", "1.0", "2.0", "null", "\"1\"", "true"] {
            assert!(LivedHour::from_json(&cn_raw(v)).is_err(), "v {v}");
        }
        let raw = LivedHour::new_demo().to_json().unwrap();
        let j: serde_json::Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(j["v"], serde_json::json!(LIVED_HOUR_V));
        assert_eq!(LivedHour::from_json(&raw).unwrap().to_json().unwrap(), raw);
        // migrate() itself: 0 -> 1, 1 stays, 2 is refused.
        let mut h = LivedHour::new_demo();
        h.v = 0;
        assert_eq!(h.clone().migrate().unwrap().v, 1);
        h.v = LIVED_HOUR_V + 1;
        assert!(h.migrate().is_err());
    }

    /// cn2: `stamp_is_newer` flags exactly a top-level unsigned integer `v`
    /// above this build's stamp, including stamps too big for u16. Anything it
    /// cannot read that way (absent, 0, 1, null, float, string, negative,
    /// nested, not JSON) is not "newer".
    #[test]
    fn cn2_stamp_is_newer_exact() {
        for v in ["2", "3", "65535", "65536", "18446744073709551615"] {
            assert!(LivedHour::stamp_is_newer(&cn_raw(v)), "v {v}");
        }
        for v in ["", "0", "1", "null", "2.0", "\"2\"", "-2", "true", "[2]"] {
            assert!(!LivedHour::stamp_is_newer(&cn_raw(v)), "v {v}");
        }
        for raw in ["", "{", "not json", "2", "[{\"v\":2}]", "{\"hour\":{\"v\":2}}", "{\"V\":2}"] {
            assert!(!LivedHour::stamp_is_newer(raw), "{raw:?}");
        }
    }

    /// cn3: each required save part is required (no defaults beyond `v`), and a
    /// node's fatigue is taken from disk as is, with no clamp on load.
    #[test]
    fn cn3_required_parts_and_fatigue_not_clamped_on_load() {
        let full: serde_json::Value = serde_json::from_str(&cn_raw("1")).unwrap();
        for key in ["nodes", "satchel", "allocation"] {
            let mut j = full.clone();
            j.as_object_mut().unwrap().remove(key);
            assert!(LivedHour::from_json(&j.to_string()).is_err(), "missing {key}");
        }
        for (part, key) in [("satchel", "takes"), ("allocation", "flow"), ("allocation", "reserve")] {
            let mut j = full.clone();
            j[part].as_object_mut().unwrap().remove(key);
            assert!(LivedHour::from_json(&j.to_string()).is_err(), "missing {part}.{key}");
        }
        for key in ["id", "state", "fatigue"] {
            let mut j = full.clone();
            j["nodes"][0].as_object_mut().unwrap().remove(key);
            assert!(LivedHour::from_json(&j.to_string()).is_err(), "missing node.{key}");
        }
        for f in [5.0f32, -3.0] {
            let mut j = full.clone();
            j["nodes"][0]["fatigue"] = serde_json::json!(f);
            assert_eq!(LivedHour::from_json(&j.to_string()).unwrap().nodes[0].fatigue, f);
        }
        // A tend after an out-of-range load clamps back into 0..=1.
        let mut n = cn_node(NodeState::Glowing, -3.0);
        let _ = n.tend();
        assert_eq!((n.fatigue, n.state), (0.0, NodeState::Tended));
    }

    /// cn4: one node tend. Only Glowing yields a take (node id, kind "tend");
    /// the 0.75 line sends Glowing to Resting and Tended to Stressed; Resting,
    /// Stressed and Idle change nothing; fatigue never leaves 0..=1.
    #[test]
    fn cn4_node_tend_state_machine() {
        for (f, after, fatigue) in [(0.0, NodeState::Tended, 0.25), (0.25, NodeState::Tended, 0.5), (0.5, NodeState::Resting, 0.75), (1.0, NodeState::Resting, 1.0)] {
            let mut n = cn_node(NodeState::Glowing, f);
            assert_eq!(n.tend(), TendResult::Taken { item: ClimateTake { node_id: 7, kind: "tend".into() } }, "f {f}");
            assert_eq!((n.state, n.fatigue), (after, fatigue), "f {f}");
        }
        for (f, after) in [(0.0, NodeState::Resting), (0.39, NodeState::Resting), (0.4, NodeState::Stressed), (1.0, NodeState::Stressed)] {
            let mut n = cn_node(NodeState::Tended, f);
            assert_eq!(n.tend(), TendResult::NoTake { reason: "node is tired — rest it or allocate flow" }, "f {f}");
            assert_eq!(n.state, after, "f {f}");
            assert!((0.0..=1.0).contains(&n.fatigue));
        }
        for (state, reason) in [(NodeState::Resting, "node is resting"), (NodeState::Stressed, "node is resting"), (NodeState::Idle, "no glow")] {
            let mut n = cn_node(state, 0.5);
            assert_eq!(n.tend(), TendResult::NoTake { reason }, "{state:?}");
            assert_eq!((n.state, n.fatigue), (state, 0.5), "{state:?}");
        }
    }

    /// cn5: tick only ever lowers fatigue and stays in 0..=1; Idle and Glowing
    /// never move; Stressed climbs back through Resting (never straight to
    /// Glowing); every tired face is Glowing again within a bounded number of
    /// ticks.
    #[test]
    fn cn5_tick_recovers_monotonically() {
        for state in CN_STATES {
            for f in [0.0f32, 0.2, 0.45, 0.5, 0.75, 1.0] {
                let mut n = cn_node(state, f);
                let mut seen = vec![state];
                for _ in 0..200 {
                    let before = n.fatigue;
                    n.tick();
                    assert!(n.fatigue <= before && (0.0..=1.0).contains(&n.fatigue), "{state:?} {f}");
                    if seen.last() != Some(&n.state) {
                        seen.push(n.state);
                    }
                }
                match state {
                    NodeState::Idle | NodeState::Glowing => assert_eq!((seen.len(), n.fatigue), (1, f), "{state:?} {f}"),
                    NodeState::Tended | NodeState::Resting => assert_eq!(seen, [state, NodeState::Glowing], "{f}"),
                    NodeState::Stressed => assert_eq!(seen, [state, NodeState::Resting, NodeState::Glowing], "{f}"),
                }
            }
        }
    }

    /// cn6: flow restore takes 0.40 off and floors at 0. Glowing only at or
    /// under 0.20. Pins today's f32 edge on the demo path: tend, tend again,
    /// then Flow leaves fatigue at 0.6 - 0.4 = 0.20000002 in f32, so the node
    /// reads Resting, not Glowing.
    #[test]
    fn cn6_flow_restore_and_demo_path_float_edge() {
        for (f, after) in [(0.0f32, NodeState::Glowing), (0.5, NodeState::Glowing), (0.55, NodeState::Glowing), (0.59, NodeState::Glowing), (0.61, NodeState::Resting), (1.0, NodeState::Resting)] {
            let mut n = cn_node(NodeState::Stressed, f);
            n.restore_from_flow();
            assert_eq!(n.state, after, "f {f}");
            assert!((0.0..=1.0).contains(&n.fatigue));
        }
        let mut hour = LivedHour::new_demo();
        let _ = hour.tend(1);
        let _ = hour.tend(1);
        assert_eq!((hour.nodes[0].state, hour.nodes[0].fatigue), (NodeState::Resting, 0.6));
        assert!(hour.allocate(AllocKind::Flow));
        assert!(hour.nodes[0].fatigue > 0.20, "f32 edge: {}", hour.nodes[0].fatigue);
        assert_eq!(hour.nodes[0].state, NodeState::Resting);
    }

    /// cn7: allocate. Flow restores only the first tired node in list order,
    /// leaves the others alone, and still spends and counts with no tired node;
    /// Reserve touches no node; a failed allocate changes nothing; the satchel
    /// spends its newest take first.
    #[test]
    fn cn7_allocate_targets_first_tired_node_only() {
        let mut hour = LivedHour::new_demo();
        hour.nodes = vec![cn_node(NodeState::Glowing, 0.0), cn_node(NodeState::Stressed, 1.0), cn_node(NodeState::Resting, 1.0), cn_node(NodeState::Tended, 0.5)];
        for (i, n) in hour.nodes.iter_mut().enumerate() {
            n.id = i as u32 + 1;
        }
        hour.satchel.push(ClimateTake { node_id: 1, kind: "old".into() });
        hour.satchel.push(ClimateTake { node_id: 2, kind: "new".into() });
        assert!(hour.allocate(AllocKind::Flow));
        assert_eq!(hour.satchel.takes, vec![ClimateTake { node_id: 1, kind: "old".into() }], "newest spent first");
        let faces: Vec<(NodeState, f32)> = hour.nodes.iter().map(|n| (n.state, n.fatigue)).collect();
        assert_eq!(faces, [(NodeState::Glowing, 0.0), (NodeState::Resting, 0.6), (NodeState::Resting, 1.0), (NodeState::Tended, 0.5)]);
        assert!(hour.allocate(AllocKind::Reserve));
        assert_eq!(hour.nodes.iter().map(|n| (n.state, n.fatigue)).collect::<Vec<_>>(), faces);
        assert_eq!((hour.allocation.flow, hour.allocation.reserve, hour.satchel.count()), (1, 1, 0));
        for kind in [AllocKind::Flow, AllocKind::Reserve] {
            assert!(!hour.allocate(kind));
        }
        assert_eq!((hour.allocation.flow, hour.allocation.reserve), (1, 1));
        assert_eq!(hour.nodes.iter().map(|n| (n.state, n.fatigue)).collect::<Vec<_>>(), faces);

        let mut calm = LivedHour::new_demo();
        calm.satchel.push(ClimateTake { node_id: 1, kind: "tend".into() });
        assert!(calm.allocate(AllocKind::Flow));
        assert_eq!(calm.allocation.flow, 1);
        assert!(calm.nodes.iter().all(|n| n.fatigue == 0.0));
    }

    /// cn8: reserve spend and the bank line. `spend_reserve` refuses at 0 and
    /// steps down one at a time; the bank line tracks the count exactly and is
    /// None at 0.
    #[test]
    fn cn8_spend_reserve_and_bank_line() {
        let mut a = Allocation { flow: 0, reserve: 2 };
        assert_eq!(a.reserve_bank_line().as_deref(), Some("Reserve 2 · repair-rights held"));
        assert!(a.spend_reserve());
        assert_eq!(a.reserve_bank_line().as_deref(), Some("Reserve 1 · repair-rights held"));
        assert!(a.spend_reserve());
        assert_eq!((a.reserve, a.reserve_bank_line()), (0, None));
        assert!(!a.spend_reserve());
        assert_eq!(a.reserve, 0);
        let big = Allocation { flow: 0, reserve: u32::MAX };
        assert_eq!(big.reserve_bank_line().as_deref(), Some("Reserve 4294967295 · repair-rights held"));
    }

    /// cn9: `LivedHour::tend` finds a node by id. An unknown id is NoTake with
    /// the satchel untouched; only a Taken result goes in the satchel; with a
    /// duplicate id only the first node is tended.
    #[test]
    fn cn9_hour_tend_by_id() {
        let mut hour = LivedHour::new_demo();
        for id in [0, 4, u32::MAX] {
            assert_eq!(hour.tend(id), TendResult::NoTake { reason: "no such node" });
        }
        assert_eq!(hour.tend(3), TendResult::NoTake { reason: "no glow" });
        assert_eq!(hour.tend(2), TendResult::Taken { item: ClimateTake { node_id: 2, kind: "tend".into() } });
        let _ = hour.tend(2);
        assert_eq!(hour.satchel.takes, vec![ClimateTake { node_id: 2, kind: "tend".into() }]);
        assert_eq!(hour.nodes[0].state, NodeState::Glowing, "other nodes untouched");

        let mut dup = LivedHour::new_demo();
        dup.nodes = vec![cn_node(NodeState::Glowing, 0.0), cn_node(NodeState::Glowing, 0.0)];
        let _ = dup.tend(7);
        assert_eq!((dup.nodes[0].state, dup.nodes[1].state), (NodeState::Tended, NodeState::Glowing));
    }

    /// cn10: face names. The serde name is exactly `label()` for all five
    /// faces; glow is strictly ordered Glowing > Tended > Resting > Idle >
    /// Stressed within (0, 1]; every tired face's hint points at R 1 flow.
    #[test]
    fn cn10_face_names_glow_order_and_hints() {
        for s in CN_STATES {
            assert_eq!(serde_json::to_string(&s).unwrap(), format!("\"{}\"", s.label()));
            assert_eq!(serde_json::from_str::<NodeState>(&format!("\"{}\"", s.label())).unwrap(), s);
            assert!(s.glow_mul() > 0.0 && s.glow_mul() <= 1.0, "{s:?}");
        }
        assert!(serde_json::from_str::<NodeState>("\"glowing\"").is_err());
        let order = [NodeState::Glowing, NodeState::Tended, NodeState::Resting, NodeState::Idle, NodeState::Stressed];
        for w in order.windows(2) {
            assert!(w[0].glow_mul() > w[1].glow_mul(), "{:?} > {:?}", w[0], w[1]);
        }
        for s in [NodeState::Tended, NodeState::Resting, NodeState::Stressed] {
            assert!(s.hand_hint().contains("R 1 flow"), "{s:?}");
        }
        assert_eq!(NodeState::Glowing.hand_hint(), "E tend");
        for k in [AllocKind::Flow, AllocKind::Reserve] {
            assert_eq!(serde_json::from_str::<AllocKind>(&serde_json::to_string(&k).unwrap()).unwrap(), k);
        }
    }

    /// LEAD-ADDED (AMEND-134 add-on `CN-REST-EDGE-1`; not a Partner-2 test, no Partner-2 trailer).
    /// Pins the `<= 0.20` edge in `tick` for a Resting node: 0.23 - 0.03 is exactly 0.20 in f32
    /// and a node that reaches 0.20 glows; one step higher (0.24 to 0.21) still rests. Kills the
    /// `<= 0.20` to `< 0.20` mutant at `tick`'s Resting arm (cargo-mutants survivor, AMEND-132).
    #[test]
    fn cn11_lead_added_resting_tick_glows_at_exactly_0_20() {
        let mut n = cn_node(NodeState::Resting, 0.23);
        n.tick();
        assert_eq!((n.fatigue, n.state), (0.20, NodeState::Glowing));
        let mut m = cn_node(NodeState::Resting, 0.24);
        m.tick();
        assert_eq!(m.state, NodeState::Resting, "0.21 is still above the edge: {}", m.fatigue);
    }
}
