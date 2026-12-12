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

    // TRANSPORT-TIER-EDGE-TESTS-1 (Lane B, tests only): exact tier table, per-grade figures, floor order,
    // saturation, the edge written and the wire names. Every number pinned is a COUNCIL CHOICE placeholder.

    use crate::flow_graph::FlowEdge;

    /// One tiered route on a fresh two-node graph.
    fn tt_one(cap: u64, upkeep: u64, tier: TransportTier, grade: u8) -> FlowEdge {
        let mut g = FlowGraph::default();
        let (a, b) = (g.node(0, 10), g.node(0, 10));
        let e = tier_edge(&mut g, a, b, cap, upkeep, tier, grade);
        g.edges[e].clone()
    }


    #[test]
    fn tt1_spec_table_and_tier_order_are_pinned() {
        let want = [(1000, 1000, 1000, 0), (2000, 1500, 3500, 10), (1500, 2500, 5000, 20), (1500, 4000, 9000, 30)];
        for (t, w) in TransportTier::ALL.into_iter().zip(want) {
            let s = t.spec();
            assert_eq!((s.capacity_pm, s.speed_pm, s.upkeep_pm, s.reliability_bonus_pm), w, "{t:?}");
        }
        assert_eq!(TransportTier::ALL, [TransportTier::Road, TransportTier::Railroad, TransportTier::Monorail, TransportTier::Maglev]);
        assert_eq!((MAX_GRADE, GRADE_THROUGHPUT_PM, GRADE_UPKEEP_PM, GRADE_RELIABILITY_PM), (3, 100, 150, 10));
        let s = TransportTier::Road.spec();
        assert_eq!(s, TierSpec { capacity_pm: 1000, speed_pm: 1000, upkeep_pm: 1000, reliability_bonus_pm: 0 }, "Road is x1 everywhere");
    }

    #[test]
    fn tt2_every_tier_and_grade_gives_its_exact_figures() {
        // (cap, upkeep, reliability) at grades 1, 2, 3 from base 1000 / 1000.
        let want = [
            [(1000, 1000, 900), (1100, 1150, 910), (1200, 1300, 920)],
            [(3000, 3500, 910), (3300, 4025, 920), (3600, 4550, 930)],
            [(3750, 5000, 920), (4125, 5750, 930), (4500, 6500, 940)],
            [(6000, 9000, 930), (6600, 10350, 940), (7200, 11700, 950)],
        ];
        for (t, rows) in TransportTier::ALL.into_iter().zip(want) {
            for (grade, w) in (1u8..=3).zip(rows) {
                let e = tt_one(1000, 1000, t, grade);
                assert_eq!((e.cap_mt_s, e.upkeep, e.reliability), w, "{t:?} grade {grade}");
                assert_eq!(e.ceiling, e.reliability, "{t:?} grade {grade}: starts at its own ceiling");
            }
            assert_eq!(tt_one(1000, 1000, t, 0), tt_one(1000, 1000, t, 1), "{t:?}: grade 0 reads as 1");
            assert_eq!(tt_one(1000, 1000, t, u8::MAX), tt_one(1000, 1000, t, MAX_GRADE), "{t:?}: grade 255 reads as 3");
        }
    }

    #[test]
    fn tt3_each_step_floors_in_order_capacity_then_speed_then_grade() {
        // (cap, upkeep) at grades 1, 2, 3 from base 1 / 1 and 7 / 3: each scale floors before the next.
        let one = [[(1, 1), (1, 1), (1, 1)], [(3, 3), (3, 3), (3, 3)], [(2, 5), (2, 5), (2, 6)], [(4, 9), (4, 10), (4, 11)]];
        let seven = [[(7, 3), (7, 3), (8, 3)], [(21, 10), (23, 11), (25, 13)], [(25, 15), (27, 17), (30, 19)], [(40, 27), (44, 31), (48, 35)]];
        for (i, t) in TransportTier::ALL.into_iter().enumerate() {
            for g in 0..3 {
                let (a, b) = (tt_one(1, 1, t, g as u8 + 1), tt_one(7, 3, t, g as u8 + 1));
                assert_eq!(((a.cap_mt_s, a.upkeep), (b.cap_mt_s, b.upkeep)), (one[i][g], seven[i][g]), "{t:?} grade {}", g + 1);
            }
        }
        assert_eq!(tt_one(1, 1, TransportTier::Monorail, 1).cap_mt_s, 2, "1 x 1.5 floors to 1 before x 2.5, not 3.75 -> 3");
        assert_eq!(tt_one(1, 1, TransportTier::Maglev, 1).cap_mt_s, 4, "capacity floors first: 1 -> 1 -> 4, not 4 -> 6");
        for t in TransportTier::ALL {
            for grade in 1..=MAX_GRADE {
                let e = tt_one(0, 0, t, grade);
                assert_eq!((e.cap_mt_s, e.upkeep), (0, 0), "{t:?} grade {grade}: nothing in, nothing out");
            }
        }
    }

    #[test]
    fn tt4_huge_bases_saturate_and_never_wrap_or_panic() {
        for base in [u64::MAX, u64::MAX / 2 + 1, 1u64 << 62] {
            for t in TransportTier::ALL {
                for grade in [0, 1, MAX_GRADE, u8::MAX] {
                    let e = tt_one(base, base, t, grade);
                    assert!(e.cap_mt_s >= u64::MAX / 1000 && e.upkeep >= u64::MAX / 1000, "{t:?} grade {grade} base {base}: saturates high, never wraps low");
                }
            }
        }
        let below = u64::MAX / 1_000_000_000;
        let e = tt_one(below, below, TransportTier::Road, 1);
        assert_eq!((e.cap_mt_s, e.upkeep), (below, below), "below the saturation knee Road grade 1 is the base exactly");
    }

    #[test]
    fn tt5_the_written_edge_is_new_last_and_otherwise_a_plain_edge() {
        let mut g = FlowGraph::default();
        let (a, b, c) = (g.node(0, 10), g.node(0, 10), g.node(0, 10));
        g.edge(a, b, 5, 5);
        g.edge(b, c, 5, 5);
        let before = g.edges.clone();
        let e = tier_edge(&mut g, c, a, 1000, 1000, TransportTier::Maglev, MAX_GRADE);
        assert_eq!((e, g.edges.len()), (2, 3), "returns the index of the edge it just added");
        assert_eq!(&g.edges[..2], &before[..], "earlier edges are untouched");
        let mut plain = FlowGraph::default();
        plain.edge(c, a, 7200, 11700);
        let want = FlowEdge { reliability: 950, ceiling: 950, ..plain.edges[0].clone() };
        assert_eq!(g.edges[e], want, "from/to kept, figures rescaled, both reliability and ceiling raised, the rest a plain edge");
        assert_eq!(g.nodes.len(), 3, "no node is added");
    }

    #[test]
    fn tt6_head_starts_stay_below_the_cap_and_serde_names_round_trip() {
        let mut top = 0;
        for t in TransportTier::ALL {
            for grade in 0..=u8::MAX {
                let e = tt_one(1, 1, t, grade);
                assert!(e.reliability >= RELIABILITY_START_PM && e.reliability <= CEILING_MAX_PM);
                top = top.max(e.reliability);
            }
        }
        assert_eq!(top, 950, "the best head start (Maglev grade 3) sits 40 below the 0.99 cap");
        for (t, name) in TransportTier::ALL.into_iter().zip(["Road", "Railroad", "Monorail", "Maglev"]) {
            let json = serde_json::to_string(&t).unwrap();
            assert_eq!(json, format!("\"{name}\""));
            assert_eq!(serde_json::from_str::<TransportTier>(&json).unwrap(), t);
        }
        assert!(serde_json::from_str::<TransportTier>("\"road\"").is_err(), "names are case-exact");
        assert!(serde_json::from_str::<TransportTier>("\"Hyperloop\"").is_err());
    }
}
