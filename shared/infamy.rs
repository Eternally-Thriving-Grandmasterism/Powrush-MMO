//! PK-RULES-1 (infamy half): the criminality number, the four marks, its decay, good deeds and the jail rules, as pure
//! integer rules (docs/design/COMBAT_AND_PVP.md §7.2, §7.3, §9.2 N1 and N4; co-direction plan card 7).
//! Seconds are caller-passed `u64`, never a clock. No floats, no RNG, no hash-order maps. The number is plainly readable
//! (`value`); whether a screen shows or hides it is a later UI card. The only currency anywhere in this module pair is
//! in-game goods and XP; nothing here touches real money. No caller yet, no client, no net. Online grey.
//! Every number is a council placeholder open to playtest tuning, not Sherif canon.

use serde::{Deserialize, Serialize};

// ---- the four mark names: PROPOSALS for Sherif's veto; change a word here and nowhere else ----
pub const MARK_CLEAR: &str = "Clear";
pub const MARK_AGGRESSOR: &str = "Aggressor";
pub const MARK_MARKED: &str = "Marked";
pub const MARK_OUTLAW: &str = "Outlaw";
// A mark is never colour alone: each also has a shape and the word (COMBAT_AND_PVP §7.1).
pub const SHAPE_CLEAR: &str = "open circle";
pub const SHAPE_AGGRESSOR: &str = "triangle";
pub const SHAPE_MARKED: &str = "diamond";
pub const SHAPE_OUTLAW: &str = "filled square";
pub const COLOUR_CLEAR: &str = "white";
pub const COLOUR_AGGRESSOR: &str = "yellow";
pub const COLOUR_MARKED: &str = "red";
pub const COLOUR_OUTLAW: &str = "black with a white outline";

// ---- numbers (placeholders) ----
pub const INFAMY_MAX: u32 = 500;
pub const MARKED_AT: u32 = 100;
pub const OUTLAW_AT: u32 = 300;
pub const KILL_BASE: u32 = 25;
pub const KILL_CAP: u32 = 100;
pub const BULLY_PROFICIENCY_GAP: u32 = 8;
pub const BULLY_TEMPER_GAP: u32 = 2;
pub const BULLY_ONE_GAP_MULT: u32 = 3;
pub const BULLY_BOTH_GAPS_MULT: u32 = 4;
pub const BULLY_WINDOW_SECS: u64 = 3600;
pub const BULLY_KILLS_FOR_REVIEW: usize = 3;
pub const BULLY_REVIEW_EXTRA: u32 = 50;
pub const AGGRESSOR_SECS: u64 = 90;
/// 2 per real online hour (N1): one point per 1800 online seconds.
pub const DECAY_SECS_PER_POINT: u64 = 1800;
pub const DECAY_PAUSE_SECS: u64 = 600;
pub const DEED_DROP: u32 = 8;
pub const DEED_PAIR_SECS: u64 = 7 * 86_400;
pub const DEED_DAILY_MAX: usize = 3;
pub const DEED_RECEIVER_MAX_PROFICIENCY: u32 = 19;
pub const DEED_MAX_DISTANCE_M: u32 = 30;
pub const RIGHTEOUS_CAP: u32 = 500;
pub const ORE_LOAD_DROP: u32 = 5;
pub const DAY_SECS: u64 = 86_400;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Mark { Clear, Aggressor, Marked, Outlaw }

impl Mark {
    pub const ALL: [Mark; 4] = [Mark::Clear, Mark::Aggressor, Mark::Marked, Mark::Outlaw];
    pub fn word(self) -> &'static str {
        match self { Mark::Clear => MARK_CLEAR, Mark::Aggressor => MARK_AGGRESSOR, Mark::Marked => MARK_MARKED, Mark::Outlaw => MARK_OUTLAW }
    }
    pub fn shape(self) -> &'static str {
        match self { Mark::Clear => SHAPE_CLEAR, Mark::Aggressor => SHAPE_AGGRESSOR, Mark::Marked => SHAPE_MARKED, Mark::Outlaw => SHAPE_OUTLAW }
    }
    pub fn colour(self) -> &'static str {
        match self { Mark::Clear => COLOUR_CLEAR, Mark::Aggressor => COLOUR_AGGRESSOR, Mark::Marked => COLOUR_MARKED, Mark::Outlaw => COLOUR_OUTLAW }
    }
    /// Marked and Outlaw: domes and guards refuse them, a bounty opens, and a kill on them costs nothing.
    pub fn is_wanted(self) -> bool { matches!(self, Mark::Marked | Mark::Outlaw) }
}

/// The mark follows from infamy alone, plus the 90 s Aggressor window (COMBAT_AND_PVP §7.1, §7.3).
pub fn mark_of(infamy: u32, aggressor_until: u64, now: u64) -> Mark {
    if infamy >= OUTLAW_AT { Mark::Outlaw }
    else if infamy >= MARKED_AT { Mark::Marked }
    else if now < aggressor_until { Mark::Aggressor }
    else { Mark::Clear }
}

/// Whether the clock that feeds decay is running. Offline never decays (N1); combat and the lawless deep pause it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Presence { Offline, Online { in_combat: bool, in_deep: bool } }

impl Presence {
    pub const CALM: Presence = Presence::Online { in_combat: false, in_deep: false };
}

/// One character's infamy. The number is `value()`; reading it never changes anything.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(from = "InfamySave")]
pub struct Infamy {
    value: u32,
    carry_secs: u64,
    paused_until: u64,
    aggressor_until: u64,
}

/// The saved shape of an Infamy. Loading goes through it so a hand-edited or corrupt save cannot hold more than 500.
#[derive(Deserialize)]
struct InfamySave { value: u32, carry_secs: u64, paused_until: u64, aggressor_until: u64 }

impl From<InfamySave> for Infamy {
    fn from(s: InfamySave) -> Self { Self { value: s.value.min(INFAMY_MAX), carry_secs: s.carry_secs, paused_until: s.paused_until, aggressor_until: s.aggressor_until } }
}

impl Infamy {
    pub fn new(value: u32) -> Self { Self { value: value.min(INFAMY_MAX), ..Self::default() } }
    pub fn value(&self) -> u32 { self.value }
    pub fn aggressor_until(&self) -> u64 { self.aggressor_until }
    pub fn mark(&self, now: u64) -> Mark { mark_of(self.value, self.aggressor_until, now) }

    /// Adds, capped at 500.
    pub fn add(&mut self, n: u32) { self.value = self.value.saturating_add(n).min(INFAMY_MAX); }
    pub fn lower(&mut self, n: u32) { self.value = self.value.saturating_sub(n); if self.value == 0 { self.carry_secs = 0; } }

    /// A hit on a Clear player: Aggressor for 90 s from this hit, and decay pauses for 10 minutes.
    pub fn flag_aggressor(&mut self, now: u64) {
        self.aggressor_until = self.aggressor_until.max(now.saturating_add(AGGRESSOR_SECS));
        self.paused_until = self.paused_until.max(now.saturating_add(DECAY_PAUSE_SECS));
    }

    /// Decay over the `dt` seconds that ended at `now_end`. Offline moves nothing, so logging off never washes infamy.
    /// A busy or lawless-deep stretch pauses the clock without losing what it had banked. Chunk size never changes the sum.
    pub fn advance(&mut self, now_end: u64, dt: u64, presence: Presence) {
        let Presence::Online { in_combat: false, in_deep: false } = presence else { return };
        if self.value == 0 { self.carry_secs = 0; return; }
        let start = now_end.saturating_sub(dt);
        let paused = self.paused_until.saturating_sub(start).min(dt);
        let eligible = dt - paused;
        let total = self.carry_secs.saturating_add(eligible);
        let points = total / DECAY_SECS_PER_POINT;
        self.carry_secs = total % DECAY_SECS_PER_POINT;
        self.value = self.value.saturating_sub(u32::try_from(points).unwrap_or(u32::MAX));
        if self.value == 0 { self.carry_secs = 0; }
    }

    /// Jail (N4): each ore load lowers infamy by 5, outside the good-deed caps.
    pub fn ore_load(&mut self) { self.lower(ORE_LOAD_DROP); }
    /// Surrender at a post halves the infamy still above Marked.
    pub fn surrender(&mut self) {
        if self.value > MARKED_AT { self.value = MARKED_AT + (self.value - MARKED_AT) / 2; }
    }
    /// Release comes once every open debt is paid and infamy is below Marked. No bail, no pay-to-skip.
    pub fn jail_release_ok(&self, open_debts: u32) -> bool { open_debts == 0 && self.value < MARKED_AT }
}

/// One kill on a Clear player: +25, x3 for an 8+ proficiency gap, x3 for a 2+ Temper gap, x4 for both, capped at 100.
pub fn kill_gain(killer_proficiency: u32, victim_proficiency: u32, killer_temper: u32, victim_temper: u32) -> u32 {
    let big = killer_proficiency >= victim_proficiency.saturating_add(BULLY_PROFICIENCY_GAP);
    let tempered = killer_temper >= victim_temper.saturating_add(BULLY_TEMPER_GAP);
    let mult = match (big, tempered) { (true, true) => BULLY_BOTH_GAPS_MULT, (false, false) => 1, _ => BULLY_ONE_GAP_MULT };
    (KILL_BASE * mult).min(KILL_CAP)
}

/// Records a bully kill (a Clear victim 8 or more proficiency below) and says whether it is the third inside an hour.
/// The extra is paid once per three, then the log starts again.
pub fn bully_review(log: &mut Vec<u64>, now: u64) -> bool {
    log.retain(|&t| t.saturating_add(BULLY_WINDOW_SECS) > now);
    log.push(now);
    if log.len() >= BULLY_KILLS_FOR_REVIEW { log.clear(); true } else { false }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeedRefuse { NoConfirm, SameOwner, SharedGroup, ReceiverTooStrong, TooFar, PairWindow, DailyCap }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeedPay { InfamyDown(u32), Righteousness(u32) }

/// A good deed offered for credit. Owners, not accounts, so a character on your own account never pays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Deed { pub doer_owner: u64, pub receiver_owner: u64, pub receiver_proficiency: u32, pub confirmed: bool, pub shared_group_30d: bool, pub distance_m: u32 }

/// Anti-farm memory for good deeds: once per pair per 7 days, at most 3 a day per doer.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeedBook {
    pair_last: Vec<(u64, u64, u64)>,
    paid: Vec<(u64, u64)>,
}

impl DeedBook {
    pub fn new() -> Self { Self::default() }

    /// Pays whole or not at all; a refusal changes nothing. Above 0 infamy the deed lowers it by 8; at 0 it adds 8
    /// righteousness (cap 500).
    pub fn record(&mut self, infamy: &mut Infamy, righteousness: &mut u32, d: &Deed, now: u64) -> Result<DeedPay, DeedRefuse> {
        if !d.confirmed { return Err(DeedRefuse::NoConfirm); }
        if d.doer_owner == d.receiver_owner { return Err(DeedRefuse::SameOwner); }
        if d.shared_group_30d { return Err(DeedRefuse::SharedGroup); }
        if d.receiver_proficiency > DEED_RECEIVER_MAX_PROFICIENCY { return Err(DeedRefuse::ReceiverTooStrong); }
        if d.distance_m > DEED_MAX_DISTANCE_M { return Err(DeedRefuse::TooFar); }
        let key = (d.doer_owner, d.receiver_owner);
        if self.pair_last.iter().any(|&(a, b, t)| (a, b) == key && t.saturating_add(DEED_PAIR_SECS) > now) { return Err(DeedRefuse::PairWindow); }
        let today = self.paid.iter().filter(|&&(o, t)| o == d.doer_owner && t.saturating_add(DAY_SECS) > now).count();
        if today >= DEED_DAILY_MAX { return Err(DeedRefuse::DailyCap); }
        self.paid.retain(|&(_, t)| t.saturating_add(DAY_SECS) > now);
        self.paid.push((d.doer_owner, now));
        self.pair_last.retain(|&(a, b, t)| (a, b) != key && t.saturating_add(DEED_PAIR_SECS) > now);
        self.pair_last.push((key.0, key.1, now));
        if infamy.value() > 0 {
            let before = infamy.value();
            infamy.lower(DEED_DROP);
            Ok(DeedPay::InfamyDown(before - infamy.value()))
        } else {
            let before = *righteousness;
            *righteousness = before.saturating_add(DEED_DROP).min(RIGHTEOUS_CAP);
            Ok(DeedPay::Righteousness(*righteousness - before))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rng(seed: &mut u64) -> u64 {
        *seed = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = *seed;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    #[test]
    fn the_four_marks_switch_exactly_at_100_and_300_and_the_aggressor_window() {
        assert_eq!(mark_of(0, 0, 10), Mark::Clear);
        assert_eq!(mark_of(99, 0, 10), Mark::Clear);
        assert_eq!(mark_of(100, 0, 10), Mark::Marked);
        assert_eq!(mark_of(299, 0, 10), Mark::Marked);
        assert_eq!(mark_of(300, 0, 10), Mark::Outlaw);
        assert_eq!(mark_of(500, 9999, 10), Mark::Outlaw, "a worse mark wins over Aggressor");
        assert_eq!(mark_of(50, 100, 99), Mark::Aggressor);
        assert_eq!(mark_of(50, 100, 100), Mark::Clear, "the window is half open: it ends at until");
    }

    #[test]
    fn every_mark_has_a_word_a_shape_and_a_colour_and_no_two_share_one() {
        let mut words = std::collections::BTreeMap::new();
        for m in Mark::ALL {
            assert!(!m.word().is_empty() && !m.shape().is_empty() && !m.colour().is_empty(), "{m:?}");
            for (kind, s) in [("word", m.word()), ("shape", m.shape()), ("colour", m.colour())] {
                assert!(words.insert((kind, s), m).is_none(), "{kind} {s} is reused");
            }
        }
        assert_eq!([Mark::Clear.word(), Mark::Aggressor.word(), Mark::Marked.word(), Mark::Outlaw.word()], ["Clear", "Aggressor", "Marked", "Outlaw"]);
        assert!(!Mark::Clear.is_wanted() && !Mark::Aggressor.is_wanted() && Mark::Marked.is_wanted() && Mark::Outlaw.is_wanted());
    }

    #[test]
    fn aggressor_lasts_90_seconds_from_the_last_hit_and_a_later_hit_extends_it() {
        let mut i = Infamy::new(0);
        i.flag_aggressor(1000);
        assert_eq!(i.mark(1000), Mark::Aggressor);
        assert_eq!(i.mark(1089), Mark::Aggressor);
        assert_eq!(i.mark(1090), Mark::Clear);
        i.flag_aggressor(1050);
        assert_eq!(i.mark(1139), Mark::Aggressor);
        assert_eq!(i.mark(1140), Mark::Clear);
        i.flag_aggressor(1000);
        assert_eq!(i.aggressor_until(), 1140, "an earlier hit never shortens the window");
    }

    #[test]
    fn decay_is_two_per_online_hour_and_never_goes_below_zero() {
        let mut i = Infamy::new(10);
        i.advance(3600, 3600, Presence::CALM);
        assert_eq!(i.value(), 8);
        i.advance(7200, 3600, Presence::CALM);
        assert_eq!(i.value(), 6);
        let mut z = Infamy::new(1);
        z.advance(10_000_000, 10_000_000, Presence::CALM);
        assert_eq!(z.value(), 0);
        z.advance(20_000_000, 10_000_000, Presence::CALM);
        assert_eq!(z.value(), 0);
    }

    #[test]
    fn decay_is_chunk_size_invariant() {
        let mut seed = 7;
        for _ in 0..200 {
            let start = (rng(&mut seed) % 501) as u32;
            let total = rng(&mut seed) % 200_000;
            let mut one = Infamy::new(start);
            one.advance(total, total, Presence::CALM);
            let mut many = Infamy::new(start);
            let (mut done, mut left) = (0u64, total);
            while left > 0 {
                let step = (rng(&mut seed) % 5000 + 1).min(left);
                done += step; left -= step;
                many.advance(done, step, Presence::CALM);
            }
            assert_eq!(one.value(), many.value(), "start {start} total {total}");
        }
    }

    #[test]
    fn offline_time_never_decays_infamy_whatever_its_length() {
        let mut seed = 11;
        for _ in 0..200 {
            let start = (rng(&mut seed) % 501) as u32;
            let mut i = Infamy::new(start);
            let dt = rng(&mut seed) % 10_000_000;
            i.advance(dt, dt, Presence::Offline);
            assert_eq!(i, Infamy::new(start));
        }
    }

    #[test]
    fn combat_and_the_lawless_deep_pause_decay_without_losing_banked_time() {
        let mut i = Infamy::new(10);
        i.advance(1000, 1000, Presence::CALM);
        i.advance(100_000, 99_000, Presence::Online { in_combat: true, in_deep: false });
        i.advance(200_000, 100_000, Presence::Online { in_combat: false, in_deep: true });
        assert_eq!(i.value(), 10);
        i.advance(200_800, 800, Presence::CALM);
        assert_eq!(i.value(), 9, "the 1000 s banked before plus 800 s crosses one point");
    }

    #[test]
    fn hitting_a_clear_player_pauses_decay_for_ten_minutes() {
        let mut i = Infamy::new(10);
        i.flag_aggressor(1000);
        i.advance(1600, 600, Presence::CALM);
        i.advance(1600 + 1800, 1800, Presence::CALM);
        assert_eq!(i.value(), 9, "the first 600 s sat inside the pause; 1800 s after it paid one point");
        i.advance(1600 + 1800 + 1200, 1200, Presence::CALM);
        assert_eq!(i.value(), 9, "the pause banked nothing, so 1200 s more is still short of the next point");
        i.advance(1600 + 1800 + 1200 + 600, 600, Presence::CALM);
        assert_eq!(i.value(), 8);
    }

    #[test]
    fn infamy_is_capped_at_500_and_floored_at_zero() {
        let mut i = Infamy::new(9999);
        assert_eq!(i.value(), 500);
        i.add(u32::MAX);
        assert_eq!(i.value(), 500);
        i.lower(u32::MAX);
        assert_eq!(i.value(), 0);
    }

    #[test]
    fn kill_gain_is_25_and_triples_for_each_gap_and_caps_at_100() {
        assert_eq!(kill_gain(10, 10, 1, 1), 25);
        assert_eq!(kill_gain(17, 10, 1, 1), 25, "7 above is not 8");
        assert_eq!(kill_gain(18, 10, 1, 1), 75);
        assert_eq!(kill_gain(10, 10, 3, 1), 75);
        assert_eq!(kill_gain(10, 10, 2, 1), 25, "one Temper step is not two");
        assert_eq!(kill_gain(18, 10, 3, 1), 100, "both gaps x4 is exactly the cap");
        assert_eq!(kill_gain(u32::MAX, 0, u32::MAX, 0), 100);
        assert_eq!(kill_gain(0, u32::MAX, 0, u32::MAX), 25, "no overflow on the high side");
    }

    #[test]
    fn the_third_bully_kill_in_an_hour_adds_the_review_extra_once_per_three() {
        let mut log = Vec::new();
        assert!(!bully_review(&mut log, 0));
        assert!(!bully_review(&mut log, 1000));
        assert!(bully_review(&mut log, 3599));
        assert!(!bully_review(&mut log, 3600), "the log starts again after a review");
        let mut spread = Vec::new();
        for k in 0..10u64 { assert!(!bully_review(&mut spread, k * 2000), "kill {k}: three never fit inside one hour"); }
    }

    fn deed(doer: u64, rcv: u64) -> Deed {
        Deed { doer_owner: doer, receiver_owner: rcv, receiver_proficiency: 5, confirmed: true, shared_group_30d: false, distance_m: 10 }
    }

    #[test]
    fn a_good_deed_lowers_infamy_by_8_and_at_zero_pays_righteousness_instead() {
        let (mut book, mut inf, mut rt) = (DeedBook::new(), Infamy::new(20), 0u32);
        assert_eq!(book.record(&mut inf, &mut rt, &deed(1, 2), 0), Ok(DeedPay::InfamyDown(8)));
        assert_eq!((inf.value(), rt), (12, 0));
        let mut small = Infamy::new(3);
        assert_eq!(book.record(&mut small, &mut rt, &deed(1, 3), 10), Ok(DeedPay::InfamyDown(3)));
        let mut clear = Infamy::new(0);
        assert_eq!(book.record(&mut clear, &mut rt, &deed(1, 4), 20), Ok(DeedPay::Righteousness(8)));
        assert_eq!(rt, 8);
        let mut cap = 497u32;
        assert_eq!(DeedBook::new().record(&mut clear, &mut cap, &deed(9, 8), 0), Ok(DeedPay::Righteousness(3)));
    }

    #[test]
    fn good_deed_farming_is_refused_by_every_anti_farm_rule_and_changes_nothing() {
        let (mut book, mut inf, mut rt) = (DeedBook::new(), Infamy::new(100), 0u32);
        let refused = |d: Deed, now: u64, book: &mut DeedBook, inf: &mut Infamy, rt: &mut u32| {
            let before = (book.clone(), *inf, *rt);
            let r = book.record(inf, rt, &d, now);
            assert_eq!((book.clone(), *inf, *rt), before, "a refusal changes nothing: {r:?}");
            r
        };
        assert_eq!(refused(Deed { confirmed: false, ..deed(1, 2) }, 0, &mut book, &mut inf, &mut rt), Err(DeedRefuse::NoConfirm));
        assert_eq!(refused(deed(1, 1), 0, &mut book, &mut inf, &mut rt), Err(DeedRefuse::SameOwner));
        assert_eq!(refused(Deed { shared_group_30d: true, ..deed(1, 2) }, 0, &mut book, &mut inf, &mut rt), Err(DeedRefuse::SharedGroup));
        assert_eq!(refused(Deed { receiver_proficiency: 20, ..deed(1, 2) }, 0, &mut book, &mut inf, &mut rt), Err(DeedRefuse::ReceiverTooStrong));
        assert_eq!(refused(Deed { distance_m: 31, ..deed(1, 2) }, 0, &mut book, &mut inf, &mut rt), Err(DeedRefuse::TooFar));
        assert!(book.record(&mut inf, &mut rt, &deed(1, 2), 100).is_ok());
        assert_eq!(refused(deed(1, 2), 100 + DEED_PAIR_SECS - 1, &mut book, &mut inf, &mut rt), Err(DeedRefuse::PairWindow));
        assert!(book.record(&mut inf, &mut rt, &deed(1, 2), 100 + DEED_PAIR_SECS).is_ok(), "the pair window reopens after 7 days");
        let mut b2 = DeedBook::new();
        for r in 10..13u64 { assert!(b2.record(&mut inf, &mut rt, &deed(5, r), 1000).is_ok()); }
        assert_eq!(refused(deed(5, 13), 1000, &mut b2, &mut inf, &mut rt), Err(DeedRefuse::DailyCap));
        assert!(b2.record(&mut inf, &mut rt, &deed(5, 13), 1000 + DAY_SECS).is_ok(), "the daily cap reopens after a day");
    }

    #[test]
    fn jail_ore_lowers_by_5_surrender_halves_above_marked_and_release_needs_no_debts_and_below_100() {
        let mut i = Infamy::new(300);
        i.surrender();
        assert_eq!(i.value(), 200);
        let mut o = Infamy::new(100);
        o.surrender();
        assert_eq!(o.value(), 100, "at exactly Marked there is nothing above it to halve");
        let mut j = Infamy::new(103);
        j.ore_load();
        assert_eq!(j.value(), 98);
        assert!(j.jail_release_ok(0));
        assert!(!j.jail_release_ok(1), "an open debt holds the sentence");
        assert!(!Infamy::new(100).jail_release_ok(0), "Marked is not below 100");
        let mut z = Infamy::new(2);
        z.ore_load();
        assert_eq!(z.value(), 0);
    }

    #[test]
    fn infamy_is_deterministic_and_round_trips_through_serde() {
        let run = || { let mut i = Infamy::new(120); i.flag_aggressor(50); i.advance(9000, 8000, Presence::CALM); i };
        assert_eq!(run(), run());
        let i = run();
        let back: Infamy = serde_json::from_str(&serde_json::to_string(&i).unwrap()).unwrap();
        assert_eq!(back, i);
        let mut b = DeedBook::new();
        b.record(&mut Infamy::new(9), &mut 0, &deed(1, 2), 5).unwrap();
        let back: DeedBook = serde_json::from_str(&serde_json::to_string(&b).unwrap()).unwrap();
        assert_eq!(back, b);
    }

    /// AMEND 7672444763: a save holding more than 500 loads as 500; an honest save round-trips unchanged.
    #[test]
    fn a_saved_infamy_above_the_cap_loads_as_the_cap() {
        let big: Infamy = serde_json::from_str(r#"{"value":9999,"carry_secs":7,"paused_until":3,"aggressor_until":2}"#).unwrap();
        assert_eq!((big.value(), big.aggressor_until()), (INFAMY_MAX, 2));
        let at_cap: Infamy = serde_json::from_str(r#"{"value":500,"carry_secs":0,"paused_until":0,"aggressor_until":0}"#).unwrap();
        assert_eq!(at_cap.value(), 500);
        let mut honest = Infamy::new(250);
        honest.flag_aggressor(40);
        let back: Infamy = serde_json::from_str(&serde_json::to_string(&honest).unwrap()).unwrap();
        assert_eq!(back, honest);
    }

    /// AMEND 7672444763: recording a deed drops pair rows past their 7-day window, so the book cannot grow forever; a live pair still blocks.
    #[test]
    fn recording_a_deed_prunes_pair_rows_older_than_the_window() {
        let (mut book, mut inf, mut rt) = (DeedBook::new(), Infamy::new(0), 0u32);
        for k in 0..3u64 { assert!(book.record(&mut inf, &mut rt, &deed(1, 10 + k), k).is_ok()); }
        assert_eq!(book.pair_last.len(), 3);
        let later = DEED_PAIR_SECS + 10;
        assert!(book.record(&mut inf, &mut rt, &deed(2, 20), later).is_ok());
        assert_eq!(book.pair_last, vec![(2, 20, later)], "the three old pairs are past their window and gone");
        assert_eq!(book.record(&mut inf, &mut rt, &deed(2, 20), later + 1), Err(DeedRefuse::PairWindow), "a live pair still blocks");
    }
}
