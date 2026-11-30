//! FLOW-GRAPH-1 — aggregate logistics core (docs/LAYERED_GAMES_AND_SERVER.md §10 card 3; §8 P7 "simulate flows, not items").
//! Nodes with a rate and a buffer, edges with a capacity and an upkeep. `step` is integer-only
//! (milli-tons, milliseconds) and runs in a fixed order, so the same graph and steps give the same state.
//! No client, no drones on screen, no wall clock. Online grey.

use serde::{Deserialize, Serialize};
use crate::powrush_gen::grove_seed; // RELIABILITY-1: the in-tree seeded mixer (powrush_gen.rs:95-104)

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

/// RELIABILITY-1 placeholders, untuned (docs/LAYERED_GAMES_AND_SERVER.md §4.5 :277-280). Per-mille: 1000 = 1.0.
pub const RELIABILITY_START_PM: u16 = 900; // COUNCIL CHOICE: a new route's reliability and its floor ceiling
pub const RELIABILITY_DECAY_PM: u16 = 1; // COUNCIL CHOICE: lost every step ("decays with use and time")
pub const CEILING_STEP_PM: u16 = 10; // §4.5 :280 "+1 point per maintained week"
pub const CEILING_MAX_PM: u16 = 990; // §4.5 :280 "up to 0.99"

/// A route `from` → `to`: at most `cap_mt_s` milli-tons per second, `upkeep` charged every step.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FlowEdge {
    pub from: usize,
    pub to: usize,
    pub cap_mt_s: u64,
    pub upkeep: u64,
    /// RELIABILITY-1 — per-mille, at most `ceiling`. Each step a seeded roll against it can break the route.
    pub reliability: u16,
    /// Raised by maintained weeks, lowered by neglected ones (`close_week`).
    pub ceiling: u16,
    /// Broken: carries nothing until `service` (§4.5 :278).
    pub broken: bool,
    /// Serviced since the last `close_week`.
    pub serviced: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FlowGraph {
    pub nodes: Vec<FlowNode>,
    pub edges: Vec<FlowEdge>,
    /// Upkeep charged so far: every edge's `upkeep`, once per step.
    pub upkeep_paid: u64,
    /// RELIABILITY-1 — the world seed for breakdown rolls, and steps taken (the rolls' clock).
    pub seed: u64,
    pub steps: u64,
}

impl FlowGraph {
    /// Adds a node with an empty buffer; returns its index.
    pub fn node(&mut self, rate_mt_s: u64, cap_mt: u64) -> usize {
        self.nodes.push(FlowNode { rate_mt_s, buffer_mt: 0, cap_mt, asleep: false });
        self.nodes.len() - 1
    }

    pub fn edge(&mut self, from: usize, to: usize, cap_mt_s: u64, upkeep: u64) {
        self.edges.push(FlowEdge { from, to, cap_mt_s, upkeep, reliability: RELIABILITY_START_PM, ceiling: RELIABILITY_START_PM, broken: false, serviced: false });
    }

    /// One logistics step of `dt_ms`: edges move stock in index order, upkeep is charged,
    /// then each producer fills its own buffer up to its cap or sleeps when full and stuck.
    pub fn step(&mut self, dt_ms: u64) {
        let mut moved = vec![false; self.nodes.len()];
        for (i, e) in self.edges.iter_mut().enumerate() {
            e.reliability = e.reliability.saturating_sub(RELIABILITY_DECAY_PM); // RELIABILITY-1
            e.broken |= grove_seed(self.seed, i as u64, self.steps) % 1_000_000 < u64::from(1000 - e.reliability); // COUNCIL CHOICE: (1000 - reliability) per million per step
            if e.broken { continue; }
            let room = self.nodes[e.to].cap_mt.saturating_sub(self.nodes[e.to].buffer_mt);
            let n = (e.cap_mt_s * dt_ms / 1000).min(self.nodes[e.from].buffer_mt).min(room);
            self.nodes[e.from].buffer_mt -= n;
            self.nodes[e.to].buffer_mt += n;
            moved[e.from] |= n > 0;
        }
        self.upkeep_paid += self.edges.iter().map(|e| e.upkeep).sum::<u64>();
        self.steps += 1; // RELIABILITY-1: the rolls' clock
        for (i, n) in self.nodes.iter_mut().enumerate() {
            let room = n.cap_mt.saturating_sub(n.buffer_mt);
            n.asleep = n.rate_mt_s > 0 && room == 0 && !moved[i];
            if !n.asleep { n.buffer_mt += (n.rate_mt_s * dt_ms / 1000).min(room); }
        }
    }

    /// RELIABILITY-1 — servicing restores a route to its ceiling and mends a breakdown (§4.5 :279).
    pub fn service(&mut self, edge: usize) {
        let e = &mut self.edges[edge];
        (e.reliability, e.broken, e.serviced) = (e.ceiling, false, true);
    }

    /// RELIABILITY-1 — the weekly maintenance record (§4.5 :280): a serviced route's ceiling rises one point, up to 0.99;
    /// a neglected one drops one point, never below the start. Reliability never sits above the ceiling.
    pub fn close_week(&mut self) {
        for e in &mut self.edges {
            e.ceiling = if e.serviced { (e.ceiling + CEILING_STEP_PM).min(CEILING_MAX_PM) } else { e.ceiling.saturating_sub(CEILING_STEP_PM).max(RELIABILITY_START_PM) };
            (e.reliability, e.serviced) = (e.reliability.min(e.ceiling), false);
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

    #[test]
    fn reliability_1_same_seed_same_breakdowns() {
        let run = |seed: u64| {
            let mut g = FlowGraph { seed, ..FlowGraph::default() };
            let (ex, depot) = (g.node(1000, 1_000_000), g.node(0, 1_000_000));
            for _ in 0..8 { g.edge(ex, depot, 1000, 0); }
            (0..2000).map(|_| { g.step(1000); g.edges.iter().filter(|e| e.broken).count() }).collect::<Vec<_>>()
        };
        assert_eq!(run(7), run(7), "a replay breaks the same routes on the same steps");
        assert_ne!(run(7), run(8), "the seed moves the rolls");
        assert!(run(7).last().is_some_and(|n| *n > 0), "a neglected fleet breaks down");
    }

    #[test]
    fn reliability_1_a_broken_route_stalls_until_serviced() {
        let mut g = FlowGraph::default();
        let (ex, depot) = (g.node(1000, 1_000_000), g.node(0, 1_000_000));
        g.edge(ex, depot, 1000, 0);
        g.edges[0].broken = true;
        for _ in 0..3 { g.step(1000); }
        assert_eq!(g.nodes[depot].buffer_mt, 0, "broken: its flow drops to zero");
        g.service(0);
        g.step(1000);
        assert!(g.nodes[depot].buffer_mt > 0 && !g.edges[0].broken, "serviced: it carries again");
        assert_eq!(g.edges[0].reliability, RELIABILITY_START_PM - RELIABILITY_DECAY_PM);
    }

    #[test]
    fn reliability_1_maintained_weeks_raise_the_ceiling_and_neglect_drops_it() {
        let mut g = FlowGraph::default();
        let (a, b) = (g.node(0, 10), g.node(0, 10));
        g.edge(a, b, 1, 0);
        for _ in 0..12 { g.service(0); g.close_week(); }
        assert_eq!((g.edges[0].ceiling, g.edges[0].reliability), (CEILING_MAX_PM, CEILING_MAX_PM), "steady care: up to 0.99");
        for _ in 0..2 { g.close_week(); }
        assert_eq!((g.edges[0].ceiling, g.edges[0].reliability), (CEILING_MAX_PM - 2 * CEILING_STEP_PM, CEILING_MAX_PM - 2 * CEILING_STEP_PM), "neglect drops it");
        for _ in 0..20 { g.close_week(); }
        assert_eq!(g.edges[0].ceiling, RELIABILITY_START_PM, "never below the start");
    }
}
