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
}
