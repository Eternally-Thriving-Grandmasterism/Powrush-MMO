//! OVERRIDE-1 — the self-heal override gate (Sherif t2614u; server-self-heal DESIGN SH-3).
//! The only writer of a gated journal: both `append` and `undo` pass here first. Precedence is kill switch, then
//! freeze, then seat rank, then automation. The gate state is read from the journal itself, and automation may
//! never write a step that sets or clears it, so automation can't move it. A refusal writes nothing.
//! Seats (t2615u Q2): Sherif, plus named stewards, which may be autonomous Rathor.ai Grokbots. **The ids are
//! unauthenticated tags.** Nothing here proves who holds a seat; that needs accounts and keys, which are Sherif's.
//! No I/O, no clock. Online grey.

pub use crate::provenance_journal::{Action, Actor, Entry, Refused};
use crate::provenance_journal::Journal;

/// What automation may write: a pause, a quarantine and a replay check (DESIGN §3). Anything else, a new action
/// included, is refused to it: no kill, freeze, unfreeze, revive, resume, unquarantine, rollback or restore.
pub const AUTOMATION_MAY: [Action; 3] = [Action::PauseWrites, Action::Quarantine, Action::VerifyReplay];

/// Seat rank: Sherif's seat (`Human`) 2, a named steward 1, automation 0.
pub fn rank(actor: Actor) -> u8 {
    match actor { Actor::Human(_) => 2, Actor::Steward(_) => 1, Actor::Automation(_) => 0 }
}

/// The standing kill switch and freeze, each as the highest seat rank that set it since it was last cleared.
/// Both cover every shard. A seat below a standing kill may write nothing; below a freeze, only a replay check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Gate {
    pub kill: Option<u8>,
    pub freeze: Option<u8>,
}

/// Why the gate wrote nothing, in the order it is checked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Denied { Killed, Frozen, AutomationMayNot, Outranked, Journal(Refused) }

/// A journal that only the gate writes. Read it with `journal()`; build one with `default` or `adopt`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Gated {
    journal: Journal,
}

impl Gated {
    pub fn journal(&self) -> &Journal { &self.journal }

    /// Folds the journal: a kill or freeze takes the rank that set it, a revive or unfreeze clears it, nothing else
    /// moves it. Only a seat at or above a standing kill or freeze may set another, so the last rank is the highest.
    pub fn gate(&self) -> Gate {
        self.journal.entries().iter().fold(Gate::default(), |g, e| {
            let r = Some(rank(e.actor));
            match e.action {
                Action::Kill => Gate { kill: r, ..g },
                Action::Revive => Gate { kill: None, ..g },
                Action::Freeze => Gate { freeze: r, ..g },
                Action::Unfreeze => Gate { freeze: None, ..g },
                _ => g,
            }
        })
    }

    fn check(&self, actor: Actor, action: Action) -> Result<(), Denied> {
        let (g, r) = (self.gate(), rank(actor));
        if g.kill.is_some_and(|k| r < k) { return Err(Denied::Killed); }
        if action != Action::VerifyReplay && g.freeze.is_some_and(|f| r < f) { return Err(Denied::Frozen); }
        if r == 0 && !AUTOMATION_MAY.contains(&action) { return Err(Denied::AutomationMayNot); }
        Ok(())
    }

    /// Writes one step if the gate allows it. Returns its seq.
    pub fn append(&mut self, actor: Actor, action: Action, shard: u64, why: u64, before: u64, after: u64) -> Result<u64, Denied> {
        self.check(actor, action)?;
        self.journal.append(actor, action, shard, why, before, after).map_err(Denied::Journal)
    }

    /// Undoes entry `seq` if the gate allows its inverse for `actor`, and no higher seat wrote the entry: automation
    /// never undoes a steward's or Sherif's step, and a steward never undoes Sherif's (a fresh append isn't rank-checked). Then the journal's own rules.
    pub fn undo(&mut self, seq: u64, actor: Actor, now: u64) -> Result<u64, Denied> {
        if self.gate().kill.is_some_and(|k| rank(actor) < k) { return Err(Denied::Killed); }
        let target = usize::try_from(seq).ok().and_then(|i| self.journal.entries().get(i)).copied();
        let t = target.ok_or(Denied::Journal(Refused::NoEntry))?;
        self.check(actor, t.action.inverse().ok_or(Denied::Journal(Refused::NoInverse))?)?;
        if rank(t.actor) > rank(actor) { return Err(Denied::Outranked); }
        self.journal.undo(seq, actor, now).map_err(Denied::Journal)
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
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Action; 11] = [Action::PauseWrites, Action::ResumeWrites, Action::Quarantine, Action::Unquarantine, Action::Rollback, Action::Restore, Action::Freeze, Action::Unfreeze, Action::Kill, Action::Revive, Action::VerifyReplay];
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
        assert_eq!(refused_to_automation, [Action::ResumeWrites, Action::Unquarantine, Action::Rollback, Action::Restore, Action::Freeze, Action::Unfreeze, Action::Kill, Action::Revive]);
    }

    #[test]
    fn override_1_automation_never_undoes_a_seat_or_frees_anything() {
        let mut g = Gated::default();
        assert_eq!((put(&mut g, H, Action::ResumeWrites), put(&mut g, H, Action::Unquarantine), put(&mut g, S, Action::ResumeWrites)), (Ok(0), Ok(1), Ok(2)));
        assert_eq!((put(&mut g, A, Action::PauseWrites), put(&mut g, A, Action::VerifyReplay)), (Ok(3), Ok(4)));
        for seq in [0, 1, 2] { refused(&mut g, |g| g.undo(seq, A, 11), Denied::Outranked); }
        refused(&mut g, |g| g.undo(3, A, 11), Denied::AutomationMayNot);
        refused(&mut g, |g| g.undo(4, A, 11), Denied::Journal(Refused::NoInverse));
        refused(&mut g, |g| g.undo(0, S, 11), Denied::Outranked);
        assert_eq!((g.undo(2, H, 11), g.undo(3, S, 11)), (Ok(5), Ok(6)), "a higher or equal seat undoes");
        assert_eq!((g.journal().entries()[6].actor, g.journal().entries()[6].action), (S, Action::ResumeWrites));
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
        assert_eq!((g.gate(), g.journal().entries().len()), (Gate { kill: Some(1), freeze: None }, 3), "one entry, and no resume or unquarantine");
        for a in ALL { refused(&mut g, |g| put(g, A, a), Denied::Killed); }
        for seq in 0..4 { refused(&mut g, |g| g.undo(seq, A, 11), Denied::Killed); }
        assert_eq!((put(&mut g, S, Action::VerifyReplay), put(&mut g, H, Action::Kill)), (Ok(3), Ok(4)));
        assert_eq!(g.gate().kill, Some(2), "Sherif's kill outranks the steward's");
        for a in ALL { refused(&mut g, |g| put(g, S, a), Denied::Killed); }
        refused(&mut g, |g| g.undo(2, S, 11), Denied::Killed);
        assert_eq!((put(&mut g, H, Action::Revive), g.gate()), (Ok(5), Gate::default()));
        assert!(g.journal().entries().iter().all(|e| !matches!(e.action, Action::ResumeWrites | Action::Unquarantine)), "nothing was unpaused");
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
            let (gate, len) = (g.gate(), g.journal().entries().len() as u64);
            for a in ALL {
                let before = g.journal().entries().len();
                let r = put(&mut g, A, a);
                assert_eq!((g.gate(), g.journal().entries().len() - before), (gate, usize::from(r.is_ok())), "{steps:?} {a:?}");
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
        assert!(Denied::Killed < Denied::Frozen && Denied::Frozen < Denied::AutomationMayNot && Denied::AutomationMayNot < Denied::Outranked && Denied::Outranked < Denied::Journal(Refused::Full));
    }

    #[test]
    fn override_1_adopt_rederives_only_what_the_gate_would_write() {
        let mut g = Gated::default();
        for (actor, a) in [(A, Action::PauseWrites), (S, Action::Freeze), (H, Action::Kill), (H, Action::Revive), (S, Action::Unfreeze)] { assert!(put(&mut g, actor, a).is_ok()); }
        assert_eq!(g.undo(0, H, 11), Ok(5));
        assert_eq!((Gated::adopt(g.journal()), Gated::adopt(&Journal::default())), (Ok(g.clone()), Ok(Gated::default())));
        let around = |steps: &[(Actor, Action)]| {
            let mut j = Journal::default();
            for &(actor, a) in steps { assert!(j.append(actor, a, 4, 9, 10, 11).is_ok()); }
            j
        };
        assert_eq!(Gated::adopt(&around(&[(H, Action::Kill), (A, Action::Revive)])), Err(1), "automation reviving Sherif's kill, written around the gate");
        assert_eq!(Gated::adopt(&around(&[(A, Action::ResumeWrites)])), Err(0));
        assert_eq!(Gated::adopt(&around(&[(S, Action::Freeze), (A, Action::Quarantine)])), Err(1));
        let mut j = around(&[(H, Action::ResumeWrites)]);
        assert_eq!(j.undo(0, A, 11), Ok(1));
        assert_eq!(Gated::adopt(&j), Err(1), "an automation undo of Sherif's step, written around the gate");
        let fine = around(&[(A, Action::PauseWrites), (H, Action::Rollback)]);
        assert_eq!(Gated::adopt(&fine).map(|g| (g.journal() == &fine, g.gate())), Ok((true, Gate::default())));
    }

    #[test]
    fn override_1_gates_and_wires_nothing() {
        let code = include_str!("override_gate.rs").split("\n#[cfg(test)]\nmod tests").next().unwrap();
        for wire in ["std::fs", "std::net", "std::time", "Instant", "client::", "serde", "tokio", "unsafe", "rand::", "std::io", "std::env", "std::process", "print", "Cell<", "sync::", "Ledger", "ledger_", "incident_watch", "static mut", ".pop(", ".remove(", ".truncate(", ".clear(", "retain", "swap", "drain", "entries_mut", "as u8"] {
            assert!(!code.contains(wire), "{wire}");
        }
        assert_eq!((code.matches("mut").count(), code.matches("&mut self,").count(), code.matches("self.journal.append(").count(), code.matches("self.journal.undo(").count(), code.matches(".journal").count(), code.matches("journal").count(), code.matches("Gated {").count()), (3, 2, 1, 1, 5, 16, 2), "write-count fingerprint; no other way in");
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
}
