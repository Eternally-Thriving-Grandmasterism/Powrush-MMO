//! PROVENANCE-1 — the self-heal journal (Sherif t2614u; server-self-heal DESIGN SH-2).
//! Append-only and hash-chained: each entry records who acted, what was done, why, and the shard's state digest
//! before and after. Undo never erases: it appends the inverse step, and only while the shard still reads the
//! entry's after-digest. The journal records actors and gates none; who may act is SH-3's. No I/O, no clock.
//! The chain hash is FNV-1a 64. It shows accidental corruption, reordering and, against a head kept elsewhere, a
//! cut tail. It is not a seal: whoever can rewrite the journal can recompute every hash. A signed chain needs
//! keys, which are Sherif's. Online grey.

/// Who acted. Ids are not authenticated here: the seat list and sign-in are Sherif's (t2615u Q2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Actor {
    /// A person at the console.
    Human(u64),
    /// A named steward seat, which may be an autonomous Rathor.ai Grokbot (t2615u Q2).
    Steward(u64),
    /// A watchdog rule acting on its own.
    Automation(u64),
}

/// What was done, as an id. Carrying it out is SH-4's; the journal only writes it down. `CloseIncident` closes the
/// incident its `why` names (SH-5c) and changes no shard state; it is last, so no earlier action's tag moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Action { PauseWrites, ResumeWrites, Quarantine, Unquarantine, Rollback, Restore, Freeze, Unfreeze, Kill, Revive, VerifyReplay, CloseIncident }

impl Action {
    /// The step that undoes this one. Every pair is its own inverse; a read-only replay check and a close have none.
    pub fn inverse(self) -> Option<Action> {
        use Action::*;
        match self {
            PauseWrites => Some(ResumeWrites), ResumeWrites => Some(PauseWrites),
            Quarantine => Some(Unquarantine), Unquarantine => Some(Quarantine),
            Rollback => Some(Restore), Restore => Some(Rollback),
            Freeze => Some(Unfreeze), Unfreeze => Some(Freeze),
            Kill => Some(Revive), Revive => Some(Kill),
            VerifyReplay | CloseIncident => None,
        }
    }
}

/// One journal line. `why` is the incident id (SH-5) or a reason code. `before` and `after` are the shard's state
/// digests; for an undo, `after` is the state it returns to, which the caller confirms (SH-4). `undoes` names the
/// entry an undo reverses. `prev` is the previous entry's `hash`, 0 for the first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Entry {
    pub seq: u64,
    pub prev: u64,
    pub actor: Actor,
    pub action: Action,
    pub shard: u64,
    pub why: u64,
    pub before: u64,
    pub after: u64,
    pub undoes: Option<u64>,
    pub hash: u64,
}

impl Entry {
    /// FNV-1a 64 over every field but `hash`, each at a fixed width, with tags for the enums and the `Option`.
    /// Destructured without `..`, so a new field does not compile until it is hashed.
    #[deny(unused_variables)]
    pub fn digest(&self) -> u64 {
        let Entry { seq, prev, actor, action, shard, why, before, after, undoes, hash: _ } = *self;
        let (who, id) = match actor { Actor::Human(i) => (0u8, i), Actor::Steward(i) => (1, i), Actor::Automation(i) => (2, i) };
        let mut b = vec![who, action as u8, u8::from(undoes.is_some())];
        for n in [seq, prev, id, shard, why, before, after, undoes.unwrap_or(0)] { b.extend(n.to_le_bytes()); }
        b.iter().fold(0xcbf2_9ce4_8422_2325, |h, &x| (h ^ u64::from(x)).wrapping_mul(0x0100_0000_01b3))
    }
}

/// Why the journal wrote nothing. A refusal leaves it exactly as it was.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Refused { Full, NoEntry, NoInverse, AlreadyUndone, Stale }

/// The entries, oldest first. Private, so in code only `append` and `undo` add to it, and nothing removes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Journal {
    entries: Vec<Entry>,
}

impl Journal {
    pub fn entries(&self) -> &[Entry] { &self.entries }

    /// The newest hash, 0 when empty. Keep a copy apart from the journal: a cut tail still verifies, but its head differs.
    pub fn head(&self) -> u64 { self.entries.last().map_or(0, |e| e.hash) }

    /// Writes one step by any actor. Returns its seq.
    pub fn append(&mut self, actor: Actor, action: Action, shard: u64, why: u64, before: u64, after: u64) -> Result<u64, Refused> {
        self.push(actor, action, shard, why, before, after, None)
    }

    #[allow(clippy::too_many_arguments)]
    fn push(&mut self, actor: Actor, action: Action, shard: u64, why: u64, before: u64, after: u64, undoes: Option<u64>) -> Result<u64, Refused> {
        let seq = u64::try_from(self.entries.len()).map_err(|_| Refused::Full)?;
        let mut e = Entry { seq, prev: self.head(), actor, action, shard, why, before, after, undoes, hash: 0 };
        e.hash = e.digest();
        self.entries.push(e);
        Ok(seq)
    }

    /// Appends the inverse of entry `seq`, by `actor`, if the shard still reads that entry's after-digest (`now`).
    /// Each entry is undone at most once; an undo is an entry, so it can be undone in turn. Returns the new seq.
    pub fn undo(&mut self, seq: u64, actor: Actor, now: u64) -> Result<u64, Refused> {
        let e = *usize::try_from(seq).ok().and_then(|i| self.entries.get(i)).ok_or(Refused::NoEntry)?;
        let inverse = e.action.inverse().ok_or(Refused::NoInverse)?;
        if self.entries.iter().any(|x| x.undoes == Some(seq)) { return Err(Refused::AlreadyUndone); }
        if now != e.after { return Err(Refused::Stale); }
        self.push(actor, inverse, e.shard, e.why, now, e.before, Some(seq))
    }

    /// Walks the chain from the first entry. `Ok` carries the head; `Err` the index of the first entry whose seq,
    /// `prev` or hash is wrong, or whose undo doesn't mirror an earlier entry not undone before.
    pub fn verify(&self) -> Result<u64, u64> {
        let mut prev = 0;
        let mut undone = std::collections::BTreeSet::new();
        for (i, e) in self.entries.iter().enumerate() {
            let at = u64::try_from(i).map_err(|_| u64::MAX)?;
            let mirrors = match e.undoes {
                None => true,
                Some(k) => k < at && undone.insert(k) && self.entries.get(usize::try_from(k).map_err(|_| at)?).is_some_and(|t| {
                    t.action.inverse() == Some(e.action) && (t.shard, t.why, t.after, t.before) == (e.shard, e.why, e.before, e.after)
                }),
            };
            if e.seq != at || e.prev != prev || e.hash != e.digest() || !mirrors { return Err(at); }
            prev = e.hash;
        }
        Ok(prev)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Action; 12] = [Action::PauseWrites, Action::ResumeWrites, Action::Quarantine, Action::Unquarantine, Action::Rollback, Action::Restore, Action::Freeze, Action::Unfreeze, Action::Kill, Action::Revive, Action::VerifyReplay, Action::CloseIncident];

    /// Three steps on shard 4 for incident 9: a pause, a quarantine, a replay check.
    fn three() -> Journal {
        let mut j = Journal::default();
        assert_eq!(j.append(Actor::Automation(1), Action::PauseWrites, 4, 9, 10, 11), Ok(0));
        assert_eq!(j.append(Actor::Automation(1), Action::Quarantine, 4, 9, 11, 12), Ok(1));
        assert_eq!(j.append(Actor::Steward(7), Action::VerifyReplay, 4, 9, 12, 12), Ok(2));
        j
    }

    #[test]
    fn provenance_1_append_records_who_what_why_and_both_states() {
        assert_eq!((Journal::default().head(), Journal::default().verify()), (0, Ok(0)), "an empty journal");
        let j = three();
        let e = j.entries();
        assert_eq!(e[0], Entry { seq: 0, prev: 0, actor: Actor::Automation(1), action: Action::PauseWrites, shard: 4, why: 9, before: 10, after: 11, undoes: None, hash: e[0].hash });
        assert_eq!((e[0].hash, j.head()), (0xcf3b_585d_511f_7040, 0xb4bb_aae2_e657_a69c), "pinned against the replica's FNV-1a");
        assert!(e.windows(2).all(|p| p[1].prev == p[0].hash) && e.iter().all(|x| x.hash == x.digest()));
        assert_eq!((e.len(), j.head(), j.verify()), (3, e[2].hash, Ok(e[2].hash)));
    }

    #[test]
    fn provenance_1_undo_appends_the_inverse_and_never_erases() {
        let mut j = three();
        let first = j.entries()[..2].to_vec();
        assert_eq!(j.undo(1, Actor::Human(2), 12), Ok(3));
        assert_eq!(j.undo(0, Actor::Steward(7), 11), Ok(4), "an older entry can be undone too, while its after still reads");
        assert_eq!(&j.entries()[..2], &first[..], "undo never touches what it reverses");
        let u = j.entries()[3];
        assert_eq!((u.actor, u.action, u.shard, u.why, u.before, u.after, u.undoes), (Actor::Human(2), Action::Unquarantine, 4, 9, 12, 11, Some(1)));
        assert_eq!(j.undo(3, Actor::Human(2), 11), Ok(5), "an undo can be undone");
        assert_eq!((j.entries()[5].action, j.entries()[5].after, j.entries().len()), (Action::Quarantine, 12, 6));
        assert_eq!((j.undo(1, Actor::Human(2), 12), j.verify()), (Err(Refused::AlreadyUndone), Ok(j.head())), "a redo does not free the original for a second undo");
        assert!(ALL.iter().all(|a| a.inverse().is_none_or(|b| b != *a && b.inverse() == Some(*a))));
        assert_eq!(ALL.iter().filter(|a| a.inverse().is_none()).collect::<Vec<_>>(), [&Action::VerifyReplay, &Action::CloseIncident]);
    }

    #[test]
    fn provenance_1_undo_refuses_and_a_refusal_writes_nothing() {
        let mut j = three();
        let kept = j.clone();
        assert_eq!(j.undo(1, Actor::Human(2), 13), Err(Refused::Stale), "the shard moved on since");
        assert_eq!(j.undo(1, Actor::Human(2), 11), Err(Refused::Stale), "its before is not its after");
        assert_eq!(j.undo(3, Actor::Human(2), 12), Err(Refused::NoEntry));
        assert_eq!(j.undo(u64::MAX, Actor::Human(2), 12), Err(Refused::NoEntry));
        assert_eq!(j.undo(2, Actor::Human(2), 12), Err(Refused::NoInverse), "a replay check has nothing to undo");
        assert_eq!(j, kept, "every refusal left the journal as it was");
        assert_eq!(j.undo(1, Actor::Human(2), 12), Ok(3));
        let kept = j.clone();
        assert_eq!((j.undo(1, Actor::Human(2), 12), j.undo(1, Actor::Steward(3), 99)), (Err(Refused::AlreadyUndone), Err(Refused::AlreadyUndone)), "once, whatever the digest");
        assert_eq!(j, kept);
    }

    #[test]
    fn provenance_1_any_changed_field_breaks_the_chain_at_its_entry() {
        let mut j = three();
        assert_eq!(j.undo(1, Actor::Human(2), 12), Ok(3));
        type Edit = fn(&mut Entry);
        let edits: &[Edit] = &[
            |e| e.seq ^= 1, |e| e.prev ^= 1, |e| e.actor = Actor::Human(1), |e| e.actor = Actor::Steward(1), |e| e.actor = Actor::Automation(8),
            |e| e.action = Action::Kill, |e| e.shard ^= 1 << 63, |e| e.why ^= 1, |e| e.before ^= 1, |e| e.after ^= 1 << 32,
            |e| e.undoes = e.undoes.xor(Some(0)), |e| e.hash ^= 1,
        ];
        for i in 0..4 {
            for (n, edit) in edits.iter().enumerate() {
                let mut bad = j.clone();
                let before = bad.entries[i];
                edit(&mut bad.entries[i]);
                if bad.entries[i] == before { continue; }
                assert_eq!(bad.verify(), Err(i as u64), "entry {i}, edit {n}");
            }
        }
        let mut forged = j.clone();
        forged.entries[3].why = 5;
        forged.entries[3].hash = forged.entries[3].digest();
        assert_eq!(forged.verify(), Err(3), "an undo must keep its target's why");
        let mut forged = j.clone();
        forged.entries[1].after = 99;
        forged.entries[1].hash = forged.entries[1].digest();
        assert_eq!(forged.verify(), Err(2), "a recomputed hash breaks the next entry's prev");
        let mut forged = j.clone();
        forged.entries[1].seq = 7;
        forged.entries[1].hash = forged.entries[1].digest();
        assert_eq!(forged.verify(), Err(1), "a renumbered entry is caught at itself");
        let mut tail = three();
        tail.entries[2].before = 99;
        tail.entries[2].hash = tail.entries[2].digest();
        assert_eq!((tail.verify(), tail.head() != three().head()), (Ok(tail.head()), true), "not a seal: a rewritten last entry verifies; only a head kept apart shows it");
    }

    #[test]
    fn provenance_1_a_cut_or_reordered_journal_is_seen() {
        let j = three();
        let head = j.head();
        let mut cut = j.clone();
        cut.entries.pop();
        assert_eq!((cut.verify(), cut.head() != head), (Ok(cut.head()), true), "a cut tail verifies alone, but its head differs");
        let mut swapped = j.clone();
        swapped.entries.swap(1, 2);
        assert_eq!(swapped.verify(), Err(1));
        let mut gap = j.clone();
        gap.entries.remove(1);
        assert_eq!(gap.verify(), Err(1));
        let mut front = j.clone();
        front.entries.remove(0);
        assert_eq!(front.verify(), Err(0));
    }

    #[test]
    fn provenance_1_an_undo_line_must_mirror_an_earlier_entry_once() {
        let fake = |undoes: u64, action: Action, before: u64, after: u64| {
            let mut j = three();
            assert!(j.push(Actor::Human(2), action, 4, 9, before, after, Some(undoes)).is_ok());
            j.verify()
        };
        assert_eq!(fake(1, Action::Unquarantine, 12, 11), Ok(fake(1, Action::Unquarantine, 12, 11).unwrap()), "the real mirror verifies");
        assert_eq!(fake(1, Action::Revive, 12, 11), Err(3), "the wrong inverse");
        assert_eq!(fake(1, Action::Unquarantine, 12, 10), Err(3), "the wrong return state");
        assert_eq!(fake(1, Action::Unquarantine, 13, 11), Err(3), "the wrong starting state");
        assert_eq!((fake(3, Action::Unquarantine, 12, 11), fake(9, Action::Unquarantine, 12, 11), fake(u64::MAX, Action::Unquarantine, 12, 11)), (Err(3), Err(3), Err(3)), "itself or a later entry");
        assert_eq!(fake(2, Action::Unquarantine, 12, 12), Err(3), "an entry with no inverse");
        let mut twice = three();
        assert_eq!(twice.undo(1, Actor::Human(2), 12), Ok(3));
        assert!(twice.push(Actor::Human(2), Action::Unquarantine, 4, 9, 12, 11, Some(1)).is_ok());
        assert_eq!(twice.verify(), Err(4), "undone twice");
        let mut ahead = three();
        assert!(ahead.push(Actor::Human(2), Action::Unquarantine, 4, 9, 12, 11, Some(4)).is_ok() && ahead.append(Actor::Human(2), Action::Quarantine, 4, 9, 11, 12).is_ok());
        assert_eq!(ahead.verify(), Err(3), "an undo of an entry written after it, even one that mirrors it");
        let mut other = three();
        assert!(other.push(Actor::Human(2), Action::Unquarantine, 5, 9, 12, 11, Some(1)).is_ok());
        assert_eq!(other.verify(), Err(3), "another shard");
    }

    #[test]
    fn provenance_1_records_every_actor_and_gates_none() {
        let mut j = Journal::default();
        for (n, actor) in [Actor::Automation(1), Actor::Steward(7), Actor::Human(2)].into_iter().enumerate() {
            for (k, a) in ALL.into_iter().enumerate() { assert_eq!(j.append(actor, a, 0, 0, 0, 0), Ok((n * 12 + k) as u64), "SH-3 gates; the journal only records"); }
        }
        assert_eq!(j.undo(8, Actor::Automation(1), 0), Ok(36), "automation undoing its own kill is recorded, not refused here");
        let e = j.entries()[0];
        let hashes = [Actor::Human(1), Actor::Steward(1), Actor::Automation(1)].map(|actor| Entry { actor, ..e }.digest());
        assert!(hashes[0] != hashes[1] && hashes[1] != hashes[2] && hashes[0] != hashes[2], "the same id in three seats hashes three ways");
        assert_ne!(Entry { undoes: Some(0), ..e }.digest(), e.digest(), "undoing entry 0 is not the same line as undoing nothing");
        assert!(Actor::Human(u64::MAX) < Actor::Steward(0) && Actor::Steward(u64::MAX) < Actor::Automation(0));
        assert!(ALL.windows(2).all(|p| p[0] < p[1]) && Refused::Full < Refused::Stale);
        assert_eq!(j.verify(), Ok(j.head()));
    }

    #[test]
    fn provenance_1_journals_and_wires_nothing() {
        let code = include_str!("provenance_journal.rs").split("\n#[cfg(test)]\nmod tests").next().unwrap();
        for wire in ["std::fs", "std::net", "std::time", "Instant", "client::", "serde", "tokio", "unsafe", "rand::", "std::io", "std::env", "std::process", "print", "Cell<", "sync::", "Ledger", "ledger_", "incident_watch", "static mut", ".pop(", ".remove(", ".truncate(", ".clear(", "retain", "swap", "drain"] {
            assert!(!code.contains(wire), "{wire}");
        }
        assert_eq!((code.matches("mut").count(), code.matches("&mut self,").count(), code.matches("self.entries").count(), code.matches("*self").count()), (7, 3, 8, 1), "only append and undo write, through push alone; any new write moves a count");
    }
}
