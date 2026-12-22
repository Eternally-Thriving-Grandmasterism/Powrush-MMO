//! LEDGER-TX-1 — double-entry integer ledger (docs/LAYERED_GAMES_AND_SERVER.md §10 card 8 :784-788; §8 P3 :622-629).
//! Whole Reserve units in `u64`, no floats. A transfer moves value between two accounts and keeps the sum; only the
//! named sources (Take, `challenge_reward`) add and only the named sinks (upkeep, wear, spoilage) remove, so `post`
//! keeps the sum of balances equal to minted minus burned. Ids are caller-chosen: a retry is a no-op, never a second
//! payment. A refused transaction changes nothing, its id included. No caller yet, no clock, no client. Online grey.

use std::collections::BTreeMap;
use serde::{Deserialize, Serialize};

pub type AccountId = u64;

/// P3 :627 transfer tags, plus the named sources and sinks of :624 and :629.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum TxKind { Barter, Credit, Exchange, Commons, Managed, War, InsurancePremium, InsuranceClaim, Take, ChallengeReward, Upkeep, Wear, Spoilage }

impl TxKind {
    /// Which side a kind touches: `(debits an account, credits an account)`. Both is a transfer.
    pub fn sides(self) -> (bool, bool) {
        match self {
            TxKind::Take | TxKind::ChallengeReward => (false, true),
            TxKind::Upkeep | TxKind::Wear | TxKind::Spoilage => (true, false),
            _ => (true, true),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tx {
    pub id: u64,
    pub kind: TxKind,
    pub from: Option<AccountId>,
    pub to: Option<AccountId>,
    pub amount: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Posted { Applied, AlreadyApplied }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TxError { Halted, ZeroAmount, WrongShape, SelfTransfer, PoolMisuse, IdReused, Insufficient, Overflow, OverEmissionCap }

/// One shard's ledger. Fields are private, so in code only `post` moves value. A ledger read back with serde
/// refuses writes until `check` passes, so an unbalanced snapshot can't be written on; `check` is no seal against a consistent edit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ledger {
    balances: BTreeMap<AccountId, u64>,
    applied: BTreeMap<u64, Tx>,
    volume: BTreeMap<TxKind, u128>,
    minted: u128,
    burned: u128,
    pool: AccountId,
    emission_cap: u64,
    cycle_emitted: u64,
    /// Not saved: a ledger read back with serde starts halted.
    #[serde(skip)]
    writable: bool,
}

impl Ledger {
    /// `pool` is the insurance pool account (§3g :201); `emission_cap` bounds `challenge_reward` per cycle (§4.6 :315).
    pub fn new(pool: AccountId, emission_cap: u64) -> Self {
        Self { balances: BTreeMap::new(), applied: BTreeMap::new(), volume: BTreeMap::new(), minted: 0, burned: 0, pool, emission_cap, cycle_emitted: 0, writable: true }
    }

    pub fn balance(&self, a: AccountId) -> u64 { self.balances.get(&a).copied().unwrap_or(0) }
    /// Total moved under one kind, the input the §4.4 transfer mix (:253) needs (P3 :627).
    pub fn volume(&self, k: TxKind) -> u128 { self.volume.get(&k).copied().unwrap_or(0) }
    pub fn cycle_emitted(&self) -> u64 { self.cycle_emitted }
    pub fn is_halted(&self) -> bool { !self.writable }

    /// The P3 :628 invariant: balances sum to minted minus burned. A fresh ledger is writable; after a check, writes
    /// run only if it passed. `post` is refused while halted, so a mismatch `check` finds never clears.
    pub fn check(&mut self) -> bool {
        let sum = self.balances.values().fold(0u128, |s, &b| s.saturating_add(u128::from(b)));
        let ok = self.minted.checked_sub(self.burned) == Some(sum);
        self.writable = ok;
        ok
    }

    /// `check`'s three inputs, read on `&self`, so reading them never halts or reopens the ledger: the balances
    /// summed in `u128` (saturating, as `check` sums), minted, and burned.
    pub fn totals(&self) -> (u128, u128, u128) {
        (self.balances.values().fold(0u128, |s, &b| s.saturating_add(u128::from(b))), self.minted, self.burned)
    }

    /// The per-cycle `challenge_reward` cap (§4.6 :315).
    pub fn emission_cap(&self) -> u64 { self.emission_cap }

    /// This cycle's emission in per-mille of its cap, rounded up so it never reads lower than it is; `None` with a
    /// zero cap, which has nothing to be near.
    pub fn emitted_pm(&self) -> Option<u128> {
        let cap = u128::from(self.emission_cap);
        (cap > 0).then(|| (u128::from(self.cycle_emitted) * 1000).div_ceil(cap))
    }

    /// Opens a new cycle for the `challenge_reward` cap. Nothing else resets.
    pub fn close_cycle(&mut self) { self.cycle_emitted = 0; }

    /// Applies `tx` whole or not at all.
    pub fn post(&mut self, tx: Tx) -> Result<Posted, TxError> {
        if !self.writable { return Err(TxError::Halted); }
        if let Some(seen) = self.applied.get(&tx.id) { return if *seen == tx { Ok(Posted::AlreadyApplied) } else { Err(TxError::IdReused) }; }
        if tx.amount == 0 { return Err(TxError::ZeroAmount); }
        let (debit, credit) = tx.kind.sides();
        if tx.from.is_some() != debit || tx.to.is_some() != credit { return Err(TxError::WrongShape); }
        if debit && credit && tx.from == tx.to { return Err(TxError::SelfTransfer); }
        let insurance = matches!(tx.kind, TxKind::InsurancePremium | TxKind::InsuranceClaim);
        let pool_side = match tx.kind { TxKind::InsurancePremium => tx.to, TxKind::InsuranceClaim => tx.from, _ => None };
        if (insurance && pool_side != Some(self.pool)) || (!insurance && (tx.from == Some(self.pool) || tx.to == Some(self.pool))) { return Err(TxError::PoolMisuse); }
        let emitted = if tx.kind == TxKind::ChallengeReward {
            Some(self.cycle_emitted.checked_add(tx.amount).filter(|&e| e <= self.emission_cap).ok_or(TxError::OverEmissionCap)?)
        } else { None };
        let from_after = match tx.from { Some(a) => Some(self.balance(a).checked_sub(tx.amount).ok_or(TxError::Insufficient)?), None => None };
        let to_after = match tx.to { Some(a) => Some(self.balance(a).checked_add(tx.amount).ok_or(TxError::Overflow)?), None => None };
        if let (Some(a), Some(b)) = (tx.from, from_after) { self.balances.insert(a, b); }
        if let (Some(a), Some(b)) = (tx.to, to_after) { self.balances.insert(a, b); }
        if !debit { self.minted = self.minted.saturating_add(u128::from(tx.amount)); }
        if !credit { self.burned = self.burned.saturating_add(u128::from(tx.amount)); }
        if let Some(e) = emitted { self.cycle_emitted = e; }
        let v = self.volume.entry(tx.kind).or_default();
        *v = v.saturating_add(u128::from(tx.amount));
        self.applied.insert(tx.id, tx);
        Ok(Posted::Applied)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const POOL: AccountId = 0;
    const A: AccountId = 1;
    const B: AccountId = 2;

    fn tx(id: u64, kind: TxKind, from: Option<AccountId>, to: Option<AccountId>, amount: u64) -> Tx {
        Tx { id, kind, from, to, amount }
    }

    /// A ledger where A was paid 1000 by a Take.
    fn funded() -> Ledger {
        let mut l = Ledger::new(POOL, 1000);
        l.post(tx(1, TxKind::Take, None, Some(A), 1000)).unwrap();
        l
    }

    #[test]
    fn ledger_tx_1_transfers_keep_the_sum_and_only_named_kinds_mint_or_burn() {
        let mut l = funded();
        for (i, k) in [TxKind::Barter, TxKind::Credit, TxKind::Exchange, TxKind::Commons, TxKind::Managed, TxKind::War].into_iter().enumerate() {
            l.post(tx(10 + i as u64, k, Some(A), Some(B), 50)).unwrap();
        }
        l.post(tx(20, TxKind::InsurancePremium, Some(B), Some(POOL), 40)).unwrap();
        l.post(tx(21, TxKind::InsuranceClaim, Some(POOL), Some(A), 15)).unwrap();
        assert_eq!((l.balance(A), l.balance(B), l.balance(POOL)), (715, 260, 25), "transfers move value and keep the sum at 1000");
        l.post(tx(30, TxKind::Upkeep, Some(A), None, 7)).unwrap();
        l.post(tx(31, TxKind::Wear, Some(B), None, 3)).unwrap();
        l.post(tx(32, TxKind::Spoilage, Some(B), None, 2)).unwrap();
        l.post(tx(33, TxKind::ChallengeReward, None, Some(B), 100)).unwrap();
        assert_eq!((l.balance(A), l.balance(B), l.balance(POOL)), (708, 355, 25), "sinks burn 12, the reward mints 100");
        assert!(l.check(), "1100 minted - 12 burned = 1088 held");
        assert_eq!((l.volume(TxKind::Barter), l.volume(TxKind::Take), l.volume(TxKind::Upkeep), l.volume(TxKind::Commons)), (50, 1000, 7, 50));
    }

    #[test]
    fn ledger_tx_1_a_retry_never_pays_twice() {
        let mut l = funded();
        let pay = tx(u64::MAX, TxKind::Barter, Some(A), Some(B), 300);
        assert_eq!((l.post(pay), l.post(pay)), (Ok(Posted::Applied), Ok(Posted::AlreadyApplied)));
        assert_eq!((l.balance(A), l.balance(B)), (700, 300), "paid once");
        assert_eq!((l.post(Tx { amount: 301, ..pay }), l.post(Tx { to: Some(3), ..pay })), (Err(TxError::IdReused), Err(TxError::IdReused)), "an id can't be reused for another payment or payee");
        let big = tx(7, TxKind::Barter, Some(B), Some(A), 400);
        assert_eq!(l.post(big), Err(TxError::Insufficient));
        l.post(tx(8, TxKind::Take, None, Some(B), 100)).unwrap();
        assert_eq!(l.post(big), Ok(Posted::Applied), "a refused id was not spent, so the retry goes through");
        assert!(l.check());
    }

    #[test]
    fn ledger_tx_1_no_free_argument_makes_value() {
        let mut l = funded();
        l.post(tx(2, TxKind::InsurancePremium, Some(A), Some(POOL), 100)).unwrap();
        let before = l.clone();
        let refused = [
            (tx(50, TxKind::Barter, Some(A), Some(B), 0), TxError::ZeroAmount),
            (tx(51, TxKind::Barter, Some(A), Some(A), 900), TxError::SelfTransfer),
            (tx(52, TxKind::Take, Some(B), Some(A), 5), TxError::WrongShape),
            (tx(53, TxKind::Upkeep, Some(A), Some(B), 5), TxError::WrongShape),
            (tx(54, TxKind::Commons, Some(A), None, 5), TxError::WrongShape),
            (tx(55, TxKind::Barter, Some(POOL), Some(B), 5), TxError::PoolMisuse),
            (tx(56, TxKind::Take, None, Some(POOL), 5), TxError::PoolMisuse),
            (tx(57, TxKind::InsurancePremium, Some(A), Some(B), 5), TxError::PoolMisuse),
            (tx(58, TxKind::InsuranceClaim, Some(B), Some(A), 5), TxError::PoolMisuse),
            (tx(59, TxKind::InsuranceClaim, Some(POOL), Some(A), 101), TxError::Insufficient),
            (tx(60, TxKind::Wear, Some(B), None, 1), TxError::Insufficient),
            (tx(61, TxKind::Take, None, Some(A), u64::MAX), TxError::Overflow),
        ];
        for (t, e) in refused {
            assert_eq!(l.post(t), Err(e), "{t:?}");
        }
        assert_eq!(l, before, "every refusal left the ledger as it was");
        assert!(l.check() && l.balance(A) + l.balance(POOL) == 1000);
        l.post(tx(62, TxKind::Take, None, Some(B), u64::MAX)).unwrap();
        assert_eq!(l.post(tx(63, TxKind::Take, None, Some(A), u64::MAX - 899)), Err(TxError::Overflow), "900 + (u64::MAX - 899) does not fit");
        assert!(l.check(), "u128 totals hold past u64::MAX");
    }

    #[test]
    fn ledger_tx_1_challenge_reward_never_passes_its_cycle_cap() {
        let mut l = Ledger::new(POOL, 1000);
        let reward = |id, amount| tx(id, TxKind::ChallengeReward, None, Some(A), amount);
        assert_eq!((l.post(reward(1, 600)), l.post(reward(2, 401))), (Ok(Posted::Applied), Err(TxError::OverEmissionCap)));
        assert_eq!((l.post(reward(3, 400)), l.post(reward(4, 1))), (Ok(Posted::Applied), Err(TxError::OverEmissionCap)), "exactly the cap, then nothing");
        assert_eq!((l.cycle_emitted(), l.balance(A)), (1000, 1000), "splitting a reward does not get round the cap");
        l.close_cycle();
        assert_eq!((l.post(reward(2, 401)), l.cycle_emitted()), (Ok(Posted::Applied), 401), "a new cycle; the refused id was not spent");
        let mut wide = Ledger::new(POOL, u64::MAX);
        assert_eq!(wide.post(reward(1, u64::MAX)), Ok(Posted::Applied));
        assert_eq!(wide.post(tx(2, TxKind::ChallengeReward, None, Some(B), 1)), Err(TxError::OverEmissionCap), "the cap counter can't wrap");
        assert!(l.check() && wide.check());
    }

    #[test]
    fn ledger_tx_1_a_mismatch_halts_writes_and_a_snapshot_must_check_first() {
        let mut l = funded();
        let json = serde_json::to_string(&l).unwrap();
        let mut back: Ledger = serde_json::from_str(&json).unwrap();
        assert_eq!(back.post(tx(2, TxKind::Barter, Some(A), Some(B), 1)), Err(TxError::Halted), "unchecked snapshot");
        assert!(back.check());
        assert_eq!(back.post(tx(2, TxKind::Barter, Some(A), Some(B), 1)), Ok(Posted::Applied));
        let mut raw: serde_json::Value = serde_json::from_str(&json).unwrap();
        raw["balances"]["1"] = serde_json::json!(1001);
        let mut forged: Ledger = serde_json::from_value(raw).unwrap();
        assert!(!forged.check() && forged.is_halted(), "one unit out of thin air halts it");
        assert_eq!(forged.post(tx(2, TxKind::Upkeep, Some(A), None, 1)), Err(TxError::Halted));
        assert!(!forged.check() && forged.is_halted(), "the mismatch is still there, so it stays halted");
        assert!(l.check() && !l.is_halted());
        l.post(tx(3, TxKind::Upkeep, Some(A), None, 1)).unwrap();
    }

    #[test]
    fn ledger_tx_1_replay_rebuilds_the_same_ledger() {
        let log = [
            tx(1, TxKind::Take, None, Some(A), 500), tx(2, TxKind::Barter, Some(A), Some(B), 200), tx(2, TxKind::Barter, Some(A), Some(B), 200),
            tx(3, TxKind::Wear, Some(B), None, 900), tx(4, TxKind::Commons, Some(B), Some(A), 50), tx(5, TxKind::Upkeep, Some(A), None, 30),
        ];
        let play = |order: &[usize]| { let mut l = Ledger::new(POOL, 0); for &i in order { let _ = l.post(log[i]); } l };
        let (one, two) = (play(&[0, 1, 2, 3, 4, 5]), play(&[0, 1, 2, 3, 4, 5]));
        assert_eq!(one, two);
        assert_eq!(serde_json::to_string(&one).unwrap(), serde_json::to_string(&two).unwrap(), "byte-identical snapshots");
        assert_eq!((one.balance(A), one.balance(B)), (320, 150));
        assert_eq!(play(&[0, 1, 2, 3, 5, 4]), one, "orders that end in one state read the same");
        assert_ne!(play(&[0, 4, 1, 2, 3, 5]), one, "a commons before B is paid is refused, so the replay differs");
    }
}
