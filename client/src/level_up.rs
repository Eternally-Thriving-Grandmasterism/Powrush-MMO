//! HIT-XP-1 — the level-up moment: a bright rising two-note chime, a golden column of light with rising sparks around the
//! player, and a short toast ("Level 4", the skill under it). Repeatable on every level of every skill; it never reads or blocks input.
//! Comfort Low gets fewer, cheaper sparks; reduced motion keeps the column and toast but drops the rising sparks.

use bevy::prelude::*;
use bevy::ui::UiTargetCamera;
use shared::local_settings::GraphicsPreset;

use crate::human_presence::SoftPresence;
use crate::local_settings::{LocalSettingsState, MasterMuteGain};
use crate::ui_above_world::LivedUiCamera;

/// PROPOSAL for Sherif's veto: the toast's big line, then the skill name under it.
pub fn toast_title(level: u32) -> String { format!("Level {level}") }
pub fn toast_sub(skill: usize) -> &'static str { crate::skill_xp::SKILL_NAMES[skill] }

pub const BURST_SECS: f32 = 1.8;
pub const TOAST_SECS: f32 = 2.6;
/// The chime: the licensed Kenney find_pickup sound played twice, the second a fifth higher, CHIME_GAP_SECS later.
pub const CHIME_ASSET: &str = crate::combat_core::FIND_ASSET;
pub const CHIME_SPEEDS: [f32; 2] = [1.25, 1.875];
pub const CHIME_GAP_SECS: f32 = 0.14;
pub const CHIME_GAIN: f32 = 0.06;
/// Vivid gold for the column and sparks (emissive, unlit).
pub const GOLD: [f32; 3] = [1.0, 0.78, 0.16];
/// FIGHT-END-1 — a slimmer column that starts above the head (was radius 0.9 from the feet), so the hero and the foe stay in
/// view; the sparks keep the old ring at the feet.
pub const COLUMN_R: f32 = 0.35;
pub const COLUMN_H: f32 = 4.0;
/// FIGHT-END-1 — the column's foot, metres above the player's feet (just over the head).
pub const COLUMN_BASE: f32 = 2.0;
/// FIGHT-END-1 — the column's alpha (was 0.35).
pub const COLUMN_ALPHA: f32 = 0.25;
/// The ring the sparks rise from (the old column radius).
pub const SPARK_RING: f32 = 0.9;

/// Sparks by preset; 0 with reduced motion.
pub fn spark_count(preset: GraphicsPreset, reduced_motion: bool) -> usize {
    if reduced_motion { return 0; }
    match preset { GraphicsPreset::Mobile => 4, GraphicsPreset::Low => 6, GraphicsPreset::Medium => 16, GraphicsPreset::High | GraphicsPreset::Ultra => 32 }
}

/// Levels gained this frame, from any skill: (skill, new level).
#[derive(Resource, Default, Debug)]
pub struct LevelUpQueue { pub ups: Vec<(usize, u32)> }

/// Counts played moments (tests and stills read it).
#[derive(Resource, Default, Debug)]
pub struct LevelUpCount(pub u32);

#[derive(Component)] pub struct LevelBurst { pub born: f32 }
#[derive(Component)] pub struct LevelColumn;
#[derive(Component)] pub struct LevelSpark { pub dir: Vec3, pub speed: f32 }
#[derive(Component)] pub struct LevelToast { pub born: f32 }
#[derive(Component)] pub struct PendingChime { pub at: f32, pub speed: f32 }

/// Push a level-up from a system that only has Commands.
pub fn push_level_up(cmd: &mut Commands, skill: usize, level: u32) {
    cmd.queue(move |w: &mut World| { w.get_resource_or_insert_with(LevelUpQueue::default).ups.push((skill, level)); });
}

pub fn chime_volume(mute: Option<&MasterMuteGain>) -> Option<f32> {
    let g = mute.map_or(1.0, |m| if m.muted { 0.0 } else { m.gain }) * CHIME_GAIN;
    (g > 0.0).then_some(g)
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn level_up_play(
    mut cmd: Commands, time: Res<Time>, mut queue: ResMut<LevelUpQueue>, mut count: ResMut<LevelUpCount>,
    presence: Option<Res<SoftPresence>>, settings: Option<Res<LocalSettingsState>>,
    mut meshes: Option<ResMut<Assets<Mesh>>>, mut mats: Option<ResMut<Assets<StandardMaterial>>>,
    ui: Query<Entity, With<LivedUiCamera>>, old: Query<Entity, Or<(With<LevelBurst>, With<LevelToast>)>>,
    kit: Option<Res<crate::class_kits::KitState>>,
) {
    let Some((skill, level)) = queue.ups.drain(..).next_back() else { return };
    count.0 = count.0.wrapping_add(1);
    let now = time.elapsed_secs();
    for e in &old { cmd.entity(e).despawn(); } // a new level replaces the last moment, never stacks
    let (preset, reduced) = settings.as_ref().map_or((GraphicsPreset::Medium, false), |s| (s.inner.graphics_preset, s.inner.reduced_motion));
    for (i, speed) in CHIME_SPEEDS.into_iter().enumerate() { cmd.spawn(PendingChime { at: now + CHIME_GAP_SECS * i as f32, speed }); }
    let at = presence.as_ref().map_or(Vec3::ZERO, |p| p.position);
    if let (Some(meshes), Some(mats)) = (meshes.as_deref_mut(), mats.as_deref_mut()) {
        let gold = Color::srgb(GOLD[0], GOLD[1], GOLD[2]);
        let col_mat = mats.add(StandardMaterial { base_color: gold.with_alpha(COLUMN_ALPHA), emissive: LinearRgba::rgb(GOLD[0] * 3.0, GOLD[1] * 3.0, GOLD[2] * 3.0), unlit: true, alpha_mode: AlphaMode::Add, ..default() });
        let root = cmd.spawn((LevelBurst { born: now }, Name::new("LevelUpBurst"), Transform::from_translation(Vec3::new(at.x, at.y - 0.9, at.z)), Visibility::Visible)).id();
        let col = cmd.spawn((LevelColumn, Name::new("LevelUpColumn"), Mesh3d(meshes.add(Cylinder::new(COLUMN_R, COLUMN_H))), MeshMaterial3d(col_mat), Transform::from_xyz(0.0, COLUMN_BASE + COLUMN_H / 2.0, 0.0))).id();
        cmd.entity(root).add_child(col);
        let n = spark_count(preset, reduced);
        if n > 0 {
            let spark_mat = mats.add(StandardMaterial { base_color: gold, emissive: LinearRgba::rgb(GOLD[0] * 6.0, GOLD[1] * 6.0, GOLD[2] * 6.0), unlit: true, ..default() });
            let spark_mesh = meshes.add(if matches!(preset, GraphicsPreset::Low | GraphicsPreset::Mobile) { Mesh::from(Cuboid::new(0.12, 0.12, 0.12)) } else { Mesh::from(Sphere::new(0.07)) });
            for k in 0..n {
                let a = k as f32 / n as f32 * std::f32::consts::TAU;
                let dir = Vec3::new(a.cos(), 0.0, a.sin());
                let s = cmd.spawn((LevelSpark { dir, speed: 1.6 + (k % 3) as f32 * 0.5 }, Name::new("LevelUpSpark"), Mesh3d(spark_mesh.clone()), MeshMaterial3d(spark_mat.clone()), Transform::from_translation(dir * SPARK_RING + Vec3::Y * 0.2))).id();
                cmd.entity(root).add_child(s);
            }
        }
    }
    if let Ok(cam) = ui.single() {
        let gold = Color::srgb(1.0, 0.86, 0.32);
        let t = cmd.spawn((LevelToast { born: now }, Node { position_type: PositionType::Absolute, top: Val::Percent(22.0), width: Val::Percent(100.0), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, ..default() }, UiTargetCamera(cam), Pickable::IGNORE)).id();
        let big = cmd.spawn((Text::new(toast_title(level)), TextFont { font_size: FontSize::Px(46.0), ..default() }, TextColor(gold))).id();
        // LEVEL-3-GOAL-1: at the level that opens keys 2 and 3 the second line names them ("Combat · Plate and Wall learned").
        let sub_line = kit.as_deref().and_then(|k| crate::class_kits::keys_learned_sub(skill, level, k)).unwrap_or_else(|| toast_sub(skill).to_string());
        let sub = cmd.spawn((Text::new(sub_line), TextFont { font_size: FontSize::Px(22.0), ..default() }, TextColor(Color::srgb(1.0, 0.95, 0.8)))).id();
        cmd.entity(t).add_children(&[big, sub]);
    }
}

fn level_up_chime(mut cmd: Commands, time: Res<Time>, assets: Option<Res<AssetServer>>, mute: Option<Res<MasterMuteGain>>, q: Query<(Entity, &PendingChime)>) {
    let now = time.elapsed_secs();
    for (e, c) in &q {
        if now < c.at { continue; }
        cmd.entity(e).despawn();
        if let (true, Some(gain), Some(assets)) = (shared::peace_audio::audio_output_safe(), chime_volume(mute.as_deref()), assets.as_deref()) {
            cmd.spawn((AudioPlayer::<AudioSource>(assets.load(CHIME_ASSET)), PlaybackSettings::DESPAWN.with_volume(bevy::audio::Volume::Linear(gain)).with_speed(c.speed)));
        }
    }
}

#[allow(clippy::type_complexity)]
fn level_up_fade(
    mut cmd: Commands, time: Res<Time>, presence: Option<Res<SoftPresence>>,
    mut bursts: Query<(Entity, &LevelBurst, &mut Transform), (Without<LevelSpark>, Without<LevelColumn>)>,
    mut cols: Query<&mut Transform, (With<LevelColumn>, Without<LevelBurst>, Without<LevelSpark>)>,
    mut sparks: Query<(&LevelSpark, &mut Transform), (Without<LevelBurst>, Without<LevelColumn>)>,
    mut toasts: Query<(Entity, &LevelToast, &mut Node)>,
) {
    let now = time.elapsed_secs();
    let dt = time.delta_secs();
    for (e, b, mut t) in &mut bursts {
        let age = now - b.born;
        if age >= BURST_SECS { cmd.entity(e).despawn(); continue; }
        if let Some(p) = presence.as_ref() { t.translation = Vec3::new(p.position.x, p.position.y - 0.9, p.position.z); } // follows the player
        let k = 1.0 - age / BURST_SECS;
        for mut c in &mut cols { c.scale = Vec3::new(0.6 + 0.4 * k, 0.4 + 0.6 * (age / 0.25).min(1.0), 0.6 + 0.4 * k); }
    }
    for (s, mut t) in &mut sparks { t.translation += (Vec3::Y * s.speed + s.dir * 0.35) * dt; }
    for (e, toast, mut node) in &mut toasts {
        let age = now - toast.born;
        if age >= TOAST_SECS { cmd.entity(e).despawn(); continue; }
        node.top = Val::Percent(22.0 - 2.0 * (age / TOAST_SECS));
    }
}

pub struct LevelUpPlugin;
impl Plugin for LevelUpPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LevelUpQueue>().init_resource::<LevelUpCount>()
            .add_systems(Update, (level_up_play, level_up_chime, level_up_fade).chain());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::local_settings::LocalSettings;
    fn tick(app: &mut App, dt: f32) { app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f32(dt))); app.update(); }
    fn app_with(preset: GraphicsPreset, reduced: bool) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default())).init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<AudioSource>()
            .insert_resource(SoftPresence { position: Vec3::new(3.0, 0.9, -4.0), ..Default::default() })
            .insert_resource(LocalSettingsState { inner: LocalSettings { graphics_preset: preset, reduced_motion: reduced, ..LocalSettings::peace_defaults() }, dirty: false })
            .insert_resource(MasterMuteGain { gain: 1.0, muted: false })
            .add_plugins(LevelUpPlugin);
        app.world_mut().spawn((Camera2d, LivedUiCamera));
        app
    }
    fn count<C: Component>(app: &mut App) -> usize { app.world_mut().query_filtered::<Entity, With<C>>().iter(app.world()).count() }

    /// LU1 — a level-up plays the column, sparks by preset (fewer on Low, none with reduced motion) and the toast; it is gone after its time.
    #[test]
    fn lu1_a_level_up_plays_the_column_sparks_by_preset_and_the_toast_then_clears() {
        for (preset, reduced, sparks) in [(GraphicsPreset::Low, false, 6), (GraphicsPreset::Medium, false, 16), (GraphicsPreset::High, false, 32), (GraphicsPreset::High, true, 0)] {
            let mut app = app_with(preset, reduced);
            tick(&mut app, 0.016);
            push(&mut app, 4, 7);
            tick(&mut app, 0.016);
            assert_eq!((count::<LevelBurst>(&mut app), count::<LevelColumn>(&mut app), count::<LevelSpark>(&mut app), count::<LevelToast>(&mut app)), (1, 1, sparks, 1), "{preset:?} {reduced}");
            let texts: Vec<String> = app.world_mut().query::<&Text>().iter(app.world()).map(|t| t.0.clone()).collect();
            assert!(texts.contains(&"Level 7".to_string()) && texts.contains(&"Combat".to_string()), "{texts:?}");
            assert_eq!(app.world().resource::<LevelUpCount>().0, 1);
            for _ in 0..20 { tick(&mut app, 0.15); }
            assert_eq!((count::<LevelBurst>(&mut app), count::<LevelSpark>(&mut app), count::<LevelToast>(&mut app)), (0, 0, 0), "it clears");
        }
        assert_eq!(spark_count(GraphicsPreset::Mobile, false), 4);
    }
    /// FIGHT-END-1 B1 — the slimmer column: radius 0.35 (was 0.9), alpha 0.25 (was 0.35), its foot 2 m over the player's feet so
    /// the hero (and a foe beside them) stay in view, at every preset; the sparks still rise from the old 0.9 m ring.
    #[test]
    fn fe1_b1_the_column_is_slim_and_starts_over_the_head() {
        assert_eq!((COLUMN_R, COLUMN_H, COLUMN_BASE, COLUMN_ALPHA, SPARK_RING), (0.35, 4.0, 2.0, 0.25, 0.9));
        for preset in [GraphicsPreset::Low, GraphicsPreset::Medium, GraphicsPreset::High] {
            let mut app = app_with(preset, false);
            tick(&mut app, 0.016);
            push(&mut app, 4, 2);
            tick(&mut app, 0.016);
            let (t, h, mesh) = { let mut q = app.world_mut().query_filtered::<(&Transform, &MeshMaterial3d<StandardMaterial>, &Mesh3d), With<LevelColumn>>(); let (t, m, me) = q.single(app.world()).unwrap(); (*t, m.0.clone(), me.0.clone()) };
            let foot = t.translation.y - COLUMN_H * t.scale.y / 2.0;
            assert!(foot >= 1.9, "{preset:?} the column starts over the head: {foot}");
            let mat = app.world().resource::<Assets<StandardMaterial>>().get(&h).unwrap();
            assert_eq!(mat.base_color.alpha(), COLUMN_ALPHA);
            let pos = app.world().resource::<Assets<Mesh>>().get(&mesh).unwrap().attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap().to_vec();
            let r = pos.iter().map(|p| (p[0] * p[0] + p[2] * p[2]).sqrt()).fold(0.0f32, f32::max);
            assert!((r - COLUMN_R).abs() < 1e-3, "{preset:?} radius {r}");
            let rings: Vec<f32> = app.world_mut().query_filtered::<&Transform, With<LevelSpark>>().iter(app.world()).map(|t| t.translation.xz().length()).collect();
            assert!(rings.iter().all(|d| (d - SPARK_RING).abs() < 0.05), "{preset:?} sparks on the 0.9 m ring");
        }
    }
    fn push(app: &mut App, skill: usize, level: u32) { app.world_mut().resource_mut::<LevelUpQueue>().ups.push((skill, level)); }

    /// LU2 — repeatable: every level plays again, a new one replaces the last instead of stacking, and the sparks rise.
    #[test]
    fn lu2_every_level_plays_again_and_replaces_the_last_moment() {
        let mut app = app_with(GraphicsPreset::Medium, false);
        tick(&mut app, 0.016);
        for level in 2..6 {
            push(&mut app, 0, level);
            tick(&mut app, 0.016);
            assert_eq!((count::<LevelBurst>(&mut app), count::<LevelToast>(&mut app)), (1, 1), "level {level}");
            let y0: f32 = app.world_mut().query_filtered::<&Transform, With<LevelSpark>>().iter(app.world()).map(|t| t.translation.y).sum();
            tick(&mut app, 0.2);
            let y1: f32 = app.world_mut().query_filtered::<&Transform, With<LevelSpark>>().iter(app.world()).map(|t| t.translation.y).sum();
            assert!(y1 > y0, "the sparks rise");
        }
        assert_eq!(app.world().resource::<LevelUpCount>().0, 4);
        push(&mut app, 0, 9); push(&mut app, 1, 3);
        tick(&mut app, 0.016);
        assert_eq!(app.world().resource::<LevelUpCount>().0, 5, "two in one frame play once, for the last");
    }

    /// LEVEL-3-GOAL-1 L3G-T1 — the learned beat rides the level-up toast: at Combat Level 3 its second line reads "Combat · Plate and
    /// Wall learned" (still two lines). A kept save, Level 4 and another skill keep the skill name.
    #[test]
    fn l3g_t1_the_toast_names_the_keys_learned_at_level_three() {
        use crate::class_kits::KitState;
        let toast = |kit: KitState, skill: usize, level: u32| {
            let mut app = app_with(GraphicsPreset::Medium, false);
            app.insert_resource(kit);
            tick(&mut app, 0.016);
            push(&mut app, skill, level);
            tick(&mut app, 0.016);
            let t = { let mut q = app.world_mut().query_filtered::<&Children, With<LevelToast>>(); q.single(app.world()).unwrap().iter().collect::<Vec<Entity>>() };
            t.iter().map(|e| app.world().get::<Text>(*e).unwrap().0.clone()).collect::<Vec<String>>()
        };
        let c = crate::skill_xp::COMBAT;
        assert_eq!(toast(KitState::default(), c, 3), ["Level 3", "Combat · Plate and Wall learned"]);
        let vault = KitState { class: shared::persona::ClassChoice::Vaultlance, ..Default::default() };
        assert_eq!(toast(vault, c, 3), ["Level 3", "Combat · Lance and Step learned"]);
        assert_eq!(toast(KitState { keys_kept: true, ..Default::default() }, c, 3), ["Level 3", "Combat"]);
        assert_eq!(toast(KitState::default(), c, 4), ["Level 4", "Combat"]);
        assert_eq!(toast(KitState::default(), 0, 3)[1], toast_sub(0));
    }

    /// LU3 — the chime: two notes, the second higher and later, from the licensed asset; mute and zero gain are silent.
    #[test]
    fn lu3_the_chime_is_two_rising_notes_and_mute_is_silent() {
        const { assert!(CHIME_SPEEDS[1] > CHIME_SPEEDS[0] && CHIME_GAP_SECS > 0.0) };
        assert!(include_str!("../../assets/asset-licenses.csv").contains("find_pickup.ogg"));
        assert_eq!((chime_volume(Some(&MasterMuteGain { gain: 1.0, muted: true })), chime_volume(Some(&MasterMuteGain { gain: 0.0, muted: false }))), (None, None));
        let n = shared::peace_audio::audio_output_safe() as usize;
        let mut app = app_with(GraphicsPreset::Medium, false);
        tick(&mut app, 0.016);
        push(&mut app, 4, 2);
        tick(&mut app, 0.016);
        assert_eq!((app.world_mut().query::<&AudioPlayer>().iter(app.world()).count(), count::<PendingChime>(&mut app)), (n, 1), "the first note now");
        tick(&mut app, 0.2);
        assert_eq!((app.world_mut().query::<&AudioPlayer>().iter(app.world()).count(), count::<PendingChime>(&mut app)), (2 * n, 0), "the second note after the gap");
    }

    /// LU4 — rig test (AMEND 7676343181): the spawned column and spark materials are gold in base and emissive (within 0.03 of GOLD), never
    /// leaf, green-skin or bark, and the checks flag green and bark controls. A Human-presence rig and a Mira rig, each with a child, carry no
    /// burst entity or burst material anywhere under them. Nothing in the moment reads input.
    #[test]
    fn lu4_rig_the_burst_is_its_own_vivid_gold_and_wears_no_rig() {
        fn near_gold(c: [f32; 3]) -> bool { c.iter().zip(GOLD).all(|(a, b)| (a - b).abs() <= 0.03) }
        fn is_green(c: [f32; 3]) -> bool { c[1] > c[0] + 0.08 && c[1] > c[2] + 0.08 } // leaf and green skin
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
        push(&mut app, 4, 3);
        tick(&mut app, 0.016);
        let world = app.world_mut();
        let root = { let mut q = world.query_filtered::<Entity, With<LevelBurst>>(); q.single(world).unwrap() };
        assert!(world.get::<ChildOf>(root).is_none(), "top-level");
        let mut q = world.query_filtered::<(Entity, &MeshMaterial3d<StandardMaterial>, &ChildOf), Or<(With<LevelColumn>, With<LevelSpark>)>>();
        let parts: Vec<(Entity, Handle<StandardMaterial>, Entity)> = q.iter(world).map(|(e, m, c)| (e, m.0.clone(), c.parent())).collect();
        assert_eq!(parts.len(), 1 + spark_count(GraphicsPreset::High, false));
        let mats = world.resource::<Assets<StandardMaterial>>();
        let mut burst_mats = Vec::new();
        for (e, m, parent) in &parts {
            assert_eq!(*parent, root, "{e:?} hangs only from the burst root");
            let mat = mats.get(m).expect("a spawned material");
            let b = mat.base_color.to_srgba();
            let base = [b.red, b.green, b.blue];
            let em = mat.emissive;
            let k = em.red.max(em.green).max(em.blue);
            assert!(k > 0.0, "it glows");
            let glow = [em.red / k, em.green / k, em.blue / k];
            assert!(gold_ok(base), "base {base:?} is gold");
            assert!(gold_ok(glow), "emissive {glow:?} is gold");
            burst_mats.push(m.id());
        }
        for top in [rig, mira] {
            let mut stack = vec![top];
            let mut seen = 0;
            while let Some(e) = stack.pop() {
                seen += 1;
                assert!(world.get::<LevelBurst>(e).is_none() && world.get::<LevelColumn>(e).is_none() && world.get::<LevelSpark>(e).is_none(), "{e:?} under a rig is no burst part");
                if let Some(m) = world.get::<MeshMaterial3d<StandardMaterial>>(e) { assert!(!burst_mats.contains(&m.0.id()), "{e:?} under a rig wears no burst material"); }
                if let Some(ch) = world.get::<Children>(e) { stack.extend(ch.iter()); }
            }
            assert_eq!(seen, 2, "the rig and its one child, nothing added");
        }
        let src = include_str!("level_up.rs");
        let prod = &src[..src.find("#[cfg(test)]").unwrap()];
        for banned in ["ButtonInput", "PlayerInput", "KeyCode", "MouseButton"] { assert!(!prod.contains(banned), "the moment never reads or blocks input: {banned}"); }
    }
}
