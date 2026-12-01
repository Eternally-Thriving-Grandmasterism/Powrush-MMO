//! INCIDENT-RECORD-1 — the self-heal incident record (Sherif t2614u; server-self-heal DESIGN SH-5).
//! Folds the watchdog's findings into incidents: one per kind, shard and indicator while it stays open, so a stall
//! reported on every look is one incident, not one per look. An id hashes what opened the incident (kind, shard,
//! indicator, tick) and the id of the closed incident it follows, never a clock or a count, so the same findings
//! give the same ids on every run. An id never carries `HUMAN_ONLY`; `why` adds it for a ledger imbalance, so a hold
//! made through `hold` here takes its bit from the record, and no flag changes which incident a `why` names. Every
//! fold and close returns a new book. No I/O, no clock, no storage. Online grey.

use crate::incident_watch::{Finding, Kind};
use crate::incident_watch::{observe, Obs};
use crate::ledger_tx::Ledger;
use crate::override_gate::{Action, Actor, Gated, HUMAN_ONLY};
use crate::self_heal::{self, Failed, Shard};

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

/// The incident id a `why` names, whatever flag rides on it.
pub fn id_of(why: u64) -> u64 { why & !HUMAN_ONLY }

/// FNV-1a 64 over the kind's name, its length, and the shard, indicator and tick of `first`, then `prior`; the top bit
/// is cleared, so an id and a flagged `why` never meet.
fn hash(first: &Finding, prior: u64) -> u64 {
    let name = format!("{:?}", first.kind);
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
        for f in findings {
            match b.open.iter().position(|i| key(&i.first) == key(f)) {
                Some(n) => {
                    let i = &mut b.open[n];
                    i.latest = *f;
                    i.looks = i.looks.saturating_add(1);
                }
                None => {
                    let prior = b.closed.iter().rev().find(|i| key(&i.first) == key(f)).map_or(0, |i| i.id);
                    b.open.push(Incident { id: hash(f, prior), prior, first: *f, latest: *f, looks: 1 });
                }
            }
        }
        b
    }

    /// Folds what the watchdog sees in `window` and `ledger` into a copy. Outside the crate this is the only way a
    /// finding reaches a book, so a caller can't hand in a ledger imbalance it built by hand.
    pub fn look(&self, shard: u64, window: &[Obs], ledger: &Ledger) -> Book { self.fold(&observe(shard, window, ledger)) }

    /// A copy with the open incident `why` names moved to closed; `None` if no open incident has that id.
    pub fn close(&self, why: u64) -> Option<Book> {
        let n = self.open.iter().position(|i| i.id == id_of(why))?;
        let mut b = self.clone();
        b.closed.push(b.open.remove(n));
        Some(b)
    }
}

/// Pauses or quarantines the incident's shard under its id. `self_heal::hold` sets `HUMAN_ONLY` from the incident's
/// own kind, so the bit comes from the record. A caller can still go round this file (see AMEND-36's notes).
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
        let f = found(Kind::LedgerImbalance, 4, 9, 0);
        let b = Book::default().fold(&[f]);
        let first = b.open()[0];
        assert_eq!((b.close(first.id() ^ 1), b.close(first.why()).map(|c| c.open().len())), (None, Some(0)), "close by id or why");
        let shut = b.close(first.id()).unwrap();
        assert_eq!((shut.closed(), shut.close(first.id())), (&[first][..], None), "closed once");
        let again = shut.fold(&[f]).open()[0];
        assert_eq!((again.prior(), again.first(), again.looks()), (first.id(), f, 1), "the same finding, chained to the last");
        assert_ne!(again.id(), first.id(), "a why is never reused for a new incident");
        let third = shut.fold(&[f]).close(again.id()).unwrap().fold(&[f]).open()[0];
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
            assert_eq!(b.close(i.id() | HUMAN_ONLY), b.close(i.id()));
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
        let next = b.close(bad.why()).unwrap().fold(&[found(Kind::LedgerImbalance, 4, 9, 0)]);
        let reopened = *next.open().last().unwrap();
        assert_eq!((hold(&mut g, A, Action::PauseWrites, &reopened, &live), g.holder(Action::PauseWrites, Action::ResumeWrites, 4)), (Ok(4), Some(2)), "a new incident is a new why");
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
        for l in [&fine, &forged] { assert_eq!(Book::default().look(4, &w, l), Book::default().fold(&observe(4, &w, l))); }
        let (a, b) = (Book::default().look(4, &w, &fine), Book::default().look(4, &w, &forged));
        let flagged = |b: &Book| b.open().iter().filter(|i| i.why() & HUMAN_ONLY != 0).copied().collect::<Vec<_>>();
        let bad = flagged(&b);
        assert_eq!((flagged(&a).len(), bad.len(), bad[0].first().kind, b.open().len()), (0, 1, Kind::LedgerImbalance, a.open().len() + 2), "only a ledger the watchdog finds unbalanced flags (it reads halted too)");
        let twice = b.look(4, &w, &forged);
        assert_eq!((twice.open().len(), twice.find(bad[0].why()).map(Incident::looks), twice.find(bad[0].id()).map(Incident::looks)), (b.open().len(), Some(2), Some(2)), "a flag never splits a key");
    }

    #[test]
    fn incident_record_1_records_and_wires_nothing() {
        let code = include_str!("incident_record.rs").split("\n#[cfg(test)]\nmod tests").next().unwrap();
        for wire in ["std::fs", "std::net", "std::time", "Instant", "client::", "serde", "tokio", "unsafe", "rand::", "std::io", "std::env", "std::process", "print", "Cell<", "sync::", "static mut", concat!("provenance", "_journal"), "Journal", "g.append(", "g.undo(", ".check(", "&mut self", "&mut Ledger", " as u", "capacity", "len() as", "counter", "seq"] {
            assert!(!code.contains(wire), "{wire}");
        }
        assert_eq!((code.matches("mut").count(), code.matches("clone()").count(), code.matches("pub fn").count(), code.matches("self_heal::hold(").count(), code.matches("HUMAN_ONLY").count(), code.matches("pub(crate) fn").count(), code.matches("observe(").count()), (4, 2, 15, 1, 6, 1, 1), "write-count fingerprint");
    }
}
