//! LOOT-GLOW-1 (loot-design-1 §7.2). Sherif's word is "2b" (docs/LOOT_RULINGS.md §1, the 3:08 PM ET Dec 5 line); the council's reading
//! of it, docs/LOOT_RULINGS.md §2 (the Q2 row), is a glow plus a standing-height pillar.
//! When a new named find lands, a soft ground disc and a thin light pillar mark the defeat spot. The pillar's height follows the
//! find's standing (Worn none, Kept short, Proven medium, Storied tall with a slow, quiet pulse); the colour is the standing face's.
//! Look only: this reads `FoundFinds`, `HexTravelState`, `CombatState` and the settings, and writes none of them. No text, no
//! pickup, no sound, no odds. Sherif may veto the look.
use bevy::prelude::*;
use shared::hex_travel::PlaceId;
use shared::temper::{Standing, NAMED_FINDS, STANDING_FACES};
use crate::combat_core::{fight_home, rise_tell, CombatState, HEALTH, PREDATOR_RESPAWN_SECS, PREDATOR_TELL_SECS};
use crate::hex_travel::HexTravelState;
use crate::local_settings::LocalSettingsState;
use crate::loot_drops::FoundFinds;

/// COUNCIL CHOICE: how long a glow stays (seconds), ending before the predator's rise tell starts.
pub const GLOW_SECS: f32 = 20.0;
const _: () = assert!(GLOW_SECS <= PREDATOR_RESPAWN_SECS - PREDATOR_TELL_SECS);
/// COUNCIL CHOICE: seconds to fade in, and to fade out at the end.
pub const GLOW_FADE_IN: f32 = 0.4;
pub const GLOW_FADE_OUT: f32 = 2.0;
/// COUNCIL CHOICE: the ground disc (radius, thickness, peak alpha) and the pillar (radius, peak alpha).
pub const DISC_RADIUS: f32 = 0.9;
pub const DISC_THICK: f32 = 0.02;
pub const DISC_ALPHA: f32 = 0.35;
pub const PILLAR_RADIUS: f32 = 0.1;
pub const PILLAR_ALPHA: f32 = 0.45;
/// COUNCIL CHOICE: the Storied pulse, one slow breath every `PULSE_SECS`, dipping by at most `PULSE_DEPTH`.
pub const PULSE_SECS: f32 = 4.0;
pub const PULSE_DEPTH: f32 = 0.2;

/// COUNCIL CHOICE (the metres are ours; docs/LOOT_RULINGS.md §2, the Q2 row, reads only "a standing-height pillar"): Worn none, Kept short, Proven medium, Storied tall.
pub const fn pillar_height(s: Standing) -> f32 {
    match s { Standing::Worn => 0.0, Standing::Kept => 1.2, Standing::Proven => 2.4, Standing::Storied => 4.0 }
}
/// The standing face's own colour (`shared/temper.rs` STANDING_FACES); the height is the cue that never depends on colour.
pub fn glow_rgb(s: Standing) -> [f32; 3] {
    STANDING_FACES.iter().find(|f| f.standing == s).map_or([1.0; 3], |f| f.rgb)
}
/// 0..=1 brightness of the glow: in over `GLOW_FADE_IN`, out over `GLOW_FADE_OUT`, and down with the predator's rise tell (`rise` 0..=1).
pub fn glow_level(age: f32, rise: Option<f32>) -> f32 {
    let inn = (age / GLOW_FADE_IN).clamp(0.0, 1.0);
    let out = ((GLOW_SECS - age) / GLOW_FADE_OUT).clamp(0.0, 1.0);
    inn * out * (1.0 - rise.unwrap_or(0.0).clamp(0.0, 1.0))
}
/// 1.0 for every standing but Storied; Storied breathes between `1 - PULSE_DEPTH` and 1. Reduced motion holds it at rest.
pub fn glow_pulse(s: Standing, age: f32, reduced_motion: bool) -> f32 {
    if s != Standing::Storied || reduced_motion { return 1.0; }
    1.0 - PULSE_DEPTH * 0.5 * (1.0 - (std::f32::consts::TAU * age / PULSE_SECS).cos())
}
/// The standing of a find by name; None for an unknown name.
pub fn find_standing(name: &str) -> Option<Standing> {
    NAMED_FINDS.iter().find(|f| f.name == name).map(|f| f.standing())
}

/// The glow's root, at the defeat spot on the ground. `place` is where it was shown.
#[derive(Component, Debug)]
pub struct LootGlow { pub place: PlaceId, pub standing: Standing, pub age: f32 }
/// One drawn piece of a glow; `peak` is its alpha at full level.
#[derive(Component, Debug)]
pub struct LootGlowPart { pub peak: f32 }

pub struct LootGlowPlugin;
impl Plugin for LootGlowPlugin {
    fn build(&self, app: &mut App) { app.add_systems(Update, (spawn_loot_glow, age_loot_glow).chain()); }
}

fn glow_material(rgb: [f32; 3]) -> StandardMaterial {
    StandardMaterial { base_color: Color::srgba(rgb[0], rgb[1], rgb[2], 0.0), unlit: true, alpha_mode: AlphaMode::Blend, ..default() }
}

/// A new named find (the owned list grew) puts one glow at the fight home of the current Place. A save that loads with finds,
/// or any change that adds no find, shows nothing. At most one glow is live; a newer one replaces it.
#[allow(clippy::too_many_arguments)]
fn spawn_loot_glow(
    mut commands: Commands,
    finds: Option<Res<FoundFinds>>,
    travel: Option<Res<HexTravelState>>,
    live: Query<Entity, With<LootGlow>>,
    meshes: Option<ResMut<Assets<Mesh>>>,
    materials: Option<ResMut<Assets<StandardMaterial>>>,
    mut seen: Local<Option<usize>>,
) {
    let Some(finds) = finds else { return };
    let owned = finds.names.len();
    let before = seen.replace(owned);
    let (Some(before), Some(travel)) = (before, travel) else { return };
    if owned <= before { return; }
    let Some(standing) = finds.names.last().and_then(|n| find_standing(n)) else { return };
    for e in &live { commands.entity(e).despawn(); }
    let [x, z] = fight_home(travel.current);
    let rgb = glow_rgb(standing);
    let height = pillar_height(standing);
    let (mut meshes, mut materials) = (meshes, materials);
    let mut root = commands.spawn((Name::new("LootGlow"), LootGlow { place: travel.current, standing, age: 0.0 }, Transform::from_xyz(x, 0.0, z), Visibility::default()));
    root.with_children(|c| {
        let mut part = |peak: f32, mesh: Mesh, at: Transform| {
            let mut e = c.spawn((LootGlowPart { peak }, crate::human_presence::CamSeeThrough, at, Visibility::default())); // FIND-PICKUP-2: never pulls the camera
            if let (Some(ms), Some(mats)) = (meshes.as_mut(), materials.as_mut()) { e.insert((Mesh3d(ms.add(mesh)), MeshMaterial3d(mats.add(glow_material(rgb))))); }
        };
        part(DISC_ALPHA, Cylinder::new(DISC_RADIUS, DISC_THICK).into(), Transform::from_xyz(0.0, DISC_THICK, 0.0));
        if height > 0.0 { part(PILLAR_ALPHA, Cylinder::new(PILLAR_RADIUS, height).into(), Transform::from_xyz(0.0, height * 0.5, 0.0)); }
    });
}

/// Ages each glow, ends it (time, a different Place, the predator back up) and sets its parts' alpha: level, pulse, peak.
fn age_loot_glow(
    mut commands: Commands,
    time: Res<Time>,
    travel: Option<Res<HexTravelState>>,
    combat: Option<Res<CombatState>>,
    settings: Option<Res<LocalSettingsState>>,
    mut roots: Query<(Entity, &mut LootGlow, &Children)>,
    parts: Query<(&LootGlowPart, &MeshMaterial3d<StandardMaterial>)>,
    materials: Option<ResMut<Assets<StandardMaterial>>>,
) {
    let reduced = settings.is_some_and(|s| s.inner.reduced_motion);
    let mut materials = materials;
    for (e, mut glow, kids) in &mut roots {
        glow.age += time.delta_secs();
        let moved = travel.as_ref().is_some_and(|t| t.current != glow.place);
        let up = combat.as_ref().is_some_and(|c| c.predator_taken < HEALTH);
        if glow.age >= GLOW_SECS || moved || up { commands.entity(e).despawn(); continue; }
        let rise = combat.as_ref().and_then(|c| rise_tell(glow.place, c.predator_taken, c.down_secs));
        let level = glow_level(glow.age, rise) * glow_pulse(glow.standing, glow.age, reduced);
        let Some(mats) = materials.as_mut() else { continue };
        for kid in kids.iter() {
            let Ok((part, handle)) = parts.get(kid) else { continue };
            if let Some(mut m) = mats.get_mut(&handle.0) { m.base_color = m.base_color.with_alpha(part.peak * level); }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat_core::HEALTH;

    const EPS: f32 = 1e-4;
    fn name_at(s: Standing, nth: usize) -> &'static str {
        NAMED_FINDS.iter().filter(|f| f.standing() == s).nth(nth).map(|f| f.name).expect("a find at that standing")
    }
    fn app_with(place: PlaceId, owned: &[&'static str], settings: Option<LocalSettingsState>) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default())).init_asset::<Mesh>().init_asset::<StandardMaterial>()
            .insert_resource(FoundFinds { names: owned.to_vec(), ..default() })
            .insert_resource(HexTravelState { current: place })
            .insert_resource(CombatState { predator_taken: HEALTH, ..default() })
            .add_plugins(LootGlowPlugin);
        if let Some(s) = settings { app.insert_resource(s); }
        crate::test_env::single_thread(&mut app);
        app.world_mut().resource_mut::<bevy::time::Time<bevy::time::Virtual>>().set_max_delta(std::time::Duration::from_secs(30));
        app.update(); // the first run only notes what the save already owns
        app
    }
    fn tick(app: &mut App, dt: f32) { app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f32(dt))); app.update(); }
    fn find_lands(app: &mut App, name: &'static str) { app.world_mut().resource_mut::<FoundFinds>().names.push(name); app.update(); }
    fn glows(app: &mut App) -> Vec<(Standing, PlaceId, Vec3)> {
        app.world_mut().query::<(&LootGlow, &Transform)>().iter(app.world()).map(|(g, t)| (g.standing, g.place, t.translation)).collect()
    }
    fn part_alphas(app: &mut App) -> Vec<(f32, f32)> {
        let mut q = app.world_mut().query::<(&LootGlowPart, &MeshMaterial3d<StandardMaterial>)>();
        let handles: Vec<(f32, Handle<StandardMaterial>)> = q.iter(app.world()).map(|(p, h)| (p.peak, h.0.clone())).collect();
        assert!(!handles.is_empty(), "a glow is drawn");
        let mats = app.world().resource::<Assets<StandardMaterial>>();
        handles.into_iter().map(|(peak, h)| (peak, mats.get(&h).unwrap().base_color.alpha())).collect()
    }
    /// (peak alpha, material rgb, mesh extent, y) of each drawn part, lowest first.
    fn drawn(app: &mut App) -> Vec<(f32, [f32; 3], Vec3, f32)> {
        let mut q = app.world_mut().query::<(&LootGlowPart, &MeshMaterial3d<StandardMaterial>, &Mesh3d, &Transform)>();
        let rows: Vec<(f32, Handle<StandardMaterial>, Handle<Mesh>, f32)> = q.iter(app.world()).map(|(p, m, h, t)| (p.peak, m.0.clone(), h.0.clone(), t.translation.y)).collect();
        let (mats, meshes) = (app.world().resource::<Assets<StandardMaterial>>(), app.world().resource::<Assets<Mesh>>());
        let mut out: Vec<_> = rows.into_iter().map(|(peak, m, h, y)| {
            let c = mats.get(&m).unwrap().base_color.to_srgba();
            let pos: Vec<[f32; 3]> = meshes.get(&h).unwrap().attribute(Mesh::ATTRIBUTE_POSITION).unwrap().as_float3().unwrap().to_vec();
            let (lo, hi) = pos.iter().fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(lo, hi), p| (lo.min(Vec3::from(*p)), hi.max(Vec3::from(*p))));
            (peak, [c.red, c.green, c.blue], hi - lo, y)
        }).collect();
        out.sort_by(|a, b| a.3.total_cmp(&b.3));
        out
    }
    /// GL1 — pillar height follows standing: Worn none, then strictly taller; every named find has one and its colour is its standing's.
    #[test]
    fn gl1_pillar_height_follows_standing_and_colour_is_the_face() {
        assert_eq!([Standing::Worn, Standing::Kept, Standing::Proven, Standing::Storied].map(pillar_height), [0.0, 1.2, 2.4, 4.0]);
        for f in NAMED_FINDS.iter() { assert!(pillar_height(f.standing()) > 0.0, "{} has a pillar", f.name); }
        for face in STANDING_FACES.iter() { assert_eq!(glow_rgb(face.standing), face.rgb); }
        let cols: Vec<[f32; 3]> = [Standing::Worn, Standing::Kept, Standing::Proven, Standing::Storied].map(glow_rgb).to_vec();
        assert!(cols.iter().enumerate().all(|(i, c)| cols.iter().skip(i + 1).all(|d| c != d)), "four distinct colours; height is the cue that never needs colour");
        assert_eq!(find_standing(NAMED_FINDS[0].name), Some(NAMED_FINDS[0].standing()));
        assert_eq!(find_standing("no such find"), None);
    }

    /// FIND-PICKUP-2 FP2-C3 — the disc and the pillar are look-only for the follow camera (CamSeeThrough), so standing in a loot glow never
    /// pulls the camera in to the hero's head.
    #[test]
    fn fp2_c3_the_glow_parts_never_pull_the_camera() {
        let mut app = app_with(PlaceId::Sanctuary, &[], None);
        find_lands(&mut app, name_at(Standing::Storied, 0));
        let parts = app.world_mut().query_filtered::<Entity, With<LootGlowPart>>().iter(app.world()).count();
        let see = app.world_mut().query_filtered::<Entity, (With<LootGlowPart>, With<crate::human_presence::CamSeeThrough>)>().iter(app.world()).count();
        assert_eq!((parts, see), (2, 2), "disc and pillar, both see-through");
    }

    /// GL2 — the level: in over 0.4 s, full, out over the last 2 s, and down with the predator's rise tell.
    #[test]
    fn gl2_level_fades_in_out_and_with_the_rise_tell() {
        assert!((glow_level(0.0, None)).abs() < EPS && (glow_level(GLOW_FADE_IN * 0.5, None) - 0.5).abs() < EPS && (glow_level(GLOW_FADE_IN, None) - 1.0).abs() < EPS);
        assert!((glow_level(10.0, None) - 1.0).abs() < EPS && (glow_level(GLOW_SECS - GLOW_FADE_OUT * 0.5, None) - 0.5).abs() < EPS && glow_level(GLOW_SECS, None).abs() < EPS);
        assert!((glow_level(10.0, Some(0.5)) - 0.5).abs() < EPS && glow_level(10.0, Some(1.0)).abs() < EPS && (glow_level(10.0, Some(0.0)) - 1.0).abs() < EPS);
        assert!(glow_level(-1.0, None) == 0.0 && glow_level(99.0, None) == 0.0 && glow_level(10.0, Some(7.0)) == 0.0, "clamped");
    }

    /// GL3 — only Storied breathes, once per 4 s, never below 0.8; reduced motion holds it at rest.
    #[test]
    fn gl3_only_storied_pulses_and_reduced_motion_holds_it() {
        for s in [Standing::Worn, Standing::Kept, Standing::Proven] { assert_eq!((0..40).map(|i| glow_pulse(s, i as f32 * 0.37, false)).collect::<Vec<_>>(), vec![1.0; 40]); }
        let (lo, hi) = (glow_pulse(Standing::Storied, PULSE_SECS * 0.5, false), glow_pulse(Standing::Storied, 0.0, false));
        assert!((lo - (1.0 - PULSE_DEPTH)).abs() < EPS && (hi - 1.0).abs() < EPS && (glow_pulse(Standing::Storied, PULSE_SECS, false) - 1.0).abs() < EPS);
        assert!((0..400).all(|i| glow_pulse(Standing::Storied, i as f32 * 0.05, false) >= 1.0 - PULSE_DEPTH - EPS));
        assert!((0..400).all(|i| glow_pulse(Standing::Storied, i as f32 * 0.05, true) == 1.0), "reduced motion");
    }

    /// GL4 — a new find puts one glow on the ground at the fight home: a disc, plus a pillar of that standing's height.
    #[test]
    fn gl4_a_new_find_shows_one_glow_at_the_fight_home() {
        for (place, s) in [(PlaceId::Heartwood, Standing::Kept), (PlaceId::Heartwood, Standing::Proven), (PlaceId::Sanctuary, Standing::Storied)] {
            let mut app = app_with(place, &[], None);
            assert!(glows(&mut app).is_empty(), "nothing before a find");
            find_lands(&mut app, name_at(s, 0));
            let [x, z] = fight_home(place);
            assert_eq!(glows(&mut app), vec![(s, place, Vec3::new(x, 0.0, z))], "{place:?} {s:?}");
            let parts = drawn(&mut app);
            assert_eq!(parts.len(), 2, "disc and pillar");
            let (disc, pillar) = (parts[0], parts[1]);
            let near = |a: Vec3, b: Vec3| a.distance(b) < EPS;
            assert!(near(disc.2, Vec3::new(2.0 * DISC_RADIUS, DISC_THICK, 2.0 * DISC_RADIUS)) && (disc.3 - DISC_THICK).abs() < EPS && disc.0 == DISC_ALPHA, "disc");
            assert!(near(pillar.2, Vec3::new(2.0 * PILLAR_RADIUS, pillar_height(s), 2.0 * PILLAR_RADIUS)) && (pillar.3 * 2.0 - pillar_height(s)).abs() < EPS && pillar.0 == PILLAR_ALPHA, "pillar of {} m on the ground", pillar_height(s));
            assert!(parts.iter().all(|p| p.1.iter().zip(glow_rgb(s)).all(|(a, b)| (a - b).abs() < EPS)), "the standing face's colour");
        }
    }

    /// GL5 — a save that loads with finds, and every change that adds no find, shows nothing.
    #[test]
    fn gl5_a_loaded_save_and_a_change_with_no_new_find_show_nothing() {
        let owned = [name_at(Standing::Kept, 0), name_at(Standing::Proven, 0)];
        let mut app = app_with(PlaceId::Heartwood, &owned, None);
        for _ in 0..3 { app.update(); }
        assert!(glows(&mut app).is_empty(), "loaded finds do not glow");
        {
            let mut f = app.world_mut().resource_mut::<FoundFinds>();
            f.dry = 5; f.pending = Some("a waiting line".into()); f.equipped = Some(owned[0]);
        }
        app.update();
        app.world_mut().resource_mut::<FoundFinds>().names.pop();
        app.update(); app.update();
        assert!(glows(&mut app).is_empty(), "a miss, a waiting line, an equip and a shorter list show nothing");
        find_lands(&mut app, owned[1]);
        assert_eq!(glows(&mut app).len(), 1, "growth after that still shows");
    }

    /// GL6 — the glow ends on its time, on leaving the Place, and when the predator is up again; a newer find replaces it.
    #[test]
    fn gl6_the_glow_ends_and_one_newer_find_replaces_it() {
        let ends = |app: &mut App| glows(app).is_empty();
        let mut app = app_with(PlaceId::Heartwood, &[], None);
        find_lands(&mut app, name_at(Standing::Kept, 0));
        tick(&mut app, GLOW_SECS - 1.0); assert!(!ends(&mut app), "still up at 19 s");
        tick(&mut app, 1.5); assert!(ends(&mut app), "gone by 20.5 s");
        let mut app = app_with(PlaceId::Heartwood, &[], None);
        find_lands(&mut app, name_at(Standing::Kept, 0));
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Sanctuary; app.update();
        assert!(ends(&mut app), "a different Place");
        let mut app = app_with(PlaceId::Heartwood, &[], None);
        find_lands(&mut app, name_at(Standing::Kept, 0));
        app.world_mut().resource_mut::<CombatState>().predator_taken = 0; app.update();
        assert!(ends(&mut app), "predator up again");
        let mut app = app_with(PlaceId::Heartwood, &[], None);
        find_lands(&mut app, name_at(Standing::Kept, 0));
        find_lands(&mut app, name_at(Standing::Storied, 0));
        assert_eq!(glows(&mut app).iter().map(|g| g.0).collect::<Vec<_>>(), vec![Standing::Storied], "one live glow, the newer");
        let n = app.world_mut().query::<&LootGlowPart>().iter(app.world()).count();
        assert_eq!(n, 2, "the older glow's parts went with it");
    }

    /// GL7 — the drawn alpha is peak × level × pulse; reduced motion holds a Storied glow at rest; the rise tell dims it.
    #[test]
    fn gl7_alpha_follows_level_pulse_reduced_motion_and_the_rise_tell() {
        let mut app = app_with(PlaceId::Heartwood, &[], None);
        find_lands(&mut app, name_at(Standing::Kept, 0));
        tick(&mut app, 1.0);
        assert!(part_alphas(&mut app).iter().all(|(peak, a)| (a - peak).abs() < EPS), "Kept at 1 s: full level, no pulse");
        let storied = name_at(Standing::Storied, 0);
        let mut live = app_with(PlaceId::Heartwood, &[], None);
        find_lands(&mut live, storied); tick(&mut live, PULSE_SECS * 0.5);
        let mut rest_settings = LocalSettingsState::default(); rest_settings.inner.reduced_motion = true;
        let mut rest = app_with(PlaceId::Heartwood, &[], Some(rest_settings));
        find_lands(&mut rest, storied); tick(&mut rest, PULSE_SECS * 0.5);
        assert!(part_alphas(&mut live).iter().all(|(peak, a)| (a - peak * (1.0 - PULSE_DEPTH)).abs() < EPS), "Storied at the dip");
        assert!(part_alphas(&mut rest).iter().all(|(peak, a)| (a - peak).abs() < EPS), "reduced motion: at rest");
        let mut tell = app_with(PlaceId::Heartwood, &[], None);
        find_lands(&mut tell, name_at(Standing::Kept, 0));
        tell.world_mut().resource_mut::<CombatState>().down_secs = PREDATOR_RESPAWN_SECS - PREDATOR_TELL_SECS + PREDATOR_TELL_SECS * 0.5;
        tick(&mut tell, 1.0);
        assert!(part_alphas(&mut tell).iter().all(|(peak, a)| (a - peak * 0.5).abs() < EPS), "half-risen tell halves it");
    }

    /// GL8 — look only: `FoundFinds` and the combat clock are never written, and every preset and Place draws the same glow.
    #[test]
    fn gl8_it_reads_and_never_writes_finds_or_combat() {
        let mut app = app_with(PlaceId::Heartwood, &[], None);
        find_lands(&mut app, name_at(Standing::Proven, 0));
        let (finds, taken, down) = (app.world().resource::<FoundFinds>().clone(), app.world().resource::<CombatState>().predator_taken, app.world().resource::<CombatState>().down_secs);
        for _ in 0..5 { tick(&mut app, 0.7); }
        let after = app.world().resource::<FoundFinds>();
        assert_eq!((after, app.world().resource::<CombatState>().predator_taken, app.world().resource::<CombatState>().down_secs), (&finds, taken, down));
        for preset in [shared::local_settings::GraphicsPreset::Mobile, shared::local_settings::GraphicsPreset::Low, shared::local_settings::GraphicsPreset::Ultra] {
            let mut s = LocalSettingsState::default(); s.inner.graphics_preset = preset;
            let mut a = app_with(PlaceId::Heartwood, &[], Some(s));
            find_lands(&mut a, name_at(Standing::Proven, 0));
            assert_eq!((glows(&mut a).len(), drawn(&mut a).len()), (1, 2), "{preset:?} draws the same glow");
        }
    }

    /// GL10 — the look numbers are pinned (every one a COUNCIL CHOICE; retuning is a one-line edit here and in the const).
    #[test]
    fn gl10_the_look_numbers_are_pinned() {
        assert_eq!((GLOW_SECS, GLOW_FADE_IN, GLOW_FADE_OUT, PULSE_SECS, PULSE_DEPTH), (20.0, 0.4, 2.0, 4.0, 0.2));
        assert_eq!((DISC_RADIUS, DISC_THICK, DISC_ALPHA, PILLAR_RADIUS, PILLAR_ALPHA), (0.9, 0.02, 0.35, 0.1, 0.45));
        assert!(GLOW_SECS <= PREDATOR_RESPAWN_SECS - PREDATOR_TELL_SECS, "the glow ends before the predator's rise tell starts");
    }

    /// GL9 — source pins: no text, light, sound, find write or pickup in the production half, and the plugin is registered once.
    #[test]
    fn gl9_source_pins_look_only_and_registered() {
        let prod = include_str!("loot_glow.rs").split("\n#[cfg(test)]\nmod tests {").next().unwrap();
        for banned in ["Text::new(", "Text2d", "PointLight", "SpotLight", "AudioPlayer", "ResMut<FoundFinds>", "fn trade", "KeyCode", "ButtonInput"] {
            assert!(!prod.contains(banned), "look only: no {banned}");
        }
        assert_eq!(prod.matches("Cylinder::new(").count(), 2, "disc and pillar");
        assert_eq!(include_str!("lib.rs").matches("loot_glow::LootGlowPlugin").count(), 1, "registered once");
        assert_eq!(include_str!("combat_core.rs").matches("loot_glow").count(), 0, "the defeat wire is not touched");
    }

    /// GL11 — the cites in this file's comments are true, found by content and section, not by line number: §1 of the rulings holds
    /// Sherif's own 3:08 PM ET "2b" line and §2 holds the council's Q2 row; the quote the pillar comment used ("pillar height by
    /// standing") is not in the rulings; and no comment here cites a line number of that doc, so an edit above them breaks nothing.
    #[test]
    fn gl11_the_comment_cites_match_the_rulings_doc() {
        let doc = include_str!("../../docs/LOOT_RULINGS.md");
        let section = |start: &str, end: &str| { let s = doc.split_once(start).expect(start).1; s.split_once(end).expect(end).0 };
        let (one, two) = (section("\n## 1. Rulings, verbatim", "\n## 2. "), section("\n## 2. What each answer means", "\n## 3. "));
        assert!(one.lines().any(|l| l.starts_with(r#"- 2026-12-05, 3:08 PM ET: "1b 2b "#)), "§1 holds Sherif's 3:08 PM word");
        assert!(two.lines().any(|l| l.starts_with("| Q2 | b |") && l.contains("standing-height pillar")), "§2 holds the Q2 reading");
        assert!(!doc.contains("pillar height by standing"), "that phrase is not in the rulings");
        let (head, rest) = include_str!("loot_glow.rs").split_once("use bevy::prelude").expect("header");
        let prod = rest.split("#[cfg(test)]").next().expect("prefix");
        assert!(head.contains(r#"Sherif's word is "2b""#) && head.contains("LOOT_RULINGS.md §1") && head.contains("LOOT_RULINGS.md §2"));
        assert!(!head.contains("LOOT_RULINGS.md:") && !prod.contains("LOOT_RULINGS.md:"), "no line-number cite of the rulings doc");
        assert!(!head.contains("Q2 b") && !prod.contains("Q2 b"), "no Q2 b framed as Sherif's words");
        assert!(!prod.contains("pillar height by standing"));
    }
}
