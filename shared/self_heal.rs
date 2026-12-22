//! REMEDY-1 — the self-heal remedies (Sherif t2614u; server-self-heal DESIGN SH-4, the SH-4b half).
//! Each remedy reads a shard's state and returns a new copy; the state handed in is never changed. Each digests
//! the state itself with `shard_sim::snapshot_digest`, so the journal's before, after and `now` come from state,
//! not a number passed in, and each writes through the override gate only. A replay check builds its replica from
//! a snapshot and a step list, never from the live state. A rollback or a restore needs a seat (the gate refuses
//! automation). The state handed in is the caller's: until a server exists, nothing proves it is the live shard.
//! No I/O, no clock, no storage. Online grey.

use crate::incident_watch::Kind;
use crate::override_gate::{Action, Actor, Denied, Gated, Refused, HUMAN_ONLY};
use crate::shard_climate::ShardClimate;
use crate::shard_sim::{snapshot_digest, ShardSim};
use crate::shard_standing::ShardStanding;
use crate::week_audit::WeekAudit;

/// One shard's state: the three ledgers `snapshot_digest` reads.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Shard {
    pub climate: ShardClimate,
    pub standing: ShardStanding,
    pub week: WeekAudit,
}

impl Shard {
    pub fn digest(&self) -> u64 { snapshot_digest(&self.climate, &self.standing, &self.week) }
}

/// A write a replay can repeat: a sim tick, or one of the climate events `shard_sim`'s replay tests use.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Step { Tick, Take, Mend, Lane, Haul }

/// Why a remedy wrote nothing. `Mismatch`: a state handed in doesn't digest to what it must. `Unreached`: the
/// shard after a remedy doesn't digest to the journal's after. `Held`: a pause or quarantine stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Failed { Gate(Denied), NotAHold, WhyTooWide, Mismatch, Unreached, Held }

/// Plays `steps` on a copy of `from` with a fresh sim, and returns the copy.
pub fn play(from: &Shard, steps: &[Step]) -> Shard {
    let (mut sim, mut s) = (ShardSim::default(), from.clone());
    for step in steps {
        match step {
            Step::Tick => sim.tick(&mut s.climate, &mut s.standing, &mut s.week),
            Step::Take => s.climate.on_glowing_take(),
            Step::Mend => s.climate.on_mend(),
            Step::Lane => s.climate.on_lane(),
            Step::Haul => s.climate.on_haul(),
        }
    }
    s
}

/// `true` while a pause or a quarantine stands on `shard`.
pub fn held(g: &Gated, shard: u64) -> bool {
    g.holder(Action::PauseWrites, Action::ResumeWrites, shard).is_some() || g.holder(Action::Quarantine, Action::Unquarantine, shard).is_some()
}

/// A write: `steps` on a copy of `live`, refused under a standing kill or freeze, then while the shard is held.
/// Reads are never refused.
pub fn write(g: &Gated, shard: u64, live: &Shard, steps: &[Step]) -> Result<Shard, Failed> {
    let stop = g.gate();
    if stop.kill.is_some() { return Err(Failed::Gate(Denied::Killed)); }
    if stop.freeze.is_some() { return Err(Failed::Gate(Denied::Frozen)); }
    if held(g, shard) { return Err(Failed::Held); }
    Ok(play(live, steps))
}

/// Pauses writes on, or quarantines, `shard` for incident `why` of `kind`. The state doesn't change, so before and
/// after are both `live`'s digest. A ledger imbalance sets `HUMAN_ONLY`, so only Sherif's seat clears it.
pub(crate) fn hold(g: &mut Gated, actor: Actor, action: Action, kind: Kind, shard: u64, why: u64, live: &Shard) -> Result<u64, Failed> {
    if !matches!(action, Action::PauseWrites | Action::Quarantine) { return Err(Failed::NotAHold); }
    if why & HUMAN_ONLY != 0 { return Err(Failed::WhyTooWide); }
    let why = if kind == Kind::LedgerImbalance { why | HUMAN_ONLY } else { why };
    let d = live.digest();
    g.append_derived(actor, action, shard, why, d, d).map_err(Failed::Gate)
}

/// Checks `live` against a replica: `steps` replayed on a copy of `from`, the last good snapshot, never on `live`.
/// Journals a replay check with `live`'s digest before and the replica's after; returns its seq and whether they agree.
pub fn verify_replay(g: &mut Gated, actor: Actor, shard: u64, why: u64, live: &Shard, from: &Shard, steps: &[Step]) -> Result<(u64, bool), Failed> {
    let (now, replica) = (live.digest(), play(from, steps).digest());
    let seq = g.append(actor, Action::VerifyReplay, shard, why, now, replica).map_err(Failed::Gate)?;
    Ok((seq, now == replica))
}

/// Rolls `shard` back to `snapshot`, which must digest to `good`, a digest the caller already trusts (a journal or
/// watchdog read). Returns the seq and a copy of `snapshot`.
pub fn rollback(g: &mut Gated, actor: Actor, shard: u64, why: u64, live: &Shard, snapshot: &Shard, good: u64) -> Result<(u64, Shard), Failed> {
    if snapshot.digest() != good { return Err(Failed::Mismatch); }
    let seq = g.append(actor, Action::Rollback, shard, why, live.digest(), good).map_err(Failed::Gate)?;
    Ok((seq, snapshot.clone()))
}

/// Undoes entry `seq`; a rollback's undo is the restore. `now` is `live`'s digest, and `back`, the state to return
/// to, must digest to the entry's before. Checked before the gate, so a mismatch reads first. Returns the seq and
/// a copy of `back`.
pub fn undo(g: &mut Gated, seq: u64, actor: Actor, live: &Shard, back: &Shard) -> Result<(u64, Shard), Failed> {
    let target = usize::try_from(seq).ok().and_then(|i| g.entries().get(i)).copied();
    if target.is_some_and(|t| t.before != back.digest()) { return Err(Failed::Mismatch); }
    let at = g.undo(seq, actor, live.digest()).map_err(Failed::Gate)?;
    Ok((at, back.clone()))
}

/// The re-digest after a remedy: `Ok` only if `now`, the shard as it stands once the copy is in place, digests to
/// entry `seq`'s after. A mismatch is journaled as its own replay check, from that after to `now`'s digest, and is
/// `Unreached`; nothing retries. If the gate refuses that entry, its refusal comes back instead.
pub fn confirm(g: &mut Gated, actor: Actor, seq: u64, now: &Shard) -> Result<(), Failed> {
    let e = usize::try_from(seq).ok().and_then(|i| g.entries().get(i)).copied().ok_or(Failed::Gate(Denied::Journal(Refused::NoEntry)))?;
    let d = now.digest();
    if e.after == d { return Ok(()); }
    g.append(actor, Action::VerifyReplay, e.shard, e.why & !HUMAN_ONLY, e.after, d).map_err(Failed::Gate)?;
    Err(Failed::Unreached)
}

#[cfg(test)]
mod tests {
    use super::*;

    const H: Actor = Actor::Human(1);
    const S: Actor = Actor::Steward(7);
    const A: Actor = Actor::Automation(3);
    const STEPS: [Step; 5] = [Step::Tick, Step::Take, Step::Mend, Step::Lane, Step::Haul];

    /// `shard_sim`'s replay start: a tired hex, everything else at its default.
    fn start() -> Shard {
        Shard { climate: ShardClimate { stress: 0.8, regen: 0.2, ..Default::default() }, ..Default::default() }
    }

    #[test]
    fn remedy_1_writes_run_on_copies_and_stop_while_held() {
        let (live, mut g) = (start(), Gated::default());
        let kept = live.clone();
        let out = write(&g, 4, &live, &STEPS).unwrap();
        assert_eq!((&live, out.digest() == live.digest(), out == play(&live, &STEPS)), (&kept, false, true), "a copy moves; the live state doesn't");
        for (action, clear) in [(Action::PauseWrites, Action::ResumeWrites), (Action::Quarantine, Action::Unquarantine)] {
            assert!(hold(&mut g, A, action, Kind::Stall, 4, 9, &live).is_ok());
            assert_eq!((write(&g, 4, &live, &STEPS), held(&g, 4), held(&g, 5)), (Err(Failed::Held), true, false));
            assert!(write(&g, 5, &live, &[Step::Tick]).is_ok(), "another shard still writes");
            assert!(g.append(S, clear, 4, 9, live.digest(), live.digest()).is_ok());
            assert_eq!(write(&g, 4, &live, &[]), Ok(kept.clone()), "a steward cleared automation's hold");
        }
        assert_eq!(live, kept);
    }

    #[test]
    fn remedy_1_a_kill_or_freeze_refuses_every_shard_write() {
        let (live, mut g) = (start(), Gated::default());
        let d = live.digest();
        for (stop, lift, want) in [(Action::Kill, Action::Revive, Denied::Killed), (Action::Freeze, Action::Unfreeze, Denied::Frozen)] {
            assert!(g.append(S, stop, 0, 0, d, d).is_ok());
            for shard in [0, 4, u64::MAX] { assert_eq!((write(&g, shard, &live, &STEPS), write(&g, shard, &live, &[])), (Err(Failed::Gate(want)), Err(Failed::Gate(want))), "{stop:?} {shard}"); }
            assert!(g.append(S, lift, 0, 0, d, d).is_ok());
            assert_eq!(write(&g, 4, &live, &[]), Ok(live.clone()), "lifted, it writes again");
        }
        assert_eq!((g.append(S, Action::Freeze, 0, 0, d, d), g.append(H, Action::Kill, 0, 0, d, d), write(&g, 4, &live, &[])), (Ok(4), Ok(5), Err(Failed::Gate(Denied::Killed))), "a kill answers before a freeze");
        assert_eq!((g.append(H, Action::Revive, 0, 0, d, d), write(&g, 4, &live, &[])), (Ok(6), Err(Failed::Gate(Denied::Frozen))));
        assert!(hold(&mut g, S, Action::PauseWrites, Kind::Stall, 4, 9, &live).is_ok());
        assert_eq!((write(&g, 4, &live, &[]), g.append(S, Action::Unfreeze, 0, 0, d, d), write(&g, 4, &live, &[])), (Err(Failed::Gate(Denied::Frozen)), Ok(8), Err(Failed::Held)), "then the hold");
    }
    #[test] fn remedy_1_only_self_heal_calls_the_derived_append() { let (mut dirs, mut named) = (vec![std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))], Vec::new()); while let Some(d) = dirs.pop() { for ent in std::fs::read_dir(&d).unwrap().map(Result::unwrap) { let (p, name) = (ent.path(), ent.file_name().to_string_lossy().into_owned()); if p.is_dir() { if name != "target" && !name.starts_with('.') { dirs.push(p); } } else if name.ends_with(".rs") && std::fs::read_to_string(&p).unwrap_or_default().contains("append_derived") { named.push(name); } } } named.sort(); assert_eq!(named, ["override_gate.rs", "self_heal.rs"], "only self_heal.rs calls the derived append"); }
    #[test]
    fn remedy_1_holds_digest_the_state_and_flag_an_imbalance() {
        let live = play(&start(), &STEPS);
        for (kind, flagged) in [(Kind::LedgerImbalance, true), (Kind::DigestDivergence, false), (Kind::Stall, false)] {
            let mut g = Gated::default();
            assert_eq!(hold(&mut g, A, Action::PauseWrites, kind, 4, 9, &live), Ok(0));
            let e = g.entries()[0];
            assert_eq!((e.actor, e.action, e.shard, e.why, e.before, e.after), (A, Action::PauseWrites, 4, if flagged { 9 | HUMAN_ONLY } else { 9 }, live.digest(), live.digest()));
            let steward = g.append(S, Action::ResumeWrites, 4, 9, e.after, e.after);
            assert_eq!(steward.is_ok(), !flagged, "{kind:?}");
            if flagged { assert_eq!((steward, g.append(H, Action::ResumeWrites, 4, 9, e.after, e.after), hold(&mut g, A, Action::PauseWrites, kind, 4, 9, &live), hold(&mut g, A, Action::PauseWrites, Kind::Stall, 4, 9, &live), g.entries().len(), held(&g, 4)), (Err(Denied::Outranked), Ok(1), Err(Failed::Gate(Denied::Retry)), Err(Failed::Gate(Denied::Retry)), 2, false), "only Sherif's seat clears an imbalance pause; a plain-id clear stops its retry like a stall's"); }
            if flagged { assert_eq!((confirm(&mut g, A, 0, &start()), g.entries().last().map(|e| e.why)), (Err(Failed::Unreached), Some(9)), "a miss names the incident by its plain id, so the public append takes it"); }
        }
        let mut g = Gated::default();
        for a in [Action::ResumeWrites, Action::Unquarantine, Action::Rollback, Action::Restore, Action::Freeze, Action::Unfreeze, Action::Kill, Action::Revive, Action::VerifyReplay] {
            assert_eq!(hold(&mut g, H, a, Kind::Stall, 4, 9, &live), Err(Failed::NotAHold));
        }
        assert_eq!((hold(&mut g, H, Action::Quarantine, Kind::Stall, 4, HUMAN_ONLY, &live), hold(&mut g, H, Action::Quarantine, Kind::Stall, 4, u64::MAX, &live)), (Err(Failed::WhyTooWide), Err(Failed::WhyTooWide)));
        assert_eq!((hold(&mut g, A, Action::Quarantine, Kind::LedgerImbalance, 4, HUMAN_ONLY - 1, &live), g.entries()[0].why), (Ok(0), u64::MAX));
        assert_eq!((g.append(H, Action::Kill, 0, 0, 0, 0), hold(&mut g, A, Action::PauseWrites, Kind::Stall, 5, 9, &live), g.entries().len()), (Ok(1), Err(Failed::Gate(Denied::Killed)), 2));
    }

    #[test]
    fn remedy_1_a_replay_comes_from_the_snapshot_never_the_live_state() {
        let from = start();
        let live = play(&from, &STEPS);
        let mut g = Gated::default();
        assert_eq!(verify_replay(&mut g, A, 4, 9, &live, &from, &STEPS), Ok((0, true)));
        assert_eq!((g.entries()[0].action, g.entries()[0].before, g.entries()[0].after), (Action::VerifyReplay, live.digest(), live.digest()));
        let drifted = play(&live, &[Step::Tick]);
        assert_eq!(verify_replay(&mut g, A, 4, 9, &drifted, &from, &STEPS), Ok((1, false)));
        assert_eq!((g.entries()[1].before, g.entries()[1].after), (drifted.digest(), live.digest()), "the replica's digest, not the live one");
        assert_eq!(verify_replay(&mut g, A, 4, 9, &from, &from, &STEPS), Ok((2, false)), "an unreplayed snapshot isn't the live state");
        assert_eq!(verify_replay(&mut g, A, 4, 9, &live, &live, &[]), Ok((3, true)));
        assert_eq!((g.append(H, Action::Freeze, 0, 0, 0, 0), verify_replay(&mut g, A, 4, 9, &live, &from, &STEPS)), (Ok(4), Ok((5, true))), "a replay check runs under a freeze");
    }

    #[test]
    fn remedy_1_a_rollback_needs_a_seat_and_a_trusted_digest() {
        let (good, mut g) = (start(), Gated::default());
        let live = play(&good, &STEPS);
        assert_eq!(rollback(&mut g, A, 4, 9, &live, &good, good.digest()), Err(Failed::Gate(Denied::AutomationMayNot)));
        assert_eq!((rollback(&mut g, S, 4, 9, &live, &live, good.digest()), g.entries().len()), (Err(Failed::Mismatch), 0), "the snapshot must be the trusted one");
        let mut weekly = good.clone();
        weekly.week.tons_moved = 1;
        assert_eq!((rollback(&mut g, S, 4, 9, &live, &weekly, good.digest()), g.entries().len()), (Err(Failed::Mismatch), 0), "the digest covers the week");
        let (seq, back) = rollback(&mut g, S, 4, 9, &live, &good, good.digest()).unwrap();
        let e = g.entries()[0];
        assert_eq!((seq, &back, e.action, e.before, e.after), (0, &good, Action::Rollback, live.digest(), good.digest()));
        assert_eq!((confirm(&mut g, A, 0, &back), confirm(&mut g, A, 3, &back), g.entries().len()), (Ok(()), Err(Failed::Gate(Denied::Journal(Refused::NoEntry))), 1));
        assert_eq!((confirm(&mut g, A, 0, &live), g.entries().len()), (Err(Failed::Unreached), 2), "a miss is journaled, not retried");
        let m = g.entries()[1];
        assert_eq!((m.action, m.shard, m.why, m.before, m.after, m.actor), (Action::VerifyReplay, 4, 9, good.digest(), live.digest(), A));
        assert_eq!((confirm(&mut g, A, 1, &live), g.entries().len()), (Ok(()), 2), "the miss's own after is where the shard is");
        assert_eq!((g.append(H, Action::Kill, 0, 0, 0, 0), confirm(&mut g, A, 0, &live), g.entries().len()), (Ok(2), Err(Failed::Gate(Denied::Killed)), 3), "a refused miss reports the refusal");
        assert_eq!(live, play(&start(), &STEPS), "the live state is untouched");
    }

    #[test]
    fn remedy_1_undo_reads_now_from_the_shard() {
        let (good, mut g) = (start(), Gated::default());
        let live = play(&good, &STEPS);
        assert!(rollback(&mut g, H, 4, 9, &live, &good, good.digest()).is_ok());
        assert_eq!(undo(&mut g, 0, A, &good, &live), Err(Failed::Gate(Denied::AutomationMayNot)), "a restore needs a seat");
        assert_eq!(undo(&mut g, 0, H, &good, &good), Err(Failed::Mismatch), "back must be the pre-rollback state");
        assert_eq!(undo(&mut g, 0, H, &live, &live), Err(Failed::Gate(Denied::Journal(Refused::Stale))), "now comes from the shard handed in");
        assert_eq!(undo(&mut g, 0, H, &good, &live), Ok((1, live.clone())));
        let e = g.entries()[1];
        assert_eq!((e.action, e.before, e.after, e.undoes, confirm(&mut g, A, 1, &live)), (Action::Restore, good.digest(), live.digest(), Some(0), Ok(())));
        assert_eq!((hold(&mut g, A, Action::PauseWrites, Kind::Stall, 4, 8, &live), undo(&mut g, 2, S, &live, &live)), (Ok(2), Ok((3, live.clone()))));
        assert_eq!((undo(&mut g, 9, H, &live, &live), g.entries().len()), (Err(Failed::Gate(Denied::Journal(Refused::NoEntry))), 4));
    }

    #[test]
    fn remedy_1_steps_replay_bit_exact() {
        let from = start();
        let (mut sim, mut s) = (ShardSim::default(), from.clone());
        sim.tick(&mut s.climate, &mut s.standing, &mut s.week);
        s.climate.on_glowing_take();
        s.climate.on_mend();
        s.climate.on_lane();
        s.climate.on_haul();
        assert_eq!((play(&from, &STEPS), play(&from, &[]), play(&play(&from, &STEPS[..2]), &STEPS[2..])), (s.clone(), from.clone(), s));
        let digests: Vec<u64> = STEPS.iter().map(|&st| play(&from, &[st]).digest()).collect();
        assert!(digests.iter().all(|&d| d != from.digest()), "every step moves the state");
        assert_eq!(play(&from, &[Step::Tick, Step::Tick]).climate.updated_at, 2, "each replay starts a fresh sim");
        assert!(STEPS.windows(2).all(|p| p[0] < p[1]));
    }

    #[test]
    fn remedy_1_copies_and_gates_and_wires_nothing() {
        let code = include_str!("self_heal.rs").split("\n#[cfg(test)]\nmod tests").next().unwrap();
        for wire in ["std::fs", "std::net", "std::time", "Instant", "client::", "serde", "tokio", "unsafe", "rand::", "std::io", "std::env", "std::process", "print", "Cell<", "sync::", "ledger_tx", "static mut", concat!("provenance", "_journal"), "Journal {", "&mut Shard", "&mut self", "as u", "capacity", "shard_id"] {
            assert!(!code.contains(wire), "{wire}");
        }
        assert_eq!((code.matches("mut").count(), code.matches("&mut Gated").count(), code.matches("g.append(").count(), code.matches("g.undo(").count(), code.matches("clone()").count(), code.matches(".digest()").count(), code.matches("pub fn").count(), code.matches("pub(crate) fn").count(), code.matches("g.append_derived(").count(), code.matches("g.gate()").count()), (10, 5, 3, 1, 3, 8, 8, 1, 1, 1), "write-count fingerprint");
    }
}
