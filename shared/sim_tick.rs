//! SIM-TICK-1: engine-free fixed simulation clock and seeded deterministic RNG.
//!
//! First authority-seam card from docs/NET_CANON.md (Merge 167) and
//! docs/ECONOMY_CANON.md section 7. Pure Rust with no Bevy dependency.
//!
//! Design choices proposed for seat ruling (see docs/NET_CANON.md section 11):
//! - Fixed tick rate: 20 Hz (50,000 us per step), matching
//!   shared/net_predict_persist.rs:38 (TICK_HZ = 20), with a 5-tick (250 ms)
//!   spiral-of-death clamp per frame.
//! - Seeded RNG: dependency-free SplitMix64 with explicit serializable state
//!   and FNV-1a 64-bit named stream forking stored in a BTreeMap.
//! - Seed source: deterministic offline default seed DEFAULT_WORLD_SEED
//!   (0x504F_5752_5553_4831, ASCII "POWRUSH1"); a future authoritative server
//!   supplies the world/shard seed.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Proposed fixed simulation tick rate in Hz (matches shared/net_predict_persist.rs:38).
pub const SIM_TICK_HZ: u32 = crate::net_predict_persist::TICK_HZ;

/// Microseconds per whole simulation tick at SIM_TICK_HZ (50,000 us at 20 Hz).
pub const SIM_FIXED_DT_MICROS: u64 = 1_000_000 / SIM_TICK_HZ as u64;

/// Default maximum whole ticks stepped in one frame (spiral-of-death clamp).
pub const SIM_MAX_TICKS_PER_STEP: u32 = 5;

/// Default maximum frame delta accepted before clamping (250,000 us = 250 ms at 20 Hz).
pub const SIM_MAX_FRAME_MICROS: u64 = SIM_FIXED_DT_MICROS * SIM_MAX_TICKS_PER_STEP as u64;

/// Deterministic offline default world seed (ASCII "POWRUSH1").
pub const DEFAULT_WORLD_SEED: u64 = 0x504F_5752_5553_4831;

const SPLITMIX_GAMMA: u64 = 0x9E37_79B9_7F4A_7C15;
const SPLITMIX_MUL_1: u64 = 0xBF58_476D_1CE4_E5B9;
const SPLITMIX_MUL_2: u64 = 0x94D0_49BB_1331_11EB;

const FNV1A_OFFSET_BASIS: u64 = 0xCBF2_9CE4_8422_2325;
const FNV1A_PRIME: u64 = 0x0000_0100_0000_01B3;

fn default_tick_hz() -> u32 {
    SIM_TICK_HZ
}

fn default_max_ticks_per_step() -> u32 {
    SIM_MAX_TICKS_PER_STEP
}

fn default_world_seed() -> u64 {
    DEFAULT_WORLD_SEED
}

/// Fixed-timestep simulation clock with integer microsecond accumulation.
///
/// Refuses negative, NaN, or infinite deltas and clamps spiral-of-death spikes.
/// All fields carry #[serde(default)] so older saves load cleanly.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SimClock {
    #[serde(default)]
    tick: u64,
    #[serde(default)]
    accumulator_micros: u64,
    #[serde(default = "default_tick_hz")]
    tick_hz: u32,
    #[serde(default = "default_max_ticks_per_step")]
    max_ticks_per_step: u32,
}

impl Default for SimClock {
    fn default() -> Self {
        Self::new(SIM_TICK_HZ, SIM_MAX_TICKS_PER_STEP)
    }
}

impl SimClock {
    /// Creates a clock at tick 0 with the given Hz and per-step tick clamp.
    /// Zero values are sanitized to safe defaults so no division by zero occurs.
    pub fn new(tick_hz: u32, max_ticks_per_step: u32) -> Self {
        Self {
            tick: 0,
            accumulator_micros: 0,
            tick_hz: if tick_hz == 0 { SIM_TICK_HZ } else { tick_hz },
            max_ticks_per_step: max_ticks_per_step.max(1),
        }
    }

    /// Whole simulation ticks elapsed so far.
    pub fn tick(&self) -> u64 {
        self.tick
    }

    /// Effective tick rate in Hz (never zero).
    pub fn tick_hz(&self) -> u32 {
        if self.tick_hz == 0 {
            SIM_TICK_HZ
        } else {
            self.tick_hz
        }
    }

    /// Effective per-step tick clamp (at least 1).
    pub fn max_ticks_per_step(&self) -> u32 {
        self.max_ticks_per_step.max(1)
    }

    /// Microseconds per whole tick (at least 1).
    pub fn fixed_dt_micros(&self) -> u64 {
        (1_000_000u64 / u64::from(self.tick_hz())).max(1)
    }

    /// Seconds per whole tick as f64.
    pub fn fixed_dt_secs_f64(&self) -> f64 {
        1.0 / f64::from(self.tick_hz())
    }

    /// Seconds per whole tick as f32.
    pub fn fixed_dt_secs(&self) -> f32 {
        self.fixed_dt_secs_f64() as f32
    }

    /// Total simulated seconds elapsed (whole ticks only).
    pub fn elapsed_secs_f64(&self) -> f64 {
        self.tick as f64 / f64::from(self.tick_hz())
    }

    /// Remaining sub-tick accumulator in microseconds.
    pub fn accumulator_micros(&self) -> u64 {
        self.accumulator_micros
    }

    /// Maximum frame delta in microseconds before spiral-of-death clamping.
    pub fn max_frame_micros(&self) -> u64 {
        self.fixed_dt_micros()
            .saturating_mul(u64::from(self.max_ticks_per_step()))
    }

    /// Advances the accumulator by delta_micros and returns the number of whole
    /// simulation ticks to run (clamped to max_ticks_per_step).
    pub fn step_micros(&mut self, delta_micros: u64) -> u32 {
        let dt_us = self.fixed_dt_micros();
        let max_ticks = self.max_ticks_per_step();
        let clamped = delta_micros.min(self.max_frame_micros());
        self.accumulator_micros = self.accumulator_micros.saturating_add(clamped);

        let raw_ticks = self.accumulator_micros / dt_us;
        let ticks_u64 = raw_ticks.min(u64::from(max_ticks));
        let consumed = ticks_u64.saturating_mul(dt_us);
        self.accumulator_micros = self.accumulator_micros.saturating_sub(consumed);

        // If clamped at max_ticks, drop excess backlog so spiral-of-death cannot build.
        if raw_ticks > u64::from(max_ticks) && self.accumulator_micros >= dt_us {
            self.accumulator_micros = dt_us.saturating_sub(1);
        }

        self.tick = self.tick.saturating_add(ticks_u64);
        ticks_u64 as u32
    }

    /// Advances the accumulator by delta_secs (in seconds) and returns whole ticks.
    /// Non-finite or non-positive deltas advance by 0 ticks.
    pub fn step_secs(&mut self, delta_secs: f64) -> u32 {
        if !delta_secs.is_finite() || delta_secs <= 0.0 {
            return 0;
        }
        let max_secs = self.max_frame_micros() as f64 / 1_000_000.0;
        let clamped_secs = delta_secs.min(max_secs);
        let micros = (clamped_secs * 1_000_000.0).round() as u64;
        self.step_micros(micros)
    }
}

/// Stafford variant 13 SplitMix64 mixing function.
#[inline]
pub const fn splitmix64_mix(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(SPLITMIX_MUL_1);
    z = (z ^ (z >> 27)).wrapping_mul(SPLITMIX_MUL_2);
    z ^ (z >> 31)
}

/// Stable 64-bit FNV-1a hash for stream labels.
#[inline]
pub const fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut hash = FNV1A_OFFSET_BASIS;
    let mut i = 0;
    while i < bytes.len() {
        hash ^= bytes[i] as u64;
        hash = hash.wrapping_mul(FNV1A_PRIME);
        i += 1;
    }
    hash
}

/// Derives an independent stream seed from a root seed and a stream label.
#[inline]
pub const fn derive_stream_seed(root_seed: u64, label: &str) -> u64 {
    let label_hash = fnv1a_64(label.as_bytes());
    splitmix64_mix(root_seed ^ label_hash.wrapping_mul(SPLITMIX_GAMMA))
}

/// Seeded deterministic PRNG (SplitMix64) with explicit serializable state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SimRng {
    #[serde(default = "default_world_seed")]
    state: u64,
}

impl Default for SimRng {
    fn default() -> Self {
        Self::new(DEFAULT_WORLD_SEED)
    }
}

impl SimRng {
    /// Creates a generator initialized to the given seed.
    pub const fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    /// Restores a generator from its exact internal state.
    pub const fn from_state(state: u64) -> Self {
        Self { state }
    }

    /// Returns the exact internal state for saving or inspection.
    pub const fn state(&self) -> u64 {
        self.state
    }

    /// Forks a deterministic child stream without advancing this generator.
    pub const fn fork(&self, label: &str) -> Self {
        Self {
            state: derive_stream_seed(self.state, label),
        }
    }

    /// Advances state and returns the next u64.
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(SPLITMIX_GAMMA);
        splitmix64_mix(self.state)
    }

    /// Advances state and returns the upper 32 bits as u32.
    pub fn next_u32(&mut self) -> u32 {
        (self.next_u64() >> 32) as u32
    }

    /// Advances state and returns a uniform f64 in [0.0, 1.0).
    pub fn next_f64(&mut self) -> f64 {
        const SCALE: f64 = 1.0 / ((1u64 << 53) as f64);
        ((self.next_u64() >> 11) as f64) * SCALE
    }

    /// Advances state and returns a uniform f32 in [0.0, 1.0).
    pub fn next_f32(&mut self) -> f32 {
        const SCALE: f32 = 1.0 / ((1u32 << 24) as f32);
        ((self.next_u64() >> 40) as f32) * SCALE
    }

    /// Returns a uniform integer in 0..bound using rejection sampling.
    /// Returns 0 when bound <= 1 (never panics).
    pub fn next_range_u64(&mut self, bound: u64) -> u64 {
        if bound <= 1 {
            return 0;
        }
        let threshold = bound.wrapping_neg() % bound;
        loop {
            let v = self.next_u64();
            if v >= threshold {
                return v % bound;
            }
        }
    }

    /// Returns a uniform integer in 0..bound using rejection sampling.
    /// Returns 0 when bound <= 1 (never panics).
    pub fn next_range_u32(&mut self, bound: u32) -> u32 {
        self.next_range_u64(u64::from(bound)) as u32
    }
}

/// Collection of named independent RNG streams backed by a BTreeMap.
///
/// Forking or drawing from one named stream (for example "loot") never affects
/// any other stream (for example "combat"). All fields carry #[serde(default)]
/// so older saves load cleanly.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SimRngBank {
    #[serde(default = "default_world_seed")]
    root_seed: u64,
    #[serde(default)]
    streams: BTreeMap<String, SimRng>,
}

impl Default for SimRngBank {
    fn default() -> Self {
        Self::new(DEFAULT_WORLD_SEED)
    }
}

impl SimRngBank {
    /// Creates a new stream bank from root_seed with no active streams yet.
    pub fn new(root_seed: u64) -> Self {
        Self {
            root_seed,
            streams: BTreeMap::new(),
        }
    }

    /// Returns the root seed used to derive named streams.
    pub fn root_seed(&self) -> u64 {
        self.root_seed
    }

    /// Returns a mutable reference to the named stream, forking it from
    /// root_seed on first access.
    pub fn stream(&mut self, name: &str) -> &mut SimRng {
        let root_seed = self.root_seed;
        self.streams
            .entry(name.to_string())
            .or_insert_with(|| SimRng::new(derive_stream_seed(root_seed, name)))
    }

    /// Inspects an already-forked stream without creating it.
    pub fn get_stream(&self, name: &str) -> Option<&SimRng> {
        self.streams.get(name)
    }

    /// Number of streams currently materialized in this bank.
    pub fn stream_count(&self) -> usize {
        self.streams.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sim_tick_golden_values_for_seed_zero() {
        // Standard SplitMix64 reference outputs for seed 0.
        let mut rng = SimRng::new(0);
        assert_eq!(rng.next_u64(), 0xE220_A839_7B1D_CDAF);
        assert_eq!(rng.next_u64(), 0x6E78_9E6A_A1B9_65F4);
        assert_eq!(rng.next_u64(), 0x06C4_5D18_8009_454F);
    }

    #[test]
    fn sim_tick_golden_values_for_default_world_seed() {
        let mut a = SimRng::new(DEFAULT_WORLD_SEED);
        let mut b = SimRng::new(DEFAULT_WORLD_SEED);
        let seq_a: Vec<u64> = (0..4).map(|_| a.next_u64()).collect();
        let seq_b: Vec<u64> = (0..4).map(|_| b.next_u64()).collect();
        assert_eq!(seq_a, seq_b);
        // Pin exact golden sequence for DEFAULT_WORLD_SEED ("POWRUSH1").
        assert_eq!(
            seq_a,
            vec![
                0xA510_9099_AC45_2971,
                0x0758_DE1A_0FCD_C4B8,
                0x28ED_2415_31A2_21C1,
                0xEEF7_9CAC_8447_BA67,
            ]
        );
    }

    #[test]
    fn sim_tick_determinism_clock_and_rng_identical() {
        let deltas_us = [16_667u64, 16_667, 16_666, 33_333, 100_000, 10_000, 40_000];
        let run = || {
            let mut clock = SimClock::default();
            let mut bank = SimRngBank::new(0x1234_5678_9ABC_DEF0);
            let mut ticks_per_frame = Vec::new();
            let mut draws = Vec::new();
            for &dt in &deltas_us {
                let n = clock.step_micros(dt);
                ticks_per_frame.push(n);
                for _ in 0..n {
                    draws.push(bank.stream("loot").next_u64());
                }
            }
            (clock.tick(), ticks_per_frame, draws)
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn sim_tick_accumulator_variable_deltas_and_spiral_clamp() {
        let mut clock = SimClock::default();
        assert_eq!(clock.tick_hz(), 20);
        assert_eq!(clock.fixed_dt_micros(), 50_000);
        assert_eq!(clock.max_ticks_per_step(), 5);

        // 16ms + 16ms + 18ms = 50ms -> 1 whole tick, 0 remainder.
        assert_eq!(clock.step_micros(16_000), 0);
        assert_eq!(clock.step_micros(16_000), 0);
        assert_eq!(clock.step_micros(18_000), 1);
        assert_eq!(clock.tick(), 1);
        assert_eq!(clock.accumulator_micros(), 0);

        // 125ms -> 2 ticks + 25ms remainder.
        assert_eq!(clock.step_micros(125_000), 2);
        assert_eq!(clock.tick(), 3);
        assert_eq!(clock.accumulator_micros(), 25_000);

        // 25ms -> completes the 4th tick.
        assert_eq!(clock.step_micros(25_000), 1);
        assert_eq!(clock.tick(), 4);
        assert_eq!(clock.accumulator_micros(), 0);

        // Huge 5-second hitch is clamped to max_ticks_per_step (5) and leaves no backlog >= 1 tick.
        assert_eq!(clock.step_secs(5.0), SIM_MAX_TICKS_PER_STEP);
        assert_eq!(clock.tick(), 4 + u64::from(SIM_MAX_TICKS_PER_STEP));
        assert!(clock.accumulator_micros() < clock.fixed_dt_micros());

        // Non-finite or negative deltas step 0 ticks.
        assert_eq!(clock.step_secs(-1.0), 0);
        assert_eq!(clock.step_secs(f64::NAN), 0);
        assert_eq!(clock.step_secs(f64::INFINITY), 0);
        assert_eq!(clock.tick(), 4 + u64::from(SIM_MAX_TICKS_PER_STEP));
    }

    #[test]
    fn sim_tick_save_restore_round_trips_and_continues_identically() {
        let mut clock = SimClock::default();
        clock.step_micros(130_000); // 2 ticks, 30_000 us remainder

        let mut bank = SimRngBank::new(0xCAFE_BABE_0000_0001);
        let _ = bank.stream("loot").next_u64();
        let _ = bank.stream("loot").next_u64();
        let _ = bank.stream("combat").next_u32();

        let clock_json = serde_json::to_string(&clock).expect("serialize clock");
        let bank_json = serde_json::to_string(&bank).expect("serialize bank");

        let mut clock_restored: SimClock = serde_json::from_str(&clock_json).expect("deserialize clock");
        let mut bank_restored: SimRngBank = serde_json::from_str(&bank_json).expect("deserialize bank");

        assert_eq!(clock_restored, clock);
        assert_eq!(bank_restored, bank);

        // Continuation must match identically.
        assert_eq!(clock_restored.step_micros(20_000), clock.step_micros(20_000));
        assert_eq!(clock_restored.tick(), clock.tick());
        for _ in 0..8 {
            assert_eq!(
                bank_restored.stream("loot").next_u64(),
                bank.stream("loot").next_u64()
            );
            assert_eq!(
                bank_restored.stream("combat").next_u64(),
                bank.stream("combat").next_u64()
            );
        }

        // Old-save compatibility: empty JSON object loads cleanly via #[serde(default)].
        let empty_clock: SimClock = serde_json::from_str("{}").expect("default clock");
        assert_eq!(empty_clock, SimClock::default());
        let empty_bank: SimRngBank = serde_json::from_str("{}").expect("default bank");
        assert_eq!(empty_bank, SimRngBank::default());
    }

    #[test]
    fn sim_tick_stream_independence() {
        let seed = 0xDEAD_BEEF_1337_4242;

        // Bank A draws only from combat.
        let mut a = SimRngBank::new(seed);
        let combat_a: Vec<u64> = (0..10).map(|_| a.stream("combat").next_u64()).collect();

        // Bank B draws heavily from loot and forge first, then draws from combat.
        let mut b = SimRngBank::new(seed);
        for _ in 0..500 {
            let _ = b.stream("loot").next_u64();
        }
        for _ in 0..25 {
            let _ = b.stream("forge").next_range_u32(100);
        }
        let combat_b: Vec<u64> = (0..10).map(|_| b.stream("combat").next_u64()).collect();

        assert_eq!(combat_a, combat_b);

        // Distinct stream names produce distinct sequences.
        let mut c = SimRngBank::new(seed);
        let loot_first = c.stream("loot").next_u64();
        let combat_first = c.stream("combat").next_u64();
        assert_ne!(loot_first, combat_first);

        // SimRng::fork does not mutate parent.
        let mut p1 = SimRng::new(seed);
        let mut p2 = SimRng::new(seed);
        let mut child = p1.fork("salvage");
        let _ = child.next_u64();
        assert_eq!(p1.next_u64(), p2.next_u64());
    }

    #[test]
    fn sim_tick_ranges_and_floats_are_in_bounds() {
        let mut rng = SimRng::new(42);
        assert_eq!(rng.next_range_u64(0), 0);
        assert_eq!(rng.next_range_u64(1), 0);
        assert_eq!(rng.next_range_u32(0), 0);
        assert_eq!(rng.next_range_u32(1), 0);
        for _ in 0..200 {
            assert!(rng.next_range_u64(7) < 7);
            assert!(rng.next_range_u32(13) < 13);
            let f = rng.next_f64();
            assert!((0.0..1.0).contains(&f));
            let f32v = rng.next_f32();
            assert!((0.0..1.0).contains(&f32v));
        }
    }
}
