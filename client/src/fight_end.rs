//! FIGHT-END-1 — the end of a fight pays off. When the Prowler falls, a short defeat beat plays where it stood: its body sinks
//! and fades in royal purple while a gold ring spreads on the ground. When a find lands, a gold gem hovers on the defeat spot,
//! inside the loot glow, and the player walks over it to pick it up. The pickup only shows and paces the find line
//! (combat_core show_find waits while a gem lies); the find is already won and saved at the defeat, so the reward logic is
//! unchanged, and a gem left alone goes when the loot glow ends, so the line still shows. Reduced motion keeps the fades and
//! drops the sink, the spread, the spin and the bob. No text, no sound, no input.
//! GEM-CALL-1 — while a gem lies, find_lies on FirstHarvestEpiphany is up, and the care prompt calls the player to it (FIND_CALL).

use bevy::prelude::*;
use shared::hex_travel::PlaceId;

use crate::combat_core::{fight_home, CombatState, Predator, HEALTH};
use crate::hex_travel::HexTravelState;
use crate::human_presence::SoftPresence;
use crate::local_settings::LocalSettingsState;
use crate::loot_drops::FoundFinds;
use crate::loot_glow::{LootGlow, GLOW_SECS};

/// How long the defeat beat plays, in seconds.
pub const DEFEAT_SECS: f32 = 0.7;
/// How far the fallen body sinks over the beat, in metres.
pub const DEFEAT_SINK: f32 = 0.8;
/// The body fades in royal purple (the regal palette; not the foe's own colour, so the beat reads the same in every Place).
pub const DEFEAT_PURPLE: [f32; 3] = [0.40, 0.10, 0.66];
/// The ring: a thin gold torus on the ground, spreading from RING_FROM to RING_TO times its radius.
pub const RING_RADIUS: f32 = 0.8;
pub const RING_TUBE: f32 = 0.06;
pub const RING_FROM: f32 = 0.5;
pub const RING_TO: f32 = 2.0;
/// The drop: a gold gem (the level-up gold), hovering over the loot glow's disc.
pub const DROP_GOLD: [f32; 3] = crate::level_up::GOLD;
pub const DROP_RADIUS: f32 = 0.22;
pub const DROP_HOVER: f32 = 0.55;
pub const DROP_BOB: f32 = 0.08;
pub const DROP_SPIN: f32 = 1.5;
/// The gem lands this many metres past the fight home, away from the player, so the player who struck from the spot still
/// sees it land and takes a step to pick it up (it is more than PICKUP_RADIUS away from where they stood).
pub const DROP_STEP: f32 = 1.6;
/// Seconds the gem takes to grow in after the find lands.
pub const DROP_GROW: f32 = 0.3;
/// Walking within this many metres of the gem (on the ground) picks it up.
pub const PICKUP_RADIUS: f32 = 1.2;
/// After a pickup the loot glow fades out over this many seconds.
pub const PICKUP_FADE: f32 = 0.5;
/// GEM-CALL-1 — the care prompt's line while a find gem lies in the Place and no glow is in reach. Same shape as "Walk to a glow";
/// the pickup is a walk, so the call names no key and no take verb (Take is the tap-E verb on a glow). PROPOSAL for Sherif's veto.
pub const FIND_CALL: &str = "Walk to the find";
/// GEM-CALL-1 — the care prompt's line: the find call while a gem lies and no glow is in reach; a glow in reach keeps its tend line.
pub fn care_line(line: &'static str, find_lies: bool, glow_in_reach: bool) -> &'static str { if find_lies && !glow_in_reach { FIND_CALL } else { line } }
/// GEM-CALL-1 — the find call holds the care prompt while a gem lies, no glow is in reach and the prompts are not hidden (H).
pub fn find_call_shows(find_lies: bool, glow_in_reach: bool, hidden: bool) -> bool { find_lies && !glow_in_reach && !hidden }

/// The beat's root, on the ground where the Prowler stood.
#[derive(Component, Debug)]
pub struct DefeatBeat { pub age: f32 }
/// The sinking body; y0 is where it stood.
#[derive(Component, Debug)]
pub struct DefeatBody { pub y0: f32 }
#[derive(Component, Debug)]
pub struct DefeatRing;
/// The gem on the ground. While one lies, the find line waits.
#[derive(Component, Debug)]
pub struct LootDrop { pub place: PlaceId, pub age: f32 }

/// The predator was standing last frame and is down now.
pub fn just_defeated(before: u32, now: u32) -> bool { before < HEALTH && now >= HEALTH }
/// 1 at the kill, 0 at the end of the beat.
pub fn defeat_fade(age: f32) -> f32 { (1.0 - age / DEFEAT_SECS).clamp(0.0, 1.0) }
/// Metres sunk so far; none with reduced motion.
pub fn body_sink(age: f32, reduced: bool) -> f32 { if reduced { 0.0 } else { DEFEAT_SINK * (age / DEFEAT_SECS).clamp(0.0, 1.0) } }
/// The ring's scale; it holds still with reduced motion.
pub fn ring_scale(age: f32, reduced: bool) -> f32 {
    if reduced { return 1.0; }
    RING_FROM + (RING_TO - RING_FROM) * (age / DEFEAT_SECS).clamp(0.0, 1.0)
}
/// The gem's height over the ground; it bobs unless motion is reduced.
pub fn drop_height(age: f32, reduced: bool) -> f32 {
    if reduced { DROP_HOVER } else { DROP_HOVER + DROP_BOB * (std::f32::consts::TAU * age / 1.6).sin() }
}
/// Where the gem lands: DROP_STEP past the fight home, on the far side from the player (straight +z if they stand on it).
pub fn drop_spot(home: Vec2, player: Vec2) -> Vec2 {
    let away = (home - player).try_normalize().unwrap_or(Vec2::Y);
    home + away * DROP_STEP
}
/// The player picks the gem up once it has grown in and they stand within PICKUP_RADIUS of it on the ground.
pub fn picks_up(drop: Vec2, player: Vec2, age: f32) -> bool { age >= DROP_GROW && drop.distance(player) <= PICKUP_RADIUS }

fn defeat_body_material() -> StandardMaterial {
    let [r, g, b] = DEFEAT_PURPLE;
    StandardMaterial { base_color: Color::srgba(r, g, b, 1.0), emissive: LinearRgba::rgb(r * 1.5, g * 1.5, b * 1.5), unlit: true, alpha_mode: AlphaMode::Blend, ..default() }
}
fn defeat_ring_material() -> StandardMaterial {
    let [r, g, b] = DROP_GOLD;
    StandardMaterial { base_color: Color::srgba(r, g, b, 0.8), emissive: LinearRgba::rgb(r * 2.0, g * 2.0, b * 2.0), unlit: true, alpha_mode: AlphaMode::Add, ..default() }
}
fn drop_material() -> StandardMaterial {
    let [r, g, b] = DROP_GOLD;
    StandardMaterial { base_color: Color::srgb(r, g, b), emissive: LinearRgba::rgb(r * 2.0, g * 2.0, b * 2.0), metallic: 0.6, perceptual_roughness: 0.3, ..default() }
}

pub struct FightEndPlugin;
impl Plugin for FightEndPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (play_defeat_beat, age_defeat_beat).chain().after(crate::combat_core::combat_fire))
            .add_systems(Update, (spawn_loot_drop, tend_loot_drop).chain());
    }
}

/// Meshes and materials, optional so a headless app without assets runs.
type Assets3d<'w> = (Option<ResMut<'w, Assets<Mesh>>>, Option<ResMut<'w, Assets<StandardMaterial>>>);

/// The frame the predator goes down, one beat spawns where it stood (a newer beat replaces an older one).
fn play_defeat_beat(
    mut cmd: Commands,
    combat: Option<Res<CombatState>>,
    mut last: Local<u32>,
    foe: Query<(&Transform, &Mesh3d), With<Predator>>,
    old: Query<Entity, With<DefeatBeat>>,
    (meshes, mats): Assets3d,
) {
    let Some(combat) = combat else { return };
    let now = combat.predator_taken;
    let before = std::mem::replace(&mut *last, now);
    if !just_defeated(before, now) { return; }
    let (Ok((at, body)), Some(mut meshes), Some(mut mats)) = (foe.single(), meshes, mats) else { return };
    for e in &old { cmd.entity(e).despawn(); }
    let ring = Torus::new(RING_RADIUS - RING_TUBE, RING_RADIUS + RING_TUBE);
    let root = cmd.spawn((DefeatBeat { age: 0.0 }, Name::new("DefeatBeat"), Transform::from_xyz(at.translation.x, 0.0, at.translation.z), Visibility::Visible)).id();
    let b = cmd.spawn((DefeatBody { y0: at.translation.y }, Name::new("DefeatBody"), Mesh3d(body.0.clone()), MeshMaterial3d(mats.add(defeat_body_material())),
        Transform { translation: Vec3::new(0.0, at.translation.y, 0.0), rotation: at.rotation, scale: at.scale })).id();
    let r = cmd.spawn((DefeatRing, Name::new("DefeatRing"), Mesh3d(meshes.add(ring)), MeshMaterial3d(mats.add(defeat_ring_material())),
        Transform::from_xyz(0.0, 0.05, 0.0).with_scale(Vec3::splat(RING_FROM)))).id();
    cmd.entity(root).add_children(&[b, r]);
}

type FightRes<'w> = (Option<Res<'w, HexTravelState>>, Option<Res<'w, CombatState>>, Option<Res<'w, SoftPresence>>);
type BodyRow<'a> = (&'a DefeatBody, &'a mut Transform, &'a MeshMaterial3d<StandardMaterial>);
type RingRow<'a> = (&'a mut Transform, &'a MeshMaterial3d<StandardMaterial>);

/// Ages each beat: the body sinks and fades, the ring spreads and fades, and the beat ends after DEFEAT_SECS.
fn age_defeat_beat(
    mut cmd: Commands,
    time: Res<Time>,
    settings: Option<Res<LocalSettingsState>>,
    mut roots: Query<(Entity, &mut DefeatBeat)>,
    mut bodies: Query<BodyRow, Without<DefeatRing>>,
    mut rings: Query<RingRow, (With<DefeatRing>, Without<DefeatBody>)>,
    mats: Option<ResMut<Assets<StandardMaterial>>>,
) {
    let reduced = settings.is_some_and(|s| s.inner.reduced_motion);
    let mut age_now = None;
    for (e, mut beat) in &mut roots {
        beat.age += time.delta_secs();
        if beat.age >= DEFEAT_SECS { cmd.entity(e).despawn(); continue; }
        age_now = Some(beat.age);
    }
    let (Some(age), Some(mut mats)) = (age_now, mats) else { return };
    let fade = defeat_fade(age);
    for (body, mut t, m) in &mut bodies {
        t.translation.y = body.y0 - body_sink(age, reduced);
        if let Some(mut mat) = mats.get_mut(&m.0) { mat.base_color = mat.base_color.with_alpha(fade); }
    }
    for (mut t, m) in &mut rings {
        t.scale = Vec3::splat(ring_scale(age, reduced));
        if let Some(mut mat) = mats.get_mut(&m.0) { mat.base_color = mat.base_color.with_alpha(0.8 * fade); }
    }
}

/// A new named find (the owned list grew) puts one gem by the fight home of the current Place (where the loot glow shows),
/// a step past it from the player.
/// A save that loads with finds shows nothing. At most one gem lies; a newer one replaces it.
fn spawn_loot_drop(
    mut cmd: Commands,
    finds: Option<Res<FoundFinds>>,
    (travel, presence): (Option<Res<HexTravelState>>, Option<Res<SoftPresence>>),
    mut seen: Local<Option<usize>>,
    live: Query<Entity, With<LootDrop>>,
    (meshes, mats): Assets3d,
) {
    let Some(finds) = finds else { return };
    let owned = finds.names.len();
    let before = seen.replace(owned);
    let (Some(before), Some(travel)) = (before, travel) else { return };
    if owned <= before { return; }
    for e in &live { cmd.entity(e).despawn(); }
    let [hx, hz] = fight_home(travel.current);
    let player = presence.as_ref().map_or(Vec2::new(hx, hz), |p| p.position.xz());
    let Vec2 { x, y: z } = drop_spot(Vec2::new(hx, hz), player);
    let mut e = cmd.spawn((LootDrop { place: travel.current, age: 0.0 }, Name::new("LootDrop"), Transform::from_xyz(x, DROP_HOVER, z).with_scale(Vec3::ZERO), Visibility::Visible));
    if let (Some(mut meshes), Some(mut mats)) = (meshes, mats) {
        let gem = Sphere::new(DROP_RADIUS).mesh().ico(0).unwrap_or_else(|_| Sphere::new(DROP_RADIUS).mesh().build());
        e.insert((Mesh3d(meshes.add(gem)), MeshMaterial3d(mats.add(drop_material()))));
    }
}

/// Ages each gem: it grows in, hovers, bobs and turns; walking over it picks it up and fades the glow; it goes with the glow
/// (time, a different Place, the predator back up).
fn tend_loot_drop(
    mut cmd: Commands,
    time: Res<Time>,
    (travel, combat, presence): FightRes,
    settings: Option<Res<LocalSettingsState>>,
    mut drops: Query<(Entity, &mut LootDrop, &mut Transform)>,
    mut glows: Query<&mut LootGlow>,
    epi: Option<ResMut<crate::first_harvest_epiphany::FirstHarvestEpiphany>>,
) {
    let reduced = settings.is_some_and(|s| s.inner.reduced_motion);
    let mut lies = false;
    for (e, mut drop, mut t) in &mut drops {
        drop.age += time.delta_secs();
        let moved = travel.as_ref().is_some_and(|tr| tr.current != drop.place);
        let up = combat.as_ref().is_some_and(|c| c.predator_taken < HEALTH);
        if drop.age >= GLOW_SECS || moved || up { cmd.entity(e).despawn(); continue; }
        if presence.as_ref().is_some_and(|p| picks_up(t.translation.xz(), p.position.xz(), drop.age)) {
            cmd.entity(e).despawn();
            for mut g in &mut glows { g.age = g.age.max(GLOW_SECS - PICKUP_FADE); }
            continue;
        }
        t.translation.y = drop_height(drop.age, reduced);
        if !reduced { t.rotate_y(DROP_SPIN * time.delta_secs()); }
        t.scale = Vec3::new(1.0, 1.4, 1.0) * (drop.age / DROP_GROW).clamp(0.0, 1.0);
        lies = true;
    }
    // GEM-CALL-1: the call is up while a gem lies; it clears on pickup and when the gem goes. Compare before write.
    if let Some(mut epi) = epi { if epi.find_lies != lies { epi.find_lies = lies; } }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::local_settings::LocalSettings;
    use shared::temper::{Standing, NAMED_FINDS};

    /// Advances dt in frames of at most 0.2 s (Bevy clamps a longer frame to 0.25 s).
    fn tick(app: &mut App, dt: f32) {
        let n = (dt / 0.2).ceil().max(1.0) as u32;
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f32(dt / n as f32)));
        for _ in 0..n { app.update(); }
    }
    fn app_with(reduced: bool) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default())).init_asset::<Mesh>().init_asset::<StandardMaterial>()
            .insert_resource(CombatState::default())
            .insert_resource(FoundFinds::default())
            .insert_resource(HexTravelState { current: PlaceId::Sanctuary })
            .insert_resource(SoftPresence { position: Vec3::new(0.0, 0.9, 40.0), ..Default::default() })
            .insert_resource(LocalSettingsState { inner: LocalSettings { reduced_motion: reduced, ..LocalSettings::peace_defaults() }, dirty: false })
            .add_plugins(FightEndPlugin);
        crate::test_env::single_thread(&mut app);
        let mesh = app.world_mut().resource_mut::<Assets<Mesh>>().add(Cuboid::new(1.0, 0.6, 0.4));
        app.world_mut().spawn((Predator, Mesh3d(mesh), Transform::from_xyz(4.0, 0.8, -2.0)));
        tick(&mut app, 0.016);
        app
    }
    fn count<C: Component>(app: &mut App) -> usize { app.world_mut().query_filtered::<Entity, With<C>>().iter(app.world()).count() }
    fn down(app: &mut App) { app.world_mut().resource_mut::<CombatState>().predator_taken = HEALTH; }

    /// FE1 D1 — the beat's numbers: a kill is the frame the pool empties, the body fades from 1 to 0 and sinks DEFEAT_SINK, the ring
    /// spreads from RING_FROM to RING_TO, and reduced motion keeps the fade with no sink, spread or bob.
    #[test]
    fn fe1_d1_the_beat_and_gem_numbers() {
        assert!(just_defeated(HEALTH - 8, HEALTH) && just_defeated(0, HEALTH + 8));
        assert!(!just_defeated(HEALTH, HEALTH) && !just_defeated(0, HEALTH - 1), "once, at the crossing");
        assert_eq!((defeat_fade(0.0), defeat_fade(DEFEAT_SECS * 0.5), defeat_fade(DEFEAT_SECS), defeat_fade(9.0)), (1.0, 0.5, 0.0, 0.0));
        assert_eq!((body_sink(0.0, false), body_sink(DEFEAT_SECS, false), body_sink(DEFEAT_SECS, true)), (0.0, DEFEAT_SINK, 0.0));
        assert_eq!((ring_scale(0.0, false), ring_scale(DEFEAT_SECS, false), ring_scale(DEFEAT_SECS, true)), (RING_FROM, RING_TO, 1.0));
        assert_eq!(drop_height(0.4, true), DROP_HOVER);
        assert!((drop_height(0.4, false) - DROP_HOVER).abs() > 0.05 && (drop_height(0.4, false) - DROP_HOVER).abs() <= DROP_BOB);
        assert!(picks_up(Vec2::ZERO, Vec2::new(PICKUP_RADIUS, 0.0), DROP_GROW) && !picks_up(Vec2::ZERO, Vec2::new(PICKUP_RADIUS + 0.01, 0.0), 5.0));
        assert!(!picks_up(Vec2::ZERO, Vec2::ZERO, DROP_GROW - 0.01), "not before it has grown in");
        assert_eq!(drop_spot(Vec2::new(1.0, 1.0), Vec2::new(1.0, -2.0)), Vec2::new(1.0, 1.0 + DROP_STEP), "past the home, away from the player");
        assert_eq!(drop_spot(Vec2::new(1.0, 1.0), Vec2::new(1.0, 1.0)), Vec2::new(1.0, 1.0 + DROP_STEP), "straight +z when standing on it");
        const { assert!(DROP_STEP > PICKUP_RADIUS, "landing from the spot never picks it up at once") };
        assert_eq!((DEFEAT_SECS, DEFEAT_SINK, RING_RADIUS, RING_TUBE, RING_FROM, RING_TO), (0.7, 0.8, 0.8, 0.06, 0.5, 2.0));
        assert_eq!((DROP_RADIUS, DROP_HOVER, DROP_BOB, DROP_SPIN, DROP_GROW, PICKUP_RADIUS, PICKUP_FADE, DROP_STEP), (0.22, 0.55, 0.08, 1.5, 0.3, 1.2, 0.5, 1.6));
    }

    /// FE1 D2 — the kill plays one beat where the Prowler stood (body and ring), the body sinks and fades, the ring spreads, and it
    /// is gone after DEFEAT_SECS; no beat while it lives or a second frame down; reduced motion fades it without the sink.
    #[test]
    fn fe1_d2_the_kill_plays_one_beat_where_the_prowler_stood() {
        for reduced in [false, true] {
            let mut app = app_with(reduced);
            tick(&mut app, 0.016);
            assert_eq!(count::<DefeatBeat>(&mut app), 0, "no beat while it lives");
            down(&mut app);
            tick(&mut app, 0.016);
            assert_eq!((count::<DefeatBeat>(&mut app), count::<DefeatBody>(&mut app), count::<DefeatRing>(&mut app)), (1, 1, 1), "reduced {reduced}");
            let at = app.world_mut().query_filtered::<&Transform, With<DefeatBeat>>().single(app.world()).unwrap().translation;
            assert_eq!((at.x, at.y, at.z), (4.0, 0.0, -2.0), "on the ground where it stood");
            tick(&mut app, 0.35);
            let (y, ring, alpha) = {
                let w = app.world_mut();
                let (y, h) = { let mut q = w.query_filtered::<(&Transform, &MeshMaterial3d<StandardMaterial>), With<DefeatBody>>(); let (t, m) = q.single(w).unwrap(); (t.translation.y, m.0.clone()) };
                let ring = { let mut q = w.query_filtered::<&Transform, With<DefeatRing>>(); q.single(w).unwrap().scale.x };
                (y, ring, w.resource::<Assets<StandardMaterial>>().get(&h).unwrap().base_color.alpha())
            };
            assert!(alpha < 0.6 && alpha > 0.2, "fading: {alpha}");
            if reduced { assert_eq!((y, ring), (0.8, 1.0), "no sink or spread"); } else { assert!(y < 0.6 && ring > 1.0, "sinks and spreads: {y} {ring}"); }
            tick(&mut app, 0.4);
            tick(&mut app, 0.016);
            assert_eq!((count::<DefeatBeat>(&mut app), count::<DefeatBody>(&mut app)), (0, 0), "gone after the beat");
            tick(&mut app, 0.016);
            assert_eq!(count::<DefeatBeat>(&mut app), 0, "no second beat while it stays down");
        }
    }

    /// FE1 R1 — rig test for the new colours: the body is royal purple and the ring and gem are the level-up gold, pinned exactly,
    /// none of them leaf, green-skin, bark or the brown and beige family, and the spawned materials wear exactly them. A
    /// Human-presence rig and a Mira rig, each with a child, carry no beat or gem part and no beat or gem material.
    #[test]
    fn fe1_r1_rig_the_beat_and_gem_colours_wear_no_rig() {
        assert_eq!((DEFEAT_PURPLE, DROP_GOLD), ([0.40, 0.10, 0.66], [1.0, 0.78, 0.16]));
        let green = |c: [f32; 3]| c[1] > c[0] + 0.08 && c[1] > c[2] + 0.08;
        let bark = |c: [f32; 3]| { let [r, g, b] = c; r > g && g > b && r - b >= 0.12 && r <= 0.34 };
        for c in [DEFEAT_PURPLE, DROP_GOLD] {
            assert!(!green(c) && !bark(c) && !crate::climate_plane::is_brown_beige_family(Color::srgb(c[0], c[1], c[2])), "{c:?}");
        }
        const { assert!(DEFEAT_PURPLE[0] <= 0.65 * DEFEAT_PURPLE[2] && DEFEAT_PURPLE[2] >= 0.6, "royal purple, not pink") };
        let mut app = app_with(false);
        let kid_a = app.world_mut().spawn((Name::new("RigChildA"), Transform::default())).id();
        let rig = app.world_mut().spawn((crate::human_presence::HumanPresence, Transform::default())).add_child(kid_a).id();
        let kid_b = app.world_mut().spawn((Name::new("RigChildB"), Transform::default())).id();
        let mira = app.world_mut().spawn((Name::new("Mira"), Transform::default())).add_child(kid_b).id();
        down(&mut app);
        app.world_mut().resource_mut::<FoundFinds>().names.push(NAMED_FINDS[0].name);
        tick(&mut app, 0.016);
        let w = app.world_mut();
        let mut q = w.query_filtered::<(&MeshMaterial3d<StandardMaterial>, Has<DefeatBody>, Has<DefeatRing>), Or<(With<DefeatBody>, With<DefeatRing>, With<LootDrop>)>>();
        let parts: Vec<(Handle<StandardMaterial>, bool, bool)> = q.iter(w).map(|(m, b, r)| (m.0.clone(), b, r)).collect();
        assert_eq!(parts.len(), 3, "body, ring and gem");
        let mats = w.resource::<Assets<StandardMaterial>>();
        let rgb = |c: Color| { let s = c.to_srgba(); [s.red, s.green, s.blue] };
        for (h, body, _ring) in &parts {
            let m = mats.get(h).unwrap();
            assert_eq!(rgb(m.base_color), if *body { DEFEAT_PURPLE } else { DROP_GOLD });
            let e = m.emissive;
            assert!(e.red.max(e.green).max(e.blue) > 0.0, "it glows");
        }
        let ids: Vec<_> = parts.iter().map(|p| p.0.id()).collect();
        for top in [rig, mira] {
            let mut stack = vec![top];
            let mut seen = 0;
            while let Some(e) = stack.pop() {
                seen += 1;
                assert!(w.get::<DefeatBeat>(e).is_none() && w.get::<DefeatBody>(e).is_none() && w.get::<DefeatRing>(e).is_none() && w.get::<LootDrop>(e).is_none());
                if let Some(m) = w.get::<MeshMaterial3d<StandardMaterial>>(e) { assert!(!ids.contains(&m.0.id())); }
                if let Some(ch) = w.get::<Children>(e) { stack.extend(ch.iter()); }
            }
            assert_eq!(seen, 2, "the rig and its one child, nothing added");
        }
        let src = include_str!("fight_end.rs");
        let prod = &src[..src.find("#[cfg(test)]").unwrap()];
        for banned in ["Text::new(", "AudioPlayer", "ButtonInput", "KeyCode", "MouseButton", "ResMut<FoundFinds>", "ResMut<CombatState>"] {
            assert!(!prod.contains(banned), "look only: no {banned}");
        }
    }

    /// FE1 P1 — a new find puts one gem a step past the fight home, away from the player; it grows in and waits, even with the player
    /// standing on the home; walking over it picks it up and fades the loot
    /// glow; a gem left alone goes when the glow would end; a loaded save shows no gem.
    #[test]
    fn fe1_p1_the_find_gem_lies_until_picked_up() {
        let mut app = app_with(false);
        app.world_mut().resource_mut::<FoundFinds>().names.push(NAMED_FINDS[0].name);
        app.world_mut().spawn(LootGlow { place: PlaceId::Sanctuary, standing: Standing::Kept, age: 1.0 });
        down(&mut app);
        tick(&mut app, 0.016);
        let [hx, hz] = fight_home(PlaceId::Sanctuary);
        let at = app.world_mut().query_filtered::<&Transform, With<LootDrop>>().single(app.world()).unwrap().translation;
        let want = drop_spot(Vec2::new(hx, hz), Vec2::new(0.0, 40.0));
        assert!((at.x - want.x).abs() < 1e-4 && (at.z - want.y).abs() < 1e-4, "a step past the home: {at}");
        app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(hx, 0.9, hz);
        for _ in 0..10 { tick(&mut app, 0.1); }
        assert_eq!(count::<LootDrop>(&mut app), 1, "standing on the home does not pick it up");
        let (x, z) = (want.x, want.y);
        let t = *app.world_mut().query_filtered::<&Transform, With<LootDrop>>().single(app.world()).unwrap();
        assert!(t.scale.x > 0.99 && (t.translation.y - DROP_HOVER).abs() <= DROP_BOB + 1e-4, "grown in and hovering: {t:?}");
        app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(x + 0.8, 0.9, z);
        tick(&mut app, 0.016);
        assert_eq!(count::<LootDrop>(&mut app), 0, "picked up");
        let g = app.world_mut().query::<&LootGlow>().single(app.world()).unwrap().age;
        assert!(g >= GLOW_SECS - PICKUP_FADE, "the glow fades out: {g}");
        // Left alone, it goes with the glow.
        let mut app = app_with(false);
        app.world_mut().resource_mut::<FoundFinds>().names.push(NAMED_FINDS[1].name);
        down(&mut app);
        tick(&mut app, 0.016);
        for _ in 0..19 { tick(&mut app, 1.0); }
        assert_eq!(count::<LootDrop>(&mut app), 1, "still there at 19 s");
        tick(&mut app, 1.1);
        assert_eq!(count::<LootDrop>(&mut app), 0, "gone with the glow");
        // It goes when the Prowler rises, and when the player leaves the Place.
        for rise in [true, false] {
            let mut app = app_with(false);
            app.world_mut().resource_mut::<FoundFinds>().names.push(NAMED_FINDS[2].name);
            down(&mut app);
            tick(&mut app, 0.016);
            tick(&mut app, 1.0);
            assert_eq!(count::<LootDrop>(&mut app), 1);
            if rise { app.world_mut().resource_mut::<CombatState>().predator_taken = 0; } else { app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Heartwood; }
            tick(&mut app, 0.016);
            assert_eq!(count::<LootDrop>(&mut app), 0, "rise {rise}");
        }
        // A save that loads with finds shows nothing.
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default())).init_asset::<Mesh>().init_asset::<StandardMaterial>()
            .insert_resource(FoundFinds { names: vec![NAMED_FINDS[0].name], ..Default::default() })
            .insert_resource(HexTravelState { current: PlaceId::Sanctuary }).add_plugins(FightEndPlugin);
        tick(&mut app, 0.016); tick(&mut app, 0.016);
        assert_eq!(count::<LootDrop>(&mut app), 0);
    }

    /// GEM-CALL-1 GC1-C1 — the find call is one short line inside UI-DOCTRINE-1, shaped like the walk line, with no key and no take
    /// verb; it takes the care prompt only while a gem lies, no glow is in reach and H has not hidden the prompts.
    #[test]
    fn gc1_c1_the_find_call_is_short_and_follows_the_gem() {
        assert_eq!(FIND_CALL, "Walk to the find");
        assert!(FIND_CALL.chars().count() <= 44 && FIND_CALL.split_whitespace().count() <= 6);
        assert!(!FIND_CALL.contains("Take") && !FIND_CALL.contains("E ") && !FIND_CALL.contains('·'), "the pickup is a walk");
        let walk = crate::first_harvest_epiphany::world_care_prompt_line(false, true, true);
        assert_eq!(walk, "Walk to a glow");
        assert_eq!(care_line(walk, true, false), FIND_CALL);
        assert_eq!(care_line(walk, false, false), walk);
        let tend = crate::first_harvest_epiphany::tap_vs_hold_prompt();
        assert_eq!(care_line(tend, true, true), tend, "a glow in reach keeps its tend line");
        let cases = [(true, false, false), (false, false, false), (true, true, false), (true, false, true)];
        assert_eq!(cases.map(|(l, g, h)| find_call_shows(l, g, h)), [true, false, false, false]);
    }

    /// GEM-CALL-1 GC1-C2 — the care prompt's flag follows the gem: up while it lies, down on pickup, when it goes with the glow, when
    /// the Prowler rises and when the player leaves the Place; a kill with no find calls nothing.
    #[test]
    fn gc1_c2_the_call_clears_on_pickup_and_when_the_gem_goes() {
        use crate::first_harvest_epiphany::FirstHarvestEpiphany;
        let lies = |app: &App| app.world().resource::<FirstHarvestEpiphany>().find_lies;
        let start = |n: Option<usize>| {
            let mut app = app_with(false);
            app.init_resource::<FirstHarvestEpiphany>();
            if let Some(n) = n { app.world_mut().resource_mut::<FoundFinds>().names.push(NAMED_FINDS[n].name); }
            down(&mut app);
            tick(&mut app, 0.016);
            tick(&mut app, 0.016);
            app
        };
        let mut app = start(Some(0));
        assert!(lies(&app), "the gem lies: the call is up");
        for _ in 0..3 { tick(&mut app, 0.1); }
        let at = app.world_mut().query_filtered::<&Transform, With<LootDrop>>().single(app.world()).unwrap().translation;
        assert!(lies(&app), "walking toward it keeps the call");
        app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(at.x, 0.9, at.z);
        tick(&mut app, 0.016);
        assert_eq!(count::<LootDrop>(&mut app), 0);
        assert!(!lies(&app), "picked up: the call clears");
        let mut app = start(Some(1));
        for _ in 0..19 { tick(&mut app, 1.0); }
        assert!(lies(&app), "still lying at 19 s");
        tick(&mut app, 1.1);
        assert!(!lies(&app), "gone with the glow: the call clears");
        for rise in [true, false] {
            let mut app = start(Some(2));
            assert!(lies(&app));
            if rise { app.world_mut().resource_mut::<CombatState>().predator_taken = 0; } else { app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Heartwood; }
            tick(&mut app, 0.016);
            assert!(!lies(&app), "rise {rise}: the call clears");
        }
        let app = start(None);
        assert!(!lies(&app), "a kill with no find calls nothing");
    }

    /// FE1 T1 — the find line on the pulse strip is "Found" and the name: at most 44 characters and 6 words for every named find.
    #[test]
    fn fe1_t1_the_find_line_is_short() {
        for f in NAMED_FINDS.iter() {
            let line = crate::loot_drops::find_toast(f);
            assert_eq!(line, format!("Found {}", f.name));
            assert!(line.chars().count() <= 44 && line.split_whitespace().count() <= 6, "{line}");
        }
    }
}
