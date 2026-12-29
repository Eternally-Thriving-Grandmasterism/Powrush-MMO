//! HIT-XP-1 -- monster hits pay XP scaled by the damage dealt against the foe's whole health, with anti-farm caps.
//! SIM-SHARED-1: core hit-XP rules live in shared::sim_step and are re-exported here unchanged.

pub use shared::sim_step::{
    base_hit_xp, foe_cap, foe_worth, FoeHit, FoeKind, HitXpBook, CAP_DEN, CAP_NUM,
    MINUTE_SECS, MINUTE_SOFT_CAP, PAST_SOFT_CAP_PCT, PLAYER_HIT_XP, WORTH_DEN, WORTH_NUM,
};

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
