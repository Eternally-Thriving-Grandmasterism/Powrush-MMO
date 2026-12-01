//! ECON-INDICATORS-1 — measure the spectrum (docs/LAYERED_GAMES_AND_SERVER.md §10 card 2 :748-752; §4.4 :245-260).
//! Pure reads of what the model already records, as per-mille integers. `None` where the input can't say,
//! so nothing to measure never reads as healthy. Rounding never flatters: a higher-is-better read is floored,
//! a lower-is-better read is rounded up. No regime label, valence or thriving score: their inputs (the needs
//! basket §5, ledger transaction kinds) do not exist yet. No client, no clock. Online grey.

use std::collections::{BTreeMap, BTreeSet};
use crate::climate_node::Allocation;
use crate::flow_graph::FlowGraph;
use crate::infra_place::Placements;
use crate::shard_climate::ShardClimate;
use crate::vertical_factory::FactoryNodeKind;
use crate::week_audit::WeekAudit;

/// §4.4 :255 "top-3 guild share of route throughput".
pub const CORRIDOR_TOP_N: usize = 3;

/// Restore ratio U_w / max(T_w, 1) (§4.4 :250), per-mille, floored. An idle week reads 0.
pub fn restore_ratio_pm(audit: &WeekAudit) -> u64 {
    u64::from(audit.restored_count) * 1000 / u64::from(audit.tons_moved.max(1))
}

/// Climate health: mean harmony minus mean stress across hexes (§4.4 :249), per-mille in -1000..=1000, floored.
/// Each hex counts once (its first record), so repeating a green hex can't lift the mean. A non-finite reading
/// counts as no harmony and full stress. `None` with no hexes.
pub fn climate_health_pm(hexes: &[ShardClimate]) -> Option<i32> {
    let read = |x: f32, bad: f64| if x.is_finite() { f64::from(x.clamp(0.0, 1.0)) } else { bad };
    let mut seen = BTreeSet::new();
    let (mut sum, mut n) = (0f64, 0u32);
    for h in hexes.iter().filter(|h| seen.insert(h.hex_id.as_str())) {
        sum += read(h.harmony, 0.0) - read(h.stress, 1.0);
        n += 1;
    }
    (n > 0).then(|| (sum * 1000.0 / f64::from(n)).floor() as i32)
}

/// Flow share: Flow over everything allocated (§4.4 :252; `Allocation` counts, card :750), per-mille, floored.
/// `None` before anything is allocated. `reserve` is the held count: once `spend_reserve` (climate_node.rs:197) has a caller, this needs a cumulative one.
pub fn flow_share_pm(a: &Allocation) -> Option<u64> {
    let all = u64::from(a.flow) + u64::from(a.reserve);
    (all > 0).then(|| u64::from(a.flow) * 1000 / all)
}

/// Holdings Gini over every House's holdings in Reserve-equivalent (§4.4 :254), per-mille, rounded up.
/// Pass every active House, including those holding nothing. `None` with no Houses or nothing held.
/// Sorted form: G = (2·Σ i·x_i - (n + 1)·Σ x) / (n·Σ x), i from 1. Each i·x_i < 2^64·2^64 fits u128;
/// the sums and products saturate, and the read never passes 1000.
pub fn holdings_gini_pm(holdings: &[u64]) -> Option<u64> {
    let mut x = holdings.to_vec();
    x.sort_unstable();
    let n = x.len() as u128;
    let total = x.iter().fold(0u128, |t, &v| t.saturating_add(u128::from(v)));
    let ranked = x.iter().zip(1u128..).fold(0u128, |t, (&v, i)| t.saturating_add(i * u128::from(v)));
    let num = ranked.saturating_mul(2).saturating_sub((n + 1).saturating_mul(total));
    (total > 0).then(|| num.saturating_mul(1000).div_ceil(n.saturating_mul(total)).min(1000) as u64)
}

/// Corridor concentration (§4.4 :255): the top `CORRIDOR_TOP_N` owners' share of placed route capacity,
/// per-mille, rounded up. COUNCIL CHOICE: capacity stands in for throughput, which the graph does not keep
/// per route. Resting and ruined routes hold 0 capacity (`infra_place` hold), so they drop out. A site whose
/// route index is not in `g` is skipped, never a panic. `None` with no route capacity.
pub fn corridor_share_pm(p: &Placements, g: &FlowGraph) -> Option<u64> {
    let mut by_owner = BTreeMap::<u64, u128>::new();
    for s in p.sites.iter().filter(|s| s.kind == FactoryNodeKind::Hauler) {
        if let Some(e) = g.edges.get(s.at) { *by_owner.entry(s.owner).or_default() += u128::from(e.cap_mt_s); }
    }
    let mut caps: Vec<u128> = by_owner.into_values().collect();
    caps.sort_unstable_by(|a, b| b.cmp(a));
    let (total, top) = (caps.iter().sum::<u128>(), caps.iter().take(CORRIDOR_TOP_N).sum::<u128>());
    (total > 0).then(|| top.saturating_mul(1000).div_ceil(total).min(1000) as u64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transport_tier::TransportTier;

    fn hex(id: &str, harmony: f32, stress: f32) -> ShardClimate {
        ShardClimate { hex_id: id.into(), harmony, stress, ..ShardClimate::default() }
    }

    fn audit(tons: u32, restored: u32) -> WeekAudit {
        WeekAudit { tons_moved: tons, restored_count: restored, ..WeekAudit::default() }
    }

    /// Each `(owner, base)` places one Road route of corridor base `base` between two fresh nodes.
    fn add_routes(g: &mut FlowGraph, p: &mut Placements, owners: &[(u64, u64)]) {
        for &(owner, base) in owners {
            let (a, b, mut reserve) = (g.node(0, 10), g.node(0, 10), u64::MAX);
            p.place_route(g, owner, None, &mut reserve, a, b, base, 0, TransportTier::Road, 1).unwrap();
        }
    }

    fn routes(owners: &[(u64, u64)]) -> (FlowGraph, Placements) {
        let (mut g, mut p) = (FlowGraph::default(), Placements::default());
        add_routes(&mut g, &mut p, owners);
        (g, p)
    }

    #[test]
    fn econ_indicators_1_nothing_to_measure_never_reads_healthy() {
        assert_eq!(restore_ratio_pm(&WeekAudit::default()), 0, "an idle week restores nothing");
        assert_eq!(climate_health_pm(&[]), None);
        assert_eq!(flow_share_pm(&Allocation::default()), None);
        assert_eq!((holdings_gini_pm(&[]), holdings_gini_pm(&[0, 0])), (None, None), "no holdings is not equality");
        assert_eq!(corridor_share_pm(&Placements::default(), &FlowGraph::default()), None);
    }

    #[test]
    fn econ_indicators_1_rounding_never_flatters() {
        assert_eq!(restore_ratio_pm(&audit(2000, 1999)), 999, "just under 1.0 does not round up to it");
        assert_eq!(climate_health_pm(&[hex("a", 0.75, 0.25), hex("b", 0.5, 0.5), hex("c", 0.5, 0.5)]), Some(166));
        assert_eq!(flow_share_pm(&Allocation { flow: 2, reserve: 1 }), Some(666));
        assert_eq!(holdings_gini_pm(&[0, 0, 1]), Some(667), "inequality rounds up");
        let (g, p) = routes(&[(1, 2000), (2, 1000), (3, 1000), (4, 1000), (5, 1000)]);
        assert_eq!(corridor_share_pm(&p, &g), Some(667), "concentration rounds up");
    }

    #[test]
    fn econ_indicators_1_padding_the_input_never_flatters() {
        let (green, grey) = (hex("a", 1.0, 0.0), hex("b", 0.0, 1.0));
        assert_eq!(climate_health_pm(&[green.clone(), grey.clone(), green.clone(), green]), climate_health_pm(&[hex("a", 1.0, 0.0), grey]), "a hex counts once");
        assert!(holdings_gini_pm(&[0, 5, 10]) > holdings_gini_pm(&[5, 10]), "leaving out a House that holds nothing would flatter");
        let (mut g, p) = routes(&[(1, 1000), (2, 1000), (3, 1000), (4, 1000)]);
        let before = corridor_share_pm(&p, &g);
        g.edges[0].cap_mt_s += 1000;
        assert!(corridor_share_pm(&p, &g) > before, "the biggest owner growing never reads as less concentrated");
        g.edges.truncate(2);
        assert_eq!(corridor_share_pm(&p, &g), Some(1000), "a stale route index is skipped, not a panic");
    }

    #[test]
    fn econ_indicators_1_corridor_share_reads_placed_route_capacity_by_owner() {
        let (mut g, mut p, mut reserve) = (FlowGraph::default(), Placements::default(), u64::MAX);
        p.place_node(&mut g, 9, None, &mut reserve, 0, 10).unwrap();
        add_routes(&mut g, &mut p, &[(1, 1000), (2, 1000), (3, 1000), (4, 1000)]);
        assert_eq!(corridor_share_pm(&p, &g), Some(750), "four equal owners: the top three hold three quarters; a depot is no corridor");
        p.close_week(&mut g, 4, &mut 0);
        assert_eq!(corridor_share_pm(&p, &g), Some(1000), "a resting owner's route drops out");
        let (a, b) = (g.node(0, 10), g.node(0, 10));
        p.place_route(&mut g, 5, None, &mut reserve, a, b, 1000, 0, TransportTier::Maglev, 1).unwrap();
        assert_eq!(corridor_share_pm(&p, &g), Some(889), "a maglev owner counts its tiered capacity: 8000 of 9000");
        add_routes(&mut g, &mut p, &[(1, 1000)]);
        assert_eq!(corridor_share_pm(&p, &g), Some(900), "an owner's routes add up: 6000 + 2000 + 1000 of 10000");
    }

    #[test]
    fn econ_indicators_1_reads_follow_the_cited_formulas() {
        assert_eq!((holdings_gini_pm(&[7, 7, 7]), holdings_gini_pm(&[100, 0, 0, 0])), (Some(0), Some(750)), "equal reads 0; one of four holding all reads (n-1)/n");
        assert_eq!(holdings_gini_pm(&[u64::MAX, 0, u64::MAX, 1]), Some(500), "u64 extremes, exact: (4M-1)/(8M+4) rounded up");
        assert_eq!(restore_ratio_pm(&audit(0, 3)), 3000, "restoring without taking is U / max(T, 1)");
        assert_eq!(climate_health_pm(&[hex("a", f32::NAN, f32::INFINITY), hex("b", f32::INFINITY, f32::NAN), hex("c", 2.0, -1.0)]), Some(-334), "bad reads are grey both ways; out-of-range clamps; a negative mean floors");
    }
}
