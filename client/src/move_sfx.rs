//! MOVE-SFX-1 — grounded footsteps. Distance on horizontal speed. Reads only.
use bevy::audio::{AudioPlayer, AudioSource, PlaybackSettings, Volume};
use bevy::prelude::*;
use shared::peace_audio::audio_output_safe;
use crate::companion_bond::CompanionBond;
use crate::human_presence::{SoftPresence, STRIDE_SPEED};
use crate::local_settings::MasterMuteGain;
pub const STEP_ASSET: &str = "audio/footstep.ogg";
pub const STEP_GAIN: f32 = 0.04; // committed peak −3.0 dBFS; x0.04 stays under −27.7
const STEP_METRES: f32 = 1.6;
pub fn step_due(acc: f32, speed: f32, grounded: bool, mounted: bool, dt: f32) -> (f32, bool) {
    if !grounded || mounted || speed <= STRIDE_SPEED { return (acc, false); }
    let next = acc + speed * dt;
    if next >= STEP_METRES { (next - STEP_METRES, true) } else { (next, false) }
}
pub fn step_volume(mute: Option<&MasterMuteGain>) -> Option<f32> {
    let gain = mute.map_or(1.0, |m| if m.muted { 0.0 } else { m.gain }) * STEP_GAIN;
    (gain > 0.0).then_some(gain)
}
pub(crate) fn play_step(cmd: &mut Commands, assets: Option<&AssetServer>, mute: Option<&MasterMuteGain>) {
    if let (true, Some(gain), Some(assets)) = (audio_output_safe(), step_volume(mute), assets) {
        cmd.spawn((AudioPlayer::<AudioSource>(assets.load(STEP_ASSET)), PlaybackSettings::DESPAWN.with_volume(Volume::Linear(gain))));
    }
}
fn footstep(time: Res<Time>, presence: Option<Res<SoftPresence>>, bond: Option<Res<CompanionBond>>, mut acc: Local<f32>, mut cmd: Commands, assets: Option<Res<AssetServer>>, mute: Option<Res<MasterMuteGain>>) {
    let Some(body) = presence.as_deref() else { return };
    let (next, due) = step_due(*acc, Vec2::new(body.velocity.x, body.velocity.z).length(), body.grounded, bond.as_ref().is_some_and(|b| b.mounted), time.delta_secs());
    *acc = next;
    if due { play_step(&mut cmd, assets.as_deref(), mute.as_deref()); }
}
pub struct MoveSfxPlugin;
impl Plugin for MoveSfxPlugin {
    fn build(&self, app: &mut App) { app.add_systems(Update, footstep); }
}
#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::*;
    use shared::peace_audio::audio_output_safe;
    use crate::human_presence::{SoftPresence, STRIDE_SPEED}; use crate::local_settings::MasterMuteGain;
    fn count(speed: f32, grounded: bool, mounted: bool) -> usize {
        let (mut acc, mut n, dt) = (0.0, 0usize, 1.0 / 60.0);
        for _ in 0..120 { let (a, due) = super::step_due(acc, speed, grounded, mounted, dt); acc = a; n += usize::from(due); }
        n
    }
    #[test]
    fn ms1_walk_fewer_than_sprint_idle_zero() { assert!(count(3.4, true, false) < count(5.4, true, false) && count(0.0, true, false) == 0 && count(STRIDE_SPEED, true, false) == 0); }
    #[test]
    fn ms2_air_or_mounted_silent() { assert_eq!((count(5.4, false, false), count(5.4, true, true)), (0, 0)); }
    #[test]
    fn ms3_mute_or_zero_none() {
        let (m, z) = (MasterMuteGain { gain: 1.0, muted: true }, MasterMuteGain { gain: 0.0, muted: false });
        assert_eq!((super::step_volume(Some(&m)), super::step_volume(Some(&z))), (None, None));
    }
    #[test]
    fn ms4_spawn_licence_gain() {
        assert_eq!(super::STEP_GAIN, 0.04);
        assert!(include_str!("../../assets/asset-licenses.csv").contains("assets/audio/footstep.ogg"));
        let expect = audio_output_safe() as usize;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default())).init_asset::<AudioSource>().insert_resource(SoftPresence { velocity: Vec3::new(5.4, 0.0, 0.0), grounded: true, ..Default::default() }).insert_resource(MasterMuteGain { gain: 1.0, muted: false });
        app.world_mut().resource_mut::<Time>().advance_by(std::time::Duration::from_secs_f32(1.0));
        app.world_mut().run_system_once(super::footstep).unwrap();
        assert_eq!(app.world_mut().query::<&AudioPlayer>().iter(app.world_mut()).count(), expect);
    }

    // MOVE-SFX-EDGE-TESTS-1: the exact gate and carry arithmetic of `step_due`, the mute and gain
    // arithmetic of `step_volume`, and the `footstep` system (horizontal speed, mount, mute,
    // accumulator across frames, plugin wiring). Tests only. Spawn counts are scaled by
    // `audio_output_safe()` the way ms4 does, so they hold with or without an audio device;
    // none of these tests touch the environment.
    use super::{footstep, step_due, step_volume, MoveSfxPlugin, STEP_GAIN, STEP_METRES};
    use crate::companion_bond::CompanionBond;
    use bevy::audio::{PlaybackMode, PlaybackSettings, Volume};
    use std::time::Duration;

    fn mse1_audio() -> usize {
        usize::from(audio_output_safe())
    }

    fn mse1_app(velocity: Vec3, grounded: bool) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<AudioSource>()
            .insert_resource(SoftPresence {
                velocity,
                grounded,
                ..Default::default()
            })
            .insert_resource(MasterMuteGain {
                gain: 1.0,
                muted: false,
            });
        app
    }

    /// Runs `footstep` in one persistent schedule (so its `Local` accumulator lives on) for
    /// `frames` frames of `dt` seconds, returning the spawned step count after each frame.
    fn mse1_run(app: &mut App, frames: usize, dt: f32) -> Vec<usize> {
        let mut schedule = Schedule::default();
        schedule.add_systems(footstep);
        (0..frames)
            .map(|_| {
                app.world_mut()
                    .resource_mut::<Time>()
                    .advance_by(Duration::from_secs_f32(dt));
                schedule.run(app.world_mut());
                app.world_mut()
                    .query::<&AudioPlayer>()
                    .iter(app.world())
                    .count()
            })
            .collect()
    }

    #[test]
    fn mse1_step_due_speed_gate_is_strict_and_a_gated_frame_keeps_the_accumulator() {
        assert_eq!(
            step_due(0.7, STRIDE_SPEED, true, false, 1.0),
            (0.7, false),
            "at the stride speed: still"
        );
        assert_eq!(step_due(0.7, 0.0, true, false, 1.0), (0.7, false));
        let (next, due) = step_due(0.7, STRIDE_SPEED + 0.01, true, false, 1.0);
        assert!(
            !due && (next - (0.7 + STRIDE_SPEED + 0.01)).abs() < 1e-6,
            "just over the stride speed walks"
        );
        // Air and mount freeze the distance (no reset, no carry).
        assert_eq!(
            step_due(0.7, 5.4, false, false, 1.0),
            (0.7, false),
            "airborne"
        );
        assert_eq!(step_due(0.7, 5.4, true, true, 1.0), (0.7, false), "mounted");
        assert_eq!(
            step_due(0.7, 5.4, false, true, 1.0),
            (0.7, false),
            "airborne and mounted"
        );
        // A frame with no time adds nothing.
        assert_eq!(step_due(0.7, 5.4, true, false, 0.0), (0.7, false));
    }

    #[test]
    fn mse1_step_due_is_inclusive_at_the_stride_and_carries_the_remainder() {
        // Exactly one stride in one frame: due, nothing left over.
        assert_eq!(step_due(0.0, STEP_METRES, true, false, 1.0), (0.0, true));
        // Just short of the stride: not due, the distance is kept as is.
        let (next, due) = step_due(0.0, STEP_METRES - 0.001, true, false, 1.0);
        assert!(!due && (next - (STEP_METRES - 0.001)).abs() < 1e-6);
        // Overshoot carries: the leftover starts the next stride.
        let (next, due) = step_due(0.0, STEP_METRES * 1.25, true, false, 1.0);
        assert!(due && (next - STEP_METRES * 0.25).abs() < 1e-5, "{next}");
        let (next, due) = step_due(1.5, 1.0, true, false, 0.2);
        assert!(due && (next - 0.1).abs() < 1e-5, "{next}");
        // Distance is speed * dt, not speed alone.
        let (next, due) = step_due(0.0, 4.0, true, false, 0.1);
        assert!(!due && (next - 0.4).abs() < 1e-6, "{next}");
        // The stride itself: 1.6 m.
        assert_eq!(STEP_METRES, 1.6);
    }

    #[test]
    fn mse1_step_due_cadence_over_ten_seconds() {
        // 3.2 m/s is two strides a second: 20 in ten seconds, give or take float drift.
        let (mut acc, mut n) = (0.0f32, 0usize);
        for _ in 0..600 {
            let (a, due) = step_due(acc, 3.2, true, false, 1.0 / 60.0);
            acc = a;
            n += usize::from(due);
        }
        assert!((19..=20).contains(&n), "{n}");
        assert!(
            (0.0..STEP_METRES).contains(&acc),
            "the accumulator stays inside one stride: {acc}"
        );
    }

    #[test]
    fn mse1_step_volume_scales_the_gain_and_every_silent_case_is_none() {
        assert_eq!(
            step_volume(None),
            Some(STEP_GAIN),
            "no mute resource: full gain times the step gain"
        );
        let on = |gain: f32| MasterMuteGain { gain, muted: false };
        assert_eq!(step_volume(Some(&on(1.0))), Some(STEP_GAIN));
        let half = step_volume(Some(&on(0.5))).unwrap();
        assert!((half - 0.5 * STEP_GAIN).abs() < 1e-7, "{half}");
        assert_eq!(
            step_volume(Some(&on(0.0))),
            None,
            "zero gain is silent, not Some(0)"
        );
        assert_eq!(
            step_volume(Some(&on(-0.5))),
            None,
            "a negative gain is silent"
        );
        assert_eq!(
            step_volume(Some(&MasterMuteGain {
                gain: 0.5,
                muted: true
            })),
            None,
            "muted wins over any gain"
        );
        assert_eq!(
            step_volume(Some(&MasterMuteGain {
                gain: 1.0,
                muted: true
            })),
            None
        );
    }

    #[test]
    fn mse1_footstep_uses_horizontal_speed_and_a_persistent_accumulator() {
        let audio = mse1_audio();
        // Pure vertical speed is not walking.
        let mut app = mse1_app(Vec3::new(0.0, 50.0, 0.0), true);
        assert_eq!(mse1_run(&mut app, 10, 1.0).last(), Some(&0));
        // 3-4-5 on x and z: 5 m/s, half a second a frame: 2.5 m per frame, so a step every frame.
        let mut app = mse1_app(Vec3::new(3.0, 50.0, 4.0), true);
        assert_eq!(
            mse1_run(&mut app, 3, 0.5),
            vec![audio, 2 * audio, 3 * audio]
        );
        // 5 m/s in 0.1 s frames is 0.5 m a frame: steps land on frames 4, 7 (then 10, 13) as the
        // remainder carries over (2.0 -> 0.4 -> 1.9 -> 0.3).
        let mut app = mse1_app(Vec3::new(3.0, 0.0, 4.0), true);
        let seen = mse1_run(&mut app, 8, 0.1);
        assert_eq!(
            seen,
            [0, 0, 0, 1, 1, 1, 2, 2].map(|n| n * audio),
            "{seen:?}"
        );
    }

    #[test]
    fn mse1_footstep_is_silent_when_mounted_airborne_muted_or_unattended() {
        let audio = mse1_audio();
        // Mounted bond: silent. Same bond unmounted: steps.
        let mut app = mse1_app(Vec3::new(5.4, 0.0, 0.0), true);
        app.insert_resource(CompanionBond {
            mounted: true,
            ..Default::default()
        });
        assert_eq!(mse1_run(&mut app, 4, 1.0).last(), Some(&0), "mounted");
        let mut app = mse1_app(Vec3::new(5.4, 0.0, 0.0), true);
        app.insert_resource(CompanionBond {
            mounted: false,
            ..Default::default()
        });
        assert_eq!(
            mse1_run(&mut app, 4, 1.0).last(),
            Some(&(4 * audio)),
            "unmounted bond"
        );
        // Airborne: silent.
        let mut app = mse1_app(Vec3::new(5.4, 0.0, 0.0), false);
        assert_eq!(mse1_run(&mut app, 4, 1.0).last(), Some(&0), "airborne");
        // Muted: silent. Zero gain: silent.
        let mut app = mse1_app(Vec3::new(5.4, 0.0, 0.0), true);
        app.insert_resource(MasterMuteGain {
            gain: 1.0,
            muted: true,
        });
        assert_eq!(mse1_run(&mut app, 4, 1.0).last(), Some(&0), "muted");
        app.insert_resource(MasterMuteGain {
            gain: 0.0,
            muted: false,
        });
        assert_eq!(mse1_run(&mut app, 4, 1.0).last(), Some(&0), "zero gain");
        // No presence: nothing to read.
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<AudioSource>();
        assert_eq!(mse1_run(&mut app, 3, 1.0).last(), Some(&0), "no presence");
        // No asset server: nothing to load, and no panic.
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(SoftPresence {
                velocity: Vec3::new(5.4, 0.0, 0.0),
                ..Default::default()
            });
        assert_eq!(
            mse1_run(&mut app, 3, 1.0).last(),
            Some(&0),
            "no asset server"
        );
    }

    #[test]
    fn mse1_a_step_is_a_despawning_one_shot_at_the_scaled_gain() {
        let audio = mse1_audio();
        let mut app = mse1_app(Vec3::new(5.4, 0.0, 0.0), true);
        app.insert_resource(MasterMuteGain {
            gain: 0.5,
            muted: false,
        });
        assert_eq!(mse1_run(&mut app, 1, 1.0), vec![audio]);
        let world = app.world_mut();
        let rows: Vec<_> = world
            .query::<&PlaybackSettings>()
            .iter(world)
            .map(|s| (s.mode, s.volume))
            .collect();
        assert_eq!(rows.len(), audio);
        for (mode, volume) in rows {
            assert!(matches!(mode, PlaybackMode::Despawn));
            assert_eq!(volume, Volume::Linear(0.5 * STEP_GAIN));
        }
    }

    #[test]
    fn mse1_the_plugin_runs_the_footstep_system() {
        let audio = mse1_audio();
        let mut app = mse1_app(Vec3::new(5.4, 0.0, 0.0), true);
        app.add_plugins(MoveSfxPlugin).insert_resource(
            bevy::time::TimeUpdateStrategy::ManualDuration(Duration::from_secs(1)),
        );
        for _ in 0..4 {
            app.update();
        }
        let count = app
            .world_mut()
            .query::<&AudioPlayer>()
            .iter(app.world())
            .count();
        assert!((2 * audio..=4 * audio).contains(&count), "{count}");
    }
}
