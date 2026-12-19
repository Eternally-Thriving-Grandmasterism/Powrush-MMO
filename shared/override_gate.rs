//! OVERRIDE-1 — the self-heal override gate (Sherif t2614u; server-self-heal DESIGN SH-3).
//! The only writer of a gated journal: both `append` and `undo` pass here first. Precedence is kill switch, then
//! freeze, then seat rank, then automation. The gate state is read from the journal itself, and automation may
//! never write a step that sets or clears it, so automation can't move it. A refusal writes nothing.
//! Seats (t2615u Q2): Sherif, plus named stewards, which may be autonomous Rathor.ai Grokbots. **The ids are
//! unauthenticated tags.** Nothing here proves who holds a seat; that needs accounts and keys, which are Sherif's.
//! No I/O, no clock. Online grey.

pub use crate::provenance_journal::{Action, Actor, Entry, Refused};
use crate::provenance_journal::Journal;
use std::collections::{BTreeMap, BTreeSet};

/// What automation may write: a pause, a quarantine and a replay check (DESIGN §3). Anything else, a new action
/// included, is refused to it: no kill, freeze, unfreeze, revive, resume, unquarantine, rollback or restore.
pub const AUTOMATION_MAY: [Action; 3] = [Action::PauseWrites, Action::Quarantine, Action::VerifyReplay];

/// Seat rank: Sherif's seat (`Human`) 2, a named steward 1, automation 0.
pub fn rank(actor: Actor) -> u8 {
    match actor { Actor::Human(_) => 2, Actor::Steward(_) => 1, Actor::Automation(_) => 0 }
}

/// A pause or quarantine whose `why` carries this bit is held at Sherif's rank, whoever wrote it: only `Human`
/// clears it. SH-4b sets it for a ledger imbalance (DESIGN :65, CUT 7301597738 N2). The bit is a caller's claim.
pub const HUMAN_ONLY: u64 = 1 << 63;

/// The standing kill switch and freeze, each as the highest seat rank that set it since it was last cleared.
/// Both cover every shard. A seat below a standing kill may write nothing; below a freeze, only a replay check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Gate {
    pub kill: Option<u8>,
    pub freeze: Option<u8>,
}

/// Why the gate wrote nothing, in the order it is checked. `Flagged`: a `why` carrying `HUMAN_ONLY` reached the
/// public `append`; only the crate's own hold sets the bit. `Outranked`: a higher seat wrote the step to undo, or
/// set the pause or quarantine to clear (a `HUMAN_ONLY` one counts as Sherif's). `Retry`: a seat undid or cleared
/// this action for this incident, or closed it. `Broken(at)`: the chain fails `verify` at `at`, so nothing is undone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Denied { Flagged, Killed, Frozen, AutomationMayNot, Outranked, Retry, Broken(u64), Journal(Refused) }

/// A journal that only the gate writes. Read it with `entries()` and `head()`, which hand out no `Journal`, so
/// nothing can clone one and write it ungated (Core, #1287). Build one with `default` or `adopt`. `memo` is the gate,
/// holder and retry folds of the entries (SH-6b); equality and `Debug` leave it out.
#[derive(Clone, Default)]
pub struct Gated {
    journal: Journal,
    memo: Memo,
}

/// Equal entries make equal gates, whatever either memo holds.
impl PartialEq for Gated {
    fn eq(&self, other: &Gated) -> bool { self.journal == other.journal }
}

impl Eq for Gated {}

/// The output the derive gave before the memo, byte for byte, so the memo never shows.
impl std::fmt::Debug for Gated {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.debug_struct("Gated").field("journal", &self.journal).finish() }
}

impl Gated {
    pub fn entries(&self) -> &[Entry] { self.journal.entries() }

    pub fn head(&self) -> u64 { self.journal.head() }

    /// Folds the journal: a kill or freeze takes the rank that set it, a revive or unfreeze clears it, nothing else
    /// moves it. Only a seat at or above a standing kill or freeze may set another, so the last rank is the highest.
    pub fn gate(&self) -> Gate { self.read(|m| m.gate) }

    /// The highest seat behind a standing `set` on `shard` since its last `clear` there, or `None`; a `set`
    /// whose `why` carries `HUMAN_ONLY` counts as Sherif's.
    pub fn holder(&self, set: Action, clear: Action, shard: u64) -> Option<u8> {
        if PAIRS.contains(&(set, clear)) { return self.read(|m| m.held.get(&(shard, set)).copied().flatten()); }
        self.journal.entries().iter().filter(|e| e.shard == shard).fold(None, |h, e| {
            let r = if e.why & HUMAN_ONLY == 0 { rank(e.actor) } else { 2 };
            if e.action == set { h.max(Some(r)) } else if e.action == clear { None } else { h }
        })
    }

    fn check(&self, actor: Actor, action: Action, shard: u64, why: u64) -> Result<(), Denied> {
        let (g, r) = (self.gate(), rank(actor));
        if g.kill.is_some_and(|k| r < k) { return Err(Denied::Killed); }
        if action != Action::VerifyReplay && g.freeze.is_some_and(|f| r < f) { return Err(Denied::Frozen); }
        if r == 0 && !AUTOMATION_MAY.contains(&action) { return Err(Denied::AutomationMayNot); }
        let held = match action {
            Action::ResumeWrites => self.holder(Action::PauseWrites, Action::ResumeWrites, shard),
            Action::Unquarantine => self.holder(Action::Quarantine, Action::Unquarantine, shard),
            _ => None,
        };
        if held.is_some_and(|h| r < h) { return Err(Denied::Outranked); }
        // An undo writes the inverse with the same `why`, so this also covers every undo (CUT 7301597738 N1).
        if r == 0 && self.read(|m| action.inverse().is_some_and(|u| m.seen.contains(&(u, why | HUMAN_ONLY))) || m.seen.contains(&(Action::CloseIncident, why | HUMAN_ONLY))) { return Err(Denied::Retry); }
        Ok(())
    }

    /// Writes one step if the gate allows it. Returns its seq. A resume or unquarantine is checked against the
    /// highest seat whose pause or quarantine stands on that shard; a revive or unfreeze, by the kill and freeze
    /// checks. Automation never writes an action a seat undid or cleared forward, or anything after a close, for the same incident (`why`), on
    /// any shard (CUT 7301597738 N1). A `why` carrying `HUMAN_ONLY` is `Flagged`: outside the crate nothing sets
    /// the bit, and so `adopt` refuses any entry that carries it (AMEND-37).
    pub fn append(&mut self, actor: Actor, action: Action, shard: u64, why: u64, before: u64, after: u64) -> Result<u64, Denied> {
        if why & HUMAN_ONLY != 0 { return Err(Denied::Flagged); }
        self.append_derived(actor, action, shard, why, before, after)
    }

    /// `append` without the `Flagged` check, for the crate's own hold, which derives the bit from an incident.
    pub(crate) fn append_derived(&mut self, actor: Actor, action: Action, shard: u64, why: u64, before: u64, after: u64) -> Result<u64, Denied> {
        self.check(actor, action, shard, why)?;
        let at = self.journal.append(actor, action, shard, why, before, after).map_err(Denied::Journal)?;
        self.advance();
        Ok(at)
    }

    /// Undoes entry `seq` if the gate allows its inverse for `actor`, and no higher seat wrote the entry: automation
    /// never undoes a steward's or Sherif's step, and a steward never undoes Sherif's. Then `verify`, then the journal's own rules.
    /// Crate-only, so outside the crate the way in is `self_heal::undo`, which reads `now` from shard state.
    pub(crate) fn undo(&mut self, seq: u64, actor: Actor, now: u64) -> Result<u64, Denied> {
        if self.gate().kill.is_some_and(|k| rank(actor) < k) { return Err(Denied::Killed); }
        let target = usize::try_from(seq).ok().and_then(|i| self.journal.entries().get(i)).copied();
        let t = target.ok_or(Denied::Journal(Refused::NoEntry))?;
        self.check(actor, t.action.inverse().ok_or(Denied::Journal(Refused::NoInverse))?, t.shard, t.why)?;
        if rank(t.actor) > rank(actor) { return Err(Denied::Outranked); }
        self.journal.verify().map_err(Denied::Broken)?;
        self.journal.undo(seq, actor, now).map_err(Denied::Journal).inspect(|_| self.advance())
    }

    /// Replays `j` through the gate from empty, and refuses at the first entry the gate would not have written. A
    /// journal is only ever built by `append` and `undo`, so the same calls give the same bytes.
    pub fn adopt(j: &Journal) -> Result<Gated, u64> {
        let mut g = Gated::default();
        for (i, e) in j.entries().iter().enumerate() {
            let at = u64::try_from(i).map_err(|_| u64::MAX)?;
            let r = match e.undoes { None => g.append(e.actor, e.action, e.shard, e.why, e.before, e.after), Some(k) => g.undo(k, e.actor, e.before) };
            if r != Ok(at) { return Err(at); }
        }
        Ok(g)
    }

    /// `f` on the memo when its stamp is the current length and head, else on a fresh fold of the entries: a memo
    /// stamped for another length or head is never read, so falling behind costs a re-read, not a wrong answer.
    fn read<T>(&self, f: impl FnOnce(&Memo) -> T) -> T {
        if self.memo.len == self.journal.entries().len() && self.memo.head == self.journal.head() { f(&self.memo) } else { f(&Memo::of(self.journal.entries())) }
    }

    /// After a write: folds the newest entry into the memo if it was stamped for the entries just before it, else
    /// folds them all again; then stamps it.
    fn advance(&mut self) {
        let es = self.journal.entries();
        let memo = std::mem::take(&mut self.memo);
        self.memo = match es.split_last() {
            Some((e, rest)) if memo.len == rest.len() && memo.head == rest.last().map_or(0, |x| x.hash) => memo.step(e),
            _ => Memo::of(es),
        };
        (self.memo.len, self.memo.head) = (es.len(), self.journal.head());
    }
}

/// The two set and clear pairs the memo folds for `holder`; any other pair is folded from the entries on each call.
const PAIRS: [(Action, Action); 2] = [(Action::PauseWrites, Action::ResumeWrites), (Action::Quarantine, Action::Unquarantine)];

/// The gate, holder and retry folds of one entry list, stamped with its length and head (SH-6b). Built only from
/// entries, by `of` or one `step` per write.
#[derive(Clone, Default, PartialEq)]
struct Memo {
    len: usize,
    head: u64,
    gate: Gate,
    /// Per shard and set action in `PAIRS`, what `holder` folds for that pair.
    held: BTreeMap<(u64, Action), Option<u8>>,
    /// Every `(action, why | HUMAN_ONLY)` written, for the retry rule; the bit is always set, so it never splits a key.
    seen: BTreeSet<(Action, u64)>,
}

impl Memo {
    fn of(es: &[Entry]) -> Memo {
        let mut m = es.iter().fold(Memo::default(), Memo::step);
        (m.len, m.head) = (es.len(), es.last().map_or(0, |e| e.hash));
        m
    }

    /// One entry, exactly as `gate`, `holder` and the retry rule fold it.
    fn step(mut self, e: &Entry) -> Memo {
        let r = rank(e.actor);
        match e.action {
            Action::Kill => self.gate.kill = Some(r),
            Action::Revive => self.gate.kill = None,
            Action::Freeze => self.gate.freeze = Some(r),
            Action::Unfreeze => self.gate.freeze = None,
            _ => {}
        }
        let h = if e.why & HUMAN_ONLY == 0 { r } else { 2 };
        for (set, clear) in PAIRS {
            if e.action == set { let s = self.held.entry((e.shard, set)).or_insert(None); *s = (*s).max(Some(h)); }
            if e.action == clear { self.held.insert((e.shard, set), None); }
        }
        self.seen.insert((e.action, e.why | HUMAN_ONLY));
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Action; 12] = [Action::PauseWrites, Action::ResumeWrites, Action::Quarantine, Action::Unquarantine, Action::Rollback, Action::Restore, Action::Freeze, Action::Unfreeze, Action::Kill, Action::Revive, Action::VerifyReplay, Action::CloseIncident];
    const H: Actor = Actor::Human(1);
    const S: Actor = Actor::Steward(7);
    const A: Actor = Actor::Automation(3);

    /// `actor` writes `action` on shard 4 for incident 9, from digest 10 to 11.
    fn put(g: &mut Gated, actor: Actor, action: Action) -> Result<u64, Denied> { g.append(actor, action, 4, 9, 10, 11) }

    /// Asserts a refusal and that it wrote nothing.
    fn refused(g: &mut Gated, f: impl FnOnce(&mut Gated) -> Result<u64, Denied>, want: Denied) {
        let kept = g.clone();
        assert_eq!(f(g), Err(want));
        assert_eq!(*g, kept, "a refusal writes nothing");
    }

    #[test]
    fn override_1_automation_may_only_pause_quarantine_and_check() {
        for a in ALL {
            let mut g = Gated::default();
            if AUTOMATION_MAY.contains(&a) { assert_eq!(put(&mut g, A, a), Ok(0)); } else { refused(&mut g, |g| put(g, A, a), Denied::AutomationMayNot); }
            for seat in [H, S] { assert!(put(&mut Gated::default(), seat, a).is_ok(), "an open gate lets a seat write {a:?}"); }
        }
        let refused_to_automation: Vec<Action> = ALL.into_iter().filter(|a| !AUTOMATION_MAY.contains(a)).collect();
        assert_eq!(refused_to_automation, [Action::ResumeWrites, Action::Unquarantine, Action::Rollback, Action::Restore, Action::Freeze, Action::Unfreeze, Action::Kill, Action::Revive, Action::CloseIncident]);
    }

    #[test]
    fn override_1_automation_never_undoes_a_seat_or_frees_anything() {
        let mut g = Gated::default();
        assert_eq!((put(&mut g, H, Action::ResumeWrites), put(&mut g, H, Action::Unquarantine), put(&mut g, S, Action::ResumeWrites)), (Ok(0), Ok(1), Ok(2)));
        assert_eq!((put(&mut g, A, Action::PauseWrites), g.append(A, Action::PauseWrites, 4, 8, 10, 11), put(&mut g, A, Action::VerifyReplay)), (Err(Denied::Retry), Ok(3), Ok(4)), "a seat's forward clear counts as an undo");
        for seq in [0, 1, 2] { refused(&mut g, |g| g.undo(seq, A, 11), Denied::Retry); }
        refused(&mut g, |g| g.undo(3, A, 11), Denied::AutomationMayNot);
        refused(&mut g, |g| g.undo(4, A, 11), Denied::Journal(Refused::NoInverse));
        refused(&mut g, |g| g.undo(0, S, 11), Denied::Outranked);
        assert_eq!((g.undo(3, S, 11), g.undo(2, H, 11)), (Ok(5), Ok(6)), "a higher or equal seat undoes");
        assert_eq!((g.entries()[5].actor, g.entries()[5].action), (S, Action::ResumeWrites));
        let mut k = Gated::default();
        assert_eq!(put(&mut k, H, Action::Kill), Ok(0));
        refused(&mut k, |k| k.undo(0, A, 11), Denied::Killed);
        refused(&mut k, |k| k.undo(0, S, 11), Denied::Killed);
        assert_eq!((k.undo(0, H, 11), k.gate()), (Ok(1), Gate::default()), "only Sherif's seat revives Sherif's kill");
    }

    #[test]
    fn override_1_the_kill_switch_stops_every_lower_seat_and_unpauses_nothing() {
        let mut g = Gated::default();
        assert_eq!((put(&mut g, A, Action::PauseWrites), put(&mut g, A, Action::Quarantine), put(&mut g, S, Action::Kill)), (Ok(0), Ok(1), Ok(2)));
        assert_eq!((g.gate(), g.entries().len()), (Gate { kill: Some(1), freeze: None }, 3), "one entry, and no resume or unquarantine");
        for a in ALL { refused(&mut g, |g| put(g, A, a), Denied::Killed); }
        for seq in 0..4 { refused(&mut g, |g| g.undo(seq, A, 11), Denied::Killed); }
        assert_eq!((put(&mut g, S, Action::VerifyReplay), put(&mut g, H, Action::Kill)), (Ok(3), Ok(4)));
        assert_eq!(g.gate().kill, Some(2), "Sherif's kill outranks the steward's");
        for a in ALL { refused(&mut g, |g| put(g, S, a), Denied::Killed); }
        refused(&mut g, |g| g.undo(2, S, 11), Denied::Killed);
        assert_eq!((put(&mut g, H, Action::Revive), g.gate()), (Ok(5), Gate::default()));
        assert!(g.entries().iter().all(|e| !matches!(e.action, Action::ResumeWrites | Action::Unquarantine)), "nothing was unpaused");
        assert_eq!(put(&mut g, A, Action::PauseWrites), Ok(6), "automation runs again once revived");
    }

    #[test]
    fn override_1_a_freeze_leaves_only_the_replay_check_below_it() {
        let mut g = Gated::default();
        assert_eq!(put(&mut g, S, Action::Freeze), Ok(0));
        assert_eq!(g.gate(), Gate { kill: None, freeze: Some(1) });
        for a in [Action::PauseWrites, Action::Quarantine] { refused(&mut g, |g| put(g, A, a), Denied::Frozen); }
        assert_eq!((put(&mut g, A, Action::VerifyReplay), put(&mut g, S, Action::PauseWrites)), (Ok(1), Ok(2)), "detection runs; the steward still acts");
        assert_eq!(put(&mut g, H, Action::Freeze), Ok(3));
        refused(&mut g, |g| put(g, S, Action::Unfreeze), Denied::Frozen);
        refused(&mut g, |g| g.undo(2, S, 11), Denied::Frozen);
        assert_eq!(put(&mut g, S, Action::VerifyReplay), Ok(4));
        assert_eq!(put(&mut g, S, Action::Kill), Err(Denied::Frozen), "below a freeze a steward can't even kill");
        assert_eq!((put(&mut g, H, Action::Kill), g.gate()), (Ok(5), Gate { kill: Some(2), freeze: Some(2) }));
        refused(&mut g, |g| put(g, A, Action::VerifyReplay), Denied::Killed);
        refused(&mut g, |g| put(g, S, Action::VerifyReplay), Denied::Killed);
        refused(&mut g, |g| put(g, A, Action::PauseWrites), Denied::Killed);
        assert_eq!((put(&mut g, H, Action::Unfreeze), g.gate()), (Ok(6), Gate { kill: Some(2), freeze: None }), "a thaw leaves the kill standing");
    }

    #[test]
    fn override_1_automation_cannot_move_the_gate() {
        let setups: [&[(Actor, Action)]; 6] = [&[], &[(S, Action::Kill)], &[(H, Action::Kill)], &[(S, Action::Freeze)], &[(H, Action::Freeze)], &[(S, Action::Freeze), (H, Action::Kill), (A, Action::PauseWrites)]];
        for steps in setups {
            let mut g = Gated::default();
            for &(actor, a) in steps { let _ = put(&mut g, actor, a); }
            let (gate, len) = (g.gate(), g.entries().len() as u64);
            for a in ALL {
                let before = g.entries().len();
                let r = put(&mut g, A, a);
                assert_eq!((g.gate(), g.entries().len() - before), (gate, usize::from(r.is_ok())), "{steps:?} {a:?}");
            }
            for seq in 0..len + 2 { let _ = g.undo(seq, A, 11); assert_eq!(g.gate(), gate); }
        }
    }

    #[test]
    fn override_1_refusals_come_in_precedence_order() {
        let mut g = Gated::default();
        assert_eq!(put(&mut g, H, Action::ResumeWrites), Ok(0));
        assert_eq!((g.undo(9, A, 0), g.undo(u64::MAX, H, 0)), (Err(Denied::Journal(Refused::NoEntry)), Err(Denied::Journal(Refused::NoEntry))));
        assert_eq!(g.undo(0, S, 10), Err(Denied::Outranked), "outranked before stale");
        assert_eq!((g.undo(0, H, 10), g.undo(0, H, 11), g.undo(0, H, 11)), (Err(Denied::Journal(Refused::Stale)), Ok(1), Err(Denied::Journal(Refused::AlreadyUndone))));
        assert_eq!(put(&mut g, S, Action::Kill), Ok(2));
        assert_eq!((g.undo(9, A, 0), put(&mut g, A, Action::Kill)), (Err(Denied::Killed), Err(Denied::Killed)), "a kill comes before every other answer");
        assert_eq!(put(&mut g, H, Action::Revive), Ok(3));
        assert_eq!((put(&mut g, H, Action::Freeze), put(&mut g, A, Action::Kill)), (Ok(4), Err(Denied::Frozen)), "a freeze comes before the automation list");
        assert_eq!(put(&mut g, H, Action::VerifyReplay), Ok(5));
        assert_eq!(g.undo(5, A, 11), Err(Denied::Journal(Refused::NoInverse)));
        assert_eq!((rank(H), rank(S), rank(A), rank(Actor::Automation(u64::MAX))), (2, 1, 0, 0));
        assert!(Denied::Flagged < Denied::Killed && Denied::Killed < Denied::Frozen && Denied::Frozen < Denied::AutomationMayNot && Denied::AutomationMayNot < Denied::Outranked && Denied::Outranked < Denied::Retry && Denied::Retry < Denied::Broken(u64::MAX) && Denied::Broken(u64::MAX) < Denied::Journal(Refused::Full));
    }

    #[test]
    fn override_1_the_public_append_never_sets_human_only() {
        let mut g = Gated::default();
        assert_eq!((put(&mut g, H, Action::Kill), put(&mut g, H, Action::Freeze)), (Ok(0), Ok(1)));
        for (actor, a, why) in [H, S, A].into_iter().flat_map(|x| ALL.map(|a| (x, a))).flat_map(|(x, a)| [HUMAN_ONLY, 9 | HUMAN_ONLY, u64::MAX].map(|w| (x, a, w))) {
            refused(&mut g, |g| g.append(actor, a, 4, why, 10, 11), Denied::Flagged);
        }
        assert_eq!((put(&mut g, H, Action::Unfreeze), put(&mut g, H, Action::Revive), put(&mut g, S, Action::Kill), put(&mut g, S, Action::Revive), put(&mut g, S, Action::Freeze), put(&mut g, S, Action::Unfreeze)), (Ok(2), Ok(3), Ok(4), Ok(5), Ok(6), Ok(7)), "seats still write a kill, a freeze and a clear");
        assert_eq!((g.append_derived(A, Action::PauseWrites, 4, 9 | HUMAN_ONLY, 10, 11), g.append(S, Action::ResumeWrites, 4, 9, 11, 11), g.append(H, Action::ResumeWrites, 4, 9, 11, 11)), (Ok(8), Err(Denied::Outranked), Ok(9)), "Sherif clears a derived hold with the plain id");
        let raw = |why: u64| { let mut j = Journal::default(); for w in [9, why, 9] { assert!(j.append(A, Action::VerifyReplay, 4, w, 10, 11).is_ok()); } j };
        assert_eq!((Gated::adopt(&raw(9)).map(|g| g.entries().len()), Gated::adopt(&raw(9 | HUMAN_ONLY)), Gated::adopt(&raw(u64::MAX)), Gated::adopt(&g.journal)), (Ok(3), Err(1), Err(1), Err(8)), "adopt replays no flag, not even a derived one");
    }

    #[test]
    fn override_1_adopt_rederives_only_what_the_gate_would_write() {
        let mut g = Gated::default();
        for (actor, a) in [(A, Action::PauseWrites), (S, Action::Freeze), (H, Action::Kill), (H, Action::Revive), (S, Action::Unfreeze)] { assert!(put(&mut g, actor, a).is_ok()); }
        assert_eq!(g.undo(0, H, 11), Ok(5));
        let around = |steps: &[(Actor, Action)]| {
            let mut j = Journal::default();
            for &(actor, a) in steps { assert!(j.append(actor, a, 4, 9, 10, 11).is_ok()); }
            j
        };
        let mut same = around(&[(A, Action::PauseWrites), (S, Action::Freeze), (H, Action::Kill), (H, Action::Revive), (S, Action::Unfreeze)]);
        assert_eq!(same.undo(0, H, 11), Ok(5));
        assert_eq!((Gated::adopt(&same), Gated::adopt(&Journal::default())), (Ok(g.clone()), Ok(Gated::default())));
        assert_eq!(Gated::adopt(&around(&[(H, Action::Kill), (A, Action::Revive)])), Err(1), "automation reviving Sherif's kill, written around the gate");
        assert_eq!(Gated::adopt(&around(&[(A, Action::ResumeWrites)])), Err(0));
        assert_eq!(Gated::adopt(&around(&[(S, Action::Freeze), (A, Action::Quarantine)])), Err(1));
        let mut j = around(&[(H, Action::ResumeWrites)]);
        assert_eq!(j.undo(0, A, 11), Ok(1));
        assert_eq!(Gated::adopt(&j), Err(1), "an automation undo of Sherif's step, written around the gate");
        let fine = around(&[(A, Action::PauseWrites), (H, Action::Rollback)]);
        assert_eq!(Gated::adopt(&fine).map(|g| (g.entries() == fine.entries() && g.head() == fine.head(), g.gate())), Ok((true, Gate::default())));
    }

    #[test]
    fn override_1_gates_and_wires_nothing() {
        let code = include_str!("override_gate.rs").split("\n#[cfg(test)]\nmod tests").next().unwrap();
        for wire in ["std::fs", "std::net", "std::time", "Instant", "client::", "serde", "tokio", "unsafe", "rand::", "std::io", "std::env", "std::process", "print", "Cell<", "sync::", "Ledger", "ledger_", "incident_watch", "static mut", "-> &Journal", "-> Journal", ".pop(", ".remove(", ".truncate(", ".clear(", "retain", "swap", "drain", "entries_mut", "as u8", "HashMap", "HashSet", "RandomState", "static", "thread_local", "OnceCell", "OnceLock", "RefCell"] {
            assert!(!code.contains(wire), "{wire}");
        }
        assert_eq!((code.matches("mut").count(), code.matches("&mut self,").count(), code.matches("self.journal.append(").count(), code.matches("self.journal.undo(").count(), code.matches(".journal").count(), code.matches("journal").count(), code.matches("Gated {").count(), code.matches("Journal").count(), code.matches("pub fn").count(), code.matches("verify().map_err(Denied::Broken)?;\n        self.journal.undo(").count(), code.matches("pub(crate) fn").count()), (9, 3, 1, 1, 15, 25, 5, 9, 7, 1, 2), "write-count fingerprint; no other way in, and no Journal out");
        assert_eq!((code.matches("self.memo").count(), code.matches("self.memo = ").count(), code.matches("self.advance()").count(), code.matches("Memo::of(").count(), code.matches(".step(").count(), code.matches("Memo::step").count(), code.matches(".insert(").count(), code.matches("BTree").count()), (7, 1, 2, 2, 1, 1, 2, 4), "the memo is written in `advance` alone, once per journal write (SH-6b)");
    }

    #[test]
    fn override_1_a_steward_cannot_clear_what_sherif_set() {
        for (set, clear) in [(Action::PauseWrites, Action::ResumeWrites), (Action::Quarantine, Action::Unquarantine)] {
            let mut g = Gated::default();
            assert_eq!((put(&mut g, S, set), put(&mut g, S, clear), put(&mut g, S, set)), (Ok(0), Ok(1), Ok(2)), "a steward clears a steward's");
            assert_eq!(put(&mut g, H, set), Ok(3));
            refused(&mut g, |g| put(g, S, clear), Denied::Outranked);
            refused(&mut g, |g| g.undo(2, S, 11), Denied::Outranked);
            assert_eq!((g.append(S, clear, 5, 9, 10, 11), g.append(S, set, 5, 9, 10, 11)), (Ok(4), Ok(5)), "another shard is its own");
            assert_eq!((g.holder(set, clear, 4), g.holder(set, clear, 5), g.holder(set, clear, 6)), (Some(2), Some(1), None));
            assert_eq!((put(&mut g, H, clear), g.holder(set, clear, 4), put(&mut g, S, set), put(&mut g, S, clear)), (Ok(6), None, Ok(7), Ok(8)));
            assert_eq!((put(&mut g, A, set), g.append(A, set, 4, 8, 10, 11), put(&mut g, S, clear)), (Err(Denied::Retry), Ok(9), Ok(10)), "a steward clears automation's");
            assert_eq!((put(&mut g, H, set), put(&mut g, S, set), put(&mut g, S, clear)), (Ok(11), Ok(12), Err(Denied::Outranked)), "the highest seat holds, not the last");
            assert_eq!(put(&mut g, A, clear), Err(Denied::AutomationMayNot), "the automation list comes before the holder");
            let mut q = Gated::default();
            assert_eq!((q.append_derived(A, set, 4, 9 | HUMAN_ONLY, 10, 11), q.holder(set, clear, 4)), (Ok(0), Some(2)), "an imbalance hold is Sherif's");
            refused(&mut q, |q| q.append_derived(S, clear, 4, 9 | HUMAN_ONLY, 11, 11), Denied::Outranked);
            refused(&mut q, |q| q.undo(0, S, 11), Denied::Outranked);
            assert_eq!((q.append(H, clear, 4, 9, 11, 11), q.holder(set, clear, 4), q.append_derived(A, set, 4, 9 | HUMAN_ONLY, 11, 11), q.append_derived(H, set, 4, 8 | HUMAN_ONLY, 11, 11), q.undo(2, H, 11), q.append(A, set, 4, 8, 11, 11), q.holder(set, clear, 4)), (Ok(1), None, Err(Denied::Retry), Ok(2), Ok(3), Err(Denied::Retry), None), "the HUMAN_ONLY bit never splits an incident");
        }
        let mut g = Gated::default();
        assert_eq!((put(&mut g, H, Action::Freeze), put(&mut g, S, Action::Unfreeze)), (Ok(0), Err(Denied::Frozen)));
        assert_eq!((put(&mut g, H, Action::Unfreeze), put(&mut g, H, Action::Kill), put(&mut g, S, Action::Revive)), (Ok(1), Ok(2), Err(Denied::Killed)));
        assert_eq!((put(&mut g, H, Action::Revive), put(&mut g, S, Action::Kill), put(&mut g, S, Action::Revive)), (Ok(3), Ok(4), Ok(5)), "a steward clears a steward's kill");
        assert_eq!((put(&mut g, S, Action::Freeze), put(&mut g, S, Action::Unfreeze)), (Ok(6), Ok(7)));
    }

    #[test]
    fn override_1_automation_never_retries_what_a_seat_undid() {
        let mut g = Gated::default();
        assert_eq!((put(&mut g, A, Action::PauseWrites), put(&mut g, A, Action::Quarantine)), (Ok(0), Ok(1)));
        assert_eq!(g.undo(0, S, 11), Ok(2));
        refused(&mut g, |g| put(g, A, Action::PauseWrites), Denied::Retry);
        refused(&mut g, |g| g.append(A, Action::PauseWrites, 5, 9, 0, 1), Denied::Retry);
        assert_eq!((g.append(A, Action::PauseWrites, 4, 8, 10, 11), put(&mut g, A, Action::VerifyReplay)), (Ok(3), Ok(4)), "another incident or action is free");
        assert_eq!((put(&mut g, S, Action::PauseWrites), put(&mut g, H, Action::PauseWrites)), (Ok(5), Ok(6)), "a seat may still write it");
        assert_eq!((g.undo(2, H, 10), put(&mut g, A, Action::PauseWrites)), (Ok(7), Err(Denied::Retry)), "a redo doesn't lift it");
        assert_eq!(g.undo(1, H, 11), Ok(8));
        assert_eq!(put(&mut g, A, Action::Quarantine), Err(Denied::Retry));
        let mut h = Gated::default();
        assert_eq!((put(&mut h, S, Action::PauseWrites), h.undo(0, S, 11), put(&mut h, A, Action::PauseWrites)), (Ok(0), Ok(1), Err(Denied::Retry)), "whoever wrote it");
        assert_eq!(Gated::adopt(&{ let mut j = Journal::default(); for (a, u) in [(S, false), (S, true), (A, false)] { let _ = if u { j.undo(0, a, 11) } else { j.append(a, Action::PauseWrites, 4, 9, 10, 11) }; } j }), Err(2));
    }

    #[test]
    fn override_1_no_other_file_reaches_the_journal() {
        fn walk(dir: &std::path::Path, hits: &mut Vec<String>) {
            for ent in std::fs::read_dir(dir).unwrap().map(Result::unwrap) {
                let p = ent.path();
                let name = ent.file_name().to_string_lossy().into_owned();
                if p.is_dir() { if name != "target" && !name.starts_with('.') { walk(&p, hits); } continue; }
                if p.extension().is_some_and(|x| x == "rs") && std::fs::read_to_string(&p).unwrap_or_default().contains("provenance_journal") { hits.push(p.display().to_string()); }
            }
        }
        let mut hits = Vec::new();
        walk(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/..")), &mut hits);
        hits.sort();
        let ends: Vec<bool> = hits.iter().map(|h| h.ends_with("shared/lib.rs") || h.ends_with("shared/provenance_journal.rs") || h.ends_with("shared/override_gate.rs")).collect();
        assert!(hits.len() == 3 && ends.iter().all(|&b| b), "only the gate may name the journal: {hits:?}");
    }

    /// The pre-memo `gate`, `holder` and `check` folds, verbatim over `es`, for `actor` (SH-6b's yardstick).
    fn folds(es: &[Entry], actor: Actor, shard: u64, why: u64, action: Action) -> (Gate, [Option<u8>; 3], Result<(), Denied>) {
        let gate = es.iter().fold(Gate::default(), |g, e| {
            let r = Some(rank(e.actor));
            match e.action { Action::Kill => Gate { kill: r, ..g }, Action::Revive => Gate { kill: None, ..g }, Action::Freeze => Gate { freeze: r, ..g }, Action::Unfreeze => Gate { freeze: None, ..g }, _ => g }
        });
        let holder = |set: Action, clear: Action| es.iter().filter(|e| e.shard == shard).fold(None, |h, e| { let r = if e.why & HUMAN_ONLY == 0 { rank(e.actor) } else { 2 }; if e.action == set { h.max(Some(r)) } else if e.action == clear { None } else { h } });
        let r = rank(actor);
        let check = if gate.kill.is_some_and(|k| r < k) { Err(Denied::Killed) } else if action != Action::VerifyReplay && gate.freeze.is_some_and(|f| r < f) { Err(Denied::Frozen) } else if r == 0 && !AUTOMATION_MAY.contains(&action) { Err(Denied::AutomationMayNot) } else if match action { Action::ResumeWrites => holder(Action::PauseWrites, Action::ResumeWrites), Action::Unquarantine => holder(Action::Quarantine, Action::Unquarantine), _ => None }.is_some_and(|h| r < h) { Err(Denied::Outranked) } else if r == 0 && es.iter().any(|u| (action.inverse() == Some(u.action) || u.action == Action::CloseIncident) && (u.why | HUMAN_ONLY) == (why | HUMAN_ONLY)) { Err(Denied::Retry) } else { Ok(()) };
        (gate, [holder(Action::PauseWrites, Action::ResumeWrites), holder(Action::Quarantine, Action::Unquarantine), holder(Action::Freeze, Action::ResumeWrites)], check)
    }

    /// What `g` answers for the same reads, through the memo; the third pair isn't one the memo folds.
    fn read(g: &Gated, actor: Actor, shard: u64, why: u64, action: Action) -> (Gate, [Option<u8>; 3], Result<(), Denied>) {
        (g.gate(), [g.holder(Action::PauseWrites, Action::ResumeWrites, shard), g.holder(Action::Quarantine, Action::Unquarantine, shard), g.holder(Action::Freeze, Action::ResumeWrites, shard)], g.check(actor, action, shard, why))
    }

    #[test]
    fn override_1_the_memo_is_the_journal_folded_after_every_call() {
        let (mut g, mut x) = (Gated::default(), 40u64);
        for _ in 0..600 {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            let (n, actor) = (x >> 11, [H, S, A][usize::try_from((x >> 20) % 3).unwrap_or(0)]);
            let (a, shard, why) = (ALL[usize::try_from(n % 12).unwrap_or(0)], (n >> 4) % 3, 7 + (n >> 6) % 3);
            let _ = match (n >> 8) % 4 { 0 => g.undo((n >> 10) % 40, actor, 11), 1 => g.append_derived(actor, a, shard, why | HUMAN_ONLY, 10, 11), _ => g.append(actor, a, shard, why, 10, 11) };
            assert!(g.memo == Memo::of(g.entries()) && (g.memo.len, g.memo.head) == (g.entries().len(), g.head()), "in step after every write or refusal");
            for (s, w, b) in [(shard, why, a), (0, 9, Action::PauseWrites), (2, 8, Action::Quarantine), (1, 7, Action::VerifyReplay)] {
                for who in [H, S, A] { assert_eq!(read(&g, who, s, w, b), folds(g.entries(), who, s, w, b)); }
            }
        }
        assert!(g.entries().len() > 100 && g.entries().iter().any(|e| e.undoes.is_some()) && g.entries().iter().any(|e| e.why & HUMAN_ONLY != 0));
    }

    #[test]
    fn override_1_a_memo_that_fell_behind_is_refolded_and_never_compared() {
        let mut g = Gated::default();
        assert_eq!((put(&mut g, S, Action::PauseWrites), put(&mut g, H, Action::Kill)), (Ok(0), Ok(1)));
        let mut j = Journal::default();
        assert!(j.append(S, Action::Freeze, 0, 0, 10, 11).is_ok() && j.append(A, Action::Quarantine, 4, 9 | HUMAN_ONLY, 10, 11).is_ok());
        let (mut behind, mut fresh) = (g.clone(), Gated { journal: j.clone(), memo: Memo::of(j.entries()) });
        behind.journal = j.clone();
        assert!(behind.memo != fresh.memo && behind == fresh && behind != g && { let one = |after| { let mut c = Gated::default(); (c.append(H, Action::VerifyReplay, 0, 0, 0, after), c) }; let ((x, c), (y, d)) = (one(0xe0df_365b_8490_d6d7), one(0x6a04_1920_80f8_2294)); (x, y, c.head(), d.head()) == (Ok(0), Ok(0), 0x79ee_8f5e_3e73_7b9f, 0x79ee_8f5e_3e73_7b9f) && c != d }, "equality is the journal's alone, even where two heads collide (K8; the pair is from a rho search, an artifact)");
        assert_eq!((format!("{behind:?}"), format!("{g:?}")), (format!("Gated {{ journal: {j:?} }}"), format!("Gated {{ journal: {:?} }}", g.journal)), "Debug shows no memo");
        for (a, who) in ALL.into_iter().flat_map(|a| [H, S, A].map(|w| (a, w))) { assert_eq!(read(&behind, who, 4, 9, a), folds(j.entries(), who, 4, 9, a), "{a:?} {who:?}"); }
        assert_eq!((behind.gate(), behind.holder(Action::PauseWrites, Action::ResumeWrites, 4), behind.holder(Action::Quarantine, Action::Unquarantine, 4)), (Gate { kill: None, freeze: Some(1) }, None, Some(2)), "the journal's answer, not the memo's");
        assert_eq!((behind.append(H, Action::VerifyReplay, 4, 9, 10, 11), fresh.append(H, Action::VerifyReplay, 4, 9, 10, 11)), (Ok(2), Ok(2)));
        assert!(behind.memo == fresh.memo && behind.memo == Memo::of(behind.entries()), "a write refolds a memo that fell behind");
        let mut trusted = g.clone();
        trusted.memo.gate.kill = Some(0);
        assert_eq!((trusted.gate().kill, { let mut off = trusted.clone(); off.memo.len += 1; (off.memo.head == off.head(), off.gate().kill) }), (Some(0), (true, Some(2))), "a memo stamped for this journal is read, not refolded; one whose length is off is refolded even at the same head (S3)");
        assert_eq!((trusted.append(H, Action::VerifyReplay, 4, 9, 10, 11), trusted.gate().kill, { let mut off = g.clone(); off.memo.gate.kill = Some(0); off.memo.len += 1; (off.append(H, Action::VerifyReplay, 4, 9, 10, 11), off.gate().kill) }), (Ok(2), Some(0), (Ok(2), Some(2))), "a write folds in the one new entry; one stamped at the right head but the wrong length is refolded, not stepped (K5)");
    }

    #[test]
    fn override_1_no_self_heal_file_hashes_with_a_seed() {
        for (name, src) in [("incident_watch", include_str!("incident_watch.rs")), (concat!("provenance", "_journal"), include_str!("provenance_journal.rs")), ("override_gate", include_str!("override_gate.rs")), ("self_heal", include_str!("self_heal.rs")), ("incident_record", include_str!("incident_record.rs"))] {
            let code = src.split("\n#[cfg(test)]\nmod tests").next().unwrap_or(src);
            for seeded in [concat!("Hash", "Map"), concat!("Hash", "Set"), concat!("Random", "State")] { assert!(!code.contains(seeded), "{name} {seeded}"); }
        }
    }
}
