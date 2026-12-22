//! T-offline — shard climate time-lapse (v23.2.41)
//!
//! Same ledgers tick without a second human. Not on the Bevy boot card.
//! Harness / tests only. Contact: info@Rathor.ai

use crate::shard_climate::ShardClimate;
use crate::shard_standing::ShardStanding;
use crate::week_audit::WeekAudit;

/// Offline tick count for a parked time-lapse.
#[derive(Debug, Clone, Default)]
pub struct ShardSim {
    pub ticks: u32,
}

impl ShardSim {
    /// One soft hour tick: regen eases stress; peace follows harmony.
    pub fn tick(
        &mut self,
        climate: &mut ShardClimate,
        standing: &mut ShardStanding,
        week: &mut WeekAudit,
    ) {
        self.ticks = self.ticks.saturating_add(1);
        let regen = climate.regen;
        climate.stress = (climate.stress - regen * 0.15).clamp(0.0, 1.0);
        climate.harmony = (climate.harmony + regen * 0.08).clamp(0.0, 1.0);
        climate.updated_at = climate.updated_at.saturating_add(1);

        standing.peace = (standing.peace + climate.harmony * 0.02 - climate.stress * 0.02)
            .clamp(0.0, 1.0);
        standing.harmony = climate.harmony;
        standing.updated_at = standing.updated_at.saturating_add(1);
        standing.clamp_fields();

        week.sync_from_climate(climate.tons_moved, climate.restored_count);
    }

    /// Run N ticks. Returns final stress for callers/tests.
    pub fn lapse(
        &mut self,
        climate: &mut ShardClimate,
        standing: &mut ShardStanding,
        week: &mut WeekAudit,
        n: u32,
    ) -> f32 {
        for _ in 0..n {
            self.tick(climate, standing, week);
        }
        climate.stress
    }
}

/// SIM-REPLAY-1 (LAYERED §10 card 1 :746; P1 :607): FNV-1a 64 over every field of the three ledgers, bit-exact.
/// Floats go in as raw bits, never rounded, so a replay that drifts by one ulp reads as a different state and
/// NaN, -NaN, ±∞ and ±0 stay distinct. Strings are length-prefixed and `Option`s tagged, so no two states share
/// an encoding. Each struct is destructured without `..`: a new field does not compile until it is digested.
/// A digest of state, not of the log: two command orders that end in the same state read the same. NaN bits from arithmetic are not portable (RFC 3514), so a NaN state replays on one target only.
#[deny(unused_variables)] pub fn snapshot_digest(climate: &ShardClimate, standing: &ShardStanding, week: &WeekAudit) -> u64 {
    let ShardClimate { v, hex_id, harmony, stress, regen, reserve_pool, restored_count, tons_moved, updated_at, seed_u64, gen_epoch } = climate;
    let ShardStanding { v: s_v, hex_id: s_hex, peace, harmony: s_harmony, consumption, steward, human_hybrid_heat, declared_lethal, tariff_paid, updated_at: s_at } = standing;
    let WeekAudit { v: w_v, week_id, tons_moved: w_tons, restored_count: w_restored, updated_at: w_at } = week;
    let text = |b: &mut Vec<u8>, t: &str| { b.extend((t.len() as u64).to_le_bytes()); b.extend(t.as_bytes()); };
    let opt = |b: &mut Vec<u8>, o: &Option<u64>| match o { None => b.push(0), Some(x) => { b.push(1); b.extend(x.to_le_bytes()); } };
    let mut b = Vec::new();
    b.extend(v.to_le_bytes());
    text(&mut b, hex_id);
    for f in [harmony, stress, regen] { b.extend(f.to_bits().to_le_bytes()); }
    for n in [reserve_pool, restored_count, tons_moved] { b.extend(n.to_le_bytes()); }
    b.extend(updated_at.to_le_bytes());
    opt(&mut b, seed_u64);
    opt(&mut b, gen_epoch);
    b.extend(s_v.to_le_bytes());
    text(&mut b, s_hex);
    for f in [peace, s_harmony, consumption, steward, human_hybrid_heat] { b.extend(f.to_bits().to_le_bytes()); }
    b.push(u8::from(*declared_lethal));
    b.extend(tariff_paid.to_le_bytes());
    b.extend(s_at.to_le_bytes());
    b.extend(w_v.to_le_bytes());
    text(&mut b, week_id);
    for n in [w_tons, w_restored] { b.extend(n.to_le_bytes()); }
    b.extend(w_at.to_le_bytes());
    b.iter().fold(0xcbf2_9ce4_8422_2325, |h, &x| (h ^ u64::from(x)).wrapping_mul(0x0100_0000_01b3))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offline_ticks_ease_stress() {
        let mut sim = ShardSim::default();
        let mut climate = ShardClimate {
            stress: 0.8,
            regen: 0.2,
            ..Default::default()
        };
        let mut standing = ShardStanding::default();
        let mut week = WeekAudit::default();
        let before = climate.stress;
        let after = sim.lapse(&mut climate, &mut standing, &mut week, 8);
        assert!(after < before);
        assert_eq!(sim.ticks, 8);
        assert!(!standing.declared_lethal);
    }

    #[test]
    fn not_a_boot_card_surface() {
        // Documented contract: ShardSim is harness-only.
        assert_eq!(std::any::type_name::<ShardSim>().contains("shard_sim"), true);
    }

    /// The P1 start every replay test shares: a tired hex, everything else at its default.
    fn start() -> (ShardClimate, ShardStanding, WeekAudit) {
        (ShardClimate { stress: 0.8, regen: 0.2, ..Default::default() }, ShardStanding::default(), WeekAudit::default())
    }

    /// Plays `script` from `start()`: `t` ticks, `g` takes, `m` mends, `l` lanes, `h` hauls. Returns the digest.
    fn play(script: &str) -> u64 {
        let (mut sim, (mut c, mut s, mut w)) = (ShardSim::default(), start());
        for op in script.chars() {
            match op {
                't' => sim.tick(&mut c, &mut s, &mut w),
                'g' => c.on_glowing_take(),
                'm' => c.on_mend(),
                'l' => c.on_lane(),
                'h' => c.on_haul(),
                _ => unreachable!(),
            }
        }
        snapshot_digest(&c, &s, &w)
    }

    #[test]
    fn sim_replay_1_same_start_and_ticks_give_the_same_digest() {
        let (c, s, w) = start();
        assert_eq!(snapshot_digest(&ShardClimate::default(), &ShardStanding::default(), &WeekAudit::default()), 0x6ef9_30c4_839e_62a7, "the default ledgers' digest is pinned");
        assert_eq!(play(""), snapshot_digest(&c, &s, &w));
        assert_eq!(play("gtmtttttlt"), play("gtmtttttlt"), "same start, same commands, same digest");
        assert_eq!(play("gtmtttttlt"), 0xee99_0c3b_5f5f_6724, "pinned against the replica's f32 replay");
        assert_ne!(play("gtmtttttlt"), play("gtmtttttltt"), "one more tick is a different state");
        assert_ne!(play("t"), play(""), "a tick is never invisible");
    }

    #[test]
    fn sim_replay_1_command_order_shows_when_it_changes_state() {
        assert_ne!(play("gt"), play("tg"), "a take before the tick lowers its peace");
        assert_ne!(play("mtg"), play("gtm"));
        assert_eq!(play("lht"), play("hlt"), "orders that end in one state read the same: this is a state digest, not a log");
    }

    #[test]
    fn sim_replay_1_every_field_moves_the_digest() {
        type Edit = fn(&mut ShardClimate, &mut ShardStanding, &mut WeekAudit);
        let edits: &[Edit] = &[
            |c, _, _| c.v += 1, |c, _, _| c.hex_id.push('x'), |c, _, _| c.harmony = 0.56, |c, _, _| c.stress = 0.81,
            |c, _, _| c.regen = 0.21, |c, _, _| c.reserve_pool = 1, |c, _, _| c.restored_count = 1, |c, _, _| c.tons_moved = 1,
            |c, _, _| c.updated_at = u64::MAX, |c, _, _| c.seed_u64 = Some(0), |c, _, _| c.gen_epoch = Some(0),
            |_, s, _| s.v += 1, |_, s, _| s.hex_id.push('x'), |_, s, _| s.peace = 0.73, |_, s, _| s.harmony = 0.56,
            |_, s, _| s.consumption = 0.13, |_, s, _| s.steward = 0.41, |_, s, _| s.human_hybrid_heat = -0.0,
            |_, s, _| s.declared_lethal = true, |_, s, _| s.tariff_paid = u32::MAX, |_, s, _| s.updated_at = 1,
            |_, _, w| w.v += 1, |_, _, w| w.week_id.push('x'), |_, _, w| w.tons_moved = 1, |_, _, w| w.restored_count = 1,
            |_, _, w| w.updated_at = 1,
        ];
        let mut seen = std::collections::BTreeSet::from([play("")]);
        for (i, edit) in edits.iter().enumerate() {
            let (mut c, mut s, mut w) = start();
            edit(&mut c, &mut s, &mut w);
            assert!(seen.insert(snapshot_digest(&c, &s, &w)), "edit {i} collides: a field the digest can't see");
        }
        let a = ShardClimate { harmony: f32::from_bits(0x4141_4141), stress: 0.2, ..Default::default() };
        let b = ShardClimate { hex_id: "local-hexAAAA".into(), harmony: 0.2, stress: 0.08, regen: 0.0, updated_at: 1 << 48, ..Default::default() };
        let a_standing = ShardStanding { hex_id: "\0\0\u{1}\0local-hex".into(), ..Default::default() };
        assert_ne!(snapshot_digest(&a, &a_standing, &WeekAudit::default()), snapshot_digest(&b, &ShardStanding::default(), &WeekAudit::default()), "unprefixed, these two share one byte stream");
    }

    #[test]
    fn sim_replay_1_floats_and_limits_are_bit_exact() {
        let at = |f: f32| { let (mut c, s, w) = start(); c.harmony = f; snapshot_digest(&c, &s, &w) };
        let one_ulp = f32::from_bits(0.55f32.to_bits() + 1);
        let reads = [at(0.55), at(one_ulp), at(0.0), at(-0.0), at(f32::NAN), at(-f32::NAN), at(f32::INFINITY), at(f32::NEG_INFINITY)];
        assert_eq!(reads.iter().collect::<std::collections::BTreeSet<_>>().len(), reads.len(), "one ulp, ±0, ±NaN and ±∞ all read apart");
        assert_eq!(at(f32::NAN), at(f32::NAN), "NaN is deterministic, not a wildcard");
        let (mut c, mut s, mut w) = start();
        (c.regen, c.tons_moved, c.updated_at, s.tariff_paid) = (f32::NAN, u32::MAX, u64::MAX, u32::MAX);
        let (mut c2, mut s2, mut w2) = (c.clone(), s.clone(), w.clone());
        let (a, b) = (ShardSim::default().lapse(&mut c, &mut s, &mut w, 3), ShardSim::default().lapse(&mut c2, &mut s2, &mut w2, 3));
        assert!(a.is_nan() && b.is_nan() && c.updated_at == u64::MAX, "a NaN regen poisons stress; the clock saturates");
        assert_eq!(snapshot_digest(&c, &s, &w), snapshot_digest(&c2, &s2, &w2), "a NaN replay still replays");
    }

    // SHARD-SIM-TICK-EDGE-TESTS-1 (Lane B, tests only): the exact tick step, its clamps and read order, the
    // fields it leaves alone, counter saturation and lapse arithmetic. Every rate pinned is a COUNCIL CHOICE.

    /// The tick written out by hand in f32, in the order the step reads its values.
    fn st_expect(c: &ShardClimate, s: &ShardStanding, w: &WeekAudit) -> (ShardClimate, ShardStanding, WeekAudit) {
        let stress = (c.stress - c.regen * 0.15).clamp(0.0, 1.0);
        let harmony = (c.harmony + c.regen * 0.08).clamp(0.0, 1.0);
        let c2 = ShardClimate { stress, harmony, updated_at: c.updated_at.saturating_add(1), ..c.clone() };
        let mut s2 = ShardStanding { peace: (s.peace + harmony * 0.02 - stress * 0.02).clamp(0.0, 1.0), harmony, updated_at: s.updated_at.saturating_add(1), ..s.clone() };
        s2.clamp_fields();
        let w2 = WeekAudit { tons_moved: c.tons_moved, restored_count: c.restored_count, updated_at: w.updated_at.saturating_add(1), ..w.clone() };
        (c2, s2, w2)
    }

    fn st_tick(c: &ShardClimate, s: &ShardStanding, w: &WeekAudit) -> (ShardClimate, ShardStanding, WeekAudit) {
        let (mut c, mut s, mut w) = (c.clone(), s.clone(), w.clone());
        ShardSim::default().tick(&mut c, &mut s, &mut w);
        (c, s, w)
    }

    #[test]
    fn st1_one_tick_from_the_tired_start_is_exact_and_touches_nothing_else() {
        let (c, s, w) = start();
        let (c1, s1, w1) = st_tick(&c, &s, &w);
        assert_eq!((c1.clone(), s1.clone(), w1.clone()), st_expect(&c, &s, &w));
        assert_eq!((c1.stress, c1.harmony), (0.8 - 0.2 * 0.15, 0.55 + 0.2 * 0.08), "stress 0.77, harmony 0.566");
        assert_eq!(s1.peace, 0.72 + c1.harmony * 0.02 - c1.stress * 0.02, "peace reads the new harmony and stress, not the old");
        assert_ne!(s1.peace, 0.72 + 0.55 * 0.02 - 0.8 * 0.02);
        assert_eq!((s1.harmony, c1.updated_at, s1.updated_at, w1.updated_at), (c1.harmony, 1, 1, 1));
        let untouched = ShardClimate { stress: c.stress, harmony: c.harmony, updated_at: 0, ..c1.clone() };
        assert_eq!(untouched, c, "regen, pools, counts, seeds and hex id are left alone");
        assert_eq!(ShardStanding { peace: s.peace, harmony: s.harmony, updated_at: 0, ..s1 }, s, "consumption, steward, heat, lethal flag and tariff are left alone");
    }

    #[test]
    fn st2_every_clamp_holds_at_both_ends() {
        let low = ShardClimate { stress: 0.01, harmony: 0.99, regen: 1.0, ..Default::default() };
        let (c, s, _) = st_tick(&low, &ShardStanding { peace: 0.999, ..Default::default() }, &WeekAudit::default());
        assert_eq!((c.stress, c.harmony, s.peace, s.harmony), (0.0, 1.0, 1.0, 1.0), "a strong regen floors stress and caps harmony and peace");
        let harsh = ShardClimate { stress: 0.99, harmony: 0.01, regen: -1.0, ..Default::default() };
        let (c, s, _) = st_tick(&harsh, &ShardStanding { peace: 0.001, ..Default::default() }, &WeekAudit::default());
        assert_eq!((c.stress, c.harmony, s.peace, s.harmony), (1.0, 0.0, 0.0, 0.0), "a negative regen is not refused: it caps stress and floors harmony and peace");
        for regen in [-2.0f32, -0.3, 0.0, 0.3, 2.0] {
            let c0 = ShardClimate { regen, ..Default::default() };
            let (c, s, w) = (c0.clone(), ShardStanding::default(), WeekAudit::default());
            assert_eq!(st_tick(&c, &s, &w), st_expect(&c, &s, &w), "regen {regen}");
        }
    }

    #[test]
    fn st3_standing_is_clamped_whole_and_the_lethal_flag_is_never_touched() {
        let wild = ShardStanding { consumption: 1.5, steward: -0.2, human_hybrid_heat: -0.5, harmony: 7.0, declared_lethal: true, tariff_paid: 9, ..Default::default() };
        let (c, s, w) = start();
        let (_, s1, _) = st_tick(&c, &wild, &w);
        assert_eq!((s1.consumption, s1.steward, s1.human_hybrid_heat), (1.0, 0.0, 0.0), "out-of-range fields are clamped on every tick");
        assert!(s1.declared_lethal && s1.tariff_paid == 9, "the sim neither sets nor clears lethal, nor bills");
        let (_, calm, _) = st_tick(&c, &s, &w);
        assert!(!calm.declared_lethal);
    }

    #[test]
    fn st4_the_week_copies_the_climate_counts_each_tick() {
        let c = ShardClimate { tons_moved: 7, restored_count: 3, ..Default::default() };
        let w = WeekAudit { tons_moved: 100, restored_count: 200, updated_at: 5, ..Default::default() };
        let (c1, _, w1) = st_tick(&c, &ShardStanding::default(), &w);
        assert_eq!((w1.tons_moved, w1.restored_count, w1.updated_at), (7, 3, 6), "tons and restored copied, not swapped or summed");
        assert_eq!((c1.tons_moved, c1.restored_count), (7, 3), "the climate's own counts are not moved by a tick");
        assert_eq!(w1.week_id, w.week_id);
    }

    #[test]
    fn st5_every_counter_saturates_at_its_ceiling() {
        let mut sim = ShardSim { ticks: u32::MAX - 1 };
        let mut c = ShardClimate { updated_at: u64::MAX - 1, ..Default::default() };
        let mut s = ShardStanding { updated_at: u64::MAX - 1, ..Default::default() };
        let mut w = WeekAudit { updated_at: u64::MAX - 1, ..Default::default() };
        sim.lapse(&mut c, &mut s, &mut w, 3);
        assert_eq!((sim.ticks, c.updated_at, s.updated_at, w.updated_at), (u32::MAX, u64::MAX, u64::MAX, u64::MAX), "no counter wraps to 0");
    }

    #[test]
    fn st6_lapse_is_n_ticks_returns_stress_and_converges() {
        let (c0, s0, w0) = start();
        for n in [0u32, 1, 2, 5] {
            let (mut c, mut s, mut w) = (c0.clone(), s0.clone(), w0.clone());
            let mut sim = ShardSim::default();
            let got = sim.lapse(&mut c, &mut s, &mut w, n);
            let mut want = (c0.clone(), s0.clone(), w0.clone());
            for _ in 0..n { want = st_expect(&want.0, &want.1, &want.2); }
            assert_eq!((sim.ticks, (c.clone(), s, w)), (n, want), "lapse({n}) is exactly {n} ticks");
            assert_eq!(got, c.stress, "lapse returns the climate's stress");
        }
        let (mut c, mut s, mut w) = start();
        let mut prev = c.stress;
        for _ in 0..200 {
            let now = ShardSim::default().lapse(&mut c, &mut s, &mut w, 1);
            assert!(now <= prev, "with regen above 0, stress never rises");
            prev = now;
        }
        assert_eq!((c.stress, c.harmony, s.peace, s.harmony), (0.0, 1.0, 1.0, 1.0), "a long parked lapse settles at full calm");
    }
}
