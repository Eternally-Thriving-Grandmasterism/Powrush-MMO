//! INCIDENT-RECORD-1 — the self-heal incident record (Sherif t2614u; server-self-heal DESIGN SH-5).
//! Folds the watchdog's findings into incidents: one per kind, shard and indicator while it stays open, so a stall
//! reported on every look is one incident, not one per look. An id hashes what opened the incident (kind, shard,
//! indicator, tick) and the id of the closed incident it follows, never a clock or a count, so the same findings
//! give the same ids on every run. An id never carries `HUMAN_ONLY`; `why` adds it for a ledger imbalance, so a hold
//! made through `hold` here takes its bit from the record, and no flag changes which incident a `why` names. Every
//! fold and close returns a new book. No I/O, no clock, no storage. Online grey.
//! The key, id and hold lookups are `BTree` indexes built from the book and the journal inside each call and never
//! kept, so no index outlives the call that built it and none can go stale (SH-6).

use crate::incident_watch::{Finding, Kind};
use crate::incident_watch::{observe, Obs};
use crate::ledger_tx::Ledger;
use crate::override_gate::{Action, Actor, Gated, HUMAN_ONLY};
use crate::override_gate::{Denied, Refused};
use crate::override_gate::rank;
use crate::self_heal::{self, Failed, Shard};
use std::collections::{BTreeMap, BTreeSet};

/// COUNCIL CHOICE: this cycle's emission, in per-mille of its cap and rounded up, at or above this is near the cap.
pub const NEAR_CAP_PM: u128 = 900;

/// One incident. `first` is the finding that opened it, kept whole as its evidence; `latest` is the newest one
/// folded in, and `looks` counts the folds that saw it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Incident {
    id: u64,
    prior: u64,
    first: Finding,
    latest: Finding,
    looks: u64,
}

impl Incident {
    pub fn id(&self) -> u64 { self.id }
    /// The id of the closed incident with the same key that this one follows, 0 for none.
    pub fn prior(&self) -> u64 { self.prior }
    pub fn first(&self) -> Finding { self.first }
    pub fn latest(&self) -> Finding { self.latest }
    pub fn looks(&self) -> u64 { self.looks }
    /// The `why` a remedy journals: the id, with `HUMAN_ONLY` when the incident is a ledger imbalance.
    pub fn why(&self) -> u64 { if self.first.kind == Kind::LedgerImbalance { self.id | HUMAN_ONLY } else { self.id } }
}

/// The incident id a `why` names, whatever flag rides on it. Never 0, so a `prior` of 0 always means none: a hash
/// of 0, and a `why` of 0 or of `HUMAN_ONLY` alone, read as 1 (Clerk N2).
pub fn id_of(why: u64) -> u64 { (why & !HUMAN_ONLY).max(1) }

/// FNV-1a 64 over the kind's name, its length, and the shard, indicator and tick of `first`, then `prior`; the top bit
/// is cleared, so an id and a flagged `why` never meet.
fn hash(first: &Finding, prior: u64) -> u64 {
    let name = match first.kind { Kind::LedgerImbalance => "LedgerImbalance", Kind::DigestDivergence => "DigestDivergence", Kind::TickRegress => "TickRegress", Kind::LedgerHalted => "LedgerHalted", Kind::Stall => "Stall", Kind::IndicatorJump => "IndicatorJump", Kind::IndicatorMissing => "IndicatorMissing", Kind::DigestUnchecked => "DigestUnchecked", Kind::Unobserved => "Unobserved" };
    let words = [u64::try_from(name.len()).unwrap_or(u64::MAX), first.shard, u64::try_from(first.index).unwrap_or(u64::MAX), first.tick, prior];
    let bytes = name.bytes().chain(words.iter().flat_map(|w| w.to_le_bytes()));
    id_of(bytes.fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)))
}

fn key(f: &Finding) -> (Kind, u64, usize) { (f.kind, f.shard, f.index) }

/// The open and the closed incidents, each in the order opened.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Book {
    open: Vec<Incident>,
    closed: Vec<Incident>,
}

impl Book {
    pub fn open(&self) -> &[Incident] { &self.open }
    pub fn closed(&self) -> &[Incident] { &self.closed }

    /// The open or closed incident `why` names, flag ignored.
    pub fn find(&self, why: u64) -> Option<&Incident> { self.open.iter().chain(&self.closed).find(|i| i.id == id_of(why)) }

    /// Folds one look's findings into a copy. A finding whose kind, shard and indicator match an open incident
    /// updates it; any other opens one, chained to the newest closed incident with that key.
    pub(crate) fn fold(&self, findings: &[Finding]) -> Book {
        let mut b = self.clone();
        let mut at: BTreeMap<(Kind, u64, usize), usize> = BTreeMap::new();
        for (n, i) in b.open.iter().enumerate() { at.entry(key(&i.first)).or_insert(n); }
        let newest: BTreeMap<(Kind, u64, usize), u64> = b.closed.iter().map(|i| (key(&i.first), i.id)).collect();
        for f in findings {
            match at.get(&key(f)).copied() {
                Some(n) => {
                    let i = &mut b.open[n];
                    i.latest = *f;
                    i.looks = i.looks.saturating_add(1);
                }
                None => {
                    let prior = newest.get(&key(f)).copied().unwrap_or(0);
                    at.insert(key(f), b.open.len());
                    b.open.push(Incident { id: hash(f, prior), prior, first: *f, latest: *f, looks: 1 });
                }
            }
        }
        b
    }

    /// Folds what the watchdog sees in `window` and `ledger` into a copy. Outside the crate this is the only way a
    /// finding reaches a book, so a caller can't hand in a ledger imbalance it built by hand. `Err(id)`, with this
    /// book unchanged, when an incident the look would open has an id already used (see `admit`). First, `Err(0)` (an
    /// id is never 0) when `ledger` is halted, the ledger's own rule for refusing a write: a ledger read back from a
    /// snapshot starts halted and stays halted until its own `check` passes, so a hand-edited, unbalanced snapshot
    /// opens nothing (SH-7). Which ledger is the shard's is still the caller's word until a server owns one.
    pub fn look(&self, g: &Gated, shard: u64, window: &[Obs], ledger: &Ledger) -> Result<Book, u64> {
        if ledger.is_halted() { return Err(0); }
        self.admit(g, self.fold(&observe(shard, window, ledger)))
    }

    /// `b`, this book with one look folded in, unless an incident `b` opened has an id already in this book, earlier
    /// in that look, or a `why` in `g`'s journal, flag ignored; then `Err` with the first such id. A new book beside
    /// an old journal finds every id that journal names taken, so restoring a book is the loader's.
    fn admit(&self, g: &Gated, b: Book) -> Result<Book, u64> {
        let fresh = b.open.get(self.open.len()..).unwrap_or(&[]);
        let mut used: BTreeSet<u64> = self.open.iter().chain(&self.closed).map(|i| i.id).chain(g.entries().iter().map(|e| e.why & !HUMAN_ONLY)).collect();
        match fresh.iter().find(|i| !used.insert(i.id)) { Some(i) => Err(i.id), None => Ok(b) }
    }

    /// Closes the open incident `why` names, flag ignored: the gate journals `CloseIncident` by `actor` under its
    /// plain id, then a copy moves it to closed. Automation may not close, and after a close the gate refuses
    /// automation anything under that id, a kept copy of the incident included. With no open incident of that id it
    /// is `NoEntry`, also for one the journal already closed; any refusal leaves the book and the journal as they were.
    /// Then a flagged (`HUMAN_ONLY`) incident needs Sherif's rank, else `Outranked`, even once its hold is cleared;
    /// then a pause or quarantine still standing under its id on any shard, set and not cleared there since (as
    /// `holder` folds it), is `Held`. Both come before the gate's own refusals.
    pub fn close(&self, g: &mut Gated, actor: Actor, why: u64, live: &Shard) -> Result<Book, Failed> {
        let shut: BTreeSet<u64> = g.entries().iter().filter(|e| e.action == Action::CloseIncident).map(|e| e.why).collect();
        let n = self.open.iter().position(|i| i.id == id_of(why) && !shut.contains(&i.id)).ok_or(Failed::Gate(Denied::Journal(Refused::NoEntry)))?;
        let (inc, es) = (self.open[n], g.entries());
        if inc.why() & HUMAN_ONLY != 0 && rank(actor) < 2 { return Err(Failed::Gate(Denied::Outranked)); }
        let pairs = [(Action::PauseWrites, Action::ResumeWrites), (Action::Quarantine, Action::Unquarantine)];
        let mut later: BTreeSet<(u64, Action)> = BTreeSet::new();
        let stands = es.iter().rev().any(|e| {
            if pairs.iter().any(|&(_, clear)| e.action == clear) { later.insert((e.shard, e.action)); }
            e.why & !HUMAN_ONLY == inc.id && pairs.iter().any(|&(set, clear)| e.action == set && !later.contains(&(e.shard, clear)))
        });
        if stands { return Err(Failed::Held); }
        let d = live.digest();
        g.append(actor, Action::CloseIncident, self.open[n].first.shard, self.open[n].id, d, d).map_err(Failed::Gate)?;
        let mut b = self.clone();
        b.closed.push(b.open.remove(n));
        Ok(b)
    }
}

/// Pauses or quarantines the incident's shard under its id. `self_heal::hold` sets `HUMAN_ONLY` from the incident's
/// own kind, so the bit comes from the record; `self_heal::hold` is pub(crate), so no caller outside the crate goes round it.
pub fn hold(g: &mut Gated, actor: Actor, action: Action, inc: &Incident, live: &Shard) -> Result<u64, Failed> {
    self_heal::hold(g, actor, action, inc.first.kind, inc.first.shard, inc.id, live)
}

/// The invariant `check` tests, from `totals` on `&self`, so it neither halts nor reopens the ledger.
pub fn balanced(l: &Ledger) -> bool {
    let (sum, minted, burned) = l.totals();
    minted.checked_sub(burned) == Some(sum)
}

/// `Some(true)` when this cycle's emission reads at or above `NEAR_CAP_PM`; `None` with a zero cap.
pub fn near_cap(l: &Ledger) -> Option<bool> { l.emitted_pm().map(|pm| pm >= NEAR_CAP_PM) }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ledger_tx::{Tx, TxKind};
    use crate::override_gate::Denied;
    use crate::shard_climate::ShardClimate;

    const H: Actor = Actor::Human(1);
    const S: Actor = Actor::Steward(7);
    const A: Actor = Actor::Automation(3);

    fn found(kind: Kind, shard: u64, tick: u64, index: usize) -> Finding { Finding { kind, shard, tick, index, now: 5, then: 6 } }

    fn live() -> Shard { Shard { climate: ShardClimate { stress: 0.8, regen: 0.2, ..Default::default() }, ..Default::default() } }

    /// A ledger with an emission cap of `cap` that has emitted `emitted` this cycle.
    fn emitting(cap: u64, emitted: u64) -> Ledger {
        let mut l = Ledger::new(99, cap);
        if emitted > 0 { assert!(l.post(Tx { id: 1, kind: TxKind::ChallengeReward, from: None, to: Some(7), amount: emitted }).is_ok()); }
        l
    }

    #[test]
    fn incident_record_1_ids_come_from_what_was_seen() {
        let f = [found(Kind::Stall, 4, 9, 0), found(Kind::DigestDivergence, 4, 9, 0), found(Kind::IndicatorJump, 4, 9, 2)];
        let (one, two) = (Book::default().fold(&f), Book::default().fold(&f));
        assert_eq!(one, two, "the same findings give the same book");
        let ids: Vec<u64> = one.open().iter().map(Incident::id).collect();
        assert_eq!(ids, [0x7621_c4eb_fca8_61d1, 0x7f62_39f9_fc51_4db2, 0x069f_db36_5bd6_cb44], "pinned by the Python replica");
        for g in [found(Kind::Stall, 5, 9, 0), found(Kind::Stall, 4, 10, 0), found(Kind::Stall, 4, 9, 1), found(Kind::Unobserved, 4, 9, 0)] {
            assert!(!ids.contains(&Book::default().fold(&[g]).open()[0].id()), "{g:?}");
        }
        let later = Book::default().fold(&[found(Kind::Unobserved, 0, 1, 0)]).fold(&f);
        assert_eq!(later.open()[1..].iter().map(Incident::id).collect::<Vec<_>>(), ids, "an id doesn't depend on what else is open");
        let odd = Finding { now: -1, then: i128::MAX, ..f[0] };
        assert_eq!(Book::default().fold(&[odd]).open()[0].id(), ids[0], "evidence values don't move the id");
        assert!(ids.iter().all(|&i| i & HUMAN_ONLY == 0 && i != 0));
        let kinds = [Kind::LedgerImbalance, Kind::DigestDivergence, Kind::TickRegress, Kind::LedgerHalted, Kind::Stall, Kind::IndicatorJump, Kind::IndicatorMissing, Kind::DigestUnchecked, Kind::Unobserved];
        assert_eq!(kinds.map(|k| Book::default().fold(&[found(k, 4, 9, 0)]).open()[0].id()), [0x5aa5_8f13_68d0_96d8, 0x7f62_39f9_fc51_4db2, 0x2888_ba02_6b64_d637, 0x07e1_8be6_55ea_df6f, 0x7621_c4eb_fca8_61d1, 0x53ef_2dad_d6aa_a006, 0x1dc5_4269_8c60_a1bf, 0x1fe2_8fe2_4ceb_02b1, 0x655e_ccde_52a5_3b11], "every kind's name, byte-identical to its Debug name (the replica hashes Debug)");
    }

    #[test]
    fn incident_record_1_a_repeated_finding_is_one_incident() {
        let stall = found(Kind::Stall, 4, 9, 0);
        let mut b = Book::default();
        for _ in 0..3 { b = b.fold(&[stall]); }
        assert_eq!((b.open().len(), b.open()[0].looks(), b.closed().len()), (1, 3, 0), "a re-run opens no duplicate");
        let newer = Finding { now: 8, tick: 10, ..stall };
        b = b.fold(&[newer, found(Kind::Stall, 5, 9, 0), newer]);
        let i = b.open()[0];
        assert_eq!((b.open().len(), i.looks(), i.first(), i.latest()), (2, 5, stall, newer), "the first finding stays as evidence");
        assert_eq!((i.first().now, i.first().then), (5, 6));
        assert_eq!(Book::default().fold(&[]), Book::default());
        assert_eq!(Book::default().fold(&[found(Kind::IndicatorMissing, 4, 9, 0), found(Kind::IndicatorMissing, 4, 9, 1)]).open().len(), 2, "each indicator is its own incident");
        let mut many = b.clone();
        many.open[0].looks = u64::MAX;
        assert_eq!(many.fold(&[stall]).open()[0].looks(), u64::MAX, "the count saturates");
    }

    #[test]
    fn incident_record_1_a_closed_incident_reopens_under_a_new_id() {
        let (f, live, mut g) = (found(Kind::LedgerImbalance, 4, 9, 0), live(), Gated::default());
        let b = Book::default().fold(&[f]);
        let first = b.open()[0];
        assert_eq!((b.close(&mut g, S, first.id() ^ 1, &live), g.entries().len()), (Err(Failed::Gate(Denied::Journal(Refused::NoEntry))), 0), "no such incident, nothing journaled");
        let shut = b.close(&mut g, H, first.why(), &live).unwrap();
        assert_eq!((shut.closed(), shut.close(&mut g, S, first.id(), &live), g.entries().len()), (&[first][..], Err(Failed::Gate(Denied::Journal(Refused::NoEntry))), 1), "closed once");
        let again = shut.fold(&[f]).open()[0];
        assert_eq!((again.prior(), again.first(), again.looks()), (first.id(), f, 1), "the same finding, chained to the last");
        assert_ne!(again.id(), first.id(), "a why is never reused for a new incident");
        let third = shut.fold(&[f]).close(&mut g, H, again.id(), &live).unwrap().fold(&[f]).open()[0];
        assert!(third.prior() == again.id() && third.id() != again.id() && third.id() != first.id());
        let other = shut.fold(&[found(Kind::Stall, 4, 9, 0)]).open()[0];
        assert_eq!(other.prior(), 0, "another key isn't chained");
        assert_eq!((shut.find(first.why()), shut.find(again.id())), (Some(&first), None));
    }

    #[test]
    fn incident_record_1_a_flag_never_splits_an_incident() {
        let b = Book::default().fold(&[found(Kind::LedgerImbalance, 4, 9, 0), found(Kind::Stall, 4, 9, 0)]);
        let (bad, stall) = (b.open()[0], b.open()[1]);
        assert_eq!((bad.why(), stall.why()), (bad.id() | HUMAN_ONLY, stall.id()), "only an imbalance carries the bit");
        for i in [bad, stall] {
            assert_eq!((id_of(i.why()), id_of(i.id() | HUMAN_ONLY), id_of(i.id())), (i.id(), i.id(), i.id()));
            assert_eq!((b.find(i.why()), b.find(i.id() | HUMAN_ONLY), b.find(i.id())), (Some(&i), Some(&i), Some(&i)));
            let close = |why: u64| { let mut g = Gated::default(); (b.close(&mut g, H, why, &live()), g) };
            assert_eq!(close(i.id() | HUMAN_ONLY), close(i.id()), "the same book and the same journal line");
        }
        assert_eq!(b.fold(&[found(Kind::LedgerImbalance, 4, 9, 0)]).open().len(), 2);
    }

    #[test]
    fn incident_record_1_a_hold_takes_its_bit_from_the_record() {
        let (live, mut g) = (live(), Gated::default());
        let d = live.digest();
        let b = Book::default().fold(&[found(Kind::LedgerImbalance, 4, 9, 0), found(Kind::Stall, 5, 9, 0)]);
        let (bad, stall) = (b.open()[0], b.open()[1]);
        assert_eq!((hold(&mut g, A, Action::PauseWrites, &bad, &live), hold(&mut g, A, Action::Quarantine, &stall, &live)), (Ok(0), Ok(1)));
        let e = g.entries();
        assert_eq!(((e[0].shard, e[0].why), (e[1].shard, e[1].why)), ((4, bad.why()), (5, stall.why())));
        assert_eq!((g.append(S, Action::ResumeWrites, 4, bad.id(), d, d), g.append(S, Action::Unquarantine, 5, stall.id(), d, d)), (Err(Denied::Outranked), Ok(2)));
        assert_eq!((g.append(H, Action::ResumeWrites, 4, bad.id(), d, d), hold(&mut g, A, Action::PauseWrites, &bad, &live), hold(&mut g, A, Action::Quarantine, &stall, &live)), (Ok(3), Err(Failed::Gate(Denied::Retry)), Err(Failed::Gate(Denied::Retry))), "a plain-id clear stops the retry");
        let next = b.close(&mut g, H, bad.why(), &live).unwrap().fold(&[found(Kind::LedgerImbalance, 4, 9, 0)]);
        let reopened = *next.open().last().unwrap();
        assert_eq!((hold(&mut g, A, Action::PauseWrites, &reopened, &live), g.holder(Action::PauseWrites, Action::ResumeWrites, 4)), (Ok(5), Some(2)), "a new incident is a new why");
        assert_eq!(hold(&mut g, A, Action::Rollback, &stall, &live), Err(Failed::NotAHold));
    }

    #[test]
    fn incident_record_1_ledger_reads_never_halt_or_reopen() {
        let l = emitting(1000, 400);
        assert_eq!((l.totals(), balanced(&l), l.is_halted()), ((400, 400, 0), true, false));
        let mut v = serde_json::to_value(&l).unwrap();
        v["balances"]["7"] = serde_json::json!(401);
        let forged: Ledger = serde_json::from_value(v).unwrap();
        assert_eq!((forged.totals(), balanced(&forged), forged.is_halted()), ((401, 400, 0), false, true), "read, not checked: still halted");
        assert_eq!(balanced(&forged), forged.clone().check());
        let mut burned = emitting(1000, 400);
        assert!(burned.post(Tx { id: 2, kind: TxKind::Upkeep, from: Some(7), to: None, amount: 1 }).is_ok());
        assert_eq!((burned.totals(), balanced(&burned)), ((399, 400, 1), true));
        assert_eq!((l.emission_cap(), emitting(3, 1).emitted_pm(), emitting(1000, 899).emitted_pm(), emitting(7, 7).emitted_pm()), (1000, Some(334), Some(899), Some(1000)), "rounded up");
        assert_eq!((near_cap(&emitting(1000, 899)), near_cap(&emitting(1000, 900)), near_cap(&emitting(1001, 900)), near_cap(&emitting(0, 0))), (Some(false), Some(true), Some(true), None));
        assert_eq!((emitting(u64::MAX, u64::MAX).emitted_pm(), emitting(u64::MAX, 1).emitted_pm()), (Some(1000), Some(1)), "no overflow at the extremes");
    }

    #[test]
    fn incident_record_1_outside_a_book_sees_only_what_the_watchdog_sees() {
        let w = [Obs { tick: 3, digest: 8, replica: Some(8), ..Default::default() }];
        let fine = emitting(1000, 400);
        let mut v = serde_json::to_value(&fine).unwrap();
        v["balances"]["7"] = serde_json::json!(401);
        let forged: Ledger = serde_json::from_value(v).unwrap();
        let g = Gated::default();
        assert_eq!((Book::default().look(&g, 4, &w, &fine), Book::default().look(&g, 4, &w, &forged)), (Ok(Book::default().fold(&observe(4, &w, &fine))), Err(0)), "a halted ledger is refused (SH-7)");
        let (a, b) = (Book::default().look(&g, 4, &w, &fine).unwrap(), Book::default().fold(&observe(4, &w, &forged)));
        let flagged = |b: &Book| b.open().iter().filter(|i| i.why() & HUMAN_ONLY != 0).copied().collect::<Vec<_>>();
        let bad = flagged(&b);
        assert_eq!((flagged(&a).len(), bad.len(), bad[0].first().kind, b.open().len()), (0, 1, Kind::LedgerImbalance, a.open().len() + 2), "only a ledger the watchdog finds unbalanced flags (it reads halted too)");
        let twice = b.fold(&observe(4, &w, &forged));
        assert_eq!((twice.open().len(), twice.find(bad[0].why()).map(Incident::looks), twice.find(bad[0].id()).map(Incident::looks)), (b.open().len(), Some(2), Some(2)), "a flag never splits a key");
    }

    #[test]
    fn incident_record_1_look_reads_only_a_ledger_that_takes_writes() {
        let (w, g, fine) = ([Obs { tick: 3, digest: 8, replica: Some(8), ..Default::default() }], Gated::default(), emitting(1000, 400));
        let back = |edits: &[(&str, &str, u64)]| { let mut v = serde_json::to_value(&fine).unwrap(); for &(a, b, n) in edits { if b.is_empty() { v[a] = serde_json::json!(n) } else { v[a][b] = serde_json::json!(n) } } serde_json::from_value::<Ledger>(v).unwrap() };
        let (honest, forged, minted) = (back(&[]), back(&[("balances", "7", 401)]), back(&[("balances", "7", 401), ("minted", "", 401)]));
        let (mut checked, mut tried, mut consistent) = (honest.clone(), forged.clone(), minted.clone());
        assert_eq!((checked.check(), tried.check(), consistent.check(), tried.is_halted()), (true, false, true, true), "a failed check leaves it halted");
        for l in [&honest, &forged, &minted, &tried] { assert_eq!((Book::default().look(&g, 4, &w, l), Book::default().look(&g, 4, &[], l)), (Err(0), Err(0)), "halted: read back and not yet checked, or checked and unbalanced, whatever the window"); }
        let want = Book::default().look(&g, 4, &w, &fine);
        assert_eq!((Book::default().look(&g, 4, &w, &checked), Book::default().look(&g, 4, &w, &consistent)), (want.clone(), want.clone()), "a snapshot that passed its own check reads as a balanced ledger does, edited or not (the caller's word, SH-7)");
        assert!(want.is_ok_and(|b| b.open().iter().all(|i| !matches!(i.first().kind, Kind::LedgerImbalance | Kind::LedgerHalted))), "no ledger finding from a ledger look reads");
        let lt = include_str!("ledger_tx.rs").split("\n#[cfg(test)]\nmod tests").next().unwrap();
        assert!(lt.contains("#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]\npub struct Ledger {\n    balances: BTreeMap<AccountId, u64>,\n    applied: BTreeMap<u64, Tx>,\n    volume: BTreeMap<TxKind, u128>,\n    minted: u128,\n    burned: u128,\n    pool: AccountId,\n    emission_cap: u64,\n    cycle_emitted: u64,\n    /// Not saved: a ledger read back with serde starts halted.\n    #[serde(skip)]\n    writable: bool,\n}\n"), "every field private, no Default, and a read-back ledger starts halted");
        assert_eq!((lt.matches("writable").count(), lt.matches("writable: true").count(), lt.matches("self.writable = ").count(), lt.matches("&mut self").count(), lt.matches("pub fn").count(), lt.matches("impl ").count(), lt.matches("Self {").count(), lt.matches("serde(").count(), lt.matches("Default").count()), (6, 1, 1, 3, 12, 2, 2, 1, 0), "only `new` opens a ledger, no `Default` on any line, and only `check` reopens one; nothing outside ledger_tx builds or edits one (SH-7)");
        let code = include_str!("incident_record.rs").split("\n#[cfg(test)]\nmod tests").next().unwrap();
        assert!(code.contains("-> Result<Book, u64> {\n        if ledger.is_halted() { return Err(0); }\n        self.admit(g, self.fold(&observe(shard, window, ledger)))\n    }\n"), "the seal comes first, in `look`");
        assert_eq!((code.matches("is_halted()").count(), code.matches("Err(0)").count(), code.matches("&Ledger").count(), code.matches("Ledger::").count()), (1, 2, 3, 0), "one seal, and the record builds no ledger");
    }

    #[test]
    fn incident_record_1_a_close_needs_a_seat_and_ends_a_kept_copy() {
        let (live, mut g) = (live(), Gated::default());
        let d = live.digest();
        let b = Book::default().fold(&[found(Kind::Stall, 4, 9, 0), found(Kind::LedgerImbalance, 5, 9, 0)]);
        let (stall, bad) = (b.open()[0], b.open()[1]);
        assert_eq!((b.close(&mut g, A, stall.id(), &live), g.entries().len()), (Err(Failed::Gate(Denied::AutomationMayNot)), 0), "automation can't close");
        let shut = b.close(&mut g, S, stall.id(), &live).unwrap();
        let e = g.entries()[0];
        assert_eq!((e.actor, e.action, e.shard, e.why, e.before, e.after, shut.open(), shut.closed()), (S, Action::CloseIncident, 4, stall.id(), d, d, &[bad][..], &[stall][..]), "journaled under the plain id");
        assert_eq!((hold(&mut g, A, Action::PauseWrites, &stall, &live), hold(&mut g, A, Action::Quarantine, &stall, &live), g.entries().len()), (Err(Failed::Gate(Denied::Retry)), Err(Failed::Gate(Denied::Retry)), 1), "a kept copy can't hold for automation");
        let next = *shut.fold(&[found(Kind::Stall, 4, 9, 0)]).open().last().unwrap();
        assert_eq!((next.prior(), hold(&mut g, A, Action::PauseWrites, &next, &live)), (stall.id(), Ok(1)), "the next incident holds under its own id");
        let gone = shut.close(&mut g, H, bad.why(), &live).unwrap();
        assert_eq!((g.entries()[2].why, hold(&mut g, A, Action::Quarantine, &bad, &live), gone.open().len()), (bad.id(), Err(Failed::Gate(Denied::Retry)), 0), "a flagged why closes under the plain id and still ends the copy");
        assert_eq!((hold(&mut g, S, Action::Quarantine, &stall, &live), b.close(&mut g, S, stall.id(), &live), g.entries().len()), (Ok(3), Err(Failed::Gate(Denied::Journal(Refused::NoEntry))), 4), "a seat may still act under a closed id; a stale copy can't close it twice");
        let k = b.fold(&[found(Kind::Unobserved, 6, 9, 0)]);
        assert_eq!((g.append(H, Action::Kill, 0, 0, d, d), k.close(&mut g, S, k.open()[2].id(), &live), g.entries().len()), (Ok(4), Err(Failed::Gate(Denied::Killed)), 5), "a close waits under a kill");
    }

    #[test]
    fn incident_record_1_an_id_already_used_is_refused() {
        assert_eq!((id_of(0), id_of(HUMAN_ONLY), id_of(1), id_of(u64::MAX)), (1, 1, 1, HUMAN_ONLY - 1), "an id is never 0");
        let (live, mut g) = (live(), Gated::default());
        let w = [Obs { tick: 3, digest: 8, replica: Some(8), ..Default::default() }];
        let mut v = serde_json::to_value(emitting(1000, 400)).unwrap();
        v["balances"]["7"] = serde_json::json!(401);
        let forged: Ledger = serde_json::from_value(v).unwrap();
        let seen = |from: &Book, g: &Gated| from.admit(g, from.fold(&observe(4, &w, &forged)));
        let b = seen(&Book::default(), &g).unwrap();
        let bad = b.open()[0];
        assert_eq!((bad.first().kind, g.append(H, Action::Kill, 0, 0, 0, 0), g.append(H, Action::Revive, 0, 0, 0, 0)), (Kind::LedgerImbalance, Ok(0), Ok(1)));
        assert_eq!(seen(&Book::default(), &g), Ok(b.clone()), "a why of 0 names no incident");
        assert_eq!(hold(&mut g, S, Action::PauseWrites, &bad, &live), Ok(2));
        assert_eq!((g.entries()[2].why, seen(&Book::default(), &g), seen(&b, &g).map(|c| c.open().len()), Book::default().look(&g, 4, &w, &forged)), (bad.why(), Err(bad.id()), Ok(b.open().len()), Err(0)), "a flagged journal line still names its id; the book that holds it looks on; `look` refuses the halted ledger first");
        let (mut twice, mut dup, mut reused, none) = (b.clone(), Book::default(), Book { open: Vec::new(), closed: vec![bad] }, Gated::default());
        twice.open.push(bad);
        dup.open.extend([bad, bad, b.open()[1], b.open()[1]]);
        reused.open.push(bad);
        assert_eq!((b.admit(&none, twice), Book::default().admit(&none, dup), Book { open: Vec::new(), closed: vec![bad] }.admit(&none, reused)), (Err(bad.id()), Err(bad.id()), Err(bad.id())), "already open, twice in one look (the first such id), or among the closed");
    }

    #[test]
    fn incident_record_1_colliding_ids_fail_closed() {
        let (w, fine, live, none) = ([Obs { tick: 3, digest: 8, replica: None, indicators: [Some(0); crate::incident_watch::INDICATORS] }], emitting(1000, 400), live(), Gated::default());
        let (a, b, id) = (0x0d2a_792a_27ec_77f9, 0x03ca_5f16_c735_46f7, 0x3087_6ad1_8ce3_4fc2);
        let one = Book::default().look(&none, a, &w, &fine).unwrap();
        let x = one.open()[0];
        assert_eq!((one.open().len(), x.first().kind, x.first().shard, x.id(), Book::default().look(&none, b, &w, &fine).map(|c| (c.open()[0].first().shard, c.open()[0].id()))), (1, Kind::DigestUnchecked, a, id, Ok((b, id))), "two shards, two keys, one id (the pair is from a rho search, an artifact)");
        let (mut g, mut h) = (Gated::default(), Gated::default());
        let shut = one.close(&mut g, S, x.id(), &live).unwrap();
        assert_eq!((one.look(&none, b, &w, &fine), shut.look(&none, b, &w, &fine), Book::default().look(&g, b, &w, &fine)), (Err(id), Err(id), Err(id)), "an open or closed incident's id is taken whatever its key, and so is a journal line's");
        assert_eq!((self_heal::hold(&mut h, A, Action::PauseWrites, Kind::LedgerImbalance, a, id, &live), h.entries()[0].why, Book::default().look(&h, b, &w, &fine)), (Ok(0), id | HUMAN_ONLY, Err(id)), "a flagged journal line on another shard names the same id: the flag never splits it");
        let both = Book::default().fold(&observe(a, &w, &fine)).fold(&observe(b, &w, &fine));
        assert_eq!((both.open().len(), both.open()[1].id(), Book::default().admit(&none, both.clone())), (2, id, Err(id)), "two colliding incidents in one admit are refused at the second");
    }

    #[test]
    fn incident_record_1_a_close_waits_for_its_holds_and_a_flag_for_sherif() {
        let (live, mut g) = (live(), Gated::default());
        let d = live.digest();
        let b = Book::default().fold(&[found(Kind::Stall, 4, 9, 0), found(Kind::LedgerImbalance, 5, 9, 0), found(Kind::Unobserved, 6, 9, 0)]);
        let (stall, bad, odd) = (b.open()[0], b.open()[1], b.open()[2]);
        let refused = |g: &mut Gated, actor: Actor, i: &Incident, want: Failed| { for w in [i.id(), i.id() | HUMAN_ONLY] { let kept = g.clone(); assert_eq!(b.close(g, actor, w, &live), Err(want), "{actor:?} {w:#x}"); assert_eq!(*g, kept, "a refusal writes nothing"); } };
        assert_eq!((hold(&mut g, A, Action::PauseWrites, &stall, &live), hold(&mut g, A, Action::Quarantine, &stall, &live)), (Ok(0), Ok(1)));
        for actor in [H, S] { refused(&mut g, actor, &stall, Failed::Held); }
        assert_eq!(g.append(S, Action::ResumeWrites, 4, stall.id(), d, d), Ok(2));
        refused(&mut g, S, &stall, Failed::Held);
        assert_eq!((g.append(S, Action::Unquarantine, 4, stall.id(), d, d), g.append(S, Action::ResumeWrites, 7, 77, d, d)), (Ok(3), Ok(4)));
        assert_eq!((g.append(S, Action::PauseWrites, 7, stall.id(), d, d), g.append(S, Action::ResumeWrites, 8, stall.id(), d, d)), (Ok(5), Ok(6)));
        refused(&mut g, S, &stall, Failed::Held);
        assert_eq!((g.append(S, Action::ResumeWrites, 7, 77, d, d), g.append(S, Action::PauseWrites, 4, 77, d, d)), (Ok(7), Ok(8)), "only a later clear on that shard ends it, as holder folds; another id's hold doesn't count");
        assert_eq!((b.close(&mut g, S, stall.id(), &live).map(|c| c.closed().len()), g.entries()[9].action), (Ok(1), Action::CloseIncident));
        assert_eq!((g.append(A, Action::VerifyReplay, 9, stall.id(), d, d), g.append(A, Action::PauseWrites, 9, stall.id(), d, d), hold(&mut g, A, Action::PauseWrites, &bad, &live)), (Err(Denied::Retry), Err(Denied::Retry), Ok(10)), "after a close automation writes nothing under its id, on any shard (D6)");
        for (actor, want) in [(A, Failed::Gate(Denied::Outranked)), (S, Failed::Gate(Denied::Outranked)), (H, Failed::Held)] { refused(&mut g, actor, &bad, want); }
        assert_eq!(g.append(H, Action::ResumeWrites, 5, bad.id(), d, d), Ok(11));
        refused(&mut g, S, &bad, Failed::Gate(Denied::Outranked));
        assert_eq!((b.close(&mut g, H, bad.id(), &live).map(|c| c.open().len()), g.entries()[12].actor), (Ok(2), H), "only Sherif closes a flagged incident, even after his clear; the flagged pause counted as a hold");
        assert_eq!((hold(&mut g, S, Action::Quarantine, &odd, &live), g.append(H, Action::Kill, 0, 0, d, d)), (Ok(13), Ok(14)));
        for actor in [H, S] { refused(&mut g, actor, &odd, Failed::Held); }
    }

    #[test]
    fn incident_record_1_the_indexes_answer_as_the_scans_did() {
        let (live, mut g) = (live(), Gated::default());
        let (a, z) = (found(Kind::Stall, 4, 9, 0), found(Kind::Unobserved, 6, 9, 0));
        let b = Book::default().fold(&[a, z, z, a, z]);
        assert_eq!(b.open().iter().map(Incident::looks).collect::<Vec<_>>(), [2, 3], "a key opened in a look is found again in that look");
        let stall = b.open()[0];
        assert_eq!((hold(&mut g, A, Action::PauseWrites, &stall, &live), b.close(&mut g, S, stall.id(), &live)), (Ok(0), Err(Failed::Held)), "the oldest entry is read");
        assert_eq!(g.append(S, Action::ResumeWrites, 4, 77, live.digest(), live.digest()), Ok(1));
        let shut = b.close(&mut g, S, stall.id(), &live).unwrap();
        assert_eq!((b.close(&mut g, S, stall.id(), &live), g.entries().len()), (Err(Failed::Gate(Denied::Journal(Refused::NoEntry))), 3), "the newest entry is read: a stale copy can't close it again");
        let again = shut.fold(&[a]).fold(&[a]);
        assert_eq!((again.open().len(), again.open()[1].prior(), again.open()[1].looks(), Book { open: vec![stall, stall], closed: Vec::new() }.fold(&[a]).open().iter().map(Incident::looks).collect::<Vec<_>>()), (2, stall.id(), 2, vec![3, 2]), "reopened once, chained to the newest close; a key open twice finds the first, as the scan did");
    }

    #[test]
    fn incident_record_1_records_and_wires_nothing() {
        let code = include_str!("incident_record.rs").split("\n#[cfg(test)]\nmod tests").next().unwrap();
        for wire in ["std::fs", "std::net", "std::time", "Instant", "client::", "serde", "tokio", "unsafe", "rand::", "std::io", "std::env", "std::process", "print", "Cell<", "sync::", "static mut", concat!("provenance", "_journal"), "Journal::", "Journal {", ": Journal", "-> Journal", "&Journal", "g.undo(", ".check(", "&mut self", "&mut Ledger", " as u", "capacity", "len() as", "counter", "seq", "HashMap", "HashSet", "RandomState", "static", "thread_local", "Once", "RefCell"] {
            assert!(!code.contains(wire), "{wire}");
        }
        assert!(code.contains("pub struct Book {\n    open: Vec<Incident>,\n    closed: Vec<Incident>,\n}"), "a book keeps no index between calls (SH-6)");
        assert!(code.contains("`self_heal::hold` is pub(crate), so no caller outside the crate goes round it.") && include_str!("override_gate.rs").contains("or anything after a close, for the same incident (`why`), on"), "the docs name the seal (D5) and the close (D6)");
        assert_eq!((code.matches("mut").count(), code.matches("clone()").count(), code.matches("pub fn").count(), code.matches("self_heal::hold(").count(), code.matches("HUMAN_ONLY").count(), code.matches("pub(crate) fn").count(), code.matches("observe(").count(), code.matches("g.append(").count(), code.matches("Action::CloseIncident").count(), code.matches("g.entries()").count(), code.matches("rank(actor)").count(), code.matches("Failed::Held").count()), (8, 2, 15, 1, 11, 1, 1, 1, 2, 3, 1, 1), "write-count fingerprint; the one gate write is the close");
        assert_eq!((code.matches(".insert(").count(), code.matches("BTreeSet<").count(), code.matches("BTreeMap<").count(), code.matches(".rev()").count()), (3, 3, 2, 1), "the three index writes, each inside one call (SH-6)");
    }
}
