//! TRANSPORT-TIER-1 — route tiers and grades on the flow graph (t2595u: "layers of infrastructure with grades and
//! qualities like railroad, maglev, monorail"; docs/LAYERED_GAMES_AND_SERVER.md §3f :168, §4.5 :277-280, §8 P7 :656).
//! Pure data plus one builder over `FlowGraph::edge`. Integer per-mille, no float, no clock, no client. Online grey.
//! Every number is an untuned placeholder (COUNCIL CHOICE). Railroad, Monorail and Maglev are Sherif's words (t2595u).

use serde::{Deserialize, Serialize};
use crate::flow_graph::{FlowGraph, CEILING_MAX_PM, RELIABILITY_START_PM};

/// A route's transport tier. `Road` is the in-tree travel-ladder word (docs/WORLD_BIBLE.md:149).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TransportTier {
    Road,
    Railroad,
    Monorail,
    Maglev,
}

/// Per-mille multipliers on a route's base figures (1000 = x1). Throughput is capacity x speed (P7 :657 "rate × dt").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TierSpec {
    pub capacity_pm: u64,
    pub speed_pm: u64,
    pub upkeep_pm: u64,
    /// Head start above `RELIABILITY_START_PM`, never above `CEILING_MAX_PM` (§3f :168 "high reliability when maintained").
    pub reliability_bonus_pm: u16,
}

/// Grades 1..=MAX_GRADE; each grade above 1 adds the steps below. COUNCIL CHOICE placeholders.
pub const MAX_GRADE: u8 = 3;
pub const GRADE_THROUGHPUT_PM: u64 = 100; // +10% throughput per grade
pub const GRADE_UPKEEP_PM: u64 = 150; // +15% upkeep per grade
pub const GRADE_RELIABILITY_PM: u16 = 10; // one flow_graph ceiling step per grade

impl TransportTier {
    pub const ALL: [TransportTier; 4] = [TransportTier::Road, TransportTier::Railroad, TransportTier::Monorail, TransportTier::Maglev];

    /// COUNCIL CHOICE: each tier carries more per route and holds better, but costs more upkeep per ton.
    pub fn spec(self) -> TierSpec {
        let (capacity_pm, speed_pm, upkeep_pm, reliability_bonus_pm) = match self {
            TransportTier::Road => (1000, 1000, 1000, 0),
            TransportTier::Railroad => (2000, 1500, 3500, 10),
            TransportTier::Monorail => (1500, 2500, 5000, 20),
            TransportTier::Maglev => (1500, 4000, 9000, 30),
        };
        TierSpec { capacity_pm, speed_pm, upkeep_pm, reliability_bonus_pm }
    }
}

/// `x` scaled by a per-mille factor, saturating instead of overflowing (AMEND-20 Clerk N1 class).
fn scale(x: u64, pm: u64) -> u64 {
    x.saturating_mul(pm) / 1000
}

/// Adds a tiered route and returns its edge index. `grade` is clamped to 1..=MAX_GRADE.
/// Road at grade 1 is exactly `FlowGraph::edge`; every other tier and grade only rescales its figures.
pub fn tier_edge(g: &mut FlowGraph, from: usize, to: usize, base_cap_mt_s: u64, base_upkeep: u64, tier: TransportTier, grade: u8) -> usize {
    let (s, up) = (tier.spec(), u64::from(grade.clamp(1, MAX_GRADE) - 1));
    let cap = scale(scale(scale(base_cap_mt_s, s.capacity_pm), s.speed_pm), 1000 + up * GRADE_THROUGHPUT_PM);
    let upkeep = scale(scale(base_upkeep, s.upkeep_pm), 1000 + up * GRADE_UPKEEP_PM);
    let rel = (RELIABILITY_START_PM + s.reliability_bonus_pm + up as u16 * GRADE_RELIABILITY_PM).min(CEILING_MAX_PM);
    g.edge(from, to, cap, upkeep);
    let e = g.edges.len() - 1;
    (g.edges[e].reliability, g.edges[e].ceiling) = (rel, rel);
    e
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transport_tier_1_road_grade_1_is_a_plain_edge() {
        let mut g = FlowGraph::default();
        let (a, b) = (g.node(0, 10), g.node(0, 10));
        g.edge(a, b, 1000, 1000);
        let e = tier_edge(&mut g, a, b, 1000, 1000, TransportTier::Road, 1);
        assert_eq!((e, &g.edges[0]), (1, &g.edges[1]), "the base tier changes nothing");
    }

    #[test]
    fn transport_tier_1_higher_tiers_carry_more_cost_more_per_ton_and_hold_better() {
        let mut g = FlowGraph::default();
        let (a, b) = (g.node(0, 10), g.node(0, 10));
        for t in TransportTier::ALL { tier_edge(&mut g, a, b, 1000, 1000, t, 1); }
        for w in g.edges.windows(2) {
            assert!(w[1].cap_mt_s > w[0].cap_mt_s, "a higher tier carries more on one route");
            assert!(w[1].upkeep * w[0].cap_mt_s > w[0].upkeep * w[1].cap_mt_s, "and pays more upkeep per ton");
            assert!(w[1].ceiling > w[0].ceiling, "and starts more reliable");
        }
    }

    #[test]
    fn transport_tier_1_grades_raise_a_route_and_clamp() {
        let mut g = FlowGraph::default();
        let (a, b) = (g.node(0, 10), g.node(0, 10));
        for grade in [0, 1, 2, 3, 9] { tier_edge(&mut g, a, b, 1000, 1000, TransportTier::Railroad, grade); }
        let e = &g.edges;
        assert_eq!((&e[0], &e[3]), (&e[1], &e[4]), "grades clamp to 1..=MAX_GRADE");
        assert!(e[2].cap_mt_s > e[1].cap_mt_s && e[2].upkeep > e[1].upkeep && e[2].ceiling > e[1].ceiling, "a grade up carries, costs and holds more");
        for t in TransportTier::ALL { let i = tier_edge(&mut g, a, b, 1, 1, t, MAX_GRADE); assert!(g.edges[i].ceiling <= CEILING_MAX_PM, "never above 0.99"); }
    }

    #[test]
    fn transport_tier_1_a_maglev_corridor_moves_its_tiered_rate_and_pays_its_upkeep() {
        let mut g = FlowGraph::default();
        let (ex, depot) = (g.node(10_000, 1_000_000_000), g.node(0, 1_000_000_000));
        let e = tier_edge(&mut g, ex, depot, 1000, 2, TransportTier::Maglev, 1);
        assert_eq!((g.edges[e].cap_mt_s, g.edges[e].upkeep), (6000, 18), "1.5 x 4.0 throughput, 9 x upkeep");
        for _ in 0..4 { g.step(1000); }
        let before = g.nodes[depot].buffer_mt;
        g.step(1000);
        assert_eq!((g.nodes[depot].buffer_mt - before, g.upkeep_paid), (6000, 5 * 18), "the tier sets the corridor's rate and bill");
    }

    #[test]
    fn transport_tier_1_neglect_returns_a_tier_head_start_to_the_floor() {
        let mut g = FlowGraph::default();
        let (a, b) = (g.node(0, 10), g.node(0, 10));
        let e = tier_edge(&mut g, a, b, 1, 0, TransportTier::Maglev, MAX_GRADE);
        assert_eq!(g.edges[e].ceiling, RELIABILITY_START_PM + 30 + 2 * GRADE_RELIABILITY_PM);
        for _ in 0..10 { g.close_week(); }
        assert_eq!(g.edges[e].ceiling, RELIABILITY_START_PM, "a head start is not kept without care");
        for _ in 0..12 { g.service(e); g.close_week(); }
        assert_eq!(g.edges[e].ceiling, CEILING_MAX_PM, "care earns the same 0.99 cap on every tier");
    }
}
