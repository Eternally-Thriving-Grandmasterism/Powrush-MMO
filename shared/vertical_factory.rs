//! Vertical factory — Slice 3 (v23.2.7)
//!
//! House found → extractor + depot + hauler + two stops → arrival.
//! Local graph. Two-client AOI waits on the parked server.
//! Contact: info@Rathor.ai

use serde::{Deserialize, Serialize};

use crate::space_law::CharterKind;

const PLACE_COST: f32 = 1.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FactoryNodeKind {
    Extractor,
    Depot,
    Hauler,
}

impl FactoryNodeKind {
    pub fn label(self) -> &'static str {
        match self {
            FactoryNodeKind::Extractor => "extractor",
            FactoryNodeKind::Depot => "depot",
            FactoryNodeKind::Hauler => "hauler",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NodeLife {
    Ghost,
    Live,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FactoryNode {
    pub kind: FactoryNodeKind,
    pub life: NodeLife,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VerticalFactory {
    pub founded: bool,
    pub kind: CharterKind,
    pub reserve: f32,
    pub nodes: Vec<FactoryNode>,
    pub route_stops: u8,
    pub arrived: bool,
    pub last_line: String,
}

impl Default for VerticalFactory {
    fn default() -> Self {
        Self {
            founded: false,
            kind: CharterKind::House,
            reserve: 3.0,
            nodes: Vec::new(),
            route_stops: 0,
            arrived: false,
            last_line: String::new(),
        }
    }
}

impl VerticalFactory {
    pub fn found_house(&mut self) {
        self.founded = true;
        self.kind = CharterKind::House;
        self.last_line = "House founded — plant an extractor".into();
    }

    pub fn has(&self, kind: FactoryNodeKind) -> bool {
        self.nodes.iter().any(|n| n.kind == kind && n.life == NodeLife::Live)
    }

    /// Tutorial order: extractor → depot → hauler → stop → stop → arrival.
    pub fn advance(&mut self) -> &'static str {
        if !self.founded {
            self.last_line = "Plant a stake first".into();
            return "unfounded";
        }
        if !self.has(FactoryNodeKind::Extractor) {
            return self.commit(FactoryNodeKind::Extractor);
        }
        if !self.has(FactoryNodeKind::Depot) {
            return self.commit(FactoryNodeKind::Depot);
        }
        if !self.has(FactoryNodeKind::Hauler) {
            return self.commit(FactoryNodeKind::Hauler);
        }
        if self.route_stops < 2 {
            self.route_stops += 1;
            self.last_line = format!("Route stop {} — the hauler has a path", self.route_stops);
            return "stop";
        }
        if !self.arrived {
            self.arrived = true;
            self.last_line = "The machine exists — a crate arrived".into();
            return "arrived";
        }
        self.last_line = "The machine exists".into();
        "idle"
    }

    fn commit(&mut self, kind: FactoryNodeKind) -> &'static str {
        if self.reserve < PLACE_COST {
            self.last_line = "Reserve too thin to plant".into();
            return "starved";
        }
        self.reserve -= PLACE_COST;
        self.nodes.push(FactoryNode {
            kind,
            life: NodeLife::Live,
        });
        self.last_line = format!("{} live — the yard takes shape", kind.label());
        "placed"
    }

    pub fn tutorial_complete(&self) -> bool {
        self.arrived && self.has(FactoryNodeKind::Extractor) && self.has(FactoryNodeKind::Depot) && self.has(FactoryNodeKind::Hauler) && self.route_stops >= 2
    }

    pub fn slab_line(&self) -> String {
        if !self.founded {
            return "Q plant a House stake (Frontier)".into();
        }
        if self.arrived {
            return self.last_line.clone();
        }
        format!(
            "Q next · reserve {:.0} · nodes {} · stops {}",
            self.reserve,
            self.nodes.len(),
            self.route_stops
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn house_found_then_crate_arrives() {
        let mut f = VerticalFactory::default();
        assert!(!f.tutorial_complete());
        f.found_house();
        assert_eq!(f.advance(), "placed"); // extractor
        assert_eq!(f.advance(), "placed"); // depot
        assert_eq!(f.advance(), "placed"); // hauler
        assert_eq!(f.advance(), "stop");
        assert_eq!(f.advance(), "stop");
        assert_eq!(f.advance(), "arrived");
        assert!(f.tutorial_complete());
        assert!(f.last_line.contains("crate arrived"));
    }

    #[test]
    fn cannot_place_before_founding() {
        let mut f = VerticalFactory::default();
        assert_eq!(f.advance(), "unfounded");
        assert!(f.nodes.is_empty());
    }

    const VF_KINDS: [FactoryNodeKind; 3] = [FactoryNodeKind::Extractor, FactoryNodeKind::Depot, FactoryNodeKind::Hauler];

    fn vf_founded() -> VerticalFactory {
        let mut f = VerticalFactory::default();
        f.found_house();
        f
    }

    fn vf_node(kind: FactoryNodeKind, life: NodeLife) -> FactoryNode {
        FactoryNode { kind, life }
    }

    /// vf1: the whole tutorial, step by step: result words, ordering of the
    /// nodes, reserve spent one per node (3 -> 0), stops counted, the exact
    /// lines, and `idle` forever after with the state frozen.
    #[test]
    fn vf1_tutorial_sequence_words_lines_and_reserve() {
        let mut f = vf_founded();
        assert_eq!(f.last_line, "House founded — plant an extractor");
        let mut steps = Vec::new();
        for _ in 0..6 {
            steps.push((f.advance(), f.last_line.clone(), f.reserve, f.nodes.len(), f.route_stops, f.arrived));
        }
        let want: Vec<(&str, &str, f32, usize, u8, bool)> = vec![
            ("placed", "extractor live — the yard takes shape", 2.0, 1, 0, false),
            ("placed", "depot live — the yard takes shape", 1.0, 2, 0, false),
            ("placed", "hauler live — the yard takes shape", 0.0, 3, 0, false),
            ("stop", "Route stop 1 — the hauler has a path", 0.0, 3, 1, false),
            ("stop", "Route stop 2 — the hauler has a path", 0.0, 3, 2, false),
            ("arrived", "The machine exists — a crate arrived", 0.0, 3, 2, true),
        ];
        let got: Vec<(&str, &str, f32, usize, u8, bool)> = steps.iter().map(|(a, b, c, d, e, g)| (*a, b.as_str(), *c, *d, *e, *g)).collect();
        assert_eq!(got, want);
        assert_eq!(f.nodes.iter().map(|n| n.kind).collect::<Vec<_>>(), VF_KINDS);
        assert!(f.nodes.iter().all(|n| n.life == NodeLife::Live));
        let done = f.clone();
        for _ in 0..3 {
            assert_eq!(f.advance(), "idle");
            assert_eq!(f.last_line, "The machine exists");
        }
        assert_eq!(VerticalFactory { last_line: done.last_line.clone(), ..f.clone() }, done, "idle changes only the line");
    }

    /// vf2: reserve gate. A node costs exactly 1.0: 1.0 places and 0.99 is
    /// starved (nothing placed, nothing spent, the line says so); a starved
    /// factory recovers when reserve is topped up and keeps its order.
    #[test]
    fn vf2_reserve_gate_is_exactly_one() {
        for (reserve, word, spent) in [(1.0f32, "placed", true), (1.5, "placed", true), (0.99, "starved", false), (0.0, "starved", false), (-1.0, "starved", false)] {
            let mut f = vf_founded();
            f.reserve = reserve;
            assert_eq!(f.advance(), word, "reserve {reserve}");
            assert_eq!(f.nodes.len(), usize::from(spent), "reserve {reserve}");
            assert_eq!(f.reserve, if spent { reserve - 1.0 } else { reserve }, "reserve {reserve}");
            if !spent {
                assert_eq!(f.last_line, "Reserve too thin to plant");
            }
        }
        let mut f = vf_founded();
        f.reserve = 1.0;
        assert_eq!(f.advance(), "placed");
        assert_eq!((f.advance(), f.advance()), ("starved", "starved"));
        assert_eq!((f.nodes.len(), f.route_stops), (1, 0), "starved never reaches the stops");
        f.reserve = 2.0;
        assert_eq!((f.advance(), f.advance(), f.advance()), ("placed", "placed", "stop"));
        assert_eq!(f.nodes.iter().map(|n| n.kind).collect::<Vec<_>>(), VF_KINDS);
    }

    /// vf3: `has` counts only Live nodes of that exact kind, and `advance`
    /// follows it: a Ghost extractor does not count (a second, Live one is
    /// planted); the first missing kind in tutorial order is the one placed.
    #[test]
    fn vf3_has_counts_live_only_and_advance_fills_first_gap() {
        let mut f = vf_founded();
        f.nodes.push(vf_node(FactoryNodeKind::Extractor, NodeLife::Ghost));
        f.nodes.push(vf_node(FactoryNodeKind::Hauler, NodeLife::Live));
        assert_eq!(VF_KINDS.map(|k| f.has(k)), [false, false, true]);
        assert_eq!(f.advance(), "placed");
        assert_eq!(f.nodes.len(), 3);
        assert_eq!(f.nodes[2], vf_node(FactoryNodeKind::Extractor, NodeLife::Live), "gap filled with a Live extractor");
        assert_eq!(f.advance(), "placed");
        assert_eq!(f.nodes[3], vf_node(FactoryNodeKind::Depot, NodeLife::Live));
        assert_eq!(f.advance(), "stop", "hauler already live, so on to the stops");
        assert!(!VerticalFactory::default().has(FactoryNodeKind::Depot));
    }

    /// vf4: `tutorial_complete` needs every leg: arrived, all three kinds Live,
    /// and two stops. Ghosts and `route_stops` of 1 do not complete it.
    #[test]
    fn vf4_tutorial_complete_needs_every_leg() {
        let mut done = vf_founded();
        for _ in 0..6 {
            done.advance();
        }
        assert!(done.tutorial_complete());
        for i in 0..3 {
            let mut f = done.clone();
            f.nodes[i].life = NodeLife::Ghost;
            assert!(!f.tutorial_complete(), "ghost {i}");
            let mut f = done.clone();
            f.nodes.remove(i);
            assert!(!f.tutorial_complete(), "removed {i}");
        }
        let mut f = done.clone();
        f.arrived = false;
        assert!(!f.tutorial_complete());
        let mut f = done.clone();
        f.route_stops = 1;
        assert!(!f.tutorial_complete());
        f.route_stops = 3;
        assert!(f.tutorial_complete(), "more than two stops still counts");
        assert!(!VerticalFactory::default().tutorial_complete());
    }

    /// vf5: unfounded advance changes only the line; `found_house` sets the
    /// House kind and line but never resets progress, reserve or stops (a
    /// second call mid-tutorial is harmless).
    #[test]
    fn vf5_unfounded_and_refound_keep_progress() {
        let mut f = VerticalFactory::default();
        assert_eq!((f.founded, f.kind, f.reserve), (false, CharterKind::House, 3.0));
        assert_eq!(f.advance(), "unfounded");
        assert_eq!(f.last_line, "Plant a stake first");
        assert_eq!(VerticalFactory { last_line: String::new(), ..f }, VerticalFactory::default());

        let mut f = vf_founded();
        f.advance();
        f.advance();
        f.kind = CharterKind::CoOp;
        let before = f.clone();
        f.found_house();
        assert_eq!(f.kind, CharterKind::House);
        assert_eq!(f.last_line, "House founded — plant an extractor");
        assert_eq!(VerticalFactory { kind: before.kind, last_line: before.last_line.clone(), ..f }, before, "progress untouched");
    }

    /// vf6: `slab_line`. Unfounded asks for a stake (whatever else is set);
    /// founded shows the live reserve (whole numbers), node and stop counts;
    /// once arrived it shows `last_line`.
    #[test]
    fn vf6_slab_line_phases() {
        let mut f = VerticalFactory::default();
        assert_eq!(f.slab_line(), "Q plant a House stake (Frontier)");
        f.arrived = true;
        assert_eq!(f.slab_line(), "Q plant a House stake (Frontier)", "unfounded wins over arrived");
        let mut f = vf_founded();
        assert_eq!(f.slab_line(), "Q next · reserve 3 · nodes 0 · stops 0");
        f.advance();
        f.advance();
        assert_eq!(f.slab_line(), "Q next · reserve 1 · nodes 2 · stops 0");
        f.advance();
        f.advance();
        assert_eq!(f.slab_line(), "Q next · reserve 0 · nodes 3 · stops 1");
        f.advance();
        f.advance();
        assert_eq!(f.slab_line(), "The machine exists — a crate arrived");
        f.advance();
        assert_eq!(f.slab_line(), "The machine exists");
        // Current display: a reserve under 1 reads "1" but cannot plant.
        let mut thin = vf_founded();
        thin.reserve = 0.99;
        assert_eq!(thin.slab_line(), "Q next · reserve 1 · nodes 0 · stops 0");
        assert_eq!(thin.advance(), "starved");
    }

    /// vf7: serde. The default writes exactly the pinned shape; a played-out
    /// factory round-trips equal and byte-stable; every field is required;
    /// kind and life use their variant names, and other spellings fail.
    #[test]
    fn vf7_serde_shape_required_fields_and_names() {
        let raw = serde_json::to_string(&VerticalFactory::default()).unwrap();
        assert_eq!(raw, r#"{"founded":false,"kind":"House","reserve":3.0,"nodes":[],"route_stops":0,"arrived":false,"last_line":""}"#);
        let mut f = vf_founded();
        for _ in 0..5 {
            f.advance();
        }
        let raw = serde_json::to_string(&f).unwrap();
        let back: VerticalFactory = serde_json::from_str(&raw).unwrap();
        assert_eq!(back, f);
        assert_eq!(serde_json::to_string(&back).unwrap(), raw);
        let full: serde_json::Value = serde_json::from_str(&raw).unwrap();
        for key in ["founded", "kind", "reserve", "nodes", "route_stops", "arrived", "last_line"] {
            let mut j = full.clone();
            j.as_object_mut().unwrap().remove(key);
            assert!(serde_json::from_value::<VerticalFactory>(j).is_err(), "missing {key}");
        }
        for key in ["kind", "life"] {
            let mut j = full.clone();
            j["nodes"][0].as_object_mut().unwrap().remove(key);
            assert!(serde_json::from_value::<VerticalFactory>(j).is_err(), "missing node.{key}");
        }
        assert_eq!(full["nodes"][0], serde_json::json!({"kind": "Extractor", "life": "Live"}));
        for bad in ["\"extractor\"", "\"EXTRACTOR\"", "\"Smelter\"", "\"\""] {
            assert!(serde_json::from_str::<FactoryNodeKind>(bad).is_err(), "{bad}");
        }
        assert!(serde_json::from_str::<NodeLife>("\"live\"").is_err());
        let mut j = full;
        j["route_stops"] = serde_json::json!(256);
        assert!(serde_json::from_value::<VerticalFactory>(j).is_err(), "route_stops is a u8");
    }

    /// vf8: node labels are the lowercase words the lines use, one each.
    #[test]
    fn vf8_labels() {
        assert_eq!(VF_KINDS.map(FactoryNodeKind::label), ["extractor", "depot", "hauler"]);
    }
}
