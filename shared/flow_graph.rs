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
    /// RELIABILITY-1b — the same wear as a route (§4.5 :277 "Every vehicle, drone, depot, extractor and station").
    pub reliability: u16,
    pub ceiling: u16,
    /// Broken: makes nothing, and no route into or out of it carries, until `service_node`.
    pub broken: bool,
    pub serviced: bool,
    /// Today's yield, per-mille of `rate_mt_s` (1000 + ε); rolled by `close_day`.
    pub yield_pm: u16,
    /// Lost from the buffer each sim day; 0 for a cold store or stock that keeps (§4.5 :272).
    pub spoil_pm: u16,
}

/// RELIABILITY-1 placeholders, untuned (docs/LAYERED_GAMES_AND_SERVER.md §4.5 :277-280). Per-mille: 1000 = 1.0.
pub const RELIABILITY_START_PM: u16 = 900; // COUNCIL CHOICE: a new route's reliability and its floor ceiling
pub const RELIABILITY_DECAY_PM: u16 = 1; // COUNCIL CHOICE: lost every step ("decays with use and time")
pub const CEILING_STEP_PM: u16 = 10; // §4.5 :280 "+1 point per maintained week"
pub const CEILING_MAX_PM: u16 = 990; // §4.5 :280 "up to 0.99"
pub const YIELD_EPS_MAX_PM: u16 = 150; // §4.5 :271 "ε is bounded (target ±15%)"
const NODE_ROLL: u64 = 1 << 32; // COUNCIL CHOICE: node, yield and route rolls take separate `grove_seed` inputs
const YIELD_ROLL: u64 = 2 << 32;
pub const RATING_UP_PM: u16 = 10; // RELIABILITY-1c, COUNCIL CHOICE: a route's rating gained each step it runs (§4.5 :281)
pub const RATING_DOWN_PM: u16 = 10; // COUNCIL CHOICE: lost each step it is broken or blocked

/// RELIABILITY-1b — ε's bound narrows as the ceiling rises (§4.5 :280 "its output variance narrows"):
/// ±15% at the start ceiling, ±1.5% at 0.99. COUNCIL CHOICE: linear in `1000 - ceiling`.
pub fn yield_bound_pm(ceiling: u16) -> u16 {
    let span = u32::from(1000u16.saturating_sub(RELIABILITY_START_PM));
    (u32::from(YIELD_EPS_MAX_PM) * u32::from(1000u16.saturating_sub(ceiling)) / span).min(u32::from(YIELD_EPS_MAX_PM)) as u16 // N3: never past ±15%, whatever the ceiling
}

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
    /// RELIABILITY-1b — a TTD service interval: every `service_every` steps (0 = off) the route is serviced
    /// and `service_cost` is added to the upkeep paid (§4.5 :279 "at an upkeep cost").
    pub service_every: u64,
    pub service_cost: u64,
    /// RELIABILITY-1c — TTD station rating, per-mille, starts full: served often keeps it high (§4.5 :281).
    pub rating: u16,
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
    /// RELIABILITY-1b — stock lost to spoilage so far (a sink, §4.5 :272).
    pub spoiled_mt: u64,
    /// RELIABILITY-1c — output lost because its routes rate low (a sink, §4.5 :281 "lets some output go to waste").
    pub wasted_mt: u64,
}

impl FlowGraph {
    /// Adds a node with an empty buffer; returns its index.
    pub fn node(&mut self, rate_mt_s: u64, cap_mt: u64) -> usize {
        self.nodes.push(FlowNode { rate_mt_s, buffer_mt: 0, cap_mt, asleep: false, reliability: RELIABILITY_START_PM, ceiling: RELIABILITY_START_PM, broken: false, serviced: false, yield_pm: 1000, spoil_pm: 0 });
        self.nodes.len() - 1
    }

    pub fn edge(&mut self, from: usize, to: usize, cap_mt_s: u64, upkeep: u64) {
        self.edges.push(FlowEdge { from, to, cap_mt_s, upkeep, reliability: RELIABILITY_START_PM, ceiling: RELIABILITY_START_PM, broken: false, serviced: false, service_every: 0, service_cost: 0, rating: 1000 });
    }

    /// One logistics step of `dt_ms`: edges move stock in index order, upkeep is charged,
    /// then each producer fills its own buffer up to its cap or sleeps when full and stuck.
    pub fn step(&mut self, dt_ms: u64) {
        let mut moved = vec![false; self.nodes.len()];
        let start: Vec<u64> = self.nodes.iter().map(|n| n.buffer_mt).collect(); // RELIABILITY-1c: shares split the opening stock
        let mut pool = vec![(0u64, 0u32); self.nodes.len()]; // (rating sum, route count) of each node's running routes
        for e in self.edges.iter().filter(|e| !e.broken) { pool[e.from] = (pool[e.from].0 + u64::from(e.rating), pool[e.from].1 + 1); }
        for (i, e) in self.edges.iter_mut().enumerate() {
            if e.service_every > 0 && (self.steps + 1) % e.service_every == 0 { // RELIABILITY-1b: the interval services it
                (e.reliability, e.broken, e.serviced) = (e.ceiling, false, true);
                self.upkeep_paid += e.service_cost;
            }
            e.reliability = e.reliability.saturating_sub(RELIABILITY_DECAY_PM); // RELIABILITY-1
            e.broken |= grove_seed(self.seed, i as u64, self.steps) % 1_000_000 < u64::from(1000u16.saturating_sub(e.reliability)); // COUNCIL CHOICE: (1000 - reliability) per million per step
            let (sum, routes) = pool[e.from]; // RELIABILITY-1c, COUNCIL CHOICE: with 2+ running routes, the opening stock splits by rating
            let share = if routes < 2 { u64::MAX } else if sum == 0 { 0 } else { start[e.from] * u64::from(e.rating) / sum };
            let up = !(e.broken || self.nodes[e.from].broken || self.nodes[e.to].broken); // RELIABILITY-1b: a broken node stalls its routes
            e.rating = if up { (e.rating + RATING_UP_PM).min(1000) } else { e.rating.saturating_sub(RATING_DOWN_PM) };
            if !up { continue; }
            let room = self.nodes[e.to].cap_mt.saturating_sub(self.nodes[e.to].buffer_mt);
            let n = (e.cap_mt_s * dt_ms / 1000).min(self.nodes[e.from].buffer_mt).min(room).min(share);
            self.nodes[e.from].buffer_mt -= n;
            self.nodes[e.to].buffer_mt += n;
            moved[e.from] |= n > 0;
        }
        let mut best: Vec<Option<u16>> = vec![None; self.nodes.len()]; // RELIABILITY-1c: each source's best-rated route
        for e in &self.edges { best[e.from] = Some(best[e.from].map_or(e.rating, |b| b.max(e.rating))); }
        self.upkeep_paid += self.edges.iter().map(|e| e.upkeep).sum::<u64>();
        self.steps += 1; // RELIABILITY-1: the rolls' clock
        for (i, n) in self.nodes.iter_mut().enumerate() {
            n.reliability = n.reliability.saturating_sub(RELIABILITY_DECAY_PM); // RELIABILITY-1b: nodes wear too
            n.broken |= grove_seed(self.seed, NODE_ROLL | i as u64, self.steps) % 1_000_000 < u64::from(1000u16.saturating_sub(n.reliability));
            let room = n.cap_mt.saturating_sub(n.buffer_mt);
            n.asleep = n.rate_mt_s > 0 && room == 0 && !moved[i];
            let made = n.rate_mt_s * dt_ms / 1000 * u64::from(n.yield_pm) / 1000;
            let kept = best[i].map_or(made, |r| made * u64::from(r) / 1000); // RELIABILITY-1c: a rarely served source wastes output
            if !n.asleep && !n.broken { n.buffer_mt += kept.min(room); self.wasted_mt += made - kept; }
        }
    }

    /// RELIABILITY-1 — servicing restores a route to its ceiling and mends a breakdown (§4.5 :279).
    pub fn service(&mut self, edge: usize) {
        let e = &mut self.edges[edge];
        (e.reliability, e.broken, e.serviced) = (e.ceiling, false, true);
    }

    /// RELIABILITY-1b — servicing a node, as `service` does a route.
    pub fn service_node(&mut self, node: usize) {
        let n = &mut self.nodes[node];
        (n.reliability, n.broken, n.serviced) = (n.ceiling, false, true);
    }

    /// RELIABILITY-1b — a TTD service interval on a route; `every == 0` turns it off.
    pub fn service_interval(&mut self, edge: usize, every: u64, cost: u64) {
        (self.edges[edge].service_every, self.edges[edge].service_cost) = (every, cost);
    }

    /// RELIABILITY-1 — the weekly maintenance record (§4.5 :280): a serviced route's ceiling rises one point, up to 0.99;
    /// a neglected one drops one point, never below the start. Reliability never sits above the ceiling.
    pub fn close_week(&mut self) {
        for e in &mut self.edges {
            e.ceiling = if e.serviced { (e.ceiling + CEILING_STEP_PM).min(CEILING_MAX_PM) } else { e.ceiling.saturating_sub(CEILING_STEP_PM).max(RELIABILITY_START_PM) };
            (e.reliability, e.serviced) = (e.reliability.min(e.ceiling), false);
        }
        for n in &mut self.nodes { // RELIABILITY-1b: the same record for nodes
            n.ceiling = if n.serviced { (n.ceiling + CEILING_STEP_PM).min(CEILING_MAX_PM) } else { n.ceiling.saturating_sub(CEILING_STEP_PM).max(RELIABILITY_START_PM) };
            (n.reliability, n.serviced) = (n.reliability.min(n.ceiling), false);
        }
    }

    /// RELIABILITY-1b — one sim day: each node rolls today's yield ε, seeded by (world seed, node, day) as §4.5 :271
    /// seeds by (world seed, hex, sim day), inside `yield_bound_pm(ceiling)`; then perishable stock spoils.
    pub fn close_day(&mut self, day: u64) {
        for (i, n) in self.nodes.iter_mut().enumerate() {
            let b = u64::from(yield_bound_pm(n.ceiling));
            n.yield_pm = (1000 - b + grove_seed(self.seed, YIELD_ROLL | i as u64, day) % (2 * b + 1)) as u16;
            let lost = n.buffer_mt * u64::from(n.spoil_pm.min(1000)) / 1000; // N3: at most the whole buffer
            (n.buffer_mt, self.spoiled_mt) = (n.buffer_mt - lost, self.spoiled_mt + lost);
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
            (0..2000).map(|_| { g.step(1000); (g.edges.iter().filter(|e| e.broken).count(), g.nodes.iter().filter(|n| n.broken).count()) }).collect::<Vec<_>>()
        };
        assert_eq!(run(7), run(7), "a replay breaks the same routes on the same steps");
        assert_ne!(run(7), run(8), "the seed moves the rolls");
        assert!(run(7).last().is_some_and(|(e, n)| *e > 0 && *n > 0), "a neglected fleet breaks down, routes and nodes (N1)");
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

    #[test]
    fn reliability_1b_a_rolled_break_zeroes_the_flow() {
        let mut g = FlowGraph { seed: 3, ..FlowGraph::default() };
        let (ex, depot) = (g.node(1000, 1_000_000), g.node(0, 1_000_000_000));
        g.edge(ex, depot, 1000, 0);
        let mut n = 0;
        while !g.edges[0].broken && n < 100_000 { g.service_node(ex); g.service_node(depot); g.step(1000); n += 1; }
        assert!(g.edges[0].broken, "a neglected route rolls a break");
        let held = g.nodes[depot].buffer_mt;
        g.service_node(ex); g.service_node(depot); g.step(1000);
        assert_eq!(g.nodes[depot].buffer_mt, held, "a rolled break carries nothing");
    }

    #[test]
    fn reliability_1b_a_broken_node_stalls_its_routes_until_serviced() {
        let mut g = FlowGraph::default();
        let (ex, depot) = (g.node(1000, 1_000_000), g.node(0, 1_000_000));
        g.edge(ex, depot, 1000, 0);
        (g.nodes[ex].buffer_mt, g.nodes[ex].broken) = (1000, true);
        for _ in 0..3 { g.step(1000); }
        assert_eq!((g.nodes[ex].buffer_mt, g.nodes[depot].buffer_mt), (1000, 0), "a broken extractor makes nothing");
        g.service_node(ex);
        for _ in 0..2 { g.step(1000); }
        assert!(g.nodes[depot].buffer_mt > 0 && !g.nodes[ex].broken, "serviced: it makes and ships again");
    }

    #[test]
    fn reliability_1b_a_service_interval_mends_and_charges_upkeep() {
        let mut g = FlowGraph::default();
        let (a, b) = (g.node(0, 10), g.node(0, 10));
        g.edge(a, b, 1, 2);
        g.service_interval(0, 5, 7);
        g.edges[0].broken = true;
        for _ in 0..5 { g.step(1000); }
        assert!(!g.edges[0].broken && g.edges[0].serviced, "the interval mended it on step 5");
        assert_eq!(g.upkeep_paid, 5 * 2 + 7, "running cost plus one service");
    }

    #[test]
    fn reliability_1b_eps_never_leaves_its_bound_and_narrows_with_care() {
        let mut g = FlowGraph { seed: 11, ..FlowGraph::default() };
        let ex = g.node(1000, 1_000_000);
        let span = |g: &mut FlowGraph| {
            let ys: Vec<u16> = (0..365).map(|d| { g.close_day(d); g.nodes[ex].yield_pm }).collect();
            (*ys.iter().min().unwrap(), *ys.iter().max().unwrap())
        };
        let (lo, hi) = span(&mut g);
        assert!(lo >= 1000 - YIELD_EPS_MAX_PM && hi <= 1000 + YIELD_EPS_MAX_PM && lo < hi, "inside ±15% and it varies: {lo}..{hi}");
        for _ in 0..9 { g.service_node(ex); g.close_week(); }
        assert_eq!(g.nodes[ex].ceiling, CEILING_MAX_PM);
        let (lo2, hi2) = span(&mut g);
        let b = yield_bound_pm(CEILING_MAX_PM);
        assert!(lo2 >= 1000 - b && hi2 <= 1000 + b && hi2 - lo2 < hi - lo, "a maintained node's variance narrows: {lo2}..{hi2}");
    }

    #[test]
    fn reliability_1b_perishable_stock_spoils_each_day_and_a_cold_store_keeps() {
        let mut g = FlowGraph::default();
        let (fresh, cold) = (g.node(0, 10_000), g.node(0, 10_000));
        (g.nodes[fresh].buffer_mt, g.nodes[fresh].spoil_pm, g.nodes[cold].buffer_mt) = (1000, 100, 1000);
        g.close_day(0);
        assert_eq!((g.nodes[fresh].buffer_mt, g.nodes[cold].buffer_mt, g.spoiled_mt), (900, 1000, 100), "spoilage is a sink");
    }

    #[test]
    fn reliability_1b_a_broken_depot_stalls_inbound_routes() {
        let mut g = FlowGraph::default();
        let (ex, depot) = (g.node(0, 1_000_000), g.node(0, 1_000_000));
        g.edge(ex, depot, 1000, 0);
        (g.nodes[ex].buffer_mt, g.nodes[depot].broken) = (5000, true);
        for _ in 0..3 { g.step(1000); }
        assert_eq!((g.nodes[ex].buffer_mt, g.nodes[depot].buffer_mt), (5000, 0), "a broken depot takes nothing in (N2)");
        g.service_node(depot);
        g.step(1000);
        assert_eq!(g.nodes[depot].buffer_mt, 1000, "serviced: the route delivers again");
    }

    #[test]
    fn reliability_1c_a_source_splits_its_stock_by_station_rating() {
        let mut g = FlowGraph::default();
        let (ex, a, b) = (g.node(0, 1_000_000), g.node(0, 1_000_000), g.node(0, 1_000_000));
        g.edge(ex, a, 1_000_000, 0);
        g.edge(ex, b, 1_000_000, 0);
        (g.nodes[ex].buffer_mt, g.edges[1].rating) = (3000, 500);
        g.step(1000);
        assert_eq!((g.nodes[a].buffer_mt, g.nodes[b].buffer_mt), (2000, 1000), "the better-served route gets the larger share");
        assert_eq!((g.edges[0].rating, g.edges[1].rating), (1000, 500 + RATING_UP_PM), "running routes rate up");
    }

    #[test]
    fn reliability_1c_a_rarely_served_source_wastes_output() {
        let mut g = FlowGraph::default();
        let (ex, depot) = (g.node(1000, 1_000_000), g.node(0, 1_000_000));
        g.edge(ex, depot, 1000, 0);
        g.step(1000);
        assert_eq!(g.wasted_mt, 0, "a well-served route wastes nothing");
        g.edges[0].broken = true;
        for _ in 0..50 { g.step(1000); }
        assert_eq!(g.edges[0].rating, 1000 - 50 * RATING_DOWN_PM, "a broken route rates down");
        assert!(g.wasted_mt > 0, "a rarely served source lets output go to waste");
        let (w, r) = (g.wasted_mt, g.edges[0].rating);
        g.service(0);
        g.step(1000);
        assert_eq!(g.edges[0].rating, r + RATING_UP_PM, "served again, it climbs back");
        assert!(g.wasted_mt > w, "until it climbs back, it still wastes");
    }

    #[test]
    fn n3_spoil_and_bound_clamps_hold() {
        let mut g = FlowGraph::default();
        let x = g.node(0, 10_000);
        (g.nodes[x].buffer_mt, g.nodes[x].spoil_pm, g.nodes[x].ceiling) = (1000, 5000, 0);
        g.close_day(0);
        assert_eq!((g.nodes[x].buffer_mt, g.spoiled_mt), (0, 1000), "spoilage takes at most the whole buffer");
        assert!(yield_bound_pm(0) == YIELD_EPS_MAX_PM && (1000 - YIELD_EPS_MAX_PM..=1000 + YIELD_EPS_MAX_PM).contains(&g.nodes[x].yield_pm), "a low ceiling never widens ε past ±15%");
    }

    // FLOW-GRAPH-EDGE-TESTS-1
    /// A graph with nodes of the given (rate, cap), no routes.
    fn graph(nodes: &[(u64, u64)]) -> FlowGraph {
        let mut g = FlowGraph::default();
        for &(r, c) in nodes {
            g.node(r, c);
        }
        g
    }

    /// FG1: the constants, the yield bound table, and what `node` and `edge` start with.
    #[test]
    fn fg1_constants_bound_table_and_defaults() {
        assert_eq!(
            (
                RELIABILITY_START_PM,
                RELIABILITY_DECAY_PM,
                CEILING_STEP_PM,
                CEILING_MAX_PM,
                YIELD_EPS_MAX_PM
            ),
            (900, 1, 10, 990, 150)
        );
        assert_eq!((RATING_UP_PM, RATING_DOWN_PM), (10, 10));
        assert_eq!((NODE_ROLL, YIELD_ROLL), (1 << 32, 2 << 32));
        for (ceiling, bound) in [
            (0, 150),
            (500, 150),
            (899, 150),
            (900, 150),
            (901, 148),
            (945, 82),
            (950, 75),
            (990, 15),
            (999, 1),
            (1000, 0),
            (1100, 0),
            (u16::MAX, 0),
        ] {
            assert_eq!(yield_bound_pm(ceiling), bound, "ceiling {ceiling}");
        }
        let mut g = FlowGraph::default();
        assert_eq!(
            (g.node(7, 70), g.node(0, 5), g.node(1, 1)),
            (0, 1, 2),
            "indices count up"
        );
        assert_eq!(
            g.nodes[0],
            FlowNode {
                rate_mt_s: 7,
                buffer_mt: 0,
                cap_mt: 70,
                asleep: false,
                reliability: 900,
                ceiling: 900,
                broken: false,
                serviced: false,
                yield_pm: 1000,
                spoil_pm: 0
            }
        );
        g.edge(0, 2, 33, 4);
        assert_eq!(
            g.edges[0],
            FlowEdge {
                from: 0,
                to: 2,
                cap_mt_s: 33,
                upkeep: 4,
                reliability: 900,
                ceiling: 900,
                broken: false,
                serviced: false,
                service_every: 0,
                service_cost: 0,
                rating: 1000
            }
        );
        let empty = FlowGraph::default();
        assert_eq!(
            (
                empty.upkeep_paid,
                empty.seed,
                empty.steps,
                empty.spoiled_mt,
                empty.wasted_mt
            ),
            (0, 0, 0, 0, 0)
        );
    }

    /// FG2: production scales with time and yield, stops at the cap, and only a stuck producer sleeps.
    #[test]
    fn fg2_production_time_yield_cap_and_sleep() {
        let mut g = graph(&[
            (1000, 1_000_000),
            (1000, 1_000_000),
            (1000, 1_000_000),
            (1000, 1_000_000),
        ]);
        (g.nodes[1].yield_pm, g.nodes[2].yield_pm) = (1150, 850);
        g.step(500);
        assert_eq!(
            g.nodes.iter().map(|n| n.buffer_mt).collect::<Vec<_>>(),
            [500, 575, 425, 500],
            "half a second at 100%, 115%, 85%"
        );
        g.step(0);
        assert_eq!(g.nodes[0].buffer_mt, 500, "no time, nothing made");
        assert_eq!(g.steps, 2, "a zero step still counts");
        // Fill to the cap, then sleep only once full and nothing left.
        let mut c = graph(&[(1000, 1500), (0, 10)]);
        c.step(1000);
        assert_eq!((c.nodes[0].buffer_mt, c.nodes[0].asleep), (1000, false));
        c.step(1000);
        assert_eq!(
            (c.nodes[0].buffer_mt, c.nodes[0].asleep),
            (1500, false),
            "the last 500 fits; not asleep yet"
        );
        c.step(1000);
        assert_eq!(
            (c.nodes[0].buffer_mt, c.nodes[0].asleep),
            (1500, true),
            "full and stuck"
        );
        // A full depot (rate 0) never sleeps.
        c.nodes[1].buffer_mt = 10;
        c.step(1000);
        assert!(!c.nodes[1].asleep);
        // A broken producer makes nothing.
        let mut b = graph(&[(1000, 1000), (0, 1_000_000)]);
        b.nodes[0].broken = true;
        b.step(1000);
        assert_eq!(b.nodes[0].buffer_mt, 0);
        assert_eq!(b.wasted_mt, 0, "nothing made is nothing wasted");
        // A full producer whose only route is blocked (a full depot) moves nothing, so it sleeps.
        let mut blocked = graph(&[(1000, 1000), (0, 50)]);
        (blocked.nodes[0].buffer_mt, blocked.nodes[1].buffer_mt) = (1000, 50);
        blocked.edge(0, 1, 1000, 0);
        blocked.step(1000);
        assert_eq!(
            (blocked.nodes[0].asleep, blocked.nodes[0].buffer_mt),
            (true, 1000)
        );
        // A full producer that shipped this step stays awake even when a route in refills it to the cap.
        let mut refill = graph(&[(1000, 1000), (0, 1_000_000), (0, 1_000_000)]);
        (refill.nodes[0].buffer_mt, refill.nodes[2].buffer_mt) = (1000, 1_000_000);
        refill.edge(0, 1, 300, 0);
        refill.edge(2, 0, 300, 0);
        refill.step(1000);
        assert_eq!(
            (refill.nodes[0].buffer_mt, refill.nodes[0].asleep),
            (1000, false),
            "it moved stock, so it is not stuck"
        );
    }

    /// FG3: routes move stock by time, buffer and room, in index order, and upkeep runs even when nothing moves.
    #[test]
    fn fg3_routes_time_room_and_index_order() {
        let mut g = graph(&[(0, 1_000_000), (0, 300)]);
        g.nodes[0].buffer_mt = 5000;
        g.edge(0, 1, 1000, 6);
        g.step(250);
        assert_eq!(
            (g.nodes[0].buffer_mt, g.nodes[1].buffer_mt),
            (4750, 250),
            "a quarter second at 1000/s"
        );
        g.step(1000);
        assert_eq!(
            (g.nodes[0].buffer_mt, g.nodes[1].buffer_mt),
            (4700, 300),
            "only the room left goes"
        );
        g.step(1000);
        assert_eq!(g.nodes[1].buffer_mt, 300);
        assert_eq!(g.upkeep_paid, 18, "upkeep every step, moving or not");
        g.edge(1, 0, 0, 4);
        g.step(1000);
        assert_eq!(g.upkeep_paid, 28, "every route's upkeep adds up");
        // An empty source sends nothing.
        let mut e = graph(&[(0, 10), (0, 10)]);
        e.edge(0, 1, 1000, 0);
        e.step(1000);
        assert_eq!(e.nodes[1].buffer_mt, 0);
        // Index order: stock can cross a chain in one step when the routes are listed source first.
        let chain = |forward: bool| {
            let mut c = graph(&[(0, 10_000), (0, 10_000), (0, 10_000)]);
            c.nodes[0].buffer_mt = 1000;
            if forward {
                c.edge(0, 1, 5000, 0);
                c.edge(1, 2, 5000, 0);
            } else {
                c.edge(1, 2, 5000, 0);
                c.edge(0, 1, 5000, 0);
            }
            c.step(1000);
            c.nodes.iter().map(|n| n.buffer_mt).collect::<Vec<_>>()
        };
        assert_eq!(chain(true), [0, 0, 1000]);
        assert_eq!(chain(false), [0, 1000, 0]);
    }

    /// FG4: the opening stock splits by rating only across two or more running routes, rounding down.
    #[test]
    fn fg4_rating_split_rules() {
        let split = |ratings: &[u16], broken: &[bool], stock: u64| {
            let mut g = graph(&[
                (0, 1_000_000),
                (0, 1_000_000),
                (0, 1_000_000),
                (0, 1_000_000),
            ]);
            g.nodes[0].buffer_mt = stock;
            for (i, (&r, &b)) in ratings.iter().zip(broken).enumerate() {
                g.edge(0, i + 1, 1_000_000, 0);
                (g.edges[i].rating, g.edges[i].broken) = (r, b);
            }
            g.step(1000);
            (
                g.nodes.iter().map(|n| n.buffer_mt).collect::<Vec<_>>(),
                g.edges.iter().map(|e| e.rating).collect::<Vec<_>>(),
            )
        };
        assert_eq!(
            split(&[300], &[false], 900).0,
            [0, 900, 0, 0],
            "one route takes everything, whatever its rating"
        );
        assert_eq!(
            split(&[1000, 1000], &[false, false], 1001).0,
            [1, 500, 500, 0],
            "the remainder stays home"
        );
        assert_eq!(
            split(&[1000, 500], &[false, false], 1000).0,
            [1, 666, 333, 0]
        );
        assert_eq!(
            split(&[1000, 500, 500], &[false, false, false], 1000).0,
            [0, 500, 250, 250]
        );
        assert_eq!(
            split(&[0, 0], &[false, false], 1000),
            (vec![1000, 0, 0, 0], vec![10, 10]),
            "two zero ratings share nothing, then rate up"
        );
        assert_eq!(
            split(&[500, 500], &[true, false], 1000),
            (vec![0, 0, 1000, 0], vec![490, 510]),
            "a broken route leaves the split; the other runs alone"
        );
        // A route out of the second node is its own pool.
        let mut g = graph(&[(0, 10_000), (0, 10_000), (0, 10_000), (0, 10_000)]);
        (g.nodes[0].buffer_mt, g.nodes[1].buffer_mt) = (100, 100);
        g.edge(1, 2, 10_000, 0);
        g.edge(0, 3, 10_000, 0);
        g.edge(0, 2, 10_000, 0);
        g.step(1000);
        assert_eq!(
            g.nodes.iter().map(|n| n.buffer_mt).collect::<Vec<_>>(),
            [0, 0, 150, 50]
        );
    }

    /// FG5: ratings move by one step each tick, within 0..=1000, and the best route sets how much output is kept.
    #[test]
    fn fg5_ratings_and_waste() {
        let mut g = graph(&[(1000, 1_000_000), (0, 1_000_000)]);
        g.edge(0, 1, 1_000_000, 0);
        g.step(1000);
        assert_eq!(g.edges[0].rating, 1000, "never above full");
        g.edges[0].rating = 5;
        g.edges[0].broken = true;
        g.step(1000);
        assert_eq!(g.edges[0].rating, 0, "never below zero");
        g.step(1000);
        assert_eq!(g.edges[0].rating, 0);
        // A broken node rates down every route into or out of it.
        let mut n = graph(&[(0, 10), (0, 10), (0, 10)]);
        n.edge(0, 1, 1, 0);
        n.edge(1, 2, 1, 0);
        n.edge(0, 2, 1, 0);
        for e in &mut n.edges {
            e.rating = 500;
        }
        n.nodes[1].broken = true;
        n.step(1000);
        assert_eq!(
            n.edges.iter().map(|e| e.rating).collect::<Vec<_>>(),
            [490, 490, 510]
        );
        // Waste: output is scaled by the source's best rating after this tick's change.
        let mut w = graph(&[(1000, 1_000_000), (0, 1_000_000), (0, 1_000_000)]);
        w.edge(0, 1, 1, 0);
        w.edge(0, 2, 1, 0);
        (w.edges[0].rating, w.edges[1].rating) = (300, 500);
        w.step(1000);
        assert_eq!((w.edges[0].rating, w.edges[1].rating), (310, 510));
        assert_eq!(
            (w.nodes[0].buffer_mt, w.wasted_mt),
            (510, 490),
            "kept at the best rating, 51%"
        );
        // A source with no routes keeps all it makes.
        let mut lone = graph(&[(1000, 1_000_000)]);
        lone.step(1000);
        assert_eq!((lone.nodes[0].buffer_mt, lone.wasted_mt), (1000, 0));
        let mut capped = graph(&[(1000, 200), (0, 1_000_000)]);
        capped.edge(0, 1, 0, 0);
        capped.edges[0].rating = 500;
        capped.step(1000);
        // Room caps what lands: 510 kept, 200 fit. Waste counts only made minus kept, so the other 310 is
        // dropped uncounted (a finding, pinned).
        assert_eq!((capped.nodes[0].buffer_mt, capped.wasted_mt), (200, 490));
    }

    /// FG6: servicing, the interval clock, and the weekly record for routes and nodes.
    #[test]
    fn fg6_service_interval_and_weeks() {
        let mut g = graph(&[(0, 10), (0, 10)]);
        g.edge(0, 1, 1, 1);
        g.service_interval(0, 3, 5);
        assert_eq!((g.edges[0].service_every, g.edges[0].service_cost), (3, 5));
        for _ in 0..7 {
            g.step(1000);
        }
        assert_eq!(g.upkeep_paid, 7 + 2 * 5, "serviced on steps 3 and 6");
        assert_eq!(
            g.edges[0].reliability, 898,
            "step 6 restores 900 then decays; step 7 decays again"
        );
        g.service_interval(0, 0, 99);
        for _ in 0..6 {
            g.step(1000);
        }
        assert_eq!(
            g.upkeep_paid,
            17 + 6,
            "every 0 is off: six more steps of running cost only"
        );
        // One step decays both kinds by one.
        let mut d = graph(&[(0, 10), (0, 10)]);
        d.edge(0, 1, 1, 0);
        d.step(1000);
        assert_eq!(
            (
                d.edges[0].reliability,
                d.nodes[0].reliability,
                d.nodes[1].reliability
            ),
            (899, 899, 899)
        );
        // service and service_node restore to the ceiling and mark it.
        (
            d.edges[0].ceiling,
            d.nodes[1].ceiling,
            d.edges[0].broken,
            d.nodes[1].broken,
        ) = (950, 960, true, true);
        d.service(0);
        d.service_node(1);
        assert_eq!(
            (
                d.edges[0].reliability,
                d.edges[0].broken,
                d.edges[0].serviced
            ),
            (950, false, true)
        );
        assert_eq!(
            (
                d.nodes[1].reliability,
                d.nodes[1].broken,
                d.nodes[1].serviced
            ),
            (960, false, true)
        );
        assert_eq!((d.nodes[0].reliability, d.nodes[0].serviced), (899, false));
        // The week: serviced rises, neglected falls to no less than the start, reliability clamps, the mark clears.
        d.close_week();
        assert_eq!(
            (
                d.edges[0].ceiling,
                d.edges[0].reliability,
                d.edges[0].serviced
            ),
            (960, 950, false)
        );
        assert_eq!(
            (
                d.nodes[1].ceiling,
                d.nodes[1].reliability,
                d.nodes[1].serviced
            ),
            (970, 960, false)
        );
        assert_eq!((d.nodes[0].ceiling, d.nodes[0].reliability), (900, 899));
        (d.nodes[0].ceiling, d.nodes[0].reliability) = (985, 985);
        d.service_node(0);
        d.close_week();
        assert_eq!(
            (d.nodes[0].ceiling, d.nodes[0].reliability),
            (990, 985),
            "capped at 0.99"
        );
        d.close_week();
        d.close_week();
        assert_eq!(
            (d.nodes[0].ceiling, d.nodes[0].reliability),
            (970, 970),
            "neglect pulls reliability down with it"
        );
        (d.edges[0].ceiling, d.edges[0].reliability) = (985, 985);
        d.service(0);
        d.close_week();
        assert_eq!(d.edges[0].ceiling, 990, "a route is capped at 0.99 too");
        (d.edges[0].ceiling, d.edges[0].reliability) = (905, 905);
        d.close_week();
        assert_eq!(
            (d.edges[0].ceiling, d.edges[0].reliability),
            (900, 900),
            "never below the start"
        );
    }

    /// FG7: the break and yield rolls follow their seeded formulas exactly, and spoilage rounds down.
    #[test]
    fn fg7_seeded_rolls_and_spoilage() {
        // Predict every break from the formula before each step and check it after.
        let mut g = FlowGraph {
            seed: 5,
            ..FlowGraph::default()
        };
        let (ex, depot) = (g.node(1000, u64::MAX / 4), g.node(0, u64::MAX / 4));
        for _ in 0..3 {
            g.edge(ex, depot, 1, 0);
        }
        let mut breaks = 0;
        for _ in 0..3000 {
            let want_e: Vec<bool> = g
                .edges
                .iter()
                .enumerate()
                .map(|(i, e)| {
                    e.broken
                        || grove_seed(g.seed, i as u64, g.steps) % 1_000_000
                            < u64::from(1000 - e.reliability.saturating_sub(1))
                })
                .collect();
            let want_n: Vec<bool> = g
                .nodes
                .iter()
                .enumerate()
                .map(|(i, n)| {
                    n.broken
                        || grove_seed(g.seed, NODE_ROLL | i as u64, g.steps + 1) % 1_000_000
                            < u64::from(1000 - n.reliability.saturating_sub(1))
                })
                .collect();
            g.step(1000);
            assert_eq!(
                g.edges.iter().map(|e| e.broken).collect::<Vec<_>>(),
                want_e,
                "step {}",
                g.steps
            );
            assert_eq!(
                g.nodes.iter().map(|n| n.broken).collect::<Vec<_>>(),
                want_n,
                "step {}",
                g.steps
            );
            breaks += want_e.iter().chain(&want_n).filter(|b| **b).count();
        }
        assert!(breaks > 0, "the run saw at least one break");
        // Yield: 1000 - b plus a roll in 0..=2b, seeded by (seed, YIELD_ROLL | node, day).
        let mut y = FlowGraph {
            seed: 9,
            ..FlowGraph::default()
        };
        y.node(0, 10);
        y.node(0, 10);
        y.nodes[1].ceiling = CEILING_MAX_PM;
        for day in [0u64, 1, 2, 365, u64::MAX] {
            y.close_day(day);
            for (i, n) in y.nodes.iter().enumerate() {
                let b = u64::from(yield_bound_pm(n.ceiling));
                assert_eq!(
                    u64::from(n.yield_pm),
                    1000 - b + grove_seed(9, YIELD_ROLL | i as u64, day) % (2 * b + 1),
                    "node {i} day {day}"
                );
            }
        }
        // A bound of zero pins the yield at exactly 100%.
        y.nodes[0].ceiling = 1000;
        y.close_day(4);
        assert_eq!(y.nodes[0].yield_pm, 1000);
        // Spoilage rounds down and adds up across days.
        let mut s = graph(&[(0, 10_000), (0, 10_000)]);
        (
            s.nodes[0].buffer_mt,
            s.nodes[0].spoil_pm,
            s.nodes[1].buffer_mt,
            s.nodes[1].spoil_pm,
        ) = (999, 1, 1000, 333);
        s.close_day(0);
        assert_eq!(
            (s.nodes[0].buffer_mt, s.nodes[1].buffer_mt, s.spoiled_mt),
            (999, 667, 333)
        );
        s.close_day(1);
        assert_eq!((s.nodes[1].buffer_mt, s.spoiled_mt), (445, 555));
        s.nodes[1].spoil_pm = 1000;
        s.close_day(2);
        assert_eq!(
            (s.nodes[1].buffer_mt, s.spoiled_mt),
            (0, 1000),
            "1000 per mille takes it all"
        );
        (s.nodes[0].buffer_mt, s.nodes[0].spoil_pm) = (1000, 1001);
        s.close_day(3);
        assert_eq!(
            (s.nodes[0].buffer_mt, s.spoiled_mt),
            (0, 2000),
            "just over 1000 per mille still takes only the buffer"
        );
    }
}
