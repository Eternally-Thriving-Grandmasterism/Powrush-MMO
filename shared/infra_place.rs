//! INFRA-PLACE-1 — ARK-style placement on the flow graph (t2595u "make the infrastructure buildable").
//! docs/LAYERED_GAMES_AND_SERVER.md §3a :120 (upkeep in Reserve, decays to Resting, never deleted) and §3g :200
//! (a ruin keeps salvage, target 50% of its build cost, and Mend rebuilds it); homestead core, COMBAT_AND_PVP.md:86.
//! Pure rules: the caller holds the Reserve and says whose core covers a spot. No build UI or grid
//! (GDD_IMMERSION_REVISION.md:101), no client, no wall clock. Online grey. Every number is a COUNCIL CHOICE.

use serde::{Deserialize, Serialize};
use crate::flow_graph::FlowGraph;
use crate::transport_tier::{tier_edge, TransportTier, GRADE_UPKEEP_PM, MAX_GRADE};
use crate::vertical_factory::FactoryNodeKind;

pub const EXTRACTOR_COST: u64 = 300; // COUNCIL CHOICE: Reserve per 1000 mt/s of rate, before the size premium
pub const DEPOT_COST: u64 = 200; // COUNCIL CHOICE: Reserve per 1000 t of buffer room, before the size premium
pub const ROUTE_COST: u64 = 100; // COUNCIL CHOICE: Reserve per 1000 mt/s of base capacity, Road grade 1
pub const RATE_KNEE_MT_S: u64 = 10_000; // COUNCIL CHOICE: a piece this size pays double per unit
pub const CAP_KNEE_MT: u64 = 10_000_000; // COUNCIL CHOICE
pub const UPKEEP_PM: u64 = 100; // COUNCIL CHOICE: one week's upkeep, per-mille of the build cost
pub const SALVAGE_PM: u64 = 500; // §3g :200 "target 50% of its build cost"

/// Live runs; Resting (unpaid) and Ruin (harmed) make, take in and carry nothing, and keep their stock.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SiteLife {
    Live,
    Resting,
    Ruin,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Site {
    pub owner: u64,
    pub kind: FactoryNodeKind,
    /// Node index (Extractor, Depot) or edge index (Hauler) in the flow graph.
    pub at: usize,
    /// What it cost to place; upkeep and salvage follow from it.
    pub cost: u64,
    /// While held: the rate (Extractor), buffer room (Depot) or capacity (Hauler) that waits at zero.
    pub kept: u64,
    /// While held: whether the route was already broken, so waking it never mends a breakdown for free.
    pub was_broken: bool,
    pub life: SiteLife,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaceError {
    InsideAnotherCore,
    ReserveTooThin,
}

/// `size × per / unit`, times `(knee + size) / knee`: the bigger the piece, the more each unit of it costs.
fn sized(size: u64, per: u64, unit: u64, knee: u64) -> u64 {
    let c = u128::from(size).saturating_mul(u128::from(per)).saturating_mul(u128::from(knee) + u128::from(size)).div_ceil(u128::from(unit) * u128::from(knee));
    c.min(u128::from(u64::MAX)) as u64
}

/// An extractor pays for its rate and its buffer; a depot (`rate_mt_s == 0`) for its buffer only.
pub fn node_cost(rate_mt_s: u64, cap_mt: u64) -> u64 {
    sized(rate_mt_s, EXTRACTOR_COST, 1000, RATE_KNEE_MT_S).saturating_add(sized(cap_mt, DEPOT_COST, 1_000_000, CAP_KNEE_MT))
}

/// A route is priced like its tier's upkeep (`transport_tier`): per ton carried it rises up tiers and grades,
/// so rail is earned and a day-one maglev is the dearest route per ton there is.
pub fn route_cost(base_cap_mt_s: u64, tier: TransportTier, grade: u8) -> u64 {
    let up = u128::from(grade.clamp(1, MAX_GRADE) - 1);
    let c = (u128::from(base_cap_mt_s) * u128::from(ROUTE_COST) * u128::from(tier.spec().upkeep_pm) * (1000 + up * u128::from(GRADE_UPKEEP_PM))).div_ceil(1_000_000_000);
    c.min(u128::from(u64::MAX)) as u64
}

pub fn weekly_upkeep(cost: u64) -> u64 {
    cost / 1000 * UPKEEP_PM + (cost % 1000 * UPKEEP_PM).div_ceil(1000)
}

pub fn salvage(cost: u64) -> u64 {
    cost / 1000 * SALVAGE_PM + cost % 1000 * SALVAGE_PM / 1000
}

/// Every piece a House placed, in placement order.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Placements {
    pub sites: Vec<Site>,
}

/// Moves a piece between Live and held. Holding zeroes its one figure (stock stays) and marks a route broken,
/// so it leaves the RELIABILITY-1c share pool; going Live puts both back. Live to Live touches nothing.
fn hold(g: &mut FlowGraph, s: &mut Site, life: SiteLife) {
    let slot = match s.kind {
        FactoryNodeKind::Extractor => &mut g.nodes[s.at].rate_mt_s,
        FactoryNodeKind::Depot => &mut g.nodes[s.at].cap_mt,
        FactoryNodeKind::Hauler => &mut g.edges[s.at].cap_mt_s,
    };
    match (s.life == SiteLife::Live, life == SiteLife::Live) {
        (true, false) => s.kept = std::mem::replace(slot, 0),
        (false, true) => *slot = std::mem::take(&mut s.kept),
        _ => {}
    }
    if s.kind == FactoryNodeKind::Hauler && (s.life == SiteLife::Live) != (life == SiteLife::Live) {
        let e = &mut g.edges[s.at];
        if life == SiteLife::Live { e.broken = std::mem::take(&mut s.was_broken) && e.broken; } else { (s.was_broken, e.broken) = (e.broken, true); }
    }
    s.life = life;
}

impl Placements {
    /// Refuses another House's core, then charges `cost`. A refusal changes nothing.
    fn pay(cost: u64, owner: u64, core_owner: Option<u64>, reserve: &mut u64) -> Result<(), PlaceError> {
        if core_owner.is_some_and(|c| c != owner) { return Err(PlaceError::InsideAnotherCore); }
        *reserve = reserve.checked_sub(cost).ok_or(PlaceError::ReserveTooThin)?;
        Ok(())
    }

    /// Places an extractor (`rate_mt_s > 0`) or a depot where the player stands; returns its site index.
    /// `core_owner` is the House whose homestead core covers the spot, if any.
    pub fn place_node(&mut self, g: &mut FlowGraph, owner: u64, core_owner: Option<u64>, reserve: &mut u64, rate_mt_s: u64, cap_mt: u64) -> Result<usize, PlaceError> {
        let (kind, cost) = (if rate_mt_s > 0 { FactoryNodeKind::Extractor } else { FactoryNodeKind::Depot }, node_cost(rate_mt_s, cap_mt));
        Self::pay(cost, owner, core_owner, reserve)?;
        let at = g.node(rate_mt_s, cap_mt);
        self.sites.push(Site { owner, kind, at, cost, kept: 0, was_broken: false, life: SiteLife::Live });
        Ok(self.sites.len() - 1)
    }

    /// Places a tiered route on a corridor; `base_cap_mt_s` is the corridor's, set by the world (§3c), not bought. Returns its site index.
    pub fn place_route(&mut self, g: &mut FlowGraph, owner: u64, core_owner: Option<u64>, reserve: &mut u64, from: usize, to: usize, base_cap_mt_s: u64, base_upkeep: u64, tier: TransportTier, grade: u8) -> Result<usize, PlaceError> {
        let cost = route_cost(base_cap_mt_s, tier, grade);
        Self::pay(cost, owner, core_owner, reserve)?;
        let at = tier_edge(g, from, to, base_cap_mt_s, base_upkeep, tier, grade);
        self.sites.push(Site { owner, kind: FactoryNodeKind::Hauler, at, cost, kept: 0, was_broken: false, life: SiteLife::Live });
        Ok(self.sites.len() - 1)
    }

    /// One week's bill for `owner`, in site order (§3a :120): each Live or Resting piece is paid from `reserve`
    /// and runs, or goes Resting when the Reserve can't cover it. Ruins cost nothing. Returns the Reserve spent.
    pub fn close_week(&mut self, g: &mut FlowGraph, owner: u64, reserve: &mut u64) -> u64 {
        let mut spent = 0;
        for s in self.sites.iter_mut().filter(|s| s.owner == owner && s.life != SiteLife::Ruin) {
            let bill = weekly_upkeep(s.cost);
            let life = if *reserve >= bill { *reserve -= bill; spent += bill; SiteLife::Live } else { SiteLife::Resting };
            hold(g, s, life);
        }
        spent
    }

    /// Harm (§3g): the piece falls to a ruin that keeps its salvage; nothing is removed and no Reserve moves.
    /// `protected` (Sanctuary, homestead cores, new players, ceasefires; HARM-MODE-1's call) refuses it.
    pub fn ruin(&mut self, g: &mut FlowGraph, site: usize, protected: bool) -> bool {
        let s = &mut self.sites[site];
        if protected || s.life == SiteLife::Ruin { return false; }
        hold(g, s, SiteLife::Ruin);
        true
    }

    /// Mend rebuilds a ruin for its build cost less the salvage it kept (§3g :200); anyone may pay.
    pub fn rebuild(&mut self, g: &mut FlowGraph, site: usize, reserve: &mut u64) -> Result<(), PlaceError> {
        let s = &mut self.sites[site];
        if s.life != SiteLife::Ruin { return Ok(()); }
        *reserve = reserve.checked_sub(s.cost - salvage(s.cost)).ok_or(PlaceError::ReserveTooThin)?;
        hold(g, s, SiteLife::Live);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A House's extractor → depot chain on a Road route, placed from a Reserve of `reserve`.
    /// Fixture costs: extractor 330 + 220 = 550, depot 220, route 100; weekly upkeep 55 + 22 + 10 = 87.
    fn chain(reserve: u64) -> (FlowGraph, Placements, u64, [usize; 3]) {
        let (mut g, mut y, mut r) = (FlowGraph::default(), Placements::default(), reserve);
        let ex = y.place_node(&mut g, 1, None, &mut r, 1000, 1_000_000).unwrap();
        let depot = y.place_node(&mut g, 1, Some(1), &mut r, 0, 1_000_000).unwrap();
        let route = y.place_route(&mut g, 1, None, &mut r, y.sites[ex].at, y.sites[depot].at, 1000, 0, TransportTier::Road, 1).unwrap();
        (g, y, r, [ex, depot, route])
    }

    /// True when some piece gives at least as much output for at most the Reserve per unit, one of them strictly.
    fn any_dominates(v: &[(u64, u64)]) -> bool {
        v.iter().any(|&(oa, ca)| v.iter().any(|&(ob, cb)| {
            let (pa, pb) = (u128::from(ca) * u128::from(ob), u128::from(cb) * u128::from(oa)); // per-unit cost, cross-multiplied
            oa >= ob && pa <= pb && (oa > ob || pa < pb)
        }))
    }

    #[test]
    fn infra_place_1_placing_costs_reserve_and_a_refusal_changes_nothing() {
        let (g, y, r, _) = chain(1000);
        assert_eq!(r, 1000 - 550 - 220 - 100, "each piece pays its build cost; your own core is fine");
        let (mut g2, mut y2, mut r2) = (g.clone(), y.clone(), r);
        assert_eq!(y2.place_node(&mut g2, 1, Some(2), &mut r2, 1000, 10), Err(PlaceError::InsideAnotherCore));
        let mut thin = 219;
        assert_eq!(y2.place_node(&mut g2, 1, None, &mut thin, 0, 1_000_000), Err(PlaceError::ReserveTooThin));
        assert_eq!((g2, y2, r2, thin), (g, y, r, 219), "a refused placement touches nothing");
    }

    #[test]
    fn infra_place_1_unpaid_pieces_rest_keep_their_stock_and_wake_when_paid() {
        let (mut g, mut y, _, [ex, depot, _]) = chain(870);
        for _ in 0..3 { g.step(1000); }
        let held = g.nodes[y.sites[depot].at].buffer_mt;
        assert_eq!(y.close_week(&mut g, 1, &mut 0), 0, "nothing to pay with");
        assert!(y.sites.iter().all(|s| s.life == SiteLife::Resting), "unpaid: every piece rests");
        for _ in 0..3 { g.step(1000); }
        assert_eq!((g.nodes[y.sites[depot].at].buffer_mt, g.nodes[y.sites[ex].at].rate_mt_s), (held, 0), "resting: nothing made or carried, stock kept");
        let mut r = 1000;
        assert_eq!(y.close_week(&mut g, 1, &mut r), 87, "one week of upkeep for all three");
        g.step(1000);
        assert!(g.nodes[y.sites[depot].at].buffer_mt > held && y.sites.iter().all(|s| s.life == SiteLife::Live), "paid: it runs again");
    }

    #[test]
    fn infra_place_1_a_resting_route_leaves_the_share_pool() {
        let (mut g, mut y, mut r, [ex, _, _]) = chain(1500);
        let spare = y.place_node(&mut g, 2, None, &mut r, 0, 1_000_000).unwrap();
        y.place_route(&mut g, 2, None, &mut r, y.sites[ex].at, y.sites[spare].at, 1000, 0, TransportTier::Road, 1).unwrap();
        y.close_week(&mut g, 2, &mut 0);
        for _ in 0..4 { g.step(1000); }
        let depot = y.sites[1].at;
        let before = g.nodes[depot].buffer_mt;
        g.step(1000);
        assert_eq!(g.nodes[depot].buffer_mt - before, 1000, "the live route carries its full rate, not a split share");
    }

    #[test]
    fn infra_place_1_a_ruin_keeps_salvage_and_never_pays_out() {
        let (mut g, mut y, mut r, [ex, _, route]) = chain(1000);
        assert!(!y.ruin(&mut g, ex, true), "protected ground refuses harm");
        assert!(y.ruin(&mut g, route, false) && !y.ruin(&mut g, route, false), "a ruin falls once");
        assert_eq!((y.sites.len(), g.edges[y.sites[route].at].cap_mt_s, r), (3, 0, 130), "nothing removed, no Reserve moves");
        assert_eq!(y.close_week(&mut g, 1, &mut r), 77, "a ruin costs no upkeep");
        y.rebuild(&mut g, route, &mut r).unwrap();
        assert_eq!((r, g.edges[y.sites[route].at].cap_mt_s, y.sites[route].life), (53 - 50, 1000, SiteLife::Live), "rebuilt for the half it did not keep");
        assert!(y.ruin(&mut g, route, false) && r == 3, "a second fall still pays nothing out");
    }

    #[test]
    fn infra_place_1_paying_or_waking_never_mends_a_breakdown() {
        let (mut g, mut y, _, [_, _, route]) = chain(870);
        g.edges[y.sites[route].at].broken = true;
        let mut r = 1000;
        y.close_week(&mut g, 1, &mut r);
        assert!(g.edges[y.sites[route].at].broken, "upkeep is not a service");
        y.close_week(&mut g, 1, &mut 0);
        y.close_week(&mut g, 1, &mut r);
        assert!(g.edges[y.sites[route].at].broken && y.sites[route].life == SiteLife::Live, "a rest and a wake keep the break");
        y.close_week(&mut g, 1, &mut 0); g.service(y.sites[route].at); y.close_week(&mut g, 1, &mut r); assert!(!g.edges[y.sites[route].at].broken, "a service while resting holds");
    }

    #[test]
    fn infra_place_1_skipping_upkeep_saves_reserve_but_never_out_hauls_paying() {
        let run = |pay: bool| {
            let (mut g, mut y, _, [_, depot, _]) = chain(870);
            let mut r = if pay { 1000 } else { 0 };
            let mut spent = 0;
            for _ in 0..4 { spent += y.close_week(&mut g, 1, &mut r); for _ in 0..3 { g.step(1000); } }
            (g.nodes[y.sites[depot].at].buffer_mt, spent)
        };
        let ((paid_mt, paid_cost), (idle_mt, idle_cost)) = (run(true), run(false));
        assert!(paid_mt > idle_mt && paid_cost > idle_cost, "a trade, not a free lunch: tons cost upkeep");
    }

    #[test]
    fn infra_place_1_no_bigger_piece_gives_more_for_less_reserve_per_unit() {
        let mut g = FlowGraph::default();
        let (a, b) = (g.node(0, 10), g.node(0, 10));
        let mut routes = Vec::new();
        for t in TransportTier::ALL {
            for grade in 1..=MAX_GRADE {
                let e = tier_edge(&mut g, a, b, 1000, 0, t, grade);
                routes.push((g.edges[e].cap_mt_s, route_cost(1000, t, grade)));
            }
        }
        assert!(!any_dominates(&routes), "rail is earned: each tier and grade up costs more per ton carried");
        let dearest = routes.iter().map(|&(o, c)| (u128::from(c) * 1_000_000 / u128::from(o), o)).max().unwrap();
        assert_eq!(dearest.1, routes[routes.len() - 1].0, "a Maglev grade 3 is the dearest route per ton");
        let rates: Vec<_> = [250, 500, 1000, 2000, 5000, 10_000, 50_000].iter().map(|&x| (x, node_cost(x, 0))).collect();
        let caps: Vec<_> = [100_000, 1_000_000, 10_000_000, 100_000_000, 1_000_000_000].iter().map(|&x| (x, node_cost(0, x))).collect();
        assert!(!any_dominates(&rates) && !any_dominates(&caps), "a bigger extractor or depot costs more per unit");
    }

    /// Reference `ceil(cost × pm / 1000)` / `floor(…)` in u128, independent of the split arithmetic.
    fn ip_pm(cost: u64, pm: u64, ceil: bool) -> u64 {
        let n = u128::from(cost) * u128::from(pm);
        (if ceil { n.div_ceil(1000) } else { n / 1000 }) as u64
    }

    fn ip_lives(y: &Placements) -> Vec<SiteLife> {
        y.sites.iter().map(|s| s.life).collect()
    }

    /// ip1: weekly upkeep is exactly ceil(cost × 10%) and salvage exactly
    /// floor(cost × 50%) for every cost, including u64::MAX (no overflow); any
    /// non-zero piece owes at least 1 a week; the rebuild charge (cost − salvage)
    /// is never below the salvage, so a ruin never rebuilds for less than half.
    #[test]
    fn ip1_upkeep_and_salvage_rounding_match_reference() {
        let mut costs: Vec<u64> = (0..=2100).collect();
        costs.extend([9_999, 10_001, 123_456_789, u64::MAX / 1000, u64::MAX - 1, u64::MAX]);
        for c in costs {
            assert_eq!(weekly_upkeep(c), ip_pm(c, UPKEEP_PM, true), "upkeep {c}");
            assert_eq!(salvage(c), ip_pm(c, SALVAGE_PM, false), "salvage {c}");
            assert!(salvage(c) <= c - salvage(c), "rebuild charge below salvage at {c}");
            assert_eq!(weekly_upkeep(c) == 0, c == 0, "upkeep zero only when free: {c}");
        }
        assert_eq!([weekly_upkeep(1), weekly_upkeep(10), weekly_upkeep(11), weekly_upkeep(1001)], [1, 1, 2, 101]);
        assert_eq!([salvage(1), salvage(3), salvage(1001)], [0, 1, 500]);
    }

    /// ip2: node and route prices at the edges. Zero is free, any non-zero size
    /// costs at least 1 (ceil), the documented fixture numbers hold, huge sizes
    /// saturate at u64::MAX instead of wrapping, and the route grade clamps into
    /// 1..=MAX_GRADE.
    #[test]
    fn ip2_node_and_route_cost_edges() {
        assert_eq!(node_cost(0, 0), 0);
        assert_eq!((node_cost(1, 0), node_cost(0, 1)), (1, 1), "no non-zero piece is free");
        assert_eq!((node_cost(1000, 0), node_cost(0, 1_000_000), node_cost(1000, 1_000_000)), (330, 220, 550));
        assert_eq!((node_cost(RATE_KNEE_MT_S, 0), node_cost(0, CAP_KNEE_MT)), (6000, 4000), "a knee-sized piece pays double per unit");
        assert_eq!(node_cost(u64::MAX, 0), u64::MAX);
        assert_eq!(node_cost(u64::MAX, u64::MAX), u64::MAX, "the sum saturates too");
        assert_eq!(node_cost(1000, 1_000_000), node_cost(1000, 0) + node_cost(0, 1_000_000), "rate and buffer add");

        assert_eq!((route_cost(0, TransportTier::Road, 1), route_cost(1, TransportTier::Road, 1)), (0, 1));
        let road: Vec<u64> = [0u8, 1, 2, 3, 4, u8::MAX].iter().map(|&g| route_cost(1000, TransportTier::Road, g)).collect();
        assert_eq!(road, [100, 100, 115, 130, 130, 130], "grade clamps into 1..=3");
        assert_eq!(route_cost(u64::MAX, TransportTier::Maglev, MAX_GRADE), u64::MAX, "saturates");
        assert_eq!(route_cost(u64::MAX, TransportTier::Road, 1), u64::MAX / 10 + 1, "a tenth, rounded up");
    }

    /// ip3: `pay` order. Another House's core is refused before the Reserve is
    /// looked at (even at 0); your own core or none is fine; a Reserve exactly
    /// equal to the cost is enough and leaves 0; one short is refused. Every
    /// refusal leaves graph, sites and Reserve untouched, for nodes and routes.
    #[test]
    fn ip3_place_refusal_order_and_exact_reserve() {
        let (mut g, mut y) = (FlowGraph::default(), Placements::default());
        let mut zero = 0;
        assert_eq!(y.place_node(&mut g, 1, Some(2), &mut zero, 1000, 0), Err(PlaceError::InsideAnotherCore));
        assert_eq!(y.place_node(&mut g, 1, Some(1), &mut zero, 1000, 0), Err(PlaceError::ReserveTooThin));
        let mut short = node_cost(1000, 0) - 1;
        assert_eq!(y.place_node(&mut g, 1, None, &mut short, 1000, 0), Err(PlaceError::ReserveTooThin));
        assert_eq!((g.nodes.len(), y.sites.len(), zero, short), (0, 0, 0, 329));
        let mut exact = node_cost(1000, 0);
        assert_eq!(y.place_node(&mut g, 1, Some(1), &mut exact, 1000, 0), Ok(0));
        assert_eq!(exact, 0);

        let mut r = 1000;
        let depot = y.place_node(&mut g, 1, None, &mut r, 0, 1_000_000).unwrap();
        let before = (g.clone(), y.clone());
        let mut thin = route_cost(1000, TransportTier::Road, 1) - 1;
        assert_eq!(y.place_route(&mut g, 1, None, &mut thin, 0, 1, 1000, 0, TransportTier::Road, 1), Err(PlaceError::ReserveTooThin));
        let mut rich = u64::MAX;
        assert_eq!(y.place_route(&mut g, 1, Some(9), &mut rich, 0, 1, 1000, 0, TransportTier::Road, 1), Err(PlaceError::InsideAnotherCore));
        assert_eq!((g.clone(), y.clone(), thin, rich), (before.0, before.1, 99, u64::MAX));
        assert_eq!(depot, 1);
    }

    /// ip4: what a placement records. rate > 0 is an Extractor, rate 0 a Depot
    /// (whatever the buffer); site indices count up in order; `at` is the new
    /// graph node or edge; the site starts Live, owns its cost, keeps nothing and
    /// is not broken; the graph gets exactly the asked figures.
    #[test]
    fn ip4_placement_records_kind_index_cost_and_graph() {
        let (mut g, mut y, mut r) = (FlowGraph::default(), Placements::default(), 100_000);
        let a = y.place_node(&mut g, 7, None, &mut r, 1, 0).unwrap();
        let b = y.place_node(&mut g, 7, None, &mut r, 0, 0).unwrap();
        let c = y.place_node(&mut g, 8, None, &mut r, 5000, 2_000_000).unwrap();
        let e = y.place_route(&mut g, 8, None, &mut r, 0, 2, 1000, 0, TransportTier::Road, 2).unwrap();
        assert_eq!((a, b, c, e), (0, 1, 2, 3));
        let kinds: Vec<FactoryNodeKind> = y.sites.iter().map(|s| s.kind).collect();
        assert_eq!(kinds, [FactoryNodeKind::Extractor, FactoryNodeKind::Depot, FactoryNodeKind::Extractor, FactoryNodeKind::Hauler]);
        assert_eq!(y.sites.iter().map(|s| (s.owner, s.at)).collect::<Vec<_>>(), [(7, 0), (7, 1), (8, 2), (8, 0)]);
        assert!(y.sites.iter().all(|s| s.life == SiteLife::Live && s.kept == 0 && !s.was_broken));
        assert_eq!(y.sites[2].cost, node_cost(5000, 2_000_000));
        assert_eq!(y.sites[3].cost, route_cost(1000, TransportTier::Road, 2));
        assert_eq!((g.nodes[2].rate_mt_s, g.nodes[2].cap_mt), (5000, 2_000_000));
        assert_eq!((g.edges[0].from, g.edges[0].to), (0, 2));
        let spent: u64 = y.sites.iter().map(|s| s.cost).sum();
        assert_eq!(r, 100_000 - spent);
    }

    /// ip5: `close_week` bills only that owner, skips ruins, and goes site by
    /// site: a piece the Reserve can't cover rests, but a cheaper piece after it
    /// is still paid if it fits. The return value is exactly what left the
    /// Reserve.
    #[test]
    fn ip5_close_week_owner_ruin_and_order() {
        let (mut g, mut y, _, [ex, _, _]) = chain(870);
        let mut r2 = 10_000;
        let other = y.place_node(&mut g, 2, None, &mut r2, 0, 1_000_000).unwrap();
        let mut r = 30; // bills 55, 22, 10
        assert_eq!(y.close_week(&mut g, 1, &mut r), 22);
        assert_eq!(r, 8);
        assert_eq!(ip_lives(&y), [SiteLife::Resting, SiteLife::Live, SiteLife::Resting, SiteLife::Live], "the other House is untouched");
        assert_eq!(y.sites[other].owner, 2);
        let mut just = 55 + 22; // exactly the extractor and depot bills; the route (10) can't fit
        assert_eq!(y.close_week(&mut g, 1, &mut just), 77, "a Reserve equal to the bill pays it");
        assert_eq!((just, ip_lives(&y)[..3].to_vec()), (0, vec![SiteLife::Live, SiteLife::Live, SiteLife::Resting]));
        let mut none_due = 5;
        assert_eq!(y.close_week(&mut g, 3, &mut none_due), 0, "an owner with no pieces pays nothing");
        assert_eq!(none_due, 5);

        assert!(y.ruin(&mut g, ex, false));
        let mut plenty = 1000;
        assert_eq!(y.close_week(&mut g, 1, &mut plenty), 32, "the ruin is skipped: 22 + 10");
        assert_eq!(ip_lives(&y)[..3], [SiteLife::Ruin, SiteLife::Live, SiteLife::Live]);
    }

    /// ip6: holding and waking keep the figures exactly. A depot rests with its
    /// buffer room parked in `kept` (rate untouched), an extractor its rate; a
    /// second rest keeps the parked figure (no double hold); waking returns it
    /// and clears `kept`. A Resting piece can fall to a ruin and still wakes
    /// with its figure on rebuild.
    #[test]
    fn ip6_hold_parks_and_returns_the_one_figure() {
        let (mut g, mut y, _, [ex, depot, route]) = chain(870);
        y.close_week(&mut g, 1, &mut 0);
        let (dn, en) = (y.sites[depot].at, y.sites[ex].at);
        assert_eq!((g.nodes[dn].cap_mt, y.sites[depot].kept), (0, 1_000_000));
        assert_eq!((g.nodes[en].rate_mt_s, g.nodes[en].cap_mt, y.sites[ex].kept), (0, 1_000_000, 1000), "an extractor parks its rate only");
        assert_eq!((g.edges[y.sites[route].at].cap_mt_s, y.sites[route].kept), (0, 1000));
        y.close_week(&mut g, 1, &mut 0);
        assert_eq!((y.sites[depot].kept, y.sites[ex].kept, y.sites[route].kept), (1_000_000, 1000, 1000), "a second rest keeps the parked figure");

        assert!(y.ruin(&mut g, depot, false), "a resting piece can still fall");
        assert_eq!(y.sites[depot].kept, 1_000_000);
        let mut r = 1000;
        y.rebuild(&mut g, depot, &mut r).unwrap();
        assert_eq!((g.nodes[dn].cap_mt, y.sites[depot].kept, y.sites[depot].life), (1_000_000, 0, SiteLife::Live));
        assert_eq!(r, 1000 - (220 - salvage(220)));
        let mut more = 1000;
        y.close_week(&mut g, 1, &mut more);
        assert_eq!((g.nodes[en].rate_mt_s, y.sites[ex].kept), (1000, 0));
        assert_eq!(g.edges[y.sites[route].at].cap_mt_s, 1000);
    }

    /// ip7: ruin and rebuild edges. Protected ground refuses even an existing
    /// ruin; a ruin moves no Reserve; rebuild on a non-ruin is Ok and free; a
    /// rebuild one short is refused and changes nothing; an exact Reserve is
    /// enough and leaves 0.
    #[test]
    fn ip7_ruin_and_rebuild_edges() {
        let (mut g, mut y, _, [ex, depot, _]) = chain(870);
        let mut r = 500;
        assert_eq!(y.rebuild(&mut g, ex, &mut r), Ok(()));
        assert_eq!((r, y.sites[ex].life), (500, SiteLife::Live), "rebuilding a live piece is free and a no-op");
        assert!(!y.ruin(&mut g, ex, true), "protected refuses a live piece");
        assert_eq!((y.sites[ex].life, g.nodes[y.sites[ex].at].rate_mt_s, r), (SiteLife::Live, 1000, 500), "and changes nothing");
        assert!(y.ruin(&mut g, ex, false));
        assert!(!y.ruin(&mut g, ex, true), "protected refuses whether or not it is already a ruin");
        assert_eq!(y.sites[ex].life, SiteLife::Ruin);
        let charge = 550 - salvage(550);
        assert_eq!(charge, 275);
        let before = (g.clone(), y.clone());
        let mut short = charge - 1;
        assert_eq!(y.rebuild(&mut g, ex, &mut short), Err(PlaceError::ReserveTooThin));
        assert_eq!((g.clone(), y.clone(), short), (before.0, before.1, charge - 1));
        let mut exact = charge;
        assert_eq!(y.rebuild(&mut g, ex, &mut exact), Ok(()));
        assert_eq!((exact, y.sites[ex].life, g.nodes[y.sites[ex].at].rate_mt_s), (0, SiteLife::Live, 1000));
        assert_eq!(y.sites[depot].life, SiteLife::Live, "other sites untouched");
    }

    /// ip8: serde. Placements round-trip byte-stable with every life; each site
    /// field is required; life and kind use their variant names.
    #[test]
    fn ip8_placements_serde_shape() {
        let (mut g, mut y, _, [ex, depot, _]) = chain(870);
        y.close_week(&mut g, 1, &mut 0);
        y.ruin(&mut g, ex, false);
        let mut r = 1000;
        y.rebuild(&mut g, depot, &mut r).unwrap();
        let raw = serde_json::to_string(&y).unwrap();
        let back: Placements = serde_json::from_str(&raw).unwrap();
        assert_eq!(back, y);
        assert_eq!(serde_json::to_string(&back).unwrap(), raw);
        let full: serde_json::Value = serde_json::from_str(&raw).unwrap();
        assert_eq!(full["sites"][0]["life"], serde_json::json!("Ruin"));
        assert_eq!(full["sites"][2]["kind"], serde_json::json!("Hauler"));
        for key in ["owner", "kind", "at", "cost", "kept", "was_broken", "life"] {
            let mut j = full.clone();
            j["sites"][0].as_object_mut().unwrap().remove(key);
            assert!(serde_json::from_value::<Placements>(j).is_err(), "missing {key}");
        }
        assert!(serde_json::from_str::<SiteLife>("\"ruin\"").is_err());
        assert_eq!(serde_json::from_str::<Placements>(r#"{"sites":[]}"#).unwrap(), Placements::default());
    }
}
