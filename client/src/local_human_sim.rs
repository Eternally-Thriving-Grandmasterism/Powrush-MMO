/*!
 * Local Human Sim — v22.15.0
 *
 * Three practice travelers. Local tick. Peer file for U.
 * Shared inhale if one stands in your pocket.
 * Contact: info@Rathor.ai | Yoi ⚡
 */

use bevy::prelude::*;
use bevy::gltf::GltfAssetLabel;
use bevy::world_serialization::WorldAssetRoot;
use std::time::Duration;

use crate::flow_weather::FlowWeather;
use crate::human_presence::SoftPresence;
use crate::title_screen::gltf_integration::{asset_file_present, practice_traveler_capsule};
use crate::lattice_flow_share::LatticeFlowShareEnvelope;
use shared::skirmish_well::WELL_ANCHORS;

const PEER_PATH: &str = "data/powrush_lattice_flow_share_peer.json";
const POCKET: f32 = 5.8;
const WALK: &str = "CharacterArmature|Walk";
const TRAVELER_WALK_CLIP_SPEED: f32 = 1.35; // m/s at rate 1.0
const FOOT: f32 = 0.695;
const YARD_GROUND_Y: f32 = 0.0; // ClimateGround climate_plane.rs:1525
fn traveler_root(at: Vec3) -> Vec3 { at.with_y(YARD_GROUND_Y + FOOT) }
fn traveler_dress_child() -> Transform { Transform::from_xyz(0.0, -FOOT, 0.0) }
const WELLS: [Vec3; 3] = [
    Vec3::new(WELL_ANCHORS[0].0, WELL_ANCHORS[0].1, WELL_ANCHORS[0].2),
    Vec3::new(WELL_ANCHORS[1].0, WELL_ANCHORS[1].1, WELL_ANCHORS[1].2),
    Vec3::new(WELL_ANCHORS[2].0, WELL_ANCHORS[2].1, WELL_ANCHORS[2].2),
];

#[derive(Component)]
struct PracticeTraveler {
    well: usize,
    phase: f32,
    walk_rate: f32,
}

#[derive(Component)]
pub struct TravelerDress(Handle<Gltf>);

#[derive(Component)]
struct TravelerWalkReady;

#[derive(Component)]
struct TravelerSceneSpawned;

#[derive(Resource, Debug)]
pub struct LocalHumanSim {
    pub active: bool,
    pub pocket: u32,
    pub last_peer_write: f64,
}

impl Default for LocalHumanSim {
    fn default() -> Self {
        Self {
            active: true,
            pocket: 0,
            last_peer_write: -30.0,
        }
    }
}

pub struct LocalHumanSimPlugin;

impl Plugin for LocalHumanSimPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LocalHumanSim>()
            .add_systems(Startup, seed_travelers)
            .add_systems(Update, (walk_wells, share_inhale, write_practice_peer))
            .add_systems(Update, (attach_traveler_scene, dress_walk, pace_walk.after(walk_wells)).chain());
    }
}

fn glb(name: &str) -> &'static str {
    match name {
        "Mira" => "models/quaternius-modular-men/mira-traveler.glb",
        "Ko" => "models/quaternius-modular-men/ko-traveler.glb",
        "Ren" => "models/quaternius-modular-men/ren-traveler.glb",
        _ => "",
    }
}

fn seed_travelers(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    assets: Res<AssetServer>,
    gltfs: Option<Res<Assets<Gltf>>>,
) {
    let mesh = meshes.add(Capsule3d::new(0.22, 0.95));
    for (name, color, well) in [
        ("Mira", Color::srgb(0.42, 0.28, 0.55), 0usize),
        ("Ko", Color::srgb(0.24, 0.36, 0.62), 1),
        ("Ren", Color::srgb(0.38, 0.34, 0.28), 2),
    ] {
        let mat = materials.add(StandardMaterial {
            base_color: color,
            perceptual_roughness: 0.7,
            ..default()
        });
        let pos = traveler_root(WELLS[well] + Vec3::new(1.4, 0.0, 0.6));
        let tag = (PracticeTraveler { well, phase: well as f32 * 0.33, walk_rate: 1.0 }, Name::new(name));
        if asset_file_present(glb(name)) && gltfs.is_some() {
            commands.spawn((Transform::from_translation(pos), Visibility::default(), TravelerDress(assets.load(glb(name))), tag.0, tag.1));
        } else {
            commands.spawn((practice_traveler_capsule(mesh.clone(), mat, pos), tag.0, tag.1));
        }
    }
    info!(target: "powrush::sim", "three practice travelers — not a live shard");
}

fn attach_traveler_scene(
    mut commands: Commands,
    assets: Res<AssetServer>,
    gltfs: Option<Res<Assets<Gltf>>>,
    q: Query<(Entity, &TravelerDress, &Name), Without<TravelerSceneSpawned>>,
) {
    let Some(gltfs) = gltfs else { return };
    for (root, dress, name) in &q {
        if gltfs.get(&dress.0).is_none() || glb(name.as_str()).is_empty() {
            continue;
        }
        let rel = glb(name.as_str());
        commands
            .entity(root)
            .with_children(|p| {
                p.spawn((
                    WorldAssetRoot(assets.load(GltfAssetLabel::Scene(0).from_asset(rel))),
                    traveler_dress_child(),
                    Visibility::default(),
                ));
            })
            .insert(TravelerSceneSpawned);
    }
}

fn dress_walk(
    mut commands: Commands,
    pending: Query<(Entity, &TravelerDress), Without<TravelerWalkReady>>,
    gltfs: Option<Res<Assets<Gltf>>>,
    graphs: Option<ResMut<Assets<AnimationGraph>>>,
    children: Query<&Children>,
    mut players: Query<(Entity, &mut AnimationPlayer), Without<AnimationGraphHandle>>,
) {
    let (Some(gltfs), Some(mut graphs)) = (gltfs, graphs) else { return };
    for (root, h) in &pending {
        let Some(g) = gltfs.get(&h.0) else { continue };
        let Some(w) = g.named_animations.get(WALK) else { continue };
        let (graph, ix) = AnimationGraph::from_clips([w.clone()]);
        let Some(node) = ix.first().copied() else { continue };
        let gh = graphs.add(graph);
        let mut attached = false;
        for desc in children.iter_descendants(root) {
            let Ok((entity, mut player)) = players.get_mut(desc) else { continue };
            let mut transitions = AnimationTransitions::new();
            transitions.play(&mut player, node, Duration::ZERO).repeat();
            commands
                .entity(entity)
                .insert((AnimationGraphHandle(gh.clone()), transitions));
            attached = true;
        }
        if attached {
            commands.entity(root).insert(TravelerWalkReady);
        }
    }
}

fn traveler_walk_rate(speed: f32) -> f32 {
    speed / TRAVELER_WALK_CLIP_SPEED
}

fn pace_walk(
    travelers: Query<(Entity, &PracticeTraveler), With<TravelerWalkReady>>,
    children: Query<&Children>,
    mut players: Query<(&AnimationTransitions, &mut AnimationPlayer)>,
) {
    for (root, t) in &travelers {
        for desc in children.iter_descendants(root) {
            let Ok((transitions, mut player)) = players.get_mut(desc) else { continue };
            if let Some(active) = transitions.get_main_animation().and_then(|n| player.animation_mut(n)) {
                active.set_speed(t.walk_rate);
            }
        }
    }
}

fn walk_wells(time: Res<Time>, mut q: Query<(&mut Transform, &mut PracticeTraveler)>) {
    let dt = time.delta_secs();
    let n = WELLS.len();
    for (mut tf, mut t) in &mut q {
        t.phase += dt * 0.18;
        if t.phase > 1.0 {
            t.phase -= 1.0;
            t.well = (t.well + 1) % n;
        }
        let want = traveler_root(WELLS[t.well].lerp(WELLS[(t.well + 1) % n], t.phase) + Vec3::new(1.2, 0.0, 0.4));
        let before = tf.translation;
        tf.translation = tf.translation.lerp(want, (1.4 * dt).min(1.0));
        if dt > 0.0 {
            let v = (tf.translation - before).with_y(0.0) / dt;
            if v.length_squared() > 0.04 {
                tf.rotation = Quat::from_rotation_y(v.x.atan2(v.z));
                t.walk_rate = traveler_walk_rate(v.length());
            }
        }
    }
}

fn share_inhale(
    presence: Res<SoftPresence>,
    time: Res<Time>,
    mut weather: ResMut<FlowWeather>,
    mut sim: ResMut<LocalHumanSim>,
    travelers: Query<&Transform, With<PracticeTraveler>>,
) {
    let now = time.elapsed_secs_f64();
    let mut pocket = 0u32;
    for tf in &travelers {
        if tf.translation.distance(presence.position) <= POCKET {
            pocket += 1;
        }
    }
    sim.pocket = pocket;
    if pocket > 0 && weather.inhaling(now) {
        weather.awe_until = weather.awe_until.max(now + 2.2);
    }
}

fn write_practice_peer(time: Res<Time>, mut sim: ResMut<LocalHumanSim>) {
    let now = time.elapsed_secs_f64();
    if now - sim.last_peer_write < 18.0 {
        return;
    }
    sim.last_peer_write = now;
    let env = LatticeFlowShareEnvelope {
        schema: "powrush_lattice_flow_share_v1".into(),
        flow_total: 2.0 + (now as f32 % 5.0) * 0.15,
        reserve_total: 1.1,
        choices_made: 1 + (now as u32 / 18),
        last_path: Some("Practice traveler — Mira".into()),
        mercy_note: "Practice file — not a live shard".into(),
        exported_at_secs: now,
    };
    save_practice_peer(&env);
}

/// PRACTICE-PEER-WARN-1. Writes the practice peer file. True when written. False when it did not serialize or the write
/// failed (a `warn!` line, never player text). Callers may ignore it.
fn save_practice_peer(env: &LatticeFlowShareEnvelope) -> bool {
    let Ok(json) = serde_json::to_string_pretty(env) else { return false };
    match shared::user_persist::write_named(PEER_PATH, json) {
        Ok(()) => true,
        Err(e) => { warn!(target: "powrush::practice", "practice peer write failed: {e}"); false }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::title_screen::gltf_integration;
    use bevy::asset::{LoadState, RecursiveDependencyLoadState};
    use bevy::render::settings::WgpuSettings;
    use bevy::tasks::tick_global_task_pools_on_main_thread;
    use std::{
        panic::{catch_unwind, AssertUnwindSafe},
        path::{Path, PathBuf},
    };
    const ROSTER: [&str; 3] = ["Mira", "Ko", "Ren"];
    fn dev_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
    }
    fn with_root<R>(root: &PathBuf, f: impl FnOnce() -> R) -> R {
        crate::test_env::with_bevy_asset_root(root, f)
    }
    /// Runs `body` with `POWRUSH_USER_DIR` on a fresh temp dir. The crate env lock covers the whole span, from the dir reset through cleanup.
    fn with_user_dir<R>(tag: &str, body: impl FnOnce(&Path) -> R) -> R {
        let dir = std::env::temp_dir().join(format!("powrush-char-{tag}-{}", std::process::id()));
        let _ud = crate::test_env::lock();
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("powrush_seal.json"), b"{}").unwrap();
        let env = shared::user_persist::USER_DIR_OVERRIDE_ENV;
        let prev = std::env::var(env).ok();
        std::env::set_var(env, &dir);
        let out = catch_unwind(AssertUnwindSafe(|| body(&dir)));
        match prev {
            Some(v) => std::env::set_var(env, v),
            None => std::env::remove_var(env),
        }
        let _ = std::fs::remove_dir_all(&dir);
        out.unwrap_or_else(|e| std::panic::resume_unwind(e))
    }
    fn scene<R>(tag: &str, root: &PathBuf, body: impl FnOnce(&Path) -> R) -> R {
        with_user_dir(tag, |dir| with_root(root, || body(dir)))
    }
    fn headless_defaults() -> App {
        let mut a = App::new();
        a.add_plugins(DefaultPlugins.set(WindowPlugin { primary_window: None, exit_condition: bevy::window::ExitCondition::DontExit, ..default() }).set(bevy::render::RenderPlugin { render_creation: WgpuSettings { backends: None, ..default() }.into(), ..default() }).disable::<bevy::audio::AudioPlugin>().disable::<bevy::winit::WinitPlugin>())
            .insert_resource(SoftPresence::default())
            .insert_resource(FlowWeather::default())
            .add_plugins(LocalHumanSimPlugin);
        a.finish();
        a.cleanup();
        crate::test_env::single_thread(&mut a);
        a
    }
    fn mk(gltf: bool) -> App {
        let mut a = App::new();
        let asset = AssetPlugin { watch_for_changes_override: Some(false), use_asset_processor_override: Some(false), ..default() };
        if gltf {
            a.add_plugins((MinimalPlugins, asset, bevy::scene::ScenePlugin, bevy::image::ImagePlugin::default(), bevy::mesh::MeshPlugin, bevy::animation::AnimationPlugin, bevy::gltf::GltfPlugin::default(), bevy::world_serialization::WorldSerializationPlugin));
        } else {
            a.add_plugins((MinimalPlugins, asset, bevy::scene::ScenePlugin, bevy::image::ImagePlugin::default(), bevy::mesh::MeshPlugin));
        }
        a.set_error_handler(bevy::ecs::error::ignore).init_asset::<Mesh>().init_asset::<StandardMaterial>().insert_resource(SoftPresence::default()).insert_resource(FlowWeather::default()).add_plugins(LocalHumanSimPlugin);
        a.finish();
        a.cleanup();
        crate::test_env::single_thread(&mut a);
        a
    }
    fn boot(app: &mut App) {
        app.world_mut().run_schedule(Startup);
        app.update();
    }
    fn assert_capsule_roster(app: &mut App) {
        assert!(app.world_mut().query::<&TravelerDress>().iter(app.world()).next().is_none());
        assert!(ROSTER.iter().all(|n| app.world_mut().query::<(&Name, Option<&Mesh3d>)>().iter(app.world()).any(|(name, m)| name.as_str() == *n && m.is_some())));
    }

    #[test]
    fn char_model_boot_default_plugins_no_duplicate_panic() {
        with_root(&dev_root(), || headless_defaults().world_mut().run_schedule(Startup));
    }

    #[test]
    fn char_model_bevy_asset_roots_and_spawn() {
        let empty = std::env::temp_dir().join(format!("pe_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&empty);
        std::fs::create_dir_all(empty.join("assets")).unwrap();
        scene("capsule", &empty, |_| {
            let mut app = mk(true);
            boot(&mut app);
            assert_capsule_roster(&mut app);
        });
        let _ = std::fs::remove_dir_all(&empty);
        scene("dev", &dev_root(), |_| {
            assert_eq!(gltf_integration::bevy_asset_base(), dev_root());
            assert!(ROSTER.iter().all(|n| asset_file_present(glb(n))));
            let csv = include_str!("../../assets/asset-licenses.csv");
            let mut app = mk(true);
            boot(&mut app);
            for n in ROSTER {
                assert!(csv.contains(&format!("assets/{}", glb(n))));
            }
            assert!(app.world_mut().query::<&TravelerDress>().iter(app.world()).nth(2).is_some());
            assert!(!app.world_mut().query::<(&Name, Option<&Mesh3d>)>().iter(app.world()).any(|(n, m)| ROSTER.contains(&n.as_str()) && m.is_some()));
        });
        scene("noloader", &dev_root(), |_| {
            assert!(ROSTER.iter().all(|n| asset_file_present(glb(n))));
            let mut app = mk(false);
            boot(&mut app);
            assert_capsule_roster(&mut app);
        });
        let pack = std::env::temp_dir().join(format!("pp_{}", std::process::id()));
        std::fs::create_dir_all(pack.join("assets/models/quaternius-modular-men")).unwrap();
        std::fs::copy(dev_root().join("assets").join(glb("Mira")), pack.join("assets/models/quaternius-modular-men/mira-traveler.glb")).unwrap();
        scene("pack", &pack, |_| {
            assert!(asset_file_present(glb("Mira")) && !asset_file_present(glb("Ko")));
        });
        let _ = std::fs::remove_dir_all(pack);
    }

    #[test]
    fn char_model_gltf_walk_lane() {
        scene("walk", &dev_root(), |_| {
            let mut app = mk(true);
            boot(&mut app);
            let h = app.world_mut().query::<&TravelerDress>().iter(app.world()).next().unwrap().0.clone();
            for _ in 0..2400 {
                app.update();
                tick_global_task_pools_on_main_thread();
                let s = app.world().resource::<AssetServer>();
                if matches!(s.get_load_state(h.id()), Some(LoadState::Loaded)) && matches!(s.get_recursive_dependency_load_state(h.id()), Some(RecursiveDependencyLoadState::Loaded)) { break; }
            }
            assert!(app.world().resource::<Assets<Gltf>>().get(&h).unwrap().named_animations.contains_key(WALK));
            let mut gf = None;
            let mut wf = None;
            for i in 0..480 {
                app.update();
                if gf.is_none() && app.world().resource::<Assets<Gltf>>().get(&h).is_some() {
                    gf = Some(i);
                }
                if app.world_mut().query::<&TravelerWalkReady>().iter(app.world()).next().is_some() {
                    wf = Some(i);
                    break;
                }
            }
            assert!(wf.expect("walk") >= gf.expect("gltf"));
        });
    }

    #[test]
    fn char_model_f8_pocket_and_peer_writes() {
        scene("f8", &dev_root(), |dir| {
            let mut app = mk(true);
            boot(&mut app);
            app.world_mut().resource_mut::<SoftPresence>().position = WELLS[0] + Vec3::new(1.4, 0.7, 0.6);
            app.update();
            assert!(app.world().resource::<LocalHumanSim>().pocket >= 1);
            for _ in 0..1200 {
                app.update();
            }
            assert!(app.world().resource::<LocalHumanSim>().last_peer_write > -30.0);
            let peer = shared::user_persist::persist_path(PEER_PATH);
            assert!(shared::user_persist::named_exists(PEER_PATH) && peer.starts_with(dir) && std::fs::read_to_string(peer).unwrap_or_default().contains("powrush_lattice_flow_share_v1"));
        });
    }

    #[test]
    fn fsw2_with_user_dir_takes_the_lock_before_the_dir() {
        let env = shared::user_persist::USER_DIR_OVERRIDE_ENV;
        let pre = format!("powrush-char-fsw2-{}", std::process::id());
        let planted = std::env::temp_dir().join(&pre);
        let held = crate::test_env::lock();
        let before = std::env::var_os(env);
        std::fs::create_dir_all(&planted).unwrap();
        std::fs::write(planted.join("sentinel"), b"1").unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        let worker = std::thread::spawn(move || { tx.send(()).unwrap(); with_user_dir("fsw2", |d| (
            d.join("powrush_seal.json").exists() && !d.join("sentinel").exists(), crate::test_env::USER_DIR_ENV_LOCK.try_lock().is_err(),
            std::env::var_os(env).as_deref() == Some(d.as_os_str()), d.to_path_buf())) });
        rx.recv().unwrap();
        let until = std::time::Instant::now() + std::time::Duration::from_millis(300);
        while std::time::Instant::now() < until {
            let sealed = std::fs::read_dir(std::env::temp_dir()).unwrap().flatten().any(|e| e.file_name().to_string_lossy().starts_with(&pre) && e.path().join("powrush_seal.json").exists());
            assert!(planted.join("sentinel").exists(), "FSW2: sentinel removed before the lock was released");
            assert!(!sealed, "FSW2: seal written before the lock was released");
            assert_eq!(std::env::var_os(env), before, "FSW2: env set before the lock was released");
            std::thread::sleep(std::time::Duration::from_millis(15));
        }
        drop(held);
        let (fresh, locked, env_ok, dir) = worker.join().unwrap();
        assert!(fresh && locked && env_ok, "FSW2: fresh={fresh} locked={locked} env_ok={env_ok}");
        let _again = crate::test_env::lock();
        assert!(!dir.exists() && std::env::var_os(env) == before, "FSW2: removed={} restored={}", !dir.exists(), std::env::var_os(env) == before);
    }
    #[test]
    fn fsw2_panic_restores_env_and_removes_dir() {
        let env = shared::user_persist::USER_DIR_OVERRIDE_ENV;
        let dir = std::env::temp_dir().join(format!("powrush-char-fsw2p-{}", std::process::id()));
        let _held = crate::test_env::lock();
        let before = std::env::var_os(env);
        let caught = std::panic::catch_unwind(AssertUnwindSafe(|| with_user_dir("fsw2p", |_| panic!("fsw2p"))));
        assert!(caught.is_err() && std::env::var_os(env) == before && !dir.exists(), "FSW2: unwind={} restored={} removed={}", caught.is_err(), std::env::var_os(env) == before, !dir.exists());
    }

    /// GROUND-SNAP-1 F1 — capsule feet stay on the yard plate (y 0.0) at spawn and across the well walk.
    #[test]
    fn ground_snap_1_traveler_feet_on_yard_ground_every_frame() {
        use bevy::time::TimeUpdateStrategy;
        let mut app = App::new();
        let asset = AssetPlugin { watch_for_changes_override: Some(false), use_asset_processor_override: Some(false), ..default() };
        app.add_plugins((MinimalPlugins, asset, bevy::mesh::MeshPlugin)).init_asset::<Mesh>().init_asset::<StandardMaterial>().add_systems(Startup, seed_travelers).add_systems(Update, walk_wells).insert_resource(TimeUpdateStrategy::ManualDuration(std::time::Duration::ZERO));
        app.finish();
        app.cleanup();
        crate::test_env::single_thread(&mut app);
        app.update();
        let min_y = {
            let w = app.world_mut();
            let h = w.query::<&Mesh3d>().iter(w).next().unwrap().0.clone();
            let pts = w.resource::<Assets<Mesh>>().get(&h).unwrap().attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap();
            pts.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min)
        };
        assert!((min_y + FOOT).abs() < 1e-4, "capsule mesh min.y {min_y} vs -FOOT");
        let feet = |app: &mut App, step: i32| {
            let mut q = app.world_mut().query_filtered::<(&Transform, &Name), With<PracticeTraveler>>();
            for (tf, name) in q.iter(app.world()) {
                assert!(crate::terrain::play_footprint(tf.translation.x, tf.translation.z), "{name} step {step}");
                let f = tf.translation.y + min_y;
                assert!(f.abs() <= 0.01, "{name} step {step} feet {f} root {} mesh_min {min_y}", tf.translation.y);
            }
        };
        feet(&mut app, 0);
        app.insert_resource(TimeUpdateStrategy::ManualDuration(std::time::Duration::from_millis(50)));
        for step in 1..=400 {
            app.update();
            feet(&mut app, step);
        }
    }

    #[test]
    fn ground_snap_1_traveler_dress_child_puts_glb_origin_on_ground() {
        for w in WELLS {
            let y = traveler_root(w).y + traveler_dress_child().translation.y;
            assert!(y.abs() <= 0.01, "{w:?} dressed origin {y}");
        }
        assert!((0.95f32 * 0.5 + 0.22 - FOOT).abs() < 1e-6);
    }

    /// NPC-LOCOMOTION-1 — each frame a practice traveler moves above 0.2 m/s, its local +Z points along its horizontal travel.
    #[test]
    fn npc_locomotion_1_traveler_local_z_follows_horizontal_travel() {
        use bevy::time::TimeUpdateStrategy;
        let mut app = App::new();
        let asset = AssetPlugin { watch_for_changes_override: Some(false), use_asset_processor_override: Some(false), ..default() };
        app.add_plugins((MinimalPlugins, asset, bevy::mesh::MeshPlugin)).init_asset::<Mesh>().init_asset::<StandardMaterial>().add_systems(Startup, seed_travelers).add_systems(Update, walk_wells).insert_resource(TimeUpdateStrategy::ManualDuration(std::time::Duration::ZERO));
        app.finish();
        app.cleanup();
        crate::test_env::single_thread(&mut app);
        app.update();
        app.insert_resource(TimeUpdateStrategy::ManualDuration(std::time::Duration::from_millis(50)));
        let mut q = app.world_mut().query::<(&Transform, &Name, &PracticeTraveler)>();
        let mut checked = 0;
        for step in 1..=400 {
            let before: Vec<(String, Vec3)> = q.iter(app.world()).map(|(tf, n, _)| (n.as_str().to_owned(), tf.translation)).collect();
            app.update();
            for (tf, n, _) in q.iter(app.world()) {
                let b = before.iter().find(|(m, _)| m == n.as_str()).unwrap().1;
                let v = (tf.translation - b).with_y(0.0) / 0.05;
                if v.length_squared() <= 0.04 { continue }
                let fwd = tf.rotation * Vec3::Z;
                assert!(fwd.dot(v.normalize()) > 0.999, "{n} step {step} local +Z {fwd:?} vs travel {v:?}");
                checked += 1;
            }
        }
        assert!(checked > 0);
    }

    /// NPC-LOCOMOTION-1 — the traveler Walk rate is horizontal speed over the clip ground speed, stored each frame above 0.2 m/s.
    #[test]
    fn npc_locomotion_1_traveler_walk_rate_follows_horizontal_speed() {
        use bevy::time::TimeUpdateStrategy;
        assert!((traveler_walk_rate(TRAVELER_WALK_CLIP_SPEED) - 1.0).abs() < 1e-6);
        assert!((traveler_walk_rate(0.675) - 0.5).abs() < 1e-6);
        assert!(traveler_walk_rate(1.3) > traveler_walk_rate(0.7));
        let mut app = App::new();
        let asset = AssetPlugin { watch_for_changes_override: Some(false), use_asset_processor_override: Some(false), ..default() };
        app.add_plugins((MinimalPlugins, asset, bevy::mesh::MeshPlugin)).init_asset::<Mesh>().init_asset::<StandardMaterial>().add_systems(Startup, seed_travelers).add_systems(Update, walk_wells).insert_resource(TimeUpdateStrategy::ManualDuration(std::time::Duration::ZERO));
        app.finish();
        app.cleanup();
        crate::test_env::single_thread(&mut app);
        app.update();
        app.insert_resource(TimeUpdateStrategy::ManualDuration(std::time::Duration::from_millis(50)));
        let mut q = app.world_mut().query::<(&Transform, &Name, &PracticeTraveler)>();
        let mut checked = 0;
        for step in 1..=400 {
            let before: Vec<(String, Vec3)> = q.iter(app.world()).map(|(tf, n, _)| (n.as_str().to_owned(), tf.translation)).collect();
            app.update();
            for (tf, n, t) in q.iter(app.world()) {
                let b = before.iter().find(|(m, _)| m == n.as_str()).unwrap().1;
                let v = (tf.translation - b).with_y(0.0) / 0.05;
                if v.length_squared() <= 0.04 { continue }
                assert!((t.walk_rate - v.length() / TRAVELER_WALK_CLIP_SPEED).abs() < 1e-3, "{n} step {step} rate {} speed {}", t.walk_rate, v.length());
                checked += 1;
            }
        }
        assert!(checked > 0);
    }

    /// PPW1 — `save_practice_peer` says whether the practice peer file was written: true after a write, false when the
    /// write failed (the failure is logged, not shown to the player).
    #[test]
    fn ppw1_save_practice_peer_reports_whether_it_wrote() {
        let tmp = std::env::temp_dir().join(format!("powrush-ppw1-{}", std::process::id()));
        let key = shared::user_persist::USER_DIR_OVERRIDE_ENV;
        let _env = crate::test_env::lock();
        let prev = std::env::var(key).ok();
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let env = LatticeFlowShareEnvelope {
            schema: "powrush_lattice_flow_share_v1".into(),
            flow_total: 2.0,
            reserve_total: 1.1,
            choices_made: 1,
            last_path: Some("Practice traveler".into()),
            mercy_note: "Practice file".into(),
            exported_at_secs: 1.0,
        };
        let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            std::env::set_var(key, tmp.join("ok"));
            let wrote = save_practice_peer(&env);
            let on_disk = shared::user_persist::read_named(PEER_PATH).is_ok();
            let blocker = tmp.join("blocker");
            std::fs::write(&blocker, b"a file, not a dir").unwrap();
            std::env::set_var(key, blocker.join("sub"));
            (wrote, on_disk, save_practice_peer(&env))
        }));
        match prev { Some(v) => std::env::set_var(key, v), None => std::env::remove_var(key) }
        let _ = std::fs::remove_dir_all(&tmp);
        let (wrote, on_disk, failed) = ran.unwrap();
        assert!(wrote && on_disk, "a good dir writes the file");
        assert!(!failed, "a dir that cannot be made means no write");
    }

    // LOCAL-HUMAN-SIM-EDGE-TESTS-1
    mod lhs1 {
        use super::super::*;
        use bevy::ecs::system::RunSystemOnce;

        const NOW: u64 = 10;

        fn inhale_world(player: Vec3, travelers: &[Vec3], awe_until: f64) -> World {
            let mut world = World::new();
            let mut time = Time::<()>::default();
            time.advance_by(Duration::from_secs(NOW));
            world.insert_resource(time);
            world.insert_resource(SoftPresence {
                position: player,
                ..Default::default()
            });
            let mut weather = FlowWeather::default();
            weather.awe_until = awe_until;
            world.insert_resource(weather);
            world.insert_resource(LocalHumanSim::default());
            for at in travelers {
                world.spawn((
                    Transform::from_translation(*at),
                    PracticeTraveler {
                        well: 0,
                        phase: 0.0,
                        walk_rate: 1.0,
                    },
                ));
            }
            world
        }

        fn inhale(world: &mut World) -> (u32, f64) {
            world.run_system_once(share_inhale).unwrap();
            (
                world.resource::<LocalHumanSim>().pocket,
                world.resource::<FlowWeather>().awe_until,
            )
        }

        #[test]
        fn lhs1_the_pocket_counts_every_traveler_within_reach_and_no_one_else() {
            let p = Vec3::new(3.0, 0.9, -2.0);
            let near = [p + Vec3::X * (POCKET - 0.01), p - Vec3::Z * 1.0, p];
            let far = [p + Vec3::X * (POCKET + 0.01), p + Vec3::splat(10.0)];
            let all: Vec<Vec3> = near.iter().chain(far.iter()).copied().collect();
            let mut world = inhale_world(p, &all, 0.0);
            world.spawn(Transform::from_translation(p));
            assert_eq!(
                inhale(&mut world).0,
                3,
                "three inside, two outside, one non-traveler"
            );
        }

        #[test]
        fn lhs1_the_pocket_is_recounted_every_frame() {
            let p = Vec3::ZERO;
            let mut world = inhale_world(p, &[Vec3::X], 0.0);
            assert_eq!(inhale(&mut world).0, 1);
            world.resource_mut::<SoftPresence>().position = Vec3::splat(50.0);
            assert_eq!(inhale(&mut world).0, 0, "walking away empties the pocket");
        }

        #[test]
        fn lhs1_a_shared_pocket_during_an_inhale_lengthens_the_awe() {
            let now = NOW as f64;
            let (_, awe) = inhale(&mut inhale_world(Vec3::ZERO, &[Vec3::X], now + 1.0));
            assert!(
                awe > now + 1.0 && awe <= now + 5.0,
                "lengthened by a short beat: {awe}"
            );
            let (_, kept) = inhale(&mut inhale_world(Vec3::ZERO, &[Vec3::X], now + 30.0));
            assert_eq!(kept, now + 30.0, "a longer awe is never shortened");
        }

        #[test]
        fn lhs1_no_inhale_or_an_empty_pocket_leaves_the_awe_alone() {
            let now = NOW as f64;
            for (awe, travelers, what) in [
                (0.0, vec![Vec3::X], "no awe running"),
                (now, vec![Vec3::X], "awe ends exactly now"),
                (now + 1.0, vec![Vec3::splat(40.0)], "inhaling but alone"),
                (now + 1.0, vec![], "no travelers at all"),
            ] {
                let (_, after) = inhale(&mut inhale_world(Vec3::ZERO, &travelers, awe));
                assert_eq!(after, awe, "{what}");
            }
        }

        fn walk_world(well: usize, phase: f32, dt_ms: u64) -> (World, Entity) {
            let mut world = World::new();
            let mut time = Time::<()>::default();
            time.advance_by(Duration::from_millis(dt_ms));
            world.insert_resource(time);
            let e = world
                .spawn((
                    Transform::from_xyz(-20.0, 0.3, 20.0),
                    PracticeTraveler {
                        well,
                        phase,
                        walk_rate: 0.5,
                    },
                ))
                .id();
            (world, e)
        }

        #[test]
        fn lhs1_the_phase_advances_with_time_and_wraps_onto_the_next_well() {
            let (mut world, e) = walk_world(1, 0.25, 1000);
            world.run_system_once(walk_wells).unwrap();
            let t = world.get::<PracticeTraveler>(e).unwrap();
            assert_eq!(t.well, 1);
            assert!(t.phase > 0.25 && t.phase < 0.5, "a slow walk: {}", t.phase);
            let step = t.phase - 0.25;
            for (well, next) in [(0, 1), (1, 2), (2, 0)] {
                let (mut world, e) = walk_world(well, 1.0 - step / 2.0, 1000);
                world.run_system_once(walk_wells).unwrap();
                let t = world.get::<PracticeTraveler>(e).unwrap();
                assert_eq!(t.well, next, "well {well} wraps to {next}");
                assert!(
                    (t.phase - step / 2.0).abs() < 1e-4,
                    "keeps the overshoot: {}",
                    t.phase
                );
            }
        }

        #[test]
        fn lhs1_a_full_second_lands_on_the_path_point_between_the_two_wells() {
            let (mut world, e) = walk_world(2, 0.5, 1000);
            world.run_system_once(walk_wells).unwrap();
            let t = world.get::<PracticeTraveler>(e).unwrap();
            let want = traveler_root(WELLS[2].lerp(WELLS[0], t.phase) + Vec3::new(1.2, 0.0, 0.4));
            let at = world.get::<Transform>(e).unwrap().translation;
            assert!(at.abs_diff_eq(want, 1e-3), "{at:?} vs {want:?}");
            assert_ne!(
                world.get::<PracticeTraveler>(e).unwrap().walk_rate,
                0.5,
                "moving sets a walk rate"
            );
        }

        #[test]
        fn lhs1_no_time_no_step_no_turn_and_no_rate_change() {
            let (mut world, e) = walk_world(0, 0.4, 0);
            let before = *world.get::<Transform>(e).unwrap();
            world.run_system_once(walk_wells).unwrap();
            let t = world.get::<PracticeTraveler>(e).unwrap();
            assert_eq!((t.well, t.phase, t.walk_rate), (0, 0.4, 0.5));
            assert_eq!(*world.get::<Transform>(e).unwrap(), before);
        }
    }

    /// LEAD-TESTS-1 helper. Runs `f` on this thread under a scoped subscriber and counts WARN events for `target`.
    fn lt1_warns<R>(target: &'static str, f: impl FnOnce() -> R) -> (R, usize) {
        struct Count(&'static str, std::sync::Arc<std::sync::atomic::AtomicUsize>);
        impl tracing::Subscriber for Count {
            fn enabled(&self, meta: &tracing::Metadata<'_>) -> bool {
                *meta.level() == tracing::Level::WARN && meta.target() == self.0
            }
            fn new_span(&self, _span: &tracing::span::Attributes<'_>) -> tracing::span::Id {
                tracing::span::Id::from_u64(1)
            }
            fn record(&self, _span: &tracing::span::Id, _values: &tracing::span::Record<'_>) {}
            fn record_follows_from(&self, _span: &tracing::span::Id, _follows: &tracing::span::Id) {}
            fn event(&self, event: &tracing::Event<'_>) {
                if self.enabled(event.metadata()) {
                    self.1.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                }
            }
            fn enter(&self, _span: &tracing::span::Id) {}
            fn exit(&self, _span: &tracing::span::Id) {}
        }
        let n = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let r = tracing::subscriber::with_default(Count(target, std::sync::Arc::clone(&n)), f);
        (r, n.load(std::sync::atomic::Ordering::Relaxed))
    }

    /// LEAD-TESTS-1 (Lead add-on; AMEND-137 gap `local_human_sim.rs:257`). A failed practice peer write logs exactly
    /// one `powrush::practice` warning; a good one logs none.
    #[test]
    fn lt1_a_failed_practice_peer_write_warns_once() {
        let tmp = std::env::temp_dir().join(format!("powrush-lt1-lhs-{}", std::process::id()));
        let key = shared::user_persist::USER_DIR_OVERRIDE_ENV;
        let _env = crate::test_env::lock();
        let prev = std::env::var(key).ok();
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let env = LatticeFlowShareEnvelope {
            schema: "powrush_lattice_flow_share_v1".into(),
            flow_total: 2.0,
            reserve_total: 1.1,
            choices_made: 1,
            last_path: Some("Practice traveler".into()),
            mercy_note: "Practice file".into(),
            exported_at_secs: 1.0,
        };
        let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            std::env::set_var(key, tmp.join("ok"));
            let good = lt1_warns("powrush::practice", || save_practice_peer(&env));
            let blocker = tmp.join("blocker");
            std::fs::write(&blocker, b"a file, not a dir").unwrap();
            std::env::set_var(key, blocker.join("sub"));
            let bad = lt1_warns("powrush::practice", || save_practice_peer(&env));
            (good, bad)
        }));
        match prev { Some(v) => std::env::set_var(key, v), None => std::env::remove_var(key) }
        let _ = std::fs::remove_dir_all(&tmp);
        let (good, bad) = ran.unwrap();
        assert_eq!(good, (true, 0), "a good write is true and logs nothing");
        assert_eq!(bad, (false, 1), "a failed write is false and logs one warning");
    }
}