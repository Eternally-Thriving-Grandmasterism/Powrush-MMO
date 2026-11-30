//! FLOW-GRAPH-1 — aggregate logistics core (docs/LAYERED_GAMES_AND_SERVER.md §10 card 3; §8 P7 "simulate flows, not items").
//! Nodes with a rate and a buffer, edges with a capacity and an upkeep. `step` is integer-only
//! (milli-tons, milliseconds) and runs in a fixed order, so the same graph and steps give the same state.
//! No client, no drones on screen, no wall clock. Online grey.

use serde::{Deserialize, Serialize};

/// An extractor (`rate_mt_s > 0`) or a depot (`rate_mt_s == 0`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FlowNode {
    /// Milli-tons made per second while awake.
    pub rate_mt_s: u64,
    /// Milli-tons held now.
    pub buffer_mt: u64,
    /// Buffer room in milli-tons. A full buffer stalls this node's producer.
    pub cap_mt: u64,
    /// Full and nothing left it this step: the producer sleeps (Factorio-style).
    pub asleep: bool,
}

/// A route `from` → `to`: at most `cap_mt_s` milli-tons per second, `upkeep` charged every step.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FlowEdge {
    pub from: usize,
    pub to: usize,
    pub cap_mt_s: u64,
    pub upkeep: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FlowGraph {
    pub nodes: Vec<FlowNode>,
    pub edges: Vec<FlowEdge>,
    /// Upkeep charged so far: every edge's `upkeep`, once per step.
    pub upkeep_paid: u64,
}

impl FlowGraph {
    /// Adds a node with an empty buffer; returns its index.
    pub fn node(&mut self, rate_mt_s: u64, cap_mt: u64) -> usize {
        self.nodes.push(FlowNode { rate_mt_s, buffer_mt: 0, cap_mt, asleep: false });
        self.nodes.len() - 1
    }

    pub fn edge(&mut self, from: usize, to: usize, cap_mt_s: u64, upkeep: u64) {
        self.edges.push(FlowEdge { from, to, cap_mt_s, upkeep });
    }

    /// One logistics step of `dt_ms`: edges move stock in index order, upkeep is charged,
    /// then each producer fills its own buffer up to its cap or sleeps when full and stuck.
    pub fn step(&mut self, dt_ms: u64) {
        let mut moved = vec![false; self.nodes.len()];
        for e in &self.edges {
            let room = self.nodes[e.to].cap_mt.saturating_sub(self.nodes[e.to].buffer_mt);
            let n = (e.cap_mt_s * dt_ms / 1000).min(self.nodes[e.from].buffer_mt).min(room);
            self.nodes[e.from].buffer_mt -= n;
            self.nodes[e.to].buffer_mt += n;
            moved[e.from] |= n > 0;
        }
        self.upkeep_paid += self.edges.iter().map(|e| e.upkeep).sum::<u64>();
        for (i, n) in self.nodes.iter_mut().enumerate() {
            let room = n.cap_mt.saturating_sub(n.buffer_mt);
            n.asleep = n.rate_mt_s > 0 && room == 0 && !moved[i];
            if !n.asleep { n.buffer_mt += (n.rate_mt_s * dt_ms / 1000).min(room); }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Test fixture only, not a tuning number: one crate is one ton.
    const CRATE_MT: u64 = 1000;

    #[test]
    fn bottleneck_equals_min_capacity_and_replays_the_same() {
        let build = || {
            let mut g = FlowGraph::default();
            let (ex, mid, depot) = (g.node(5000, 1_000_000), g.node(0, 1_000_000), g.node(0, 1_000_000));
            g.edge(ex, mid, 3000, 0);
            g.edge(mid, depot, 2000, 0);
            (g, depot)
        };
        let ((mut g, depot), (mut twin, _)) = (build(), build());
        for _ in 0..10 { g.step(1000); twin.step(1000); }
        let before = g.nodes[depot].buffer_mt;
        g.step(1000);
        assert_eq!(g.nodes[depot].buffer_mt - before, 2000, "the slowest edge sets the arrival rate");
        twin.step(1000);
        assert_eq!(g, twin, "same graph, same steps, same state");
    }

    #[test]
    fn stalled_producer_sleeps_until_stock_can_leave() {
        let mut g = FlowGraph::default();
        let ex = g.node(1000, 2000);
        for _ in 0..3 { g.step(1000); }
        assert!(g.nodes[ex].asleep && g.nodes[ex].buffer_mt == 2000, "full and stuck: asleep, buffer at cap");
        let depot = g.node(0, 1_000_000);
        g.edge(ex, depot, 500, 0);
        g.step(1000);
        assert!(!g.nodes[ex].asleep && g.nodes[depot].buffer_mt == 500 && g.nodes[ex].buffer_mt == 2000, "stock left, so it woke and refilled");
    }

    #[test]
    fn upkeep_is_charged_every_step() {
        let mut g = FlowGraph::default();
        let (a, b) = (g.node(0, 10), g.node(0, 10));
        g.edge(a, b, 1, 3);
        g.edge(b, a, 1, 4);
        for _ in 0..5 { g.step(1000); }
        assert_eq!(g.upkeep_paid, 35);
    }

    #[test]
    fn vertical_factory_chain_as_a_graph_arrives_too() {
        use crate::vertical_factory::{FactoryNodeKind, VerticalFactory};
        let mut f = VerticalFactory::default();
        f.found_house();
        for _ in 0..6 { f.advance(); }
        assert!(f.tutorial_complete() && f.arrived, "the tutorial chain arrives");
        let mut g = FlowGraph::default();
        let (ex, depot) = (g.node(CRATE_MT, CRATE_MT), g.node(0, CRATE_MT));
        for _ in f.nodes.iter().filter(|n| n.kind == FactoryNodeKind::Hauler) { g.edge(ex, depot, CRATE_MT, 0); }
        assert_eq!(g.edges.len(), 1, "one hauler, one route");
        let mut steps = 0;
        while g.nodes[depot].buffer_mt < CRATE_MT && steps < 10 { g.step(1000); steps += 1; }
        assert_eq!((g.nodes[depot].buffer_mt, steps), (CRATE_MT, 2), "extract one step, haul the next: a crate arrived");
    }
}
