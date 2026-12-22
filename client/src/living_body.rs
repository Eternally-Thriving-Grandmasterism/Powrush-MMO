/*!
 * Living Body — v22.13.0
 *
 * Breath, carry, shade. Grove / Heartwood rest the lungs.
 *
 * H-2026-09-11-B: the same breath / heavy / winded state now names a `BodyTell`
 * so Presentation can show it on the person (PERSON_READ_SPEC §4 Stance).
 * Reads only — no new sim write, no new verb.
 *
 * Contact: info@Rathor.ai | Yoi ⚡
 */

use bevy::prelude::*;

use crate::fabricator::FabricatorYard;
use crate::harvest_feel::SoftRbePool;
use crate::input::PlayerInput;
use crate::living_practice_loop::SoftPlayerRealm;

#[derive(Resource, Debug)]
pub struct LivingBody {
    pub breath: f32,
    pub heavy: bool,
    pub winded: bool,
    pub in_shade: bool,
}

impl Default for LivingBody {
    fn default() -> Self {
        Self {
            breath: 1.0,
            heavy: false,
            winded: false,
            in_shade: false,
        }
    }
}

/// What the lungs and the load are saying, named for the body rig.
///
/// Presentation only: the sim still owns `breath` / `heavy` / `winded`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BodyTell {
    /// Rested and unladen — stand tall.
    #[default]
    Easy,
    /// Carrying a full pool — chest folds down over the load.
    Heavy,
    /// Out of breath — deepest fold, slowest, biggest chest rise.
    Winded,
}

impl BodyTell {
    /// Waist bow (radians) the load pulls out of a standing person.
    pub fn waist_load(self) -> f32 {
        match self {
            BodyTell::Easy => 0.0,
            BodyTell::Heavy => 0.17,
            BodyTell::Winded => 0.29,
        }
    }

    /// Elbows-out flare (radians) so a loaded stance is not a straight pillar.
    pub fn arm_flare(self) -> f32 {
        match self {
            BodyTell::Easy => 0.06,
            BodyTell::Heavy => 0.22,
            BodyTell::Winded => 0.17,
        }
    }

    /// Knee give (metres) under the load.
    pub fn knee_give(self) -> f32 {
        match self {
            BodyTell::Easy => 0.0,
            BodyTell::Heavy => 0.035,
            BodyTell::Winded => 0.055,
        }
    }
}

impl LivingBody {
    pub fn carry_mul(&self) -> f32 {
        if self.heavy {
            0.82
        } else {
            1.0
        }
    }

    pub fn can_sprint(&self) -> bool {
        self.breath > 0.08 && !self.winded
    }

    /// Winded reads before heavy: empty lungs are the louder tell.
    pub fn tell(&self) -> BodyTell {
        if self.winded {
            BodyTell::Winded
        } else if self.heavy {
            BodyTell::Heavy
        } else {
            BodyTell::Easy
        }
    }

    /// Chest rise per breath (metres) — spent lungs heave, rested lungs barely move.
    pub fn breath_rise(&self) -> f32 {
        let spent = 1.0 - self.breath.clamp(0.0, 1.0);
        let base = 0.012 + spent * 0.030;
        if self.winded {
            base + 0.016
        } else {
            base
        }
    }

    /// Breath cycles per second — winded is slower and heavier, not faster.
    pub fn breath_rate(&self) -> f32 {
        if self.winded {
            0.62
        } else {
            0.95 - (1.0 - self.breath.clamp(0.0, 1.0)) * 0.22
        }
    }
}

pub struct LivingBodyPlugin;

impl Plugin for LivingBodyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LivingBody>()
            .add_systems(Update, breathe_and_weigh);
    }
}

fn breathe_and_weigh(
    time: Res<Time>,
    input: Res<PlayerInput>,
    pool: Res<SoftRbePool>,
    realm: Res<SoftPlayerRealm>,
    yard: Option<Res<FabricatorYard>>,
    mut body: ResMut<LivingBody>,
) {
    let dt = time.delta_secs();
    let stocked = yard.as_ref().is_some_and(|y| y.fab.crate_stock > 0);
    body.heavy = pool.vitality >= 3.2 || stocked;
    body.in_shade = matches!(realm.current, Some(0) | Some(2));
    let moving = input.movement.length_squared() > 0.04;
    let want_sprint = input.sprint && moving && body.can_sprint();
    if want_sprint {
        body.breath = (body.breath - dt * 0.28).max(0.0);
        if body.breath <= 0.08 {
            body.winded = true;
        }
    } else {
        let mut recover = if moving { 0.16 } else { 0.28 };
        if body.in_shade {
            recover *= 1.55;
        }
        body.breath = (body.breath + dt * recover).min(1.0);
        if body.breath >= 0.42 {
            body.winded = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn winded_tell_beats_heavy_tell() {
        let easy = LivingBody::default();
        assert_eq!(easy.tell(), BodyTell::Easy);
        let heavy = LivingBody {
            heavy: true,
            ..Default::default()
        };
        assert_eq!(heavy.tell(), BodyTell::Heavy);
        let both = LivingBody {
            heavy: true,
            winded: true,
            breath: 0.04,
            ..Default::default()
        };
        assert_eq!(both.tell(), BodyTell::Winded);
    }

    #[test]
    fn load_folds_the_waist_in_named_steps() {
        assert_eq!(BodyTell::Easy.waist_load(), 0.0);
        assert!(BodyTell::Heavy.waist_load() > BodyTell::Easy.waist_load());
        assert!(BodyTell::Winded.waist_load() > BodyTell::Heavy.waist_load());
        assert!(BodyTell::Winded.knee_give() > BodyTell::Heavy.knee_give());
        assert!(BodyTell::Heavy.arm_flare() > BodyTell::Easy.arm_flare());
    }

    #[test]
    fn spent_lungs_heave_slower_and_deeper() {
        let rested = LivingBody::default();
        let tired = LivingBody {
            breath: 0.20,
            ..Default::default()
        };
        let winded = LivingBody {
            breath: 0.04,
            winded: true,
            ..Default::default()
        };
        assert!(tired.breath_rise() > rested.breath_rise());
        assert!(winded.breath_rise() > tired.breath_rise());
        assert!(winded.breath_rate() < tired.breath_rate());
        assert!(tired.breath_rate() < rested.breath_rate());
    }

    #[test]
    fn carry_and_sprint_gates_are_unchanged() {
        let heavy = LivingBody {
            heavy: true,
            ..Default::default()
        };
        assert!(heavy.carry_mul() < 1.0);
        assert!(LivingBody::default().can_sprint());
        let winded = LivingBody {
            breath: 0.05,
            winded: true,
            ..Default::default()
        };
        assert!(!winded.can_sprint());
    }

    /// H1: `breathe_and_weigh` alone for one frame, with a yard holding `stock` crates or no yard.
    fn weigh(vitality: f32, stock: Option<u32>) -> LivingBody {
        let mut app = App::new();
        app.add_plugins(bevy::MinimalPlugins)
            .init_resource::<PlayerInput>()
            .init_resource::<SoftPlayerRealm>()
            .init_resource::<LivingBody>()
            .insert_resource(SoftRbePool { vitality, ..Default::default() })
            .add_systems(Update, breathe_and_weigh);
        if let Some(crate_stock) = stock {
            let fab = shared::fabricator::Fabricator { crate_stock, ..Default::default() };
            app.insert_resource(crate::fabricator::FabricatorYard { fab, bench_glow: 0.0 });
        }
        app.update();
        app.world_mut().remove_resource::<LivingBody>().unwrap()
    }

    /// HL6 — `vitality >= 3.2` is still heavy with stock 0 or no yard, and heavy still carries at 0.82.
    #[test]
    fn hl6_vitality_still_marks_heavy() {
        for stock in [None, Some(0)] {
            let (full, light) = (weigh(3.2, stock), weigh(3.1, stock));
            assert_eq!((full.heavy, full.carry_mul(), light.heavy, light.carry_mul()), (true, 0.82, false, 1.0));
        }
    }

    /// HL6 — one stocked LaneCrate is heavy below 3.2 at the same 0.82; winded still beats heavy.
    #[test]
    fn hl6_stocked_crate_marks_heavy_below_vitality() {
        let body = weigh(0.0, Some(1));
        assert_eq!((body.heavy, body.carry_mul(), body.tell()), (true, 0.82, BodyTell::Heavy));
        let winded = LivingBody { winded: true, breath: 0.04, ..body };
        assert_eq!(winded.tell(), BodyTell::Winded);
    }

    // LIVING-BODY-EDGE-TESTS-1: `breathe_and_weigh` on its own, and the clamps and gates of the
    // pure lung maths. Tests only. The stamina rates and thresholds belong to Sherif, so the
    // system tests compare drain and recovery against each other and bracket the hysteresis
    // thresholds loosely; only the sprint gate (0.08) that an existing test already calls
    // "unchanged" is pinned exactly.
    use bevy::ecs::system::RunSystemOnce;
    use std::time::Duration;

    struct Lbe1 {
        world: World,
    }

    impl Lbe1 {
        fn new() -> Self {
            let mut world = World::new();
            world.insert_resource(Time::<()>::default());
            world.init_resource::<PlayerInput>();
            world.init_resource::<SoftRbePool>();
            world.init_resource::<SoftPlayerRealm>();
            world.init_resource::<LivingBody>();
            Self { world }
        }

        fn walk(mut self, movement: Vec2, sprint: bool) -> Self {
            let mut input = self.world.resource_mut::<PlayerInput>();
            input.movement = movement;
            input.sprint = sprint;
            self
        }

        fn lungs(mut self, breath: f32, winded: bool) -> Self {
            let mut body = self.world.resource_mut::<LivingBody>();
            body.breath = breath;
            body.winded = winded;
            self
        }

        fn realm(mut self, current: Option<u8>) -> Self {
            self.world.resource_mut::<SoftPlayerRealm>().current = current;
            self
        }

        fn step(&mut self, dt: f32) -> &mut Self {
            self.world
                .resource_mut::<Time>()
                .advance_by(Duration::from_secs_f32(dt));
            self.world.run_system_once(breathe_and_weigh).unwrap();
            self
        }

        fn body(&self) -> &LivingBody {
            self.world.resource::<LivingBody>()
        }
    }

    const LBE1_RUN: Vec2 = Vec2::new(1.0, 0.0);

    #[test]
    fn lbe1_shade_follows_the_realm() {
        for (realm, shade) in [
            (None, false),
            (Some(0), true),
            (Some(1), false),
            (Some(2), true),
            (Some(3), false),
            (Some(9), false),
        ] {
            let mut sim = Lbe1::new().realm(realm);
            sim.step(0.1);
            assert_eq!(sim.body().in_shade, shade, "realm {realm:?}");
        }
        // Leaving the shade clears it again.
        let mut sim = Lbe1::new().realm(Some(0));
        sim.step(0.1);
        assert!(sim.body().in_shade);
        sim.world.resource_mut::<SoftPlayerRealm>().current = Some(1);
        sim.step(0.1);
        assert!(!sim.body().in_shade);
    }

    #[test]
    fn lbe1_heavy_is_recomputed_every_frame() {
        let mut sim = Lbe1::new();
        sim.world.resource_mut::<LivingBody>().heavy = true;
        sim.step(0.1);
        assert!(
            !sim.body().heavy,
            "a stale heavy flag is cleared when nothing is carried"
        );
        sim.world.resource_mut::<SoftRbePool>().vitality = 3.2;
        sim.step(0.1);
        assert!(sim.body().heavy);
        sim.world.resource_mut::<SoftRbePool>().vitality = 0.0;
        sim.step(0.1);
        assert!(!sim.body().heavy, "and cleared again when the load goes");
    }

    #[test]
    fn lbe1_only_a_moving_sprint_with_breath_drains_it() {
        let drain = |movement: Vec2, sprint: bool, breath: f32, winded: bool| {
            let mut sim = Lbe1::new().walk(movement, sprint).lungs(breath, winded);
            sim.step(0.1);
            sim.body().breath - breath
        };
        assert!(
            drain(LBE1_RUN, true, 0.9, false) < 0.0,
            "sprinting while moving spends breath"
        );
        assert!(drain(LBE1_RUN, false, 0.9, false) > 0.0, "walking recovers");
        assert!(
            drain(Vec2::ZERO, true, 0.9, false) > 0.0,
            "sprint held but standing still recovers"
        );
        assert!(
            drain(Vec2::new(0.1, 0.0), true, 0.9, false) > 0.0,
            "a stick inside the dead zone is not moving"
        );
        assert!(
            drain(Vec2::new(0.3, 0.0), true, 0.9, false) < 0.0,
            "a clear stick push is moving"
        );
        assert!(
            drain(Vec2::new(0.0, -1.0), true, 0.9, false) < 0.0,
            "any direction counts"
        );
        assert!(
            drain(LBE1_RUN, true, 0.9, true) > 0.0,
            "winded cannot sprint, so it recovers"
        );
        assert!(
            drain(LBE1_RUN, true, 0.05, false) > 0.0,
            "spent lungs cannot sprint, so they recover"
        );
    }

    #[test]
    fn lbe1_drain_scales_with_time_and_never_goes_below_zero() {
        let spent = |dt: f32| {
            let mut sim = Lbe1::new().walk(LBE1_RUN, true).lungs(1.0, false);
            sim.step(dt);
            1.0 - sim.body().breath
        };
        let (one, two) = (spent(0.1), spent(0.2));
        assert!(one > 0.0 && (two / one - 2.0).abs() < 1e-3, "{one} {two}");
        let mut sim = Lbe1::new().walk(LBE1_RUN, true).lungs(0.5, false);
        sim.step(100.0);
        assert_eq!(sim.body().breath, 0.0, "floored at zero");
        assert!(sim.body().winded);
    }

    #[test]
    fn lbe1_recovery_ranks_still_over_moving_and_shade_over_sun_and_caps_at_one() {
        let gain = |movement: Vec2, realm: Option<u8>| {
            let mut sim = Lbe1::new()
                .walk(movement, false)
                .lungs(0.2, false)
                .realm(realm);
            sim.step(0.1);
            sim.body().breath - 0.2
        };
        let (still, moving) = (gain(Vec2::ZERO, None), gain(LBE1_RUN, None));
        assert!(still > moving && moving > 0.0, "{still} {moving}");
        let (still_shade, moving_shade) = (gain(Vec2::ZERO, Some(0)), gain(LBE1_RUN, Some(2)));
        assert!(
            still_shade > still && moving_shade > moving,
            "shade recovers faster"
        );
        assert!(
            still_shade / still < 2.0 && still_shade / still > 1.2,
            "a boost, not a different mechanic"
        );
        // Doubling the time doubles the recovery, and it stops at a full chest.
        let mut sim = Lbe1::new().lungs(0.2, false);
        sim.step(0.2);
        assert!((sim.body().breath - 0.2 - 2.0 * still).abs() < 1e-4);
        let mut sim = Lbe1::new().lungs(0.9, false);
        sim.step(100.0);
        assert_eq!(sim.body().breath, 1.0);
    }

    #[test]
    fn lbe1_winded_latches_when_spent_and_only_lifts_after_a_real_recovery() {
        // Just above the sprint gate: not winded after the frame. Below it: winded.
        let mut sim = Lbe1::new().walk(LBE1_RUN, true).lungs(0.1, false);
        sim.step(0.05);
        assert!(!sim.body().winded && sim.body().breath < 0.1 && sim.body().breath > 0.08);
        let mut sim = Lbe1::new().walk(LBE1_RUN, true).lungs(0.1, false);
        sim.step(0.2);
        assert!(sim.body().winded && sim.body().breath < 0.08);
        // Keep holding sprint and running: the lungs refill but the body stays winded until
        // well past the gate, and then lifts for good.
        let mut was_winded_midway = false;
        let mut frames = 0;
        while sim.body().winded && frames < 500 {
            sim.step(0.05);
            frames += 1;
            if sim.body().breath > 0.2 && sim.body().breath < 0.3 {
                was_winded_midway |= sim.body().winded;
            }
        }
        assert!(frames < 500, "it does lift");
        assert!(
            was_winded_midway,
            "still winded between the sprint gate and the lift"
        );
        assert!(
            sim.body().breath > 0.3,
            "lifted well above the sprint gate: {}",
            sim.body().breath
        );
        assert!(
            sim.body().breath < 0.8,
            "and well before a full chest: {}",
            sim.body().breath
        );
        // A body that is not winded and not spent can sprint again.
        sim.step(0.05);
        assert!(sim.body().can_sprint());
    }

    #[test]
    fn lbe1_a_full_chest_lifts_winded_even_while_sprint_is_held_and_a_low_one_does_not() {
        let mut sim = Lbe1::new().walk(LBE1_RUN, true).lungs(1.0, true);
        // Winded with a full chest still cannot sprint (the system takes the recovery branch),
        // and a full chest clears the flag.
        sim.step(0.1);
        assert!(!sim.body().winded);
        assert_eq!(sim.body().breath, 1.0);
        // Spent and winded, not moving: stays winded while below the lift, whatever the input.
        let mut sim = Lbe1::new().lungs(0.1, true);
        sim.step(0.05);
        assert!(sim.body().winded && sim.body().breath > 0.1);
    }

    #[test]
    fn lbe1_the_plugin_registers_the_body_and_the_system() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<PlayerInput>()
            .init_resource::<SoftRbePool>()
            .init_resource::<SoftPlayerRealm>()
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                Duration::from_millis(100),
            ))
            .add_plugins(LivingBodyPlugin);
        assert_eq!(app.world().resource::<LivingBody>().breath, 1.0);
        app.world_mut().resource_mut::<PlayerInput>().movement = LBE1_RUN;
        app.world_mut().resource_mut::<PlayerInput>().sprint = true;
        for _ in 0..5 {
            app.update();
        }
        assert!(
            app.world().resource::<LivingBody>().breath < 1.0,
            "the system ran"
        );
    }

    #[test]
    fn lbe1_sprint_gate_and_lung_clamps() {
        // The gate: strictly above 0.08, and never while winded, whatever the breath.
        let at = |breath: f32, winded: bool| {
            LivingBody {
                breath,
                winded,
                ..Default::default()
            }
            .can_sprint()
        };
        assert!(!at(0.08, false) && at(0.081, false) && at(1.0, false));
        assert!(!at(1.0, true) && !at(0.0, false));
        // Out-of-range breath is clamped before it shapes the chest or the rate.
        let body = |breath: f32, winded: bool| LivingBody {
            breath,
            winded,
            ..Default::default()
        };
        assert_eq!(
            body(2.0, false).breath_rise(),
            body(1.0, false).breath_rise()
        );
        assert_eq!(
            body(-1.0, false).breath_rise(),
            body(0.0, false).breath_rise()
        );
        assert_eq!(
            body(2.0, false).breath_rate(),
            body(1.0, false).breath_rate()
        );
        assert_eq!(
            body(-1.0, false).breath_rate(),
            body(0.0, false).breath_rate()
        );
        // Winded: the rate ignores the breath, the rise is deeper than the same lungs unwinded.
        assert_eq!(
            body(0.04, true).breath_rate(),
            body(0.9, true).breath_rate()
        );
        assert!(body(0.5, true).breath_rise() > body(0.5, false).breath_rise());
        assert!(body(0.0, false).breath_rise() > body(1.0, false).breath_rise());
        assert!(body(0.0, false).breath_rate() < body(1.0, false).breath_rate());
        // The winded rate is slower than even empty unwinded lungs, as the doc says.
        assert!(body(0.5, true).breath_rate() < body(0.0, false).breath_rate());
    }

    #[test]
    fn lbe1_each_tell_has_its_own_stance_numbers() {
        use BodyTell::*;
        // Waist, flare and knee are ordered by how much the body is carrying or spent.
        assert!(
            Winded.arm_flare() > Easy.arm_flare() && Winded.arm_flare() < Heavy.arm_flare(),
            "winded flares less than heavy"
        );
        assert!(Heavy.knee_give() > Easy.knee_give());
        assert_eq!(Easy.knee_give(), 0.0);
        assert_eq!(BodyTell::default(), Easy);
        // The default body is rested and unladen.
        let body = LivingBody::default();
        assert_eq!(
            (body.breath, body.heavy, body.winded, body.in_shade),
            (1.0, false, false, false)
        );
        assert_eq!(body.tell(), Easy);
    }
}
