//! HIT-XP-1 — monster hits pay XP scaled by the damage dealt against the foe's whole health, with anti-farm caps.
//! Sherif's rulings (Dec 13): XP comes from hits as in Conquer Online, not only from tags and kills; hits on other players pay 0
//! (PK-RULES-1 hit_xp_on_player). Every number here is a council placeholder for playtest tuning. Pure: no clock, no RNG; the
//! caller passes integer damage and seconds.

/// A foe's worth in hit XP: 5/4 of its shown toughness, all of it paid when its whole health is taken by hits (rounded up per hit,
/// so a kill by hits pays this or a little more). The Prowler: 250 at toughness 200 (Sworn, Unbroken: 25 plain hits of 10, the old
/// pay) and 125 at toughness 100 (Sheltered, Steady). The live path passes each hit's whole swing, the killing blow too, so a Sheltered
/// kill is 13 hits of 10 = 130 (the old pay), a little over the worth; the per-foe cap (150) bounds it.
pub const WORTH_NUM: u32 = 5;
pub const WORTH_DEN: u32 = 4;
pub const fn foe_worth(shown_max: u32) -> u32 { shown_max * WORTH_NUM / WORTH_DEN }
/// Per-foe cap: one foe life never pays more than 6/5 of its worth from hits, however the damage is split.
pub const CAP_NUM: u32 = 6;
pub const CAP_DEN: u32 = 5;
pub const fn foe_cap(worth: u32) -> u32 { worth * CAP_NUM / CAP_DEN }
/// Per-minute soft cap: past this much hit XP (before the tier premium) in the last 60 seconds, a hit pays only PAST_SOFT_CAP_PCT.
/// Today's daily cap of 38 paying hits (380 at 10 a hit) binds first in normal play; this guards bursts if that cap is ever lifted.
pub const MINUTE_SOFT_CAP: u32 = 400;
pub const PAST_SOFT_CAP_PCT: u32 = 25;
pub const MINUTE_SECS: f64 = 60.0;
/// Hits on another player pay nothing (anti-farm, Sherif's 9:13 AM ruling); the same 0 as PK-RULES-1.
pub const PLAYER_HIT_XP: u32 = 0;

/// What was hit. Only a hostile monster pays: no training target or non-hostile creature is built to pay yet.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FoeKind { Hostile, NonHostile, Training, Player }

/// One landed hit. dealt and max are in the foe's own health points. The live path (combat_core::land_hit_paid) passes the whole
/// swing, not the health it really took, so the killing blow pays in full; base_hit_xp clamps dealt to max.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct FoeHit { pub kind: FoeKind, pub dealt: u32, pub max: u32, pub worth: u32, pub full_regen: bool, pub leashing: bool }

/// The running book: what this foe life has paid, and the paid hits of the last minute.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HitXpBook { pub foe_paid: u32, pub window: Vec<(f64, u32)> }

/// The hit's raw share of the foe's worth: dealt over max, rounded up, never above the worth. 0 when nothing was dealt.
pub const fn base_hit_xp(dealt: u32, max: u32, worth: u32) -> u32 {
    if max == 0 || dealt == 0 { return 0; }
    let d = if dealt < max { dealt } else { max } as u64;
    let n = (d * worth as u64).div_ceil(max as u64);
    n as u32
}

impl HitXpBook {
    /// A new foe life (the foe was untouched when this hit began): the per-foe cap starts over. The minute window does not.
    pub fn new_foe(&mut self) { self.foe_paid = 0; }
    /// Hit XP paid in the minute ending at now.
    pub fn last_minute(&self, now: f64) -> u32 { self.window.iter().filter(|&&(t, _)| now - t < MINUTE_SECS).map(|&(_, x)| x).sum() }

    /// The XP one hit on the book's own foe pays, before the tier premium. Records it.
    pub fn pay(&mut self, hit: FoeHit, now: f64) -> u32 {
        let mut paid = self.foe_paid;
        let pay = self.pay_on(&mut paid, hit, now);
        self.foe_paid = paid;
        pay
    }
    /// The XP one hit pays on a foe whose foe-life count is foe_paid (a line can hit several foes, each under its own cap); the minute
    /// window is the player's and shared. Records it.
    pub fn pay_on(&mut self, foe_paid: &mut u32, hit: FoeHit, now: f64) -> u32 {
        if hit.kind != FoeKind::Hostile || hit.full_regen || hit.leashing { return 0; }
        let base = base_hit_xp(hit.dealt, hit.max, hit.worth).min(foe_cap(hit.worth).saturating_sub(*foe_paid));
        self.window.retain(|&(t, _)| now - t < MINUTE_SECS);
        let recent = self.last_minute(now);
        let under = MINUTE_SOFT_CAP.saturating_sub(recent);
        let pay = if base <= under { base } else { under + (base - under) * PAST_SOFT_CAP_PCT / 100 };
        if pay > 0 { *foe_paid += pay; self.window.push((now, pay)); }
        pay
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn mob(dealt: u32) -> FoeHit { FoeHit { kind: FoeKind::Hostile, dealt, max: 200, worth: 250, full_regen: false, leashing: false } }

    /// HX1 — a kill by hits pays the worth or a little more, however the damage is split; the light pool is worth half.
    #[test]
    fn hx1_a_kill_by_hits_pays_about_the_budget_on_every_pool() {
        // Fed the way the live path feeds it: every hit passes its whole swing, the killing blow too, so the total is the worth or a little
        // more, never past the per-foe cap.
        for (per, worth) in [(8u32, 250u32), (16, 250), (9, 250), (11, 250), (19, 250), (200, 250), (16, 125), (22, 125)] {
            let (mut b, mut left, mut total, mut t) = (HitXpBook::default(), 200u32, 0u32, 0.0);
            while left > 0 { left = left.saturating_sub(per); total += b.pay(FoeHit { worth, ..mob(per) }, t); t += 5.0; }
            assert!((worth..=foe_cap(worth)).contains(&total), "{per} a swing on worth {worth} paid {total}");
        }
        let (mut b, mut total) = (HitXpBook::default(), 0);
        for i in 0..13 { total += b.pay(FoeHit { worth: 125, ..mob(16) }, f64::from(i) * 5.0); }
        assert_eq!(total, 130, "a Sheltered kill: 13 plain swings of 16 on the light pool pay 130, as before");
        assert_eq!((foe_worth(200), foe_worth(100), foe_cap(250), foe_cap(125)), (250, 125, 300, 150));
        assert_eq!((base_hit_xp(8, 200, 250), base_hit_xp(16, 200, 125), base_hit_xp(0, 200, 250), base_hit_xp(9, 0, 250), base_hit_xp(999, 200, 250), base_hit_xp(9, 200, 250)), (10, 10, 0, 0, 250, 12));
    }

    /// HX2 — anti-farm: no XP from a foe at full regen or leashing, a non-hostile creature, a training target or a player.
    #[test]
    fn hx2_regen_leash_non_hostile_training_and_players_pay_nothing() {
        let mut b = HitXpBook::default();
        assert_eq!(b.pay(FoeHit { full_regen: true, ..mob(16) }, 0.0), 0);
        assert_eq!(b.pay(FoeHit { leashing: true, ..mob(16) }, 0.0), 0);
        for kind in [FoeKind::NonHostile, FoeKind::Training, FoeKind::Player] { assert_eq!(b.pay(FoeHit { kind, ..mob(16) }, 0.0), 0, "{kind:?}"); }
        assert_eq!((b.foe_paid, b.window.len()), (0, 0), "a refused hit records nothing");
        assert_eq!(PLAYER_HIT_XP, 0);
        assert_eq!(u64::from(PLAYER_HIT_XP), shared::pk_rules::PVP_HIT_XP, "the same 0 as PK-RULES-1");
        assert_eq!(b.pay(mob(16), 0.0), 20, "the same hit on a hostile foe pays");
    }

    /// HX3 — the per-foe cap: one foe life never pays past the cap, even from damage that would (a foe that healed); a new life starts over.
    #[test]
    fn hx3_one_foe_life_pays_at_most_the_cap_and_a_new_life_starts_over() {
        let mut b = HitXpBook::default();
        let mut paid = 0;
        for i in 0..40 { paid += b.pay(mob(16), f64::from(i) * 30.0); }
        assert_eq!(paid, foe_cap(250));
        assert_eq!(b.pay(mob(16), 2000.0), 0);
        b.new_foe();
        assert_eq!(b.pay(mob(16), 2001.0), 20);
    }

    /// HX4 — the minute soft cap: past 400 in 60 s a hit pays a quarter; the part under the line pays in full; a minute later it is full again.
    #[test]
    fn hx4_past_the_minute_soft_cap_hits_pay_a_quarter() {
        let mut b = HitXpBook::default();
        let mut paid = 0;
        for i in 0..7 { b.new_foe(); paid += b.pay(mob(48), f64::from(i)); } // 7 x 60 = 420 raw
        assert_eq!(paid, 6 * 60 + 40 + 20 * PAST_SOFT_CAP_PCT / 100, "the 7th hit: 40 under the line, 20 at a quarter");
        b.new_foe();
        assert_eq!(b.pay(mob(48), 10.0), 60 * PAST_SOFT_CAP_PCT / 100);
        assert_eq!(b.last_minute(10.0), paid + 15);
        b.new_foe();
        assert_eq!(b.pay(mob(48), 71.0), 60, "a minute after the burst it pays in full again");
    }
}
