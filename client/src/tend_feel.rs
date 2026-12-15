//! TEND-FEEL-1 — the tend answers in the world, not only in text: a gold light pulse (a halo that swells and settles)
//! around the glow, a ring of gold motes that rise from it, and one soft rising note on top of the well sting, so a tend
//! sounds higher than a take. Repeatable on every tend in reach; a new tend replaces the last answer, never stacks.
//! It reads the tend count the pool already keeps and never reads or blocks input. Motes are budgeted per preset;
//! reduced motion keeps the halo and drops the motes.
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use shared::local_settings::GraphicsPreset;

use crate::harvest_feel::SoftRbePool;
use crate::level_up::GOLD;
use crate::local_settings::{LocalSettingsState, MasterMuteGain};
use crate::mercy_harvest_nodes::{MercyHarvestNode, NearbyMercyNode};

/// How long the halo and motes live.
pub const BURST_SECS: f32 = 0.9;
/// Halo radius at rest, and the scale it swells to halfway through.
pub const HALO_R: f32 = 0.6;
/// TEND-FEEL-2 — the halo peaks at 1.6 x (was 2.2 x, a 1.32 m dome at High that turned travelers standing in it into flat gold silhouettes).
pub const HALO_PEAK: f32 = 1.6;
/// TEND-FEEL-2 — the halo is a soft wash: its blend alpha and emissive scale (was 0.3 and 2.5), so what it adds to any pixel stays under HALO_ADD_MAX.
pub const HALO_ALPHA: f32 = 0.10;
pub const HALO_EMISSIVE: f32 = 2.0;
/// The most the halo may add to one colour channel behind it: well under half, so a traveler inside it keeps its own colour.
pub const HALO_ADD_MAX: f32 = 0.21;
/// What the halo adds to a channel of the pixel behind it, at its strongest: alpha x emissive x the gold channel.
pub fn halo_add() -> f32 {
    HALO_ALPHA * HALO_EMISSIVE * GOLD[0].max(GOLD[1]).max(GOLD[2])
}
/// The note: the existing soft well sting (generated sines, already licensed), a fifth up, NOTE_GAP_SECS after the tend.
pub const NOTE_ASSET: &str = shared::peace_audio::STING_ASSET;
pub const NOTE_SPEED: f32 = 1.5;
pub const NOTE_GAP_SECS: f32 = 0.12;
/// Quieter than the well sting it follows (STING_GAIN_OPEN 0.28).
pub const NOTE_GAIN: f32 = 0.14;

/// Motes by preset; 0 with reduced motion.
pub fn mote_count(preset: GraphicsPreset, reduced_motion: bool) -> usize {
    if reduced_motion {
        return 0;
    }
    match preset {
        GraphicsPreset::Mobile => 4,
        GraphicsPreset::Low => 6,
        GraphicsPreset::Medium => 10,
        GraphicsPreset::High | GraphicsPreset::Ultra => 16,
    }
}

/// Halo scale at a given age: swells from 1 to HALO_PEAK and settles back by BURST_SECS.
pub fn halo_scale(age: f32) -> f32 {
    let k = (age / BURST_SECS).clamp(0.0, 1.0);
    1.0 + (HALO_PEAK - 1.0) * (k * std::f32::consts::PI).sin()
}

/// A tend landed this frame: the pool counted one more, and a glow is in reach to answer it.
pub fn tend_landed(seen: u32, tends: u32, in_reach: bool) -> bool {
    tends > seen && in_reach
}

pub fn note_volume(mute: Option<&MasterMuteGain>) -> Option<f32> {
    let g = mute.map_or(1.0, |m| if m.muted { 0.0 } else { m.gain }) * NOTE_GAIN;
    (g > 0.0).then_some(g)
}

/// Counts played answers (tests and stills read it).
#[derive(Resource, Default, Debug)]
pub struct TendFeelCount(pub u32);

#[derive(Component)]
pub struct TendBurst {
    pub born: f32,
}
#[derive(Component)]
pub struct TendHalo {
    pub born: f32,
}
#[derive(Component)]
pub struct TendMote {
    pub dir: Vec3,
    pub speed: f32,
}
#[derive(Component)]
pub struct PendingTendNote {
    pub at: f32,
}

/// Where and how the answer is drawn: the glow in reach, the preset, and the assets.
#[derive(SystemParam)]
pub struct TendFeelWorld<'w, 's> {
    nearby: Option<Res<'w, NearbyMercyNode>>,
    glows: Query<'w, 's, &'static Transform, With<MercyHarvestNode>>,
    settings: Option<Res<'w, LocalSettingsState>>,
    meshes: Option<ResMut<'w, Assets<Mesh>>>,
    mats: Option<ResMut<'w, Assets<StandardMaterial>>>,
}

fn tend_feel_play(
    mut cmd: Commands,
    time: Res<Time>,
    pool: Option<Res<SoftRbePool>>,
    mut seen: Local<Option<u32>>,
    mut count: ResMut<TendFeelCount>,
    mut world: TendFeelWorld,
    old: Query<Entity, With<TendBurst>>,
) {
    let tends = pool.as_ref().map_or(0, |p| p.tends);
    let Some(last) = seen.replace(tends) else { return }; // the first frame only learns the count a save brought
    let in_reach = world.nearby.as_ref().filter(|n| n.in_range).and_then(|n| n.entity).and_then(|e| world.glows.get(e).ok()).map(|t| t.translation);
    if !tend_landed(last, tends, in_reach.is_some()) {
        return;
    }
    let Some(at) = in_reach else { return };
    count.0 = count.0.wrapping_add(1);
    let now = time.elapsed_secs();
    for e in &old {
        cmd.entity(e).despawn();
    }
    cmd.spawn(PendingTendNote { at: now + NOTE_GAP_SECS });
    let (preset, reduced) = world.settings.as_ref().map_or((GraphicsPreset::Medium, false), |s| (s.inner.graphics_preset, s.inner.reduced_motion));
    let (Some(meshes), Some(mats)) = (world.meshes.as_deref_mut(), world.mats.as_deref_mut()) else { return };
    let gold = Color::srgb(GOLD[0], GOLD[1], GOLD[2]);
    let root = cmd.spawn((TendBurst { born: now }, Name::new("TendBurst"), Transform::from_translation(at), Visibility::Visible)).id();
    let halo_mat = mats.add(StandardMaterial { base_color: gold.with_alpha(HALO_ALPHA), emissive: LinearRgba::rgb(GOLD[0] * HALO_EMISSIVE, GOLD[1] * HALO_EMISSIVE, GOLD[2] * HALO_EMISSIVE), unlit: true, alpha_mode: AlphaMode::Add, ..default() });
    let halo = cmd.spawn((TendHalo { born: now }, Name::new("TendHalo"), Mesh3d(meshes.add(Sphere::new(HALO_R))), MeshMaterial3d(halo_mat), Transform::default())).id();
    cmd.entity(root).add_child(halo);
    let n = mote_count(preset, reduced);
    if n == 0 {
        return;
    }
    let mote_mat = mats.add(StandardMaterial { base_color: gold, emissive: LinearRgba::rgb(GOLD[0] * 5.0, GOLD[1] * 5.0, GOLD[2] * 5.0), unlit: true, ..default() });
    let mote_mesh = meshes.add(if matches!(preset, GraphicsPreset::Low | GraphicsPreset::Mobile) { Mesh::from(Cuboid::new(0.09, 0.09, 0.09)) } else { Mesh::from(Sphere::new(0.06)) });
    for k in 0..n {
        let a = k as f32 / n as f32 * std::f32::consts::TAU;
        let dir = Vec3::new(a.cos(), 0.0, a.sin());
        let m = cmd.spawn((TendMote { dir, speed: 1.1 + (k % 3) as f32 * 0.35 }, Name::new("TendMote"), Mesh3d(mote_mesh.clone()), MeshMaterial3d(mote_mat.clone()), Transform::from_translation(dir * HALO_R + Vec3::Y * 0.1))).id();
        cmd.entity(root).add_child(m);
    }
}

fn tend_feel_note(mut cmd: Commands, time: Res<Time>, assets: Option<Res<AssetServer>>, mute: Option<Res<MasterMuteGain>>, q: Query<(Entity, &PendingTendNote)>) {
    let now = time.elapsed_secs();
    for (e, note) in &q {
        if now < note.at {
            continue;
        }
        cmd.entity(e).despawn();
        if let (true, Some(gain), Some(assets)) = (shared::peace_audio::audio_output_safe(), note_volume(mute.as_deref()), assets.as_deref()) {
            cmd.spawn((AudioPlayer::<AudioSource>(assets.load(NOTE_ASSET)), PlaybackSettings::DESPAWN.with_volume(bevy::audio::Volume::Linear(gain)).with_speed(NOTE_SPEED)));
        }
    }
}

fn tend_feel_fade(
    mut cmd: Commands,
    time: Res<Time>,
    bursts: Query<(Entity, &TendBurst)>,
    mut halos: Query<(&TendHalo, &mut Transform), Without<TendMote>>,
    mut motes: Query<(&TendMote, &mut Transform), Without<TendHalo>>,
) {
    let now = time.elapsed_secs();
    let dt = time.delta_secs();
    for (e, b) in &bursts {
        if now - b.born >= BURST_SECS {
            cmd.entity(e).despawn();
        }
    }
    for (h, mut t) in &mut halos {
        t.scale = Vec3::splat(halo_scale(now - h.born));
    }
    for (m, mut t) in &mut motes {
        t.translation += (Vec3::Y * m.speed + m.dir * 0.5) * dt;
    }
}

pub struct TendFeelPlugin;
impl Plugin for TendFeelPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TendFeelCount>().add_systems(Update, (tend_feel_play, tend_feel_note, tend_feel_fade).chain());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::local_settings::LocalSettings;
    fn tick(app: &mut App, dt: f32) { app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f32(dt))); app.update(); }
    const AT: Vec3 = Vec3::new(3.6, 0.55, 0.0);
    fn app_with(preset: GraphicsPreset, reduced: bool) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default())).init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<AudioSource>()
            .insert_resource(LocalSettingsState { inner: LocalSettings { graphics_preset: preset, reduced_motion: reduced, ..LocalSettings::peace_defaults() }, dirty: false })
            .insert_resource(MasterMuteGain { gain: 1.0, muted: false })
            .insert_resource(SoftRbePool::default())
            .add_plugins(TendFeelPlugin);
        let glow = app.world_mut().spawn((MercyHarvestNode { name: "Sanctuary ember", climate_id: 1, vitality: 0.5, harvests: 0, pulse: 0.0 }, Transform::from_translation(AT))).id();
        app.insert_resource(NearbyMercyNode { entity: Some(glow), name: Some("Sanctuary ember"), distance: 1.0, in_range: true, nodes_exist: true, last_harvested: None });
        app
    }
    fn count<C: Component>(app: &mut App) -> usize { app.world_mut().query_filtered::<Entity, With<C>>().iter(app.world()).count() }
    fn tend(app: &mut App) { app.world_mut().resource_mut::<SoftRbePool>().credit_tend(0.5); }
    fn played(app: &App) -> u32 { app.world().resource::<TendFeelCount>().0 }

    /// TF1 — a tend in reach plays the halo and the motes by preset (none with reduced motion) at the glow, and it clears after BURST_SECS.
    #[test]
    fn tf1_a_tend_in_reach_plays_the_halo_and_motes_by_preset_at_the_glow_then_clears() {
        for (preset, reduced, motes) in [(GraphicsPreset::Mobile, false, 4), (GraphicsPreset::Low, false, 6), (GraphicsPreset::Medium, false, 10), (GraphicsPreset::High, false, 16), (GraphicsPreset::Ultra, false, 16), (GraphicsPreset::High, true, 0)] {
            let mut app = app_with(preset, reduced);
            tick(&mut app, 0.016);
            tend(&mut app);
            tick(&mut app, 0.016);
            assert_eq!((count::<TendBurst>(&mut app), count::<TendHalo>(&mut app), count::<TendMote>(&mut app), played(&app)), (1, 1, motes, 1), "{preset:?} {reduced}");
            let at = { let w = app.world_mut(); let mut q = w.query_filtered::<&Transform, With<TendBurst>>(); q.single(w).unwrap().translation };
            assert_eq!(at, AT, "at the glow");
            for _ in 0..6 { tick(&mut app, 0.15); }
            assert_eq!((count::<TendBurst>(&mut app), count::<TendHalo>(&mut app), count::<TendMote>(&mut app)), (0, 0, 0), "{preset:?} it clears");
        }
    }

    /// TF2 — no answer on the first frame (a save's count), none without a new tend, none out of reach;
    /// every later tend plays again and replaces the last answer instead of stacking.
    #[test]
    fn tf2_only_a_new_tend_in_reach_plays_and_a_new_one_replaces_the_last() {
        let mut app = app_with(GraphicsPreset::Medium, false);
        for _ in 0..3 { tend(&mut app); }
        tick(&mut app, 0.016);
        tick(&mut app, 0.016);
        assert_eq!((count::<TendBurst>(&mut app), played(&app)), (0, 0), "a loaded count is not a tend");
        app.world_mut().resource_mut::<NearbyMercyNode>().in_range = false;
        tend(&mut app);
        tick(&mut app, 0.016);
        assert_eq!((count::<TendBurst>(&mut app), played(&app)), (0, 0), "out of reach");
        app.world_mut().resource_mut::<NearbyMercyNode>().in_range = true;
        tick(&mut app, 0.016);
        assert_eq!(played(&app), 0, "the out-of-reach tend is spent, not replayed later");
        for n in 1..=4u32 {
            tend(&mut app);
            tick(&mut app, 0.016);
            assert_eq!((count::<TendBurst>(&mut app), count::<TendHalo>(&mut app), played(&app)), (1, 1, n), "tend {n}");
            tick(&mut app, 0.2);
        }
        assert!(!tend_landed(4, 4, true) && !tend_landed(3, 4, false) && tend_landed(3, 4, true));
    }

    /// TF3 — the halo swells and settles; the motes rise.
    #[test]
    fn tf3_the_halo_swells_and_settles_and_the_motes_rise() {
        assert!((halo_scale(0.0) - 1.0).abs() < 1e-4 && (halo_scale(BURST_SECS) - 1.0).abs() < 1e-4 && (halo_scale(9.0) - 1.0).abs() < 1e-4);
        assert!((halo_scale(BURST_SECS / 2.0) - HALO_PEAK).abs() < 1e-4 && halo_scale(BURST_SECS * 0.25) > 1.3);
        let mut app = app_with(GraphicsPreset::Medium, false);
        tick(&mut app, 0.016);
        tend(&mut app);
        tick(&mut app, 0.016);
        let y0: f32 = app.world_mut().query_filtered::<&Transform, With<TendMote>>().iter(app.world()).map(|t| t.translation.y).sum();
        tick(&mut app, 0.3);
        let y1: f32 = app.world_mut().query_filtered::<&Transform, With<TendMote>>().iter(app.world()).map(|t| t.translation.y).sum();
        let s = app.world_mut().query_filtered::<&Transform, With<TendHalo>>().single(app.world()).unwrap().scale.x;
        assert!(y1 > y0 && s > 1.3, "{y0} {y1} {s}");
    }

    /// TF4 — the note: one soft note, a fifth up, NOTE_GAP_SECS after the tend, from the licensed well sting; mute and zero gain are silent.
    #[test]
    fn tf4_the_note_is_one_soft_rising_note_and_mute_is_silent() {
        const { assert!(NOTE_SPEED > 1.0 && NOTE_GAP_SECS > 0.0 && NOTE_GAIN < shared::peace_audio::STING_GAIN_OPEN) };
        assert!(include_str!("../../assets/asset-licenses.csv").contains("assets/audio/peace_well_sting.ogg") && NOTE_ASSET == "audio/peace_well_sting.ogg");
        assert_eq!((note_volume(Some(&MasterMuteGain { gain: 1.0, muted: true })), note_volume(Some(&MasterMuteGain { gain: 0.0, muted: false }))), (None, None));
        assert_eq!(note_volume(None), Some(NOTE_GAIN));
        let n = shared::peace_audio::audio_output_safe() as usize;
        let mut app = app_with(GraphicsPreset::Medium, false);
        tick(&mut app, 0.016);
        tend(&mut app);
        tick(&mut app, 0.016);
        assert_eq!((app.world_mut().query::<&AudioPlayer>().iter(app.world()).count(), count::<PendingTendNote>(&mut app)), (0, 1), "not yet");
        tick(&mut app, 0.2);
        assert_eq!((app.world_mut().query::<&AudioPlayer>().iter(app.world()).count(), count::<PendingTendNote>(&mut app)), (n, 0), "the note after the gap");
        let speeds: Vec<f32> = app.world_mut().query::<&PlaybackSettings>().iter(app.world()).map(|p| p.speed).collect();
        assert!(speeds.iter().all(|s| *s == NOTE_SPEED) && speeds.len() == n, "{speeds:?}");
    }

    /// TEND-FEEL-2 T1 — the High dome is tamed: the halo's peak radius is at most 1 m, what it adds to a pixel behind it is at most HALO_ADD_MAX
    /// (the old 0.3 alpha x 2.5 emissive added about 0.7), and the material really spawned at every preset carries those numbers.
    #[test]
    fn tf2_t1_the_halo_is_a_soft_wash_not_a_dome_at_every_preset() {
        const { assert!(HALO_R * HALO_PEAK <= 1.0) };
        assert!(halo_add() <= HALO_ADD_MAX && halo_add() >= 0.1, "adds {}", halo_add());
        assert!(0.3 * 2.5 * GOLD[0].max(GOLD[1]).max(GOLD[2]) > 2.0 * HALO_ADD_MAX, "the old halo added far more");
        for preset in [GraphicsPreset::Mobile, GraphicsPreset::Low, GraphicsPreset::Medium, GraphicsPreset::High, GraphicsPreset::Ultra] {
            let mut app = app_with(preset, false);
            tick(&mut app, 0.016);
            tend(&mut app);
            tick(&mut app, 0.016);
            let world = app.world_mut();
            let handle = world.query_filtered::<&MeshMaterial3d<StandardMaterial>, With<TendHalo>>().single(world).unwrap().0.clone();
            let mat = world.resource::<Assets<StandardMaterial>>().get(&handle).unwrap();
            let (a, e) = (mat.base_color.to_srgba().alpha, mat.emissive);
            assert!(mat.alpha_mode == AlphaMode::Add && (a - HALO_ALPHA).abs() < 1e-6, "{preset:?}: alpha {a}");
            assert!(a * e.red.max(e.green).max(e.blue) <= HALO_ADD_MAX + 1e-6, "{preset:?}: the halo adds {}", a * e.red.max(e.green).max(e.blue));
        }
    }

    /// TF5 — rig test: the halo and mote materials are gold in base and emissive (within 0.03 of level_up::GOLD), never leaf, green skin or
    /// bark, and the checks flag those controls. The burst is top-level, not under the glow, so the glow's own breathing never scales it.
    /// A Human-presence rig and a Mira rig, each with a child, carry no burst part or burst material. Nothing in the answer reads input.
    #[test]
    fn tf5_rig_the_answer_is_its_own_vivid_gold_and_wears_no_rig() {
        fn near_gold(c: [f32; 3]) -> bool { c.iter().zip(GOLD).all(|(a, b)| (a - b).abs() <= 0.03) }
        fn is_green(c: [f32; 3]) -> bool { c[1] > c[0] + 0.08 && c[1] > c[2] + 0.08 }
        fn is_bark(c: [f32; 3]) -> bool { let [r, g, b] = c; r >= g && g >= b && (r - b) >= 0.03 && (r - b) < 0.45 && r < 0.95 }
        fn gold_ok(c: [f32; 3]) -> bool { near_gold(c) && !is_green(c) && !is_bark(c) }
        for (control, what) in [([0.30, 0.70, 0.30], "leaf"), ([0.45, 0.78, 0.40], "green skin"), ([0.45, 0.30, 0.18], "bark")] {
            assert!(!gold_ok(control) && (is_green(control) || is_bark(control)), "the check flags {what}");
        }
        assert!(gold_ok(GOLD));
        let mut app = app_with(GraphicsPreset::High, false);
        let kid_a = app.world_mut().spawn((Name::new("RigChildA"), Transform::default())).id();
        let rig = app.world_mut().spawn((crate::human_presence::HumanPresence, Transform::default())).add_child(kid_a).id();
        let kid_b = app.world_mut().spawn((Name::new("RigChildB"), Transform::default())).id();
        let mira = app.world_mut().spawn((Name::new("Mira"), Transform::default())).add_child(kid_b).id();
        tick(&mut app, 0.016);
        tend(&mut app);
        tick(&mut app, 0.016);
        let world = app.world_mut();
        let root = { let mut q = world.query_filtered::<Entity, With<TendBurst>>(); q.single(world).unwrap() };
        assert!(world.get::<ChildOf>(root).is_none(), "top-level");
        let mut q = world.query_filtered::<(Entity, &MeshMaterial3d<StandardMaterial>, &ChildOf), Or<(With<TendHalo>, With<TendMote>)>>();
        let parts: Vec<(Entity, Handle<StandardMaterial>, Entity)> = q.iter(world).map(|(e, m, c)| (e, m.0.clone(), c.parent())).collect();
        assert_eq!(parts.len(), 1 + mote_count(GraphicsPreset::High, false));
        let mats = world.resource::<Assets<StandardMaterial>>();
        let mut burst_mats = Vec::new();
        for (e, m, parent) in &parts {
            assert_eq!(*parent, root, "{e:?} hangs only from the burst root");
            let mat = mats.get(m).expect("a spawned material");
            let b = mat.base_color.to_srgba();
            let base = [b.red, b.green, b.blue];
            let em = mat.emissive;
            let k = em.red.max(em.green).max(em.blue);
            assert!(k > 0.0 && mat.unlit, "it glows");
            assert!(gold_ok(base), "base {base:?} is gold");
            assert!(gold_ok([em.red / k, em.green / k, em.blue / k]), "emissive is gold");
            burst_mats.push(m.id());
        }
        for top in [rig, mira] {
            let mut stack = vec![top];
            let mut seen = 0;
            while let Some(e) = stack.pop() {
                seen += 1;
                assert!(world.get::<TendBurst>(e).is_none() && world.get::<TendHalo>(e).is_none() && world.get::<TendMote>(e).is_none(), "{e:?} under a rig is no burst part");
                if let Some(m) = world.get::<MeshMaterial3d<StandardMaterial>>(e) { assert!(!burst_mats.contains(&m.0.id()), "{e:?} under a rig wears no burst material"); }
                if let Some(ch) = world.get::<Children>(e) { stack.extend(ch.iter()); }
            }
            assert_eq!(seen, 2, "the rig and its one child, nothing added");
        }
        let src = include_str!("tend_feel.rs");
        let prod = &src[..src.find("#[cfg(test)]").unwrap()];
        for banned in ["ButtonInput", "PlayerInput", "KeyCode", "MouseButton"] { assert!(!prod.contains(banned), "the answer never reads or blocks input: {banned}"); }
    }

    /// TF6 — the take and tend lines a yard glow writes fit LINE_BUDGET, use one name ("glow") and no retired word, at every Place
    /// and every credit the pool can pay; the Place prefix drops only when it would not fit.
    #[test]
    fn tf6_take_and_tend_lines_fit_44_and_say_glow() {
        use crate::first_harvest_epiphany::{spoken_node, take_pulse_line, take_tired_line, tend_pulse_at_place, LINE_BUDGET, pulse_line_is_take_or_tend};
        assert_eq!(LINE_BUDGET, 44);
        assert_eq!((spoken_node("Sanctuary ember"), spoken_node("Horizon seed"), spoken_node("Verdant well"), spoken_node("North Well")), ("the glow".into(), "the glow".into(), "Verdant well".into(), "North Well".into()));
        let pool = SoftRbePool::default().line();
        let mut lines = vec![take_tired_line("Sanctuary ember"), take_tired_line("Verdant well"), take_tired_line("North Well")];
        for c in (6..=14).map(|k| k as f32 / 10.0) {
            for key in ["E", "A", "F", "X"] { lines.push(take_pulse_line(true, &spoken_node("Sanctuary ember"), c, key, &pool)); }
        }
        for c in (22..=48).map(|k| k as f32 / 100.0) {
            for node in ["Sanctuary ember", "Horizon seed", "Verdant well", "North Well"] {
                for place in [None, Some("Sanctuary"), Some("Heartwood"), Some("Depths"), Some("Threshold-near")] {
                    lines.push(tend_pulse_at_place(&spoken_node(node), c, place));
                }
            }
        }
        for l in &lines {
            assert!(l.chars().count() <= LINE_BUDGET, "{} > 44: {l}", l.chars().count());
            assert!(crate::player_words::retired_in(l).is_none(), "{l}");
            assert!(pulse_line_is_take_or_tend(l), "the clean yard still shows it: {l}");
        }
        assert_eq!(take_pulse_line(true, "the glow", 1.2, "E", &pool), "Taken · +1.2 vitality · hold E to tend");
        assert_eq!(take_tired_line("Sanctuary ember"), "The glow is tired · tend it for more");
        assert_eq!(tend_pulse_at_place("the glow", 0.4, Some("Sanctuary")), "Sanctuary · Tended the glow · +0.4 harmony");
        assert_eq!(tend_pulse_at_place("North Well", 0.4, Some("Threshold-near")), "Tended North Well · +0.4 harmony", "the prefix drops when it would not fit");
        assert_eq!(tend_pulse_at_place("North Well", 0.4, Some("Heartwood")), "Heartwood · Tended North Well · +0.4 harmony", "44 fits");
    }
}
