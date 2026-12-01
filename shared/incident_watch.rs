//! INCIDENT-WATCH-1 — the self-heal watchdog's read-only checks (Sherif t2614u; server-self-heal DESIGN SH-1).
//! A pure read of one shard's recent looks and its ledger, giving sorted findings, each with a proposed next
//! step. It proposes and never applies: the ledger is checked on a clone, and nothing is posted, paused or
//! written. A missing reading is a finding, never a pass. Integers only, no clock, no randomness. Online grey.

use crate::ledger_tx::Ledger;

/// COUNCIL CHOICE: a stall is this many newest looks on one tick.
pub const STALL_OBS: usize = 3;
/// COUNCIL CHOICE: a per-mille indicator moving more than this between the two newest looks is a jump.
pub const JUMP_PM: u128 = 250;
/// The §4.4 reads of `economy_indicators`, in its order: restore ratio, climate health, flow share, holdings Gini,
/// corridor share. A fixed width, so a reading can be `None` but never left out.
pub const INDICATORS: usize = 5;

/// One look at a shard; a window holds them oldest first. `replica` is a second digest of the same tick (a replay
/// or a mirror), `None` when none was compared. `indicators` are the per-mille reads, `None` when unmeasured.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Obs {
    pub tick: u64,
    pub digest: u64,
    pub replica: Option<u64>,
    pub indicators: [Option<i64>; INDICATORS],
}

/// Declaration order is the sort order, the three critical kinds first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind { LedgerImbalance, DigestDivergence, TickRegress, LedgerHalted, Stall, IndicatorJump, IndicatorMissing, DigestUnchecked, Unobserved }

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity { Critical, Warn }

/// A next step, as an id. Nothing in this file carries one out. A passing `check` reopens a halted ledger (ledger_tx.rs:76), so resuming must be a human's (SH-3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Proposal { Watch, VerifyReplay, PauseWrites, Quarantine, AskHuman }

impl Kind {
    pub fn severity(self) -> Severity {
        match self { Kind::LedgerImbalance | Kind::DigestDivergence | Kind::TickRegress => Severity::Critical, _ => Severity::Warn }
    }

    pub fn proposal(self) -> Proposal {
        match self {
            Kind::LedgerImbalance => Proposal::PauseWrites,
            Kind::DigestDivergence | Kind::TickRegress => Proposal::Quarantine,
            Kind::Stall => Proposal::VerifyReplay,
            Kind::LedgerHalted => Proposal::AskHuman,
            Kind::IndicatorJump | Kind::IndicatorMissing | Kind::DigestUnchecked | Kind::Unobserved => Proposal::Watch,
        }
    }
}

/// `tick` is the newest look's, 0 with none. `index` is the indicator's, 0 for other kinds. `now` and `then` are
/// the pair compared: digest and replica, newest and previous tick or reading, the stalled tick twice; 0 for none.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Finding {
    pub kind: Kind,
    pub shard: u64,
    pub tick: u64,
    pub index: usize,
    pub now: i128,
    pub then: i128,
}

/// Checks the newest look in `window` against the one before it, and a clone of `ledger`; the live ledger is
/// only read. A jump compares two i64 reads in i128, so it is exact. Sorted, so the same input gives the same list.
pub fn observe(shard: u64, window: &[Obs], ledger: &Ledger) -> Vec<Finding> {
    let tick = window.last().map_or(0, |o| o.tick);
    let at = |kind, index, now: i128, then: i128| Finding { kind, shard, tick, index, now, then };
    let mut out = Vec::new();
    if !ledger.clone().check() { out.push(at(Kind::LedgerImbalance, 0, 0, 0)); }
    if ledger.is_halted() { out.push(at(Kind::LedgerHalted, 0, 0, 0)); }
    let Some(new) = window.last() else { out.push(at(Kind::Unobserved, 0, 0, 0)); return out; };
    match new.replica {
        None => out.push(at(Kind::DigestUnchecked, 0, i128::from(new.digest), 0)),
        Some(r) if r != new.digest => out.push(at(Kind::DigestDivergence, 0, i128::from(new.digest), i128::from(r))),
        Some(_) => {}
    }
    let prev = window.len().checked_sub(2).map(|i| &window[i]);
    if let Some(p) = prev.filter(|p| new.tick < p.tick) { out.push(at(Kind::TickRegress, 0, i128::from(new.tick), i128::from(p.tick))); }
    if window.len() >= STALL_OBS && window[window.len() - STALL_OBS..].iter().all(|o| o.tick == new.tick) {
        out.push(at(Kind::Stall, 0, i128::from(new.tick), i128::from(new.tick)));
    }
    for (i, now) in new.indicators.iter().enumerate() {
        let then = prev.and_then(|p| p.indicators[i]).map(i128::from);
        match now.map(i128::from) {
            None => out.push(at(Kind::IndicatorMissing, i, 0, then.unwrap_or(0))),
            Some(n) => if let Some(t) = then.filter(|&t| (n - t).unsigned_abs() > JUMP_PM) { out.push(at(Kind::IndicatorJump, i, n, t)); },
        }
    }
    out.sort();
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ledger_tx::{Tx, TxKind};

    /// The reads given come first; the rest read a steady 0.
    fn look(tick: u64, digest: u64, replica: Option<u64>, reads: &[Option<i64>]) -> Obs {
        let mut indicators = [Some(0); INDICATORS];
        indicators[..reads.len()].copy_from_slice(reads);
        Obs { tick, digest, replica, indicators }
    }

    /// A writable ledger holding 40 at account 7, minted by a Take.
    fn books() -> Ledger {
        let mut l = Ledger::new(99, 10);
        assert!(l.post(Tx { id: 1, kind: TxKind::Take, from: None, to: Some(7), amount: 40 }).is_ok());
        l
    }

    /// `books()` read back from JSON with account 7 set to `balance`: halted, as every read-back ledger starts.
    fn read_back(balance: u64) -> Ledger {
        let mut v = serde_json::to_value(books()).unwrap();
        v["balances"]["7"] = serde_json::json!(balance);
        serde_json::from_value(v).unwrap()
    }

    fn kinds(f: &[Finding]) -> Vec<Kind> { f.iter().map(|x| x.kind).collect() }

    #[test]
    fn incident_watch_1_a_quiet_shard_reads_clean() {
        let w = [look(1, 5, Some(5), &[Some(0), Some(-3)]), look(2, 6, Some(6), &[Some(100), Some(-3)]), look(3, 7, Some(7), &[Some(350), Some(-253)])];
        assert_eq!(observe(4, &w, &books()), vec![], "jumps of exactly 250 and a tick a look are quiet");
        assert_eq!(observe(4, &w[..1], &books()), vec![], "one look has nothing to jump or stall against");
    }

    #[test]
    fn incident_watch_1_a_ledger_is_checked_on_a_copy() {
        let w = [look(1, 5, Some(5), &[])];
        let (bad, good) = (read_back(41), read_back(40));
        assert_eq!(kinds(&observe(0, &w, &bad)), [Kind::LedgerImbalance, Kind::LedgerHalted], "a forged balance");
        assert_eq!(kinds(&observe(0, &w, &good)), [Kind::LedgerHalted], "balanced but halted is a halt, not an imbalance");
        assert!(good.is_halted() && bad.is_halted() && good == read_back(40), "the live ledger is only read: still halted, unchanged");
        let mut live = books();
        assert_eq!(observe(0, &w, &live), vec![]);
        assert!(!live.is_halted() && live.post(Tx { id: 2, kind: TxKind::Upkeep, from: Some(7), to: None, amount: 1 }).is_ok(), "still writable");
        assert_eq!([Kind::LedgerImbalance.proposal(), Kind::LedgerHalted.proposal()], [Proposal::PauseWrites, Proposal::AskHuman]);
    }

    #[test]
    fn incident_watch_1_one_bit_of_digest_divergence_is_found() {
        let d = 0x6ef9_30c4_839e_62a7u64;
        for bit in [0, 31, 63] {
            let f = observe(2, &[look(9, d, Some(d ^ 1 << bit), &[])], &books());
            assert_eq!(f, vec![Finding { kind: Kind::DigestDivergence, shard: 2, tick: 9, index: 0, now: i128::from(d), then: i128::from(d ^ 1 << bit) }]);
        }
        assert_eq!(observe(2, &[look(9, d, None, &[])], &books()), vec![Finding { kind: Kind::DigestUnchecked, shard: 2, tick: 9, index: 0, now: i128::from(d), then: 0 }], "no replica is never a pass");
        assert_eq!(observe(2, &[look(9, u64::MAX, Some(u64::MAX), &[])], &books()), vec![]);
        assert_eq!(kinds(&observe(2, &[look(9, 1, Some(2), &[]), look(10, 3, Some(3), &[])], &books())), [] as [Kind; 0], "only the newest look is judged");
    }

    #[test]
    fn incident_watch_1_a_stall_takes_three_looks_and_a_regress_one() {
        let at = |ticks: &[u64]| kinds(&observe(0, &ticks.iter().map(|&t| look(t, 1, Some(1), &[])).collect::<Vec<_>>(), &books()));
        assert_eq!((at(&[5, 5]), at(&[4, 5, 5]), at(&[5, 5, 6])), (vec![], vec![], vec![]), "two looks on one tick are not a stall yet");
        assert_eq!((at(&[5, 5, 5]), at(&[1, 9, 9, 9])), (vec![Kind::Stall], vec![Kind::Stall]));
        assert_eq!((at(&[6, 5]), at(&[u64::MAX, 0]), at(&[9, 9, 9, 8])), (vec![Kind::TickRegress], vec![Kind::TickRegress], vec![Kind::TickRegress]));
        assert_eq!(at(&[9, 2, 3]), vec![], "an older regress is not the newest look's");
        let s = observe(3, &[look(7, 1, Some(1), &[]), look(7, 1, Some(1), &[]), look(7, 1, Some(1), &[])], &books());
        assert_eq!(s, vec![Finding { kind: Kind::Stall, shard: 3, tick: 7, index: 0, now: 7, then: 7 }]);
        assert_eq!(observe(3, &[look(6, 1, Some(1), &[]), look(5, 1, Some(1), &[])], &books())[0], Finding { kind: Kind::TickRegress, shard: 3, tick: 5, index: 0, now: 5, then: 6 });
        assert_eq!([Kind::Stall.proposal(), Kind::TickRegress.proposal(), Kind::DigestDivergence.proposal()], [Proposal::VerifyReplay, Proposal::Quarantine, Proposal::Quarantine]);
    }

    #[test]
    fn incident_watch_1_a_jump_and_a_missing_reading_are_found() {
        let pair = |a: &[Option<i64>], b: &[Option<i64>]| observe(0, &[look(1, 1, Some(1), a), look(2, 1, Some(1), b)], &books());
        let f = |kind, index, now, then| Finding { kind, shard: 0, tick: 2, index, now, then };
        assert_eq!(pair(&[Some(0)], &[Some(251)]), vec![f(Kind::IndicatorJump, 0, 251, 0)]);
        assert_eq!(pair(&[Some(251)], &[Some(0)]), vec![f(Kind::IndicatorJump, 0, 0, 251)], "a fall is a jump too");
        assert_eq!(pair(&[Some(i64::MIN)], &[Some(i64::MAX)]), vec![f(Kind::IndicatorJump, 0, i128::from(i64::MAX), i128::from(i64::MIN))], "exact at the extremes");
        assert_eq!(pair(&[Some(5), Some(5)], &[Some(5), None]), vec![f(Kind::IndicatorMissing, 1, 0, 5)]);
        assert_eq!(pair(&[None], &[None]), vec![f(Kind::IndicatorMissing, 0, 0, 0)], "still unmeasured is still a finding");
        assert_eq!(pair(&[], &[None; INDICATORS]), (0..INDICATORS).map(|i| f(Kind::IndicatorMissing, i, 0, 0)).collect::<Vec<_>>(), "every read is checked");
        assert_eq!((pair(&[None], &[Some(900)]), kinds(&observe(0, &[look(1, 1, Some(1), &[Some(0)]), look(2, 1, Some(1), &[None]), look(3, 1, Some(1), &[Some(900)])], &books()))), (vec![], vec![]), "a reading that comes back has nothing to jump from, even across a gap");
        assert_eq!(observe(0, &[look(2, 1, Some(1), &[None, Some(3)])], &books()), vec![f(Kind::IndicatorMissing, 0, 0, 0)]);
        assert_eq!(Obs::default().indicators, [None; INDICATORS], "a default look has measured nothing");
        assert_eq!(include_str!("economy_indicators.rs").matches("\npub fn ").count(), INDICATORS, "one slot per §4.4 read on main");
    }

    #[test]
    fn incident_watch_1_nothing_observed_is_a_finding() {
        assert_eq!(observe(8, &[], &books()), vec![Finding { kind: Kind::Unobserved, shard: 8, tick: 0, index: 0, now: 0, then: 0 }]);
        assert_eq!(kinds(&observe(8, &[], &read_back(39))), [Kind::LedgerImbalance, Kind::LedgerHalted, Kind::Unobserved]);
    }

    #[test]
    fn incident_watch_1_findings_are_sorted_repeatable_and_ranked() {
        let w = [look(9, 1, Some(1), &[Some(0), Some(0)]), look(9, 1, Some(1), &[Some(0), Some(0)]), look(9, 2, Some(3), &[Some(900), None])];
        let f = observe(1, &w, &read_back(0));
        let want = [Kind::LedgerImbalance, Kind::DigestDivergence, Kind::LedgerHalted, Kind::Stall, Kind::IndicatorJump, Kind::IndicatorMissing];
        assert_eq!((kinds(&f), f.clone()), (want.to_vec(), observe(1, &w, &read_back(0))), "most serious first, the same every run");
        assert!(f.windows(2).all(|p| p[0] < p[1]));
        let all = [Kind::LedgerImbalance, Kind::DigestDivergence, Kind::TickRegress, Kind::LedgerHalted, Kind::Stall, Kind::IndicatorJump, Kind::IndicatorMissing, Kind::DigestUnchecked, Kind::Unobserved];
        assert_eq!(all.iter().filter(|k| k.severity() == Severity::Critical).count(), 3);
        assert!(all.windows(2).all(|p| p[0] < p[1] && p[0].severity() <= p[1].severity()));
        assert!(all[4..].iter().all(|k| k.proposal() == Proposal::Watch || *k == Kind::Stall));
    }

    #[test]
    fn incident_watch_1_proposes_only_and_wires_nothing() {
        let code = include_str!("incident_watch.rs").split("\n#[cfg(test)]\nmod tests").next().unwrap();
        for wire in ["&mut", "std::fs", "std::net", "std::time", "Instant", "client::", "serde", "tokio", ".post(", "close_cycle", "unsafe", "rand::", "std::io", "std::env", "std::process", "print", "Cell<", "sync::"] {
            assert!(!code.contains(wire), "{wire}");
        }
    }
}
