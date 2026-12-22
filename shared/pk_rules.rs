//! PK-RULES-1: world player-kill rules as pure, deterministic integer rules (docs/design/COMBAT_AND_PVP.md §4 to §9;
//! co-direction plan card 7, Q2 b, Q6 b, Q7 a, Q8 a). Stances, zones and safe zones, the Newcomer Aegis and spawn calm,
//! who may hit whom, and what a kill costs the killer and takes from the victim: a small share of carried goods and a
//! small capped share of recent combat XP, moved whole from victim to killer and never created or destroyed.
//! Equipped gear, levels and Reserve are never taken. Guards against self-feeding and alt-feeding work by OWNER, not by
//! account: one owner's accounts never hit each other, share one pair memory and share the daily budgets. An AI account
//! follows the same rules as a human, needs an accountable owner and a per-minute action cap, and its infamy also lands on
//! the owner. In-game goods and XP only; nothing here is, buys or touches real money. Seconds are caller-passed `u64` (no
//! clock), ordered maps only (no hash order), no RNG: the same inputs always give the same outcome.
//! No caller yet, no client UI, no net. Online grey. Every number is a council placeholder open to playtest tuning.

use std::collections::{BTreeMap, BTreeSet};
use serde::{Deserialize, Serialize};
use crate::infamy::{bully_review, kill_gain, Infamy, Mark, BULLY_PROFICIENCY_GAP, BULLY_REVIEW_EXTRA, BULLY_WINDOW_SECS, DAY_SECS, INFAMY_MAX};

// ---- stance words: PROPOSALS (they come from the docs) for Sherif's veto; change a word here and nowhere else ----
pub const STANCE_PASSIVE: &str = "Passive";
pub const STANCE_FRIENDLY: &str = "Friendly";
pub const STANCE_APPREHEND: &str = "Apprehend";
pub const STANCE_HOSTILE: &str = "Hostile";

// ---- numbers (placeholders) ----
pub const SPAWN_CALM_SECS: u64 = 8;
pub const AEGIS_END_PROFICIENCY: u32 = 12;
pub const AEGIS_WILDS_SECS: u64 = 8 * 3600;
pub const AEGIS_MAX_SECS: u64 = 14 * DAY_SECS;
pub const AI_PLAYER_ACTIONS_PER_MIN: u32 = 20;
pub const AI_AGENTS_PER_OWNER: u32 = 2;
/// Per-mille of each taken stack, by the victim's mark. The lawless deep scales it by 3/2.
pub const GOODS_PM_CLEAR: u64 = 30;
pub const GOODS_PM_MARKED: u64 = 80;
pub const GOODS_PM_OUTLAW: u64 = 120;
pub const XP_PM_CLEAR: u64 = 50;
pub const XP_PM_MARKED: u64 = 100;
pub const XP_PM_OUTLAW: u64 = 150;
pub const DEEP_NUM: u64 = 3;
pub const DEEP_DEN: u64 = 2;
pub const TAKE_MAX_STACKS: usize = 3;
pub const TAKE_STACK_CAP: u64 = 40;
pub const TAKE_KILL_GOODS_CAP: u64 = 80;
pub const KILLER_DAY_GOODS_CAP: u64 = 240;
pub const VICTIM_DAY_GOODS_CAP: u64 = 160;
pub const VICTIM_DAY_TAKES_MAX: usize = 3;
pub const XP_KILL_CAP: u64 = 150;
pub const XP_MIN_RECENT: u64 = 20;
pub const KILLER_DAY_XP_CAP: u64 = 450;
pub const VICTIM_DAY_XP_CAP: u64 = 300;
/// A victim who just died has nothing left to take: no second take inside this window, by anyone.
pub const VICTIM_REST_SECS: u64 = 600;
/// One owner may take from one other owner once per day (no corpse camping, no ping-pong).
pub const PAIR_SECS: u64 = DAY_SECS;
/// Each kill opens a debt for 7 real days (N2); the debt ledger itself is a later card.
pub const DEBT_SECS: u64 = 7 * DAY_SECS;
/// Hits on a player pay no XP, so a hit cannot be farmed; only the take moves XP, and it is zero-sum.
pub const PVP_HIT_XP: u64 = 0;
pub fn hit_xp_on_player(_base: u64) -> u64 { PVP_HIT_XP }
pub fn may_register_agent(already_running: u32) -> bool { already_running < AI_AGENTS_PER_OWNER }
pub fn spawn_calm_until(release_at: u64) -> u64 { release_at.saturating_add(SPAWN_CALM_SECS) }

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Stance { Passive, Friendly, Apprehend, Hostile }

impl Stance {
    pub const ALL: [Stance; 4] = [Stance::Passive, Stance::Friendly, Stance::Apprehend, Stance::Hostile];
    pub fn word(self) -> &'static str {
        match self { Stance::Passive => STANCE_PASSIVE, Stance::Friendly => STANCE_FRIENDLY, Stance::Apprehend => STANCE_APPREHEND, Stance::Hostile => STANCE_HOSTILE }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Zone { SanctuaryDome, HomesteadCore, DepthsLanding, ContestedWilds, LawlessDeep, WarInstance, Battleground, Duel }

impl Zone {
    pub const ALL: [Zone; 8] = [Zone::SanctuaryDome, Zone::HomesteadCore, Zone::DepthsLanding, Zone::ContestedWilds, Zone::LawlessDeep, Zone::WarInstance, Zone::Battleground, Zone::Duel];
    /// Dome, core and landing: no player damage, whatever the stance, mark or consent.
    pub fn is_safe(self) -> bool { matches!(self, Zone::SanctuaryDome | Zone::HomesteadCore | Zone::DepthsLanding) }
    /// War, battleground, duel: a frame everyone entered; no infamy, no take, no bounty.
    pub fn is_consented(self) -> bool { matches!(self, Zone::WarInstance | Zone::Battleground | Zone::Duel) }
    pub fn is_world_pk(self) -> bool { matches!(self, Zone::ContestedWilds | Zone::LawlessDeep) }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind { Human, Ai }

/// The Newcomer Aegis (§5.2): ends at proficiency 12, 8 hours in the wilds, a hit on a player, or 14 days. Never refreshed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Aegis { pub began_at: u64, pub wilds_secs: u64, pub struck_player: bool }

pub fn aegis_holds(a: &Aegis, proficiency: u32, now: u64) -> bool {
    !a.struck_player && proficiency < AEGIS_END_PROFICIENCY && a.wilds_secs < AEGIS_WILDS_SECS && now.saturating_sub(a.began_at) < AEGIS_MAX_SECS
}

/// One account in a fight. `owner` is the account that answers for it: a human's own id, or the human behind an AI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Combatant {
    pub account: u64,
    pub owner: u64,
    pub kind: Kind,
    pub stance: Stance,
    pub proficiency: u32,
    pub temper: u32,
    pub aegis: Option<Aegis>,
    pub calm_until: u64,
    pub infamy: Infamy,
}

impl Combatant {
    /// A human answers for themselves (their characters share one owner id); an AI must name a different owner.
    pub fn accountable(&self) -> bool { match self.kind { Kind::Human => true, Kind::Ai => self.owner != self.account } }
    pub fn mark(&self, now: u64) -> Mark { self.infamy.mark(now) }
    pub fn aegis_up(&self, now: u64) -> bool { self.aegis.is_some_and(|a| aegis_holds(&a, self.proficiency, now)) }
    pub fn calm_up(&self, now: u64) -> bool { now < self.calm_until }
}

/// What the caller knows about the moment. Guild, party and friend links are the caller's to compute.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ctx {
    pub zone: Zone,
    pub now: u64,
    pub ceasefire: bool,
    /// Attacker and victim are guild mates, party members or friends.
    pub friendly_link: bool,
    /// They shared a guild or friends list in the last 30 days (bounty and deed anti-farm).
    pub shared_group_30d: bool,
    /// The attacker's player-targeted actions in the last 60 s (only an AI account is held to the cap).
    pub ai_actions_last_min: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal { NoAccountableOwner, SameOwner, Ceasefire, SafeZone, AiRateLimit, SpawnCalm, Aegis, Passive, FriendlyFizzle, NotLegalTarget }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Frame { World, Consented }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hit { pub frame: Frame, pub makes_aggressor: bool, pub ends_attacker_calm: bool, pub ends_attacker_aegis: bool }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict { Allowed(Hit), Refused(Refusal) }

/// The lawless deep makes Passive and Friendly into Apprehend. A player may still choose Hostile.
pub fn effective_stance(zone: Zone, s: Stance) -> Stance {
    if zone == Zone::LawlessDeep && matches!(s, Stance::Passive | Stance::Friendly) { Stance::Apprehend } else { s }
}

/// May `a` damage `v` right now? Pure; the same inputs give the same answer.
pub fn can_hit(a: &Combatant, v: &Combatant, ctx: &Ctx) -> Verdict {
    use Refusal::*;
    let no = |r| Verdict::Refused(r);
    if !a.accountable() { return no(NoAccountableOwner); }
    if a.owner == v.owner { return no(SameOwner); }
    if ctx.ceasefire { return no(Ceasefire); }
    if ctx.zone.is_safe() { return no(SafeZone); }
    if a.kind == Kind::Ai && ctx.ai_actions_last_min >= AI_PLAYER_ACTIONS_PER_MIN { return no(AiRateLimit); }
    if v.calm_up(ctx.now) { return no(SpawnCalm); }
    let ends_calm = a.calm_up(ctx.now);
    if ctx.zone.is_consented() {
        return Verdict::Allowed(Hit { frame: Frame::Consented, makes_aggressor: false, ends_attacker_calm: ends_calm, ends_attacker_aegis: false });
    }
    if v.aegis_up(ctx.now) { return no(Aegis); }
    let vmark = v.mark(ctx.now);
    match effective_stance(ctx.zone, a.stance) {
        Stance::Passive => return no(Passive),
        Stance::Friendly if ctx.friendly_link => return no(FriendlyFizzle),
        Stance::Apprehend if vmark == Mark::Clear => return no(NotLegalTarget),
        _ => {}
    }
    Verdict::Allowed(Hit { frame: Frame::World, makes_aggressor: vmark == Mark::Clear, ends_attacker_calm: ends_calm, ends_attacker_aegis: a.aegis_up(ctx.now) })
}

/// Carried goods (never equipped gear): good id to quantity, plus goods that may never be taken (quest items, goods
/// mid-craft, heraldry in progress).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Carried { stacks: BTreeMap<u32, u64>, protected: BTreeSet<u32> }

impl Carried {
    pub fn new() -> Self { Self::default() }
    pub fn with(mut self, good: u32, qty: u64) -> Self { if qty > 0 { self.stacks.insert(good, qty); } self }
    pub fn protect(mut self, good: u32) -> Self { self.protected.insert(good); self }
    pub fn qty(&self, good: u32) -> u64 { self.stacks.get(&good).copied().unwrap_or(0) }
    pub fn is_protected(&self, good: u32) -> bool { self.protected.contains(&good) }
    pub fn total_units(&self) -> u128 { self.stacks.values().map(|&q| u128::from(q)).sum() }
    pub fn stacks(&self) -> impl Iterator<Item = (u32, u64)> + '_ { self.stacks.iter().map(|(&g, &q)| (g, q)) }
}

/// XP in whole points. `recent_combat` is XP from combat in the last hour; `into_level` is progress inside the current level.
/// Only recent combat XP can be taken, and never more than the progress inside the level, so nobody loses a level.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct XpBook { pub total: u64, pub recent_combat: u64, pub into_level: u64 }

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Take { pub goods: Vec<(u32, u64)>, pub xp: u64 }

impl Take {
    pub fn is_empty(&self) -> bool { self.goods.is_empty() && self.xp == 0 }
    pub fn units(&self) -> u64 { self.goods.iter().map(|&(_, q)| q).sum() }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoTake { VictimJustDied, PairMemory, VictimLossCap, KillerBudget, NothingToTake }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
struct TakeRec { at: u64, killer_owner: u64, victim_owner: u64, units: u64, xp: u64 }

/// What the rules remember between kills. Owner-keyed, so alts share it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct KillMemory {
    takes: Vec<TakeRec>,
    pair_last: Vec<(u64, u64, u64)>,
    deaths: BTreeMap<u64, u64>,
    bully: BTreeMap<u64, Vec<u64>>,
}

impl KillMemory {
    pub fn new() -> Self { Self::default() }
    fn prune(&mut self, now: u64) {
        self.takes.retain(|t| t.at.saturating_add(DAY_SECS) > now);
        self.pair_last.retain(|&(_, _, t)| t.saturating_add(PAIR_SECS) > now);
        self.deaths.retain(|_, &mut t| t.saturating_add(VICTIM_REST_SECS) > now);
        self.bully.retain(|_, log| { log.retain(|&t| t.saturating_add(BULLY_WINDOW_SECS) > now); !log.is_empty() });
    }
    fn day(&self, now: u64, pick: impl Fn(&TakeRec) -> bool) -> (u64, u64, usize) {
        self.takes.iter().filter(|t| t.at.saturating_add(DAY_SECS) > now && pick(t)).fold((0, 0, 0), |(u, x, n), t| (u.saturating_add(t.units), x.saturating_add(t.xp), n + 1))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorldKill {
    pub victim_mark: Mark,
    /// Total added to the killer's infamy (0 when the victim was Aggressor, Marked or Outlaw).
    pub infamy_gain: u32,
    /// The third bully kill in an hour: the gain includes the extra, and a review-log row should be written.
    pub review_mark: bool,
    /// For an AI killer: the owner who answers for it takes the same infamy.
    pub owner_charge: Option<(u64, u32)>,
    pub take: Take,
    pub no_take: Option<NoTake>,
    /// A public bounty may be claimed on this victim (Marked or Outlaw, no shared group, not the killer's own owner).
    pub bounty_claimable: bool,
    pub debt_until: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KillResult { Refused(Refusal), Consented, World(WorldKill) }

fn goods_pm(m: Mark, zone: Zone) -> u64 {
    let base = match m { Mark::Clear | Mark::Aggressor => GOODS_PM_CLEAR, Mark::Marked => GOODS_PM_MARKED, Mark::Outlaw => GOODS_PM_OUTLAW };
    if zone == Zone::LawlessDeep { base * DEEP_NUM / DEEP_DEN } else { base }
}
fn xp_pm(m: Mark, zone: Zone) -> u64 {
    let base = match m { Mark::Clear | Mark::Aggressor => XP_PM_CLEAR, Mark::Marked => XP_PM_MARKED, Mark::Outlaw => XP_PM_OUTLAW };
    if zone == Zone::LawlessDeep { base * DEEP_NUM / DEEP_DEN } else { base }
}

/// What a take is worked out from: who, where, and what the victim carries.
struct TakeFor<'a> { mark: Mark, zone: Zone, goods: &'a Carried, vxp: &'a XpBook, killer_owner: u64, victim_owner: u64, victim_account: u64, now: u64 }

fn compute_take(t: &TakeFor, mem: &KillMemory) -> (Take, Option<NoTake>) {
    let TakeFor { mark: victim_mark, zone, goods, vxp, killer_owner, victim_owner, victim_account, now } = *t;
    let empty = Take::default();
    if mem.deaths.get(&victim_account).is_some_and(|&t| t.saturating_add(VICTIM_REST_SECS) > now) { return (empty, Some(NoTake::VictimJustDied)); }
    if mem.pair_last.iter().any(|&(a, b, t)| (a, b) == (killer_owner, victim_owner) && t.saturating_add(PAIR_SECS) > now) { return (empty, Some(NoTake::PairMemory)); }
    let (v_units, v_xp, v_n) = mem.day(now, |t| t.victim_owner == victim_owner);
    if v_n >= VICTIM_DAY_TAKES_MAX || (v_units >= VICTIM_DAY_GOODS_CAP && v_xp >= VICTIM_DAY_XP_CAP) { return (empty, Some(NoTake::VictimLossCap)); }
    let (k_units, k_xp, _) = mem.day(now, |t| t.killer_owner == killer_owner);
    let goods_room = TAKE_KILL_GOODS_CAP.min(KILLER_DAY_GOODS_CAP.saturating_sub(k_units)).min(VICTIM_DAY_GOODS_CAP.saturating_sub(v_units));
    let xp_room = XP_KILL_CAP.min(KILLER_DAY_XP_CAP.saturating_sub(k_xp)).min(VICTIM_DAY_XP_CAP.saturating_sub(v_xp));
    if goods_room == 0 && xp_room == 0 { return (empty, Some(NoTake::KillerBudget)); }

    let mut order: Vec<(u32, u64)> = goods.stacks().filter(|&(g, _)| !goods.is_protected(g)).collect();
    order.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let pm = goods_pm(victim_mark, zone);
    let mut left = goods_room;
    let mut taken = Vec::new();
    for &(g, q) in order.iter().take(TAKE_MAX_STACKS) {
        let share = u64::try_from(u128::from(q) * u128::from(pm) / 1000).unwrap_or(u64::MAX);
        let n = share.min(TAKE_STACK_CAP).min(left);
        if n > 0 { taken.push((g, n)); left -= n; }
    }
    taken.sort();
    let xp = if vxp.recent_combat < XP_MIN_RECENT { 0 } else {
        let share = u64::try_from(u128::from(vxp.recent_combat) * u128::from(xp_pm(victim_mark, zone)) / 1000).unwrap_or(u64::MAX);
        share.min(XP_KILL_CAP).min(xp_room).min(vxp.into_level).min(vxp.recent_combat)
    };
    let take = Take { goods: taken, xp };
    if take.is_empty() { (take, Some(NoTake::NothingToTake)) } else { (take, None) }
}

/// A kill: the victim is at 0 health in `ctx.zone`. Checks the hit was legal, prices infamy for the killer, and works out
/// the take under every guard. Only a counted world kill writes to `mem`; a refusal or a consented kill changes nothing.
pub fn resolve_kill(killer: &Combatant, victim: &Combatant, ctx: &Ctx, goods: &Carried, vxp: &XpBook, mem: &mut KillMemory) -> KillResult {
    let hit = match can_hit(killer, victim, ctx) { Verdict::Refused(r) => return KillResult::Refused(r), Verdict::Allowed(h) => h };
    if hit.frame == Frame::Consented { return KillResult::Consented; }
    let now = ctx.now;
    mem.prune(now);
    let vmark = victim.mark(now);
    let mut gain = 0;
    let mut review = false;
    if vmark == Mark::Clear {
        gain = kill_gain(killer.proficiency, victim.proficiency, killer.temper, victim.temper);
        if killer.proficiency >= victim.proficiency.saturating_add(BULLY_PROFICIENCY_GAP) {
            review = bully_review(mem.bully.entry(killer.owner).or_default(), now);
            if review { gain += BULLY_REVIEW_EXTRA; }
        }
        gain = gain.min(INFAMY_MAX);
    }
    let (take, no_take) = compute_take(&TakeFor { mark: vmark, zone: ctx.zone, goods, vxp, killer_owner: killer.owner, victim_owner: victim.owner, victim_account: victim.account, now }, mem);
    mem.deaths.insert(victim.account, now);
    if !take.is_empty() {
        mem.takes.push(TakeRec { at: now, killer_owner: killer.owner, victim_owner: victim.owner, units: take.units(), xp: take.xp });
        mem.pair_last.retain(|&(a, b, _)| (a, b) != (killer.owner, victim.owner));
        mem.pair_last.push((killer.owner, victim.owner, now));
    }
    let owner_charge = (killer.kind == Kind::Ai && gain > 0).then_some((killer.owner, gain));
    KillResult::World(WorldKill {
        victim_mark: vmark, infamy_gain: gain, review_mark: review, owner_charge, bounty_claimable: vmark.is_wanted() && !ctx.shared_group_30d,
        debt_until: if take.is_empty() { 0 } else { now.saturating_add(DEBT_SECS) }, take, no_take,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApplyError { VictimShort, KillerOverflow, XpShort, BadTake }

/// Moves a take from victim to killer, whole or not at all. Goods and XP are only moved, never made or lost. Stolen XP
/// raises the killer's total and level progress but is not "recent combat XP", so it cannot be stolen straight back out.
pub fn apply_take(victim: &mut Carried, killer: &mut Carried, vxp: &mut XpBook, kxp: &mut XpBook, take: &Take) -> Result<(), ApplyError> {
    // A take is pub and can be built by hand: its good ids must be strictly ascending (no duplicate row) and no row may be
    // zero, checked before anything moves. compute_take always builds takes this way.
    if take.goods.windows(2).any(|w| w[0].0 >= w[1].0) || take.goods.iter().any(|&(_, n)| n == 0) { return Err(ApplyError::BadTake); }
    for &(g, n) in &take.goods {
        if victim.is_protected(g) || victim.qty(g) < n { return Err(ApplyError::VictimShort); }
        if killer.qty(g).checked_add(n).is_none() { return Err(ApplyError::KillerOverflow); }
    }
    if take.xp > vxp.recent_combat || take.xp > vxp.into_level || take.xp > vxp.total { return Err(ApplyError::XpShort); }
    if kxp.total.checked_add(take.xp).is_none() || kxp.into_level.checked_add(take.xp).is_none() { return Err(ApplyError::KillerOverflow); }
    for &(g, n) in &take.goods {
        let left = victim.qty(g) - n;
        if left == 0 { victim.stacks.remove(&g); } else { victim.stacks.insert(g, left); }
        killer.stacks.insert(g, killer.qty(g) + n);
    }
    vxp.total -= take.xp; vxp.recent_combat -= take.xp; vxp.into_level -= take.xp;
    kxp.total += take.xp; kxp.into_level += take.xp;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infamy::{MARKED_AT, OUTLAW_AT};

    const NOW: u64 = 1_000_000;

    fn rng(seed: &mut u64) -> u64 {
        *seed = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = *seed;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn human(account: u64, owner: u64) -> Combatant {
        Combatant { account, owner, kind: Kind::Human, stance: Stance::Hostile, proficiency: 10, temper: 1, aegis: None, calm_until: 0, infamy: Infamy::new(0) }
    }
    fn ai(account: u64, owner: u64) -> Combatant { Combatant { kind: Kind::Ai, ..human(account, owner) } }
    fn with_infamy(mut c: Combatant, n: u32) -> Combatant { c.infamy = Infamy::new(n); c }
    fn aggressor(mut c: Combatant) -> Combatant { c.infamy.flag_aggressor(NOW - 10); c }
    fn ctx(zone: Zone) -> Ctx { Ctx { zone, now: NOW, ceasefire: false, friendly_link: false, shared_group_30d: false, ai_actions_last_min: 0 } }
    fn bag() -> Carried { Carried::new().with(1, 100).with(2, 50).with(3, 10).with(4, 400) }
    fn xp() -> XpBook { XpBook { total: 10_000, recent_combat: 1000, into_level: 800 } }
    fn world(r: KillResult) -> WorldKill { match r { KillResult::World(w) => w, o => panic!("not a world kill: {o:?}") } }
    fn victims() -> [(Mark, Combatant); 4] {
        [(Mark::Clear, human(2, 2)), (Mark::Aggressor, aggressor(human(2, 2))), (Mark::Marked, with_infamy(human(2, 2), MARKED_AT)), (Mark::Outlaw, with_infamy(human(2, 2), OUTLAW_AT))]
    }

    #[test]
    fn the_stance_table_decides_who_a_player_may_hit_in_the_wilds() {
        for (mark, v) in victims() {
            assert_eq!(v.mark(NOW), mark);
            for s in Stance::ALL {
                let a = Combatant { stance: s, ..human(1, 1) };
                let got = can_hit(&a, &v, &ctx(Zone::ContestedWilds));
                let want = match s {
                    Stance::Passive => Verdict::Refused(Refusal::Passive),
                    Stance::Apprehend if mark == Mark::Clear => Verdict::Refused(Refusal::NotLegalTarget),
                    _ => Verdict::Allowed(Hit { frame: Frame::World, makes_aggressor: mark == Mark::Clear, ends_attacker_calm: false, ends_attacker_aegis: false }),
                };
                assert_eq!(got, want, "{} vs {}", s.word(), mark.word());
            }
        }
    }

    #[test]
    fn friendly_fizzles_on_a_linked_player_but_hostile_does_not_and_a_clear_stranger_still_flags() {
        let c = Ctx { friendly_link: true, ..ctx(Zone::ContestedWilds) };
        let f = Combatant { stance: Stance::Friendly, ..human(1, 1) };
        assert_eq!(can_hit(&f, &human(2, 2), &c), Verdict::Refused(Refusal::FriendlyFizzle));
        assert!(matches!(can_hit(&f, &human(2, 2), &ctx(Zone::ContestedWilds)), Verdict::Allowed(Hit { makes_aggressor: true, .. })));
        assert!(matches!(can_hit(&human(1, 1), &human(2, 2), &c), Verdict::Allowed(_)), "Hostile has no friends list");
    }

    #[test]
    fn the_lawless_deep_turns_passive_and_friendly_into_apprehend_and_hostile_stays_hostile() {
        assert_eq!(effective_stance(Zone::LawlessDeep, Stance::Passive), Stance::Apprehend);
        assert_eq!(effective_stance(Zone::LawlessDeep, Stance::Friendly), Stance::Apprehend);
        assert_eq!(effective_stance(Zone::LawlessDeep, Stance::Hostile), Stance::Hostile);
        assert_eq!(effective_stance(Zone::ContestedWilds, Stance::Passive), Stance::Passive);
        let p = Combatant { stance: Stance::Passive, ..human(1, 1) };
        let deep = ctx(Zone::LawlessDeep);
        assert_eq!(can_hit(&p, &human(2, 2), &deep), Verdict::Refused(Refusal::NotLegalTarget), "hunts marks, never a Clear person");
        assert!(matches!(can_hit(&p, &with_infamy(human(2, 2), OUTLAW_AT), &deep), Verdict::Allowed(Hit { makes_aggressor: false, .. })));
    }

    #[test]
    fn safe_zones_refuse_every_hit_whatever_the_stance_mark_aegis_kind_or_link() {
        let mut seed = 5;
        for zone in [Zone::SanctuaryDome, Zone::HomesteadCore, Zone::DepthsLanding] {
            assert!(zone.is_safe() && !zone.is_world_pk() && !zone.is_consented());
            for s in Stance::ALL {
                for (_, v) in victims() {
                    for kind in [Kind::Human, Kind::Ai] {
                        let a = Combatant { stance: s, kind, ..human(1, if kind == Kind::Ai { 9 } else { 1 }) };
                        let c = Ctx { friendly_link: rng(&mut seed).is_multiple_of(2), ..ctx(zone) };
                        assert_eq!(can_hit(&a, &v, &c), Verdict::Refused(Refusal::SafeZone), "{zone:?} {} {}", s.word(), v.mark(NOW).word());
                        assert_eq!(resolve_kill(&a, &v, &c, &bag(), &xp(), &mut KillMemory::new()), KillResult::Refused(Refusal::SafeZone));
                    }
                }
            }
        }
        assert!(Zone::ALL.iter().all(|z| [z.is_safe(), z.is_world_pk(), z.is_consented()].iter().filter(|b| **b).count() == 1), "every zone is exactly one kind");
    }

    #[test]
    fn a_ceasefire_stands_player_damage_down_in_the_world_and_in_a_war_instance() {
        for z in [Zone::ContestedWilds, Zone::LawlessDeep, Zone::WarInstance, Zone::Battleground, Zone::Duel] {
            let c = Ctx { ceasefire: true, ..ctx(z) };
            assert_eq!(can_hit(&human(1, 1), &human(2, 2), &c), Verdict::Refused(Refusal::Ceasefire), "{z:?}");
        }
    }

    #[test]
    fn consented_frames_cost_no_infamy_take_nothing_open_no_bounty_and_leave_memory_untouched() {
        for z in [Zone::WarInstance, Zone::Battleground, Zone::Duel] {
            let (mut mem, before) = (KillMemory::new(), KillMemory::new());
            let mut big = human(1, 1);
            big.proficiency = 40;
            let r = resolve_kill(&big, &with_infamy(human(2, 2), OUTLAW_AT), &ctx(z), &bag(), &xp(), &mut mem);
            assert_eq!(r, KillResult::Consented, "{z:?}");
            assert_eq!(mem, before);
        }
    }

    #[test]
    fn the_aegis_ends_at_proficiency_12_eight_wilds_hours_a_hit_or_14_days_and_is_never_refreshed() {
        let a = Aegis { began_at: 0, wilds_secs: 0, struck_player: false };
        assert!(aegis_holds(&a, 11, 100));
        assert!(!aegis_holds(&a, 12, 100));
        assert!(aegis_holds(&Aegis { wilds_secs: AEGIS_WILDS_SECS - 1, ..a }, 11, 100));
        assert!(!aegis_holds(&Aegis { wilds_secs: AEGIS_WILDS_SECS, ..a }, 11, 100));
        assert!(!aegis_holds(&Aegis { struck_player: true, ..a }, 1, 100));
        assert!(aegis_holds(&a, 1, AEGIS_MAX_SECS - 1));
        assert!(!aegis_holds(&a, 1, AEGIS_MAX_SECS));
        assert!(!aegis_holds(&a, 1, u64::MAX), "no overflow, never refreshed");
    }

    #[test]
    fn an_aegis_victim_cannot_be_hit_in_the_wilds_or_the_deep_and_hitting_ends_the_attackers_own() {
        let mut v = human(2, 2);
        v.aegis = Some(Aegis { began_at: NOW - 100, wilds_secs: 0, struck_player: false });
        for z in [Zone::ContestedWilds, Zone::LawlessDeep] {
            assert_eq!(can_hit(&human(1, 1), &v, &ctx(z)), Verdict::Refused(Refusal::Aegis), "{z:?}");
        }
        v.proficiency = 12;
        assert!(matches!(can_hit(&human(1, 1), &v, &ctx(Zone::ContestedWilds)), Verdict::Allowed(_)), "the Aegis ended at proficiency 12");
        let mut a = human(1, 1);
        a.aegis = Some(Aegis { began_at: NOW - 100, wilds_secs: 0, struck_player: false });
        assert!(matches!(can_hit(&a, &human(2, 2), &ctx(Zone::ContestedWilds)), Verdict::Allowed(Hit { ends_attacker_aegis: true, .. })));
    }

    #[test]
    fn spawn_calm_lasts_8_seconds_and_attacking_ends_it_early() {
        assert_eq!(spawn_calm_until(100), 108);
        let mut v = human(2, 2);
        v.calm_until = spawn_calm_until(NOW - 3);
        assert_eq!(can_hit(&human(1, 1), &v, &ctx(Zone::ContestedWilds)), Verdict::Refused(Refusal::SpawnCalm));
        v.calm_until = NOW;
        assert!(matches!(can_hit(&human(1, 1), &v, &ctx(Zone::ContestedWilds)), Verdict::Allowed(_)));
        let mut a = human(1, 1);
        a.calm_until = NOW + 5;
        assert!(matches!(can_hit(&a, &human(2, 2), &ctx(Zone::ContestedWilds)), Verdict::Allowed(Hit { ends_attacker_calm: true, .. })));
    }

    #[test]
    fn accounts_of_one_owner_never_hit_each_other_in_any_zone() {
        for z in Zone::ALL {
            assert_eq!(can_hit(&human(1, 7), &human(2, 7), &ctx(z)), Verdict::Refused(Refusal::SameOwner), "{z:?}");
        }
        assert_eq!(can_hit(&ai(5, 7), &human(2, 7), &ctx(Zone::ContestedWilds)), Verdict::Refused(Refusal::SameOwner), "an agent never hits its own owner's characters");
    }

    #[test]
    fn an_ai_account_needs_an_accountable_owner_and_stays_under_the_action_cap() {
        assert!(ai(5, 7).accountable() && !ai(5, 5).accountable() && human(1, 1).accountable());
        assert_eq!(can_hit(&ai(5, 5), &human(2, 2), &ctx(Zone::ContestedWilds)), Verdict::Refused(Refusal::NoAccountableOwner));
        let under = Ctx { ai_actions_last_min: AI_PLAYER_ACTIONS_PER_MIN - 1, ..ctx(Zone::ContestedWilds) };
        let over = Ctx { ai_actions_last_min: AI_PLAYER_ACTIONS_PER_MIN, ..ctx(Zone::ContestedWilds) };
        assert!(matches!(can_hit(&ai(5, 7), &human(2, 2), &under), Verdict::Allowed(_)));
        assert_eq!(can_hit(&ai(5, 7), &human(2, 2), &over), Verdict::Refused(Refusal::AiRateLimit));
        assert!(matches!(can_hit(&human(1, 1), &human(2, 2), &over), Verdict::Allowed(_)), "the input layer caps a human; this cap is the agent's");
        assert!(may_register_agent(0) && may_register_agent(1) && !may_register_agent(2) && !may_register_agent(9));
    }

    fn rand_case(seed: &mut u64) -> (Combatant, Combatant, Ctx, Carried, XpBook) {
        let zones = [Zone::ContestedWilds, Zone::LawlessDeep, Zone::ContestedWilds, Zone::LawlessDeep, Zone::Duel, Zone::SanctuaryDome];
        let mut k = human(1, 1);
        k.proficiency = (rng(seed) % 40) as u32;
        k.temper = (rng(seed) % 5) as u32;
        let mut v = with_infamy(human(2, 2), [0, 0, 50, 100, 200, 300, 500][(rng(seed) % 7) as usize]);
        v.proficiency = (rng(seed) % 40) as u32;
        v.temper = (rng(seed) % 5) as u32;
        let c = ctx(zones[(rng(seed) % zones.len() as u64) as usize]);
        let mut bag = Carried::new();
        for g in 0..(rng(seed) % 7) as u32 {
            let q = match rng(seed) % 4 { 0 => rng(seed) % 20, 1 => rng(seed) % 500, 2 => rng(seed) % 100_000, _ => u64::MAX / 4 + rng(seed) % 1000 };
            bag = bag.with(g, q);
            if rng(seed).is_multiple_of(5) { bag = bag.protect(g); }
        }
        let total = rng(seed) % 1_000_000;
        let recent = if total == 0 { 0 } else { rng(seed) % (total + 1) };
        let into = if total == 0 { 0 } else { rng(seed) % (total + 1) };
        (k, v, c, bag, XpBook { total, recent_combat: recent, into_level: into })
    }

    #[test]
    fn property_every_take_is_zero_sum_capped_unprotected_and_never_costs_a_level() {
        let mut seed = 99;
        let mut took_goods = 0;
        let mut took_xp = 0;
        for case in 0..1500 {
            let (k, v, c, bag, vxp) = rand_case(&mut seed);
            let mut mem = KillMemory::new();
            let KillResult::World(w) = resolve_kill(&k, &v, &c, &bag, &vxp, &mut mem) else { continue };
            let t = &w.take;
            assert!(t.goods.len() <= TAKE_MAX_STACKS, "case {case}");
            assert!(t.units() <= TAKE_KILL_GOODS_CAP, "case {case}");
            assert!(t.xp <= XP_KILL_CAP && t.xp <= vxp.into_level && t.xp <= vxp.recent_combat, "case {case}");
            if vxp.recent_combat < XP_MIN_RECENT { assert_eq!(t.xp, 0, "case {case}"); }
            for &(g, n) in &t.goods {
                assert!(!bag.is_protected(g), "case {case}: protected {g} taken");
                assert!(n > 0 && n <= TAKE_STACK_CAP && n <= bag.qty(g), "case {case}");
            }
            let (mut vb, mut kb) = (bag.clone(), Carried::new().with(0, 7).with(1, u64::MAX / 2));
            let (mut vx, mut kx) = (vxp, XpBook { total: 500, recent_combat: 50, into_level: 40 });
            let before_goods: u128 = vb.total_units() + kb.total_units();
            let before_xp = u128::from(vx.total) + u128::from(kx.total);
            let kx_recent = kx.recent_combat;
            apply_take(&mut vb, &mut kb, &mut vx, &mut kx, t).expect("a computed take always applies");
            assert_eq!(vb.total_units() + kb.total_units(), before_goods, "case {case}: goods are conserved");
            assert_eq!(u128::from(vx.total) + u128::from(kx.total), before_xp, "case {case}: XP is conserved");
            assert_eq!(kx.recent_combat, kx_recent, "case {case}: stolen XP is not recent combat XP");
            assert!(vx.into_level <= vxp.into_level && vx.recent_combat <= vxp.recent_combat);
            took_goods += usize::from(!t.goods.is_empty());
            took_xp += usize::from(t.xp > 0);
        }
        assert!(took_goods > 100 && took_xp > 100, "the property cases really exercise takes: {took_goods} goods, {took_xp} xp");
    }

    #[test]
    fn property_a_long_run_never_breaks_any_daily_budget_pair_rule_or_rest_window() {
        let mut seed = 2024;
        let mut mem = KillMemory::new();
        let mut log: Vec<(u64, u64, u64, u64, u64)> = Vec::new();
        let mut now = NOW;
        for _ in 0..4000 {
            now += rng(&mut seed) % 900;
            let ko = 1 + rng(&mut seed) % 4;
            let vo = 10 + rng(&mut seed) % 4;
            let k = human(ko * 100 + rng(&mut seed) % 3, ko);
            let mut v = with_infamy(human(vo * 100 + rng(&mut seed) % 3, vo), [0, 100, 300][(rng(&mut seed) % 3) as usize]);
            v.proficiency = 10;
            let c = Ctx { now, ..ctx(if rng(&mut seed).is_multiple_of(2) { Zone::ContestedWilds } else { Zone::LawlessDeep }) };
            let bag = Carried::new().with(1, 5000).with(2, 5000).with(3, 5000);
            let vxp = XpBook { total: 90_000, recent_combat: 5000, into_level: 5000 };
            if let KillResult::World(w) = resolve_kill(&k, &v, &c, &bag, &vxp, &mut mem) {
                if !w.take.is_empty() { log.push((now, ko, vo, w.take.units(), w.take.xp)); }
            }
        }
        assert!(log.len() > 100, "only {} takes", log.len());
        for (i, &(at, ..)) in log.iter().enumerate() {
            let win: Vec<_> = log.iter().skip(i).take_while(|r| r.0 < at + DAY_SECS).collect();
            for owner in 1..=4u64 {
                let (u, x): (u64, u64) = win.iter().filter(|r| r.1 == owner).fold((0, 0), |a, r| (a.0 + r.3, a.1 + r.4));
                assert!(u <= KILLER_DAY_GOODS_CAP && x <= KILLER_DAY_XP_CAP, "killer owner {owner} took {u} goods and {x} xp inside one day");
            }
            for owner in 10..14u64 {
                let rows: Vec<_> = win.iter().filter(|r| r.2 == owner).collect();
                let (u, x): (u64, u64) = rows.iter().fold((0, 0), |a, r| (a.0 + r.3, a.1 + r.4));
                assert!(u <= VICTIM_DAY_GOODS_CAP && x <= VICTIM_DAY_XP_CAP && rows.len() <= VICTIM_DAY_TAKES_MAX, "victim owner {owner}: {u} goods, {x} xp, {} takes inside one day", rows.len());
            }
            for (a, b) in [(1, 10), (1, 11), (2, 12), (3, 13), (4, 10)] {
                assert!(win.iter().filter(|r| r.1 == a && r.2 == b).count() <= 1, "pair {a},{b} paid twice in a day");
            }
        }
    }

    #[test]
    fn the_take_shares_follow_the_victims_mark_and_the_deep_scales_them() {
        let mut m = KillMemory::new();
        let k = human(1, 1);
        let mut g = |mark_v: Combatant, zone| world(resolve_kill(&k, &mark_v, &ctx(zone), &bag(), &xp(), &mut m)).take;
        let clear = g(human(2, 2), Zone::ContestedWilds);
        assert_eq!(clear.goods, vec![(1, 3), (2, 1), (4, 12)], "3% of 400, 100 and 50; the stack of 10 is the fourth and is left alone");
        assert_eq!(clear.xp, 50);
        let marked = g(with_infamy(human(3, 3), MARKED_AT), Zone::ContestedWilds);
        assert_eq!((marked.goods, marked.xp), (vec![(1, 8), (2, 4), (4, 32)], 100));
        let outlaw = g(with_infamy(human(4, 4), OUTLAW_AT), Zone::ContestedWilds);
        assert_eq!((outlaw.goods, outlaw.xp), (vec![(1, 12), (2, 6), (4, 40)], 150), "48 of 400 is cut to the 40 stack cap");
        let deep = g(human(5, 5), Zone::LawlessDeep);
        assert_eq!((deep.goods, deep.xp), (vec![(1, 4), (2, 2), (4, 18)], 75), "the deep is x3/2");
        let agg = g(aggressor(human(6, 6)), Zone::ContestedWilds);
        assert_eq!(agg.goods, clear.goods, "an Aggressor loses the Clear share");
    }

    #[test]
    fn caps_hold_for_huge_stacks_small_xp_and_xp_inside_the_level() {
        let big = Carried::new().with(1, 1_000_000).with(2, 1_000_000).with(3, 1_000_000).with(4, 1_000_000);
        let t = world(resolve_kill(&human(1, 1), &with_infamy(human(2, 2), OUTLAW_AT), &ctx(Zone::LawlessDeep), &big, &xp(), &mut KillMemory::new())).take;
        assert_eq!(t.goods, vec![(1, 40), (2, 40)], "three stacks at most, 40 each, 80 a kill: the second stack fills the cap");
        let huge = Carried::new().with(1, u64::MAX).with(2, u64::MAX);
        let t = world(resolve_kill(&human(1, 1), &with_infamy(human(2, 2), OUTLAW_AT), &ctx(Zone::LawlessDeep), &huge, &XpBook { total: u64::MAX, recent_combat: u64::MAX, into_level: u64::MAX }, &mut KillMemory::new())).take;
        assert_eq!((t.units(), t.xp), (80, XP_KILL_CAP), "no overflow at the top of u64");
        let t = |recent, into| world(resolve_kill(&human(1, 1), &human(2, 2), &ctx(Zone::ContestedWilds), &Carried::new(), &XpBook { total: 99_999, recent_combat: recent, into_level: into }, &mut KillMemory::new())).take.xp;
        assert_eq!(t(19, 19), 0, "under 20 recent XP there is nothing to take");
        assert_eq!(t(20, 20), 1);
        assert_eq!(t(1000, 30), 30, "never more than the progress inside the level: no de-level");
        assert_eq!(t(1000, 0), 0);
        assert_eq!(t(100_000, 99_999), 150);
    }

    #[test]
    fn protected_goods_are_never_taken_and_the_take_holds_only_goods_and_xp() {
        let b = Carried::new().with(1, 9000).protect(1).with(2, 2000);
        let t = world(resolve_kill(&human(1, 1), &human(2, 2), &ctx(Zone::ContestedWilds), &b, &xp(), &mut KillMemory::new())).take;
        assert_eq!(t.goods, vec![(2, 40)], "a quest item or goods mid-craft stay put");
        let Take { goods: _, xp: _ } = t; // no Reserve, no equipment and no level field exists to take
        assert_eq!(hit_xp_on_player(500), 0, "hits on a player pay no XP; only the zero-sum take moves any");
    }

    #[test]
    fn infamy_follows_the_victims_mark_and_a_bully_pays_more() {
        let mut m = KillMemory::new();
        let k = human(1, 1);
        let gain = |v: Combatant, m: &mut KillMemory| world(resolve_kill(&k, &v, &ctx(Zone::ContestedWilds), &bag(), &xp(), m)).infamy_gain;
        assert_eq!(gain(human(2, 2), &mut m), 25);
        for (_, v) in victims().into_iter().skip(1) { assert_eq!(gain(Combatant { account: v.account + 50, owner: v.owner + 50, ..v }, &mut m), 0, "{} costs the killer nothing", v.mark(NOW).word()); }
        let mut big = k;
        big.proficiency = 30;
        big.temper = 4;
        assert_eq!(world(resolve_kill(&big, &human(3, 3), &ctx(Zone::ContestedWilds), &bag(), &xp(), &mut KillMemory::new())).infamy_gain, 100);
    }

    #[test]
    fn three_bully_kills_in_an_hour_add_fifty_and_a_review_mark_and_alts_count_together() {
        let mut m = KillMemory::new();
        let mut big = human(1, 1);
        big.proficiency = 30;
        let alt = Combatant { account: 11, ..big };
        let mut run = |k: &Combatant, victim: u64, at: u64| {
            let c = Ctx { now: at, ..ctx(Zone::ContestedWilds) };
            world(resolve_kill(k, &human(victim, victim), &c, &bag(), &xp(), &mut m))
        };
        let (a, b, c) = (run(&big, 20, NOW), run(&alt, 21, NOW + 60), run(&big, 22, NOW + 120));
        assert_eq!((a.infamy_gain, a.review_mark), (75, false));
        assert_eq!((b.infamy_gain, b.review_mark), (75, false));
        assert_eq!((c.infamy_gain, c.review_mark), (125, true), "75 + the 50 extra on the third, though two came from an alt");
        assert!(!run(&big, 23, NOW + 180).review_mark, "the next three start over");
    }

    #[test]
    fn an_ai_kill_gives_the_same_result_as_a_human_kill_plus_the_same_infamy_on_its_owner() {
        let mut seed = 31;
        let mut compared = 0;
        for _ in 0..800 {
            let (k, v, c, bag, vxp) = rand_case(&mut seed);
            let robot = Combatant { kind: Kind::Ai, owner: 77, ..k };
            let (mut mh, mut ma) = (KillMemory::new(), KillMemory::new());
            let h = resolve_kill(&k, &v, &c, &bag, &vxp, &mut mh);
            let a = resolve_kill(&robot, &v, &c, &bag, &vxp, &mut ma);
            match (h, a) {
                (KillResult::World(h), KillResult::World(mut a)) => {
                    assert_eq!(h.owner_charge, None);
                    assert_eq!(a.owner_charge, (a.infamy_gain > 0).then_some((77, a.infamy_gain)));
                    a.owner_charge = None;
                    assert_eq!(h, a);
                    compared += 1;
                }
                (h, a) => assert_eq!(h, a),
            }
        }
        assert!(compared > 100);
    }

    #[test]
    fn corpse_camping_costs_infamy_each_time_but_pays_once_a_day_per_owner_pair() {
        let mut m = KillMemory::new();
        let k = human(1, 1);
        let at = |t: u64| Ctx { now: NOW + t, ..ctx(Zone::ContestedWilds) };
        let first = world(resolve_kill(&k, &human(2, 2), &at(0), &bag(), &xp(), &mut m));
        assert!(!first.take.is_empty() && first.no_take.is_none());
        let again = world(resolve_kill(&k, &human(2, 2), &at(700), &bag(), &xp(), &mut m));
        assert_eq!((again.take.is_empty(), again.no_take, again.infamy_gain), (true, Some(NoTake::PairMemory), 25), "the take is gone but the infamy is not");
        let alt_victim = world(resolve_kill(&Combatant { account: 11, ..k }, &human(12, 2), &at(800), &bag(), &xp(), &mut m));
        assert_eq!(alt_victim.no_take, Some(NoTake::PairMemory), "the victim's other character is the same owner");
        let alt_killer = world(resolve_kill(&Combatant { account: 13, ..k }, &human(2, 2), &at(1400), &bag(), &xp(), &mut m));
        assert_eq!(alt_killer.no_take, Some(NoTake::PairMemory), "the killer's other character is the same owner");
        let next_day = world(resolve_kill(&k, &human(2, 2), &at(DAY_SECS), &bag(), &xp(), &mut m));
        assert!(next_day.no_take.is_none(), "after a day the pair is open again");
    }

    #[test]
    fn a_victim_who_just_died_has_nothing_left_for_a_second_killer() {
        let mut m = KillMemory::new();
        let at = |t: u64| Ctx { now: NOW + t, ..ctx(Zone::ContestedWilds) };
        let v = human(2, 2);
        assert!(world(resolve_kill(&human(1, 1), &v, &at(0), &bag(), &xp(), &mut m)).no_take.is_none());
        assert_eq!(world(resolve_kill(&human(3, 3), &v, &at(VICTIM_REST_SECS - 1), &bag(), &xp(), &mut m)).no_take, Some(NoTake::VictimJustDied));
        assert!(world(resolve_kill(&human(3, 3), &v, &at(VICTIM_REST_SECS - 1 + VICTIM_REST_SECS), &bag(), &xp(), &mut m)).no_take.is_none());
    }

    #[test]
    fn a_victim_owner_loses_at_most_three_takes_a_day_across_all_their_characters() {
        let mut m = KillMemory::new();
        let at = |t: u64| Ctx { now: NOW + t, ..ctx(Zone::ContestedWilds) };
        for n in 0..3u64 {
            let r = world(resolve_kill(&human(10 + n, 10 + n), &human(40 + n, 2), &at(n * 1000), &bag(), &xp(), &mut m));
            assert!(r.no_take.is_none(), "take {n}");
        }
        assert_eq!(world(resolve_kill(&human(20, 20), &human(43, 2), &at(4000), &bag(), &xp(), &mut m)).no_take, Some(NoTake::VictimLossCap));
    }

    #[test]
    fn one_victim_owner_loses_at_most_160_goods_and_300_xp_a_day_across_different_killers() {
        let mut m = KillMemory::new();
        let rich = Carried::new().with(1, 100_000).with(2, 100_000);
        let rich_xp = XpBook { total: 99_999, recent_combat: 5000, into_level: 5000 };
        let v = with_infamy(human(2, 2), OUTLAW_AT);
        let mut rows = Vec::new();
        for n in 0..3u64 {
            let c = Ctx { now: NOW + n * 1000, ..ctx(Zone::LawlessDeep) };
            let r = world(resolve_kill(&human(10 + n, 10 + n), &v, &c, &rich, &rich_xp, &mut m));
            rows.push((r.take.units(), r.take.xp));
        }
        assert_eq!(rows, vec![(80, 150), (80, 150), (0, 0)], "the third killer finds both caps spent");
        let mut m = KillMemory::new();
        let xs: Vec<u64> = (0..3u64).map(|n| {
            let c = Ctx { now: NOW + n * 1000, ..ctx(Zone::LawlessDeep) };
            world(resolve_kill(&human(10 + n, 10 + n), &v, &c, &Carried::new(), &rich_xp, &mut m)).take.xp
        }).collect();
        assert_eq!(xs, vec![150, 150, 0], "with no goods to hide behind, the 300 XP a day cap still stops the third");
    }

    #[test]
    fn one_owner_running_many_accounts_shares_one_daily_goods_and_xp_budget() {
        let mut m = KillMemory::new();
        let rich = Carried::new().with(1, 100_000).with(2, 100_000);
        let rich_xp = XpBook { total: 99_999, recent_combat: 5000, into_level: 5000 };
        let (mut goods, mut xps) = (0, 0);
        let mut last = None;
        for n in 0..6u64 {
            let c = Ctx { now: NOW + n * 1000, ..ctx(Zone::LawlessDeep) };
            let r = world(resolve_kill(&human(100 + n, 5), &with_infamy(human(200 + n, 200 + n), OUTLAW_AT), &c, &rich, &rich_xp, &mut m));
            goods += r.take.units(); xps += r.take.xp;
            last = r.no_take;
        }
        assert_eq!((goods, xps), (KILLER_DAY_GOODS_CAP, KILLER_DAY_XP_CAP), "six alts of one owner, one budget");
        assert_eq!(last, Some(NoTake::KillerBudget));
    }

    #[test]
    fn a_wanted_victim_opens_a_bounty_unless_the_two_shared_a_group() {
        let mut flags = Vec::new();
        for (mark, v) in victims() {
            let r = world(resolve_kill(&human(1, 1), &v, &ctx(Zone::ContestedWilds), &bag(), &xp(), &mut KillMemory::new()));
            assert_eq!(r.victim_mark, mark);
            flags.push(r.bounty_claimable);
        }
        assert_eq!(flags, [false, false, true, true]);
        let shared = Ctx { shared_group_30d: true, ..ctx(Zone::ContestedWilds) };
        assert!(!world(resolve_kill(&human(1, 1), &with_infamy(human(2, 2), OUTLAW_AT), &shared, &bag(), &xp(), &mut KillMemory::new())).bounty_claimable);
    }

    #[test]
    fn a_take_opens_a_seven_day_debt_and_an_empty_take_opens_none() {
        let r = world(resolve_kill(&human(1, 1), &human(2, 2), &ctx(Zone::ContestedWilds), &bag(), &xp(), &mut KillMemory::new()));
        assert_eq!(r.debt_until, NOW + 7 * DAY_SECS);
        let e = world(resolve_kill(&human(1, 1), &human(2, 2), &ctx(Zone::ContestedWilds), &Carried::new(), &XpBook::default(), &mut KillMemory::new()));
        assert_eq!((e.debt_until, e.no_take), (0, Some(NoTake::NothingToTake)));
    }

    #[test]
    fn a_refused_kill_changes_no_memory() {
        let mut m = KillMemory::new();
        world(resolve_kill(&human(1, 1), &human(2, 2), &ctx(Zone::ContestedWilds), &bag(), &xp(), &mut m));
        let before = m.clone();
        for (k, v, c) in [
            (human(1, 1), human(2, 2), ctx(Zone::SanctuaryDome)),
            (human(1, 1), human(3, 1), ctx(Zone::ContestedWilds)),
            (Combatant { stance: Stance::Passive, ..human(1, 1) }, human(4, 4), ctx(Zone::ContestedWilds)),
            (ai(9, 9), human(4, 4), ctx(Zone::ContestedWilds)),
        ] {
            assert!(matches!(resolve_kill(&k, &v, &c, &bag(), &xp(), &mut m), KillResult::Refused(_)));
            assert_eq!(m, before);
        }
    }

    #[test]
    fn apply_take_is_all_or_nothing() {
        let t = Take { goods: vec![(1, 5), (2, 5)], xp: 10 };
        let fresh = || (Carried::new().with(1, 10).with(2, 10), Carried::new(), XpBook { total: 100, recent_combat: 50, into_level: 50 }, XpBook::default());
        let (mut vb, mut kb, mut vx, mut kx) = fresh();
        assert_eq!(apply_take(&mut vb, &mut kb, &mut vx, &mut kx, &t), Ok(()));
        assert_eq!((vb.qty(1), kb.qty(1), vx.total, kx.total, kx.recent_combat), (5, 5, 90, 10, 0));
        let cases: [(Take, ApplyError); 4] = [
            (Take { goods: vec![(1, 5), (2, 11)], xp: 0 }, ApplyError::VictimShort),
            (Take { goods: vec![(3, 1)], xp: 0 }, ApplyError::VictimShort),
            (Take { goods: vec![], xp: 51 }, ApplyError::XpShort),
            (Take { goods: vec![(1, 5)], xp: 51 }, ApplyError::XpShort),
        ];
        for (bad, err) in cases {
            let (mut vb, mut kb, mut vx, mut kx) = fresh();
            let (b0, k0) = (vb.clone(), kb.clone());
            assert_eq!(apply_take(&mut vb, &mut kb, &mut vx, &mut kx, &bad), Err(err));
            assert_eq!((vb, kb, vx, kx), (b0, k0, fresh().2, fresh().3), "a refused take changes nothing");
        }
        let (mut vb, mut kb, mut vx, mut kx) = fresh();
        vb = vb.protect(1);
        assert_eq!(apply_take(&mut vb, &mut kb, &mut vx, &mut kx, &Take { goods: vec![(1, 1)], xp: 0 }), Err(ApplyError::VictimShort));
        kb = Carried::new().with(1, u64::MAX);
        let (mut vb, _, mut vx, mut kx) = fresh();
        assert_eq!(apply_take(&mut vb, &mut kb, &mut vx, &mut kx, &Take { goods: vec![(1, 1)], xp: 0 }), Err(ApplyError::KillerOverflow));
    }

    #[test]
    fn the_same_inputs_always_give_the_same_outcome_whatever_order_the_goods_were_added_in() {
        let a = Carried::new().with(1, 100).with(2, 50).with(3, 10).with(4, 400);
        let b = Carried::new().with(4, 400).with(3, 10).with(2, 50).with(1, 100);
        assert_eq!(a, b);
        let tie_a = Carried::new().with(9, 100).with(5, 100).with(7, 100).with(6, 100);
        let tie_b = Carried::new().with(6, 100).with(7, 100).with(5, 100).with(9, 100);
        let run = |bag: &Carried| { let mut m = KillMemory::new(); (resolve_kill(&human(1, 1), &human(2, 2), &ctx(Zone::LawlessDeep), bag, &xp(), &mut m), m) };
        assert_eq!(run(&tie_a), run(&tie_b));
        let (r, m) = run(&tie_a);
        assert_eq!(world(r).take.goods, vec![(5, 4), (6, 4), (7, 4)], "equal stacks are taken lowest id first");
        assert_eq!(run(&a), run(&a));
        let back: KillMemory = serde_json::from_str(&serde_json::to_string(&m).unwrap()).unwrap();
        assert_eq!(back, m);
        let c: Carried = serde_json::from_str(&serde_json::to_string(&a).unwrap()).unwrap();
        assert_eq!(c, a);
    }

    #[test]
    fn the_new_words_are_all_in_one_place_and_the_source_has_no_money_words() {
        assert_eq!([Stance::Passive.word(), Stance::Friendly.word(), Stance::Apprehend.word(), Stance::Hostile.word()], ["Passive", "Friendly", "Apprehend", "Hostile"]);
        let banned = [["str", "ipe"].concat(), ["pay", "pal"].concat(), ["dol", "lar"].concat(), ["pur", "chase"].concat(), ["chec", "kout"].concat(), ["pre", "mium"].concat()];
        for (name, src) in [("pk_rules.rs", include_str!("pk_rules.rs")), ("infamy.rs", include_str!("infamy.rs"))] {
            let low = src.to_lowercase();
            for w in &banned { assert!(!low.contains(w.as_str()), "{name} mentions {w}"); }
        }
    }

    /// AMEND 7672444763: a hand-built take with a duplicate row, an unsorted pair of rows or a zero row is refused before
    /// anything moves; both bags and both XP books stay exactly as they were.
    #[test]
    fn a_hand_built_duplicate_or_unsorted_take_is_refused_and_moves_nothing() {
        for goods in [vec![(3, 8), (3, 8)], vec![(2, 4), (1, 8)], vec![(1, 0)], vec![(1, 5), (2, 0)]] {
            let (mut v, mut k, mut vx, mut kx) = (bag(), Carried::new().with(3, 1), xp(), xp());
            let before = (v.clone(), k.clone(), vx, kx);
            let t = Take { goods: goods.clone(), xp: 10 };
            assert_eq!(apply_take(&mut v, &mut k, &mut vx, &mut kx, &t), Err(ApplyError::BadTake), "{goods:?}");
            assert_eq!((v, k, vx, kx), before, "{goods:?}: nothing moved");
        }
        let (mut v, mut k, mut vx, mut kx) = (bag(), Carried::new(), xp(), xp());
        assert_eq!(apply_take(&mut v, &mut k, &mut vx, &mut kx, &Take { goods: vec![(1, 8), (3, 8)], xp: 0 }), Ok(()), "a sorted take still moves");
        assert_eq!((v.qty(3), k.qty(3), v.qty(1), k.qty(1)), (2, 8, 92, 8));
    }

    /// AMEND 7672444763: the bully log of every owner drops kills older than an hour on the next kill, and an owner with
    /// nothing left in the window leaves the map, so it cannot grow forever.
    #[test]
    fn the_bully_memory_prunes_old_owners_on_the_next_kill() {
        let mut m = KillMemory::new();
        for owner in 1..=5u64 {
            let mut big = human(owner, owner);
            big.proficiency = 30;
            let c = Ctx { now: NOW + owner, ..ctx(Zone::ContestedWilds) };
            let _ = resolve_kill(&big, &human(100 + owner, 100 + owner), &c, &bag(), &xp(), &mut m);
        }
        assert_eq!(m.bully.len(), 5);
        let mut late = human(9, 9);
        late.proficiency = 30;
        let c = Ctx { now: NOW + BULLY_WINDOW_SECS + 10, ..ctx(Zone::ContestedWilds) };
        let _ = resolve_kill(&late, &human(200, 200), &c, &bag(), &xp(), &mut m);
        assert_eq!(m.bully.keys().copied().collect::<Vec<_>>(), vec![9], "only the new kill is still inside the window");
    }
}
