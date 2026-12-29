//! SIM-TICK-1: minimal Bevy wiring for the engine-free shared fixed tick and seeded RNG.
//!
//! Creates SimClockRes and SimRngRes as Bevy resources and feeds the shared
//! SimClock from the real frame delta in PreUpdate. No socket, no UI, no
//! player-visible change. Online stays grey.

use bevy::prelude::*;
use shared::sim_tick::{SimClock, SimRngBank, DEFAULT_WORLD_SEED};

/// Client Bevy resource wrapping the engine-free fixed simulation clock.
#[derive(Resource, Debug, Clone, PartialEq, Eq, Default)]
pub struct SimClockRes {
    pub clock: SimClock,
    /// Whole simulation ticks stepped during the current frame.
    pub last_ticks: u32,
}

impl SimClockRes {
    /// Whole simulation ticks elapsed since session start.
    pub fn tick(&self) -> u64 {
        self.clock.tick()
    }

    /// Whole simulation ticks emitted on the current frame.
    pub fn last_ticks(&self) -> u32 {
        self.last_ticks
    }

    /// Simulated seconds stepped on the current frame (last_ticks * fixed_dt).
    pub fn last_step_secs(&self) -> f32 {
        self.last_ticks as f32 * self.clock.fixed_dt_secs()
    }

    /// Total simulated seconds elapsed (whole ticks only).
    pub fn elapsed_secs(&self) -> f32 {
        self.clock.elapsed_secs_f64() as f32
    }
}

/// Client Bevy resource wrapping the engine-free seeded deterministic RNG bank.
#[derive(Resource, Debug, Clone, PartialEq, Eq)]
pub struct SimRngRes {
    pub bank: SimRngBank,
}

impl Default for SimRngRes {
    fn default() -> Self {
        Self {
            bank: SimRngBank::new(DEFAULT_WORLD_SEED),
        }
    }
}

/// Advances the shared fixed simulation clock from the frame delta once per frame.
fn advance_sim_clock(time: Res<Time>, mut sim: ResMut<SimClockRes>) {
    sim.last_ticks = sim.clock.step_secs(time.delta_secs_f64());
}

pub struct SimTickPlugin;

impl Plugin for SimTickPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SimClockRes>()
            .init_resource::<SimRngRes>()
            .add_systems(PreUpdate, advance_sim_clock);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn step_app(app: &mut App, secs: f32) {
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            Duration::from_secs_f32(secs),
        ));
        app.update();
    }

    #[test]
    fn st1_client_plugin_advances_clock_from_frame_delta_and_clamps() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, SimTickPlugin));
        crate::test_env::single_thread(&mut app);

        // First update under ManualDuration advances Time by 0s (startup).
        step_app(&mut app, 0.025);
        // Second update feeds 25ms -> 0 whole 50ms ticks yet.
        step_app(&mut app, 0.025);
        assert_eq!(app.world().resource::<SimClockRes>().tick(), 0);
        assert_eq!(app.world().resource::<SimClockRes>().last_ticks(), 0);

        // Third update feeds another 25ms -> 50ms total -> 1 tick.
        step_app(&mut app, 0.025);
        assert_eq!(app.world().resource::<SimClockRes>().tick(), 1);
        assert_eq!(app.world().resource::<SimClockRes>().last_ticks(), 1);
        assert!((app.world().resource::<SimClockRes>().last_step_secs() - 0.05).abs() < 1e-6);

        // Spiral-of-death hitch (2.0s) clamps to 5 ticks.
        step_app(&mut app, 2.0);
        assert_eq!(app.world().resource::<SimClockRes>().last_ticks(), 5);
        assert_eq!(app.world().resource::<SimClockRes>().tick(), 6);

        // Seeded RNG bank resource is initialized and deterministic.
        let mut rng_res = app.world_mut().resource_mut::<SimRngRes>();
        let a = rng_res.bank.stream("loot").next_u64();
        let mut fresh = SimRngBank::new(DEFAULT_WORLD_SEED);
        assert_eq!(a, fresh.stream("loot").next_u64());
    }
}
