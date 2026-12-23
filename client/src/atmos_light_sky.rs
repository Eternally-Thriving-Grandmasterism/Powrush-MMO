//! ATMOS-LIGHT-SKY-1 — vivid stylized Sanctuary atmosphere, sky and lighting.
//!
//! Scoped to the Sanctuary only. Heartwood (indigo-violet dusk, amber lamp the
//! only warm colour, `docs/ART_BIBLE.md` Heartwood colour), Threshold (pipe-air)
//! and the Depths (wet-stone night) keep their own sky, fog, ambient and sun
//! untouched.
//!
//! 1. Sky: in the Sanctuary the VP-SKY-1 gradient dome is repainted from the
//!    live atmosphere (azure zenith with a royal-purple crown, vivid mid sky,
//!    warm gold horizon band) and follows the player on XZ so it never drifts
//!    out of reach. A luminous sun disc rides the sun direction on Medium and
//!    up (one draw, unlit, fog off, no shadows, NoCollide).
//! 2. Coordinated 3-phase mood: Radiant Day -> Golden Hour -> Twilight Glow,
//!    driven by the existing LivingDay clock (no second clock), smoothly and
//!    cyclically blended. In the Sanctuary it drives the directional sun
//!    (angle, warm key colour, bounded illuminance), a cool azure/violet
//!    GlobalAmbientLight fill so shadows stay rich and readable, and the camera
//!    DistanceFog whose colour is exactly the sky horizon band.
//! 3. Presets: Medium / High / Ultra get the full dome repaint, sun disc and
//!    atmospheric fog. Low / Mobile keep a vivid sky clear colour and the
//!    lightweight sun / ambient tint, without the sun disc or dome rewrite.
//!    Reduced motion (camera punch scale 0) locks the mood to Radiant Day.
//! 4. Leaving the Sanctuary: the first frame outside restores exactly what the
//!    other writers left on the frame the Sanctuary look took over (sun,
//!    ambient, fog, clear colour, dome vertex colours and dome pose), then the
//!    atmosphere writes nothing until the player is back in the Sanctuary. The
//!    sun disc is hidden outside the Sanctuary.
//!
//! Writers: the atmosphere runs last. Update runs after
//! FogWriteSet::ArrivalBeat; PostUpdate runs after shard_climate's
//! lean_fog_toward_place. No FogWriteSet member is added.
//!
//! Contact: info@Rathor.ai | Yoi ⚡

use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::prelude::*;

use shared::local_settings::GraphicsPreset;

use crate::human_presence::SoftPresence;
use crate::living_day::LivingDay;
use crate::living_practice_loop::SoftPlayerRealm;
use crate::local_settings::{LocalFeedbackFeel, LocalSettingsState};
use crate::sky_backdrop::SkyBackdropPart;

/// Sun disc distance from the player (m), inside the 900 m dome.
pub const SUN_DISC_DISTANCE: f32 = 760.0;
/// Sun disc radius (m).
pub const SUN_DISC_RADIUS: f32 = 40.0;
pub const SUN_ILLUMINANCE_MIN: f32 = 7_500.0;
pub const SUN_ILLUMINANCE_MAX: f32 = 13_500.0;
pub const AMBIENT_MIN: f32 = 120.0;
pub const AMBIENT_MAX: f32 = 420.0;
pub const FOG_START_MIN: f32 = 2.0;
pub const FOG_END_MAX: f32 = 900.0;
/// Reduced-motion lock: Radiant Day mood position.
pub const REDUCED_MOTION_MOOD: f32 = 0.0;

/// The three luminous mood phases.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AtmosPhase {
    RadiantDay,
    GoldenHour,
    TwilightGlow,
}

/// The Sanctuary look applies only in the Sanctuary realm (0, or no realm
/// mirror yet). Threshold (1, 4), Heartwood (2) and the Depths (3) are left
/// exactly as their own writers paint them.
pub fn in_sanctuary(realm: Option<u8>) -> bool {
    !matches!(realm, Some(1) | Some(2) | Some(3) | Some(4))
}

/// One palette key (sRGB), plus light and fog numbers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AtmosKey {
    pub zenith: [f32; 3],
    pub mid: [f32; 3],
    pub horizon: [f32; 3],
    pub sun_disc: [f32; 3],
    pub sun_color: [f32; 3],
    pub sun_illuminance: f32,
    pub sun_elevation_deg: f32,
    pub ambient: [f32; 3],
    pub ambient_brightness: f32,
    pub fog_start: f32,
    pub fog_end: f32,
}

/// LivingDay phase -> continuous mood position in 0..3 (cyclic). Radiant Day
/// holds through the day band, Golden Hour centres on dusk, Twilight Glow
/// holds through night, and dawn returns to Radiant Day.
pub fn mood_position(day_phase: f32) -> f32 {
    let p = if day_phase.is_finite() {
        day_phase.rem_euclid(1.0)
    } else {
        0.18
    };
    const K: [(f32, f32); 8] = [
        (0.00, 0.0),
        (0.36, 0.0),
        (0.44, 1.0),
        (0.52, 1.0),
        (0.60, 2.0),
        (0.84, 2.0),
        (0.92, 3.0),
        (1.00, 3.0),
    ];
    for w in K.windows(2) {
        let (a, b) = (w[0], w[1]);
        if p >= a.0 && p <= b.0 {
            let span = b.0 - a.0;
            let t = if span > 0.0 { (p - a.0) / span } else { 0.0 };
            let s = t * t * (3.0 - 2.0 * t);
            return (a.1 + (b.1 - a.1) * s).rem_euclid(3.0);
        }
    }
    0.0
}

pub fn phase_for_mood(m: f32) -> AtmosPhase {
    let x = if m.is_finite() {
        m.rem_euclid(3.0)
    } else {
        0.0
    };
    if !(0.5..2.5).contains(&x) {
        AtmosPhase::RadiantDay
    } else if x < 1.5 {
        AtmosPhase::GoldenHour
    } else {
        AtmosPhase::TwilightGlow
    }
}

/// Sanctuary keys: Radiant Day, Golden Hour, Twilight Glow.
fn sanctuary_keys() -> [AtmosKey; 3] {
    [
        AtmosKey {
            zenith: [0.09, 0.24, 0.78],
            mid: [0.32, 0.50, 0.94],
            horizon: [1.00, 0.72, 0.34],
            sun_disc: [1.00, 0.86, 0.42],
            sun_color: [1.00, 0.92, 0.76],
            sun_illuminance: 13_000.0,
            sun_elevation_deg: 22.0,
            ambient: [0.60, 0.68, 1.00],
            ambient_brightness: 315.0,
            fog_start: 64.0,
            fog_end: 540.0,
        },
        AtmosKey {
            zenith: [0.16, 0.30, 0.78],
            mid: [0.52, 0.56, 0.90],
            horizon: [1.00, 0.74, 0.42],
            sun_disc: [1.00, 0.90, 0.62],
            sun_color: [1.00, 0.80, 0.54],
            sun_illuminance: 11_500.0,
            sun_elevation_deg: 13.0,
            ambient: [0.66, 0.70, 0.98],
            ambient_brightness: 270.0,
            fog_start: 50.0,
            fog_end: 460.0,
        },
        AtmosKey {
            zenith: [0.20, 0.12, 0.50],
            mid: [0.46, 0.34, 0.78],
            horizon: [0.98, 0.60, 0.62],
            sun_disc: [1.00, 0.82, 0.70],
            sun_color: [0.96, 0.76, 0.78],
            sun_illuminance: 8_500.0,
            sun_elevation_deg: 8.0,
            ambient: [0.62, 0.58, 0.98],
            ambient_brightness: 240.0,
            fog_start: 45.0,
            fog_end: 420.0,
        },
    ]
}

fn lerp3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

fn lerpf(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn lerp_key(a: &AtmosKey, b: &AtmosKey, t: f32) -> AtmosKey {
    AtmosKey {
        zenith: lerp3(a.zenith, b.zenith, t),
        mid: lerp3(a.mid, b.mid, t),
        horizon: lerp3(a.horizon, b.horizon, t),
        sun_disc: lerp3(a.sun_disc, b.sun_disc, t),
        sun_color: lerp3(a.sun_color, b.sun_color, t),
        sun_illuminance: lerpf(a.sun_illuminance, b.sun_illuminance, t),
        sun_elevation_deg: lerpf(a.sun_elevation_deg, b.sun_elevation_deg, t),
        ambient: lerp3(a.ambient, b.ambient, t),
        ambient_brightness: lerpf(a.ambient_brightness, b.ambient_brightness, t),
        fog_start: lerpf(a.fog_start, b.fog_start, t),
        fog_end: lerpf(a.fog_end, b.fog_end, t),
    }
}

/// Sanctuary palette at mood position `m` (cyclic, smooth, no hard step).
pub fn atmos_key(m: f32) -> AtmosKey {
    let k = sanctuary_keys();
    let x = if m.is_finite() {
        m.rem_euclid(3.0)
    } else {
        0.0
    };
    let i = (x.floor() as usize).min(2);
    let j = (i + 1) % 3;
    let t = x - i as f32;
    let s = t * t * (3.0 - 2.0 * t);
    let mut out = lerp_key(&k[i], &k[j], s);
    out.sun_illuminance = out
        .sun_illuminance
        .clamp(SUN_ILLUMINANCE_MIN, SUN_ILLUMINANCE_MAX);
    out.ambient_brightness = out.ambient_brightness.clamp(AMBIENT_MIN, AMBIENT_MAX);
    out.fog_start = out.fog_start.clamp(FOG_START_MIN, FOG_END_MAX - 2.0);
    out.fog_end = out.fog_end.clamp(out.fog_start + 2.0, FOG_END_MAX);
    out
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Sky colour (sRGB) at normalised dome height `h` in -1..=1.
pub fn sky_color_at(key: &AtmosKey, h: f32) -> [f32; 3] {
    let h = if h.is_finite() {
        h.clamp(-1.0, 1.0)
    } else {
        0.0
    };
    if h >= 0.0 {
        // Royal-purple crown at the very top of the dome.
        let crown = lerp3(key.zenith, [0.34, 0.18, 0.66], 0.30);
        if h < 0.10 {
            key.horizon
        } else if h < 0.34 {
            lerp3(key.horizon, key.mid, smooth((h - 0.10) / 0.24))
        } else if h < 0.62 {
            lerp3(key.mid, key.zenith, smooth((h - 0.34) / 0.28))
        } else {
            lerp3(key.zenith, crown, smooth((h - 0.62) / 0.38))
        }
    } else {
        // Below the horizon the dome stays the horizon band so fog and sky meet.
        lerp3(key.horizon, key.mid, (-h * 0.12).min(1.0))
    }
}

/// Distance fog colour is exactly the sky horizon band.
pub fn fog_color_for(key: &AtmosKey) -> [f32; 3] {
    sky_color_at(key, 0.0)
}

/// Sun azimuth kept from VP-LIGHT-1 so the yard shadow direction stays familiar.
pub fn sun_azimuth_rad() -> f32 {
    36.0_f32.atan2(14.0)
}

/// Unit vector from the player toward the sun.
pub fn sun_direction(key: &AtmosKey) -> Vec3 {
    let el = key.sun_elevation_deg.to_radians();
    let az = sun_azimuth_rad();
    Vec3::new(el.cos() * az.sin(), el.sin(), el.cos() * az.cos()).normalize_or_zero()
}

/// Directional light pose: sits along the sun direction, aimed at the player.
pub fn sun_transform(key: &AtmosKey, player: Vec3) -> Transform {
    let pos = player + sun_direction(key) * 40.0;
    Transform::from_translation(pos).looking_at(player, Vec3::Y)
}

/// Sun disc pose: far along the sun direction from the player.
pub fn sun_disc_translation(key: &AtmosKey, player: Vec3) -> Vec3 {
    player + sun_direction(key) * SUN_DISC_DISTANCE
}

/// Preset plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AtmosPlan {
    pub repaint_dome: bool,
    pub sun_disc: bool,
    pub atmospheric_fog: bool,
}

pub fn atmos_plan(preset: GraphicsPreset) -> AtmosPlan {
    match preset {
        GraphicsPreset::Mobile | GraphicsPreset::Low => AtmosPlan {
            repaint_dome: false,
            sun_disc: false,
            atmospheric_fog: false,
        },
        GraphicsPreset::Medium | GraphicsPreset::High | GraphicsPreset::Ultra => AtmosPlan {
            repaint_dome: true,
            sun_disc: true,
            atmospheric_fog: true,
        },
    }
}

/// Low / Mobile fog stays lighter: push the range out so the yard stays clear.
pub fn fog_range_for(key: &AtmosKey, plan: AtmosPlan) -> (f32, f32) {
    if plan.atmospheric_fog {
        (key.fog_start, key.fog_end)
    } else {
        (key.fog_start * 1.25, (key.fog_end * 1.35).min(FOG_END_MAX))
    }
}

fn srgb(c: [f32; 3]) -> Color {
    Color::srgb(c[0], c[1], c[2])
}

/// Luminous sun disc mesh.
pub fn sun_disc_mesh() -> Mesh {
    Sphere::new(SUN_DISC_RADIUS).mesh().uv(24, 12)
}

#[derive(Component, Debug, Clone, Copy)]
pub struct AtmosSunDisc;

#[derive(Resource, Debug, Default)]
pub struct AtmosState {
    pub mood: f32,
    pub last_painted: Option<[f32; 9]>,
    /// What the other writers had left when the Sanctuary look took over;
    /// restored once on the first frame outside the Sanctuary.
    saved: Option<SavedLook>,
    /// What the Sanctuary atmosphere wrote on its last frame, so the exit
    /// restore only puts back values nobody else has written since.
    wrote: Option<SavedLook>,
    /// The Sanctuary atmosphere wrote the dome vertex colours.
    dome_painted: bool,
    /// The Sanctuary look was applied on the previous frame.
    in_sanctuary: bool,
}

/// Snapshot of every value the Sanctuary atmosphere overwrites.
#[derive(Debug, Clone)]
struct SavedLook {
    clear: Option<Color>,
    ambient: Option<GlobalAmbientLight>,
    suns: Vec<(Entity, DirectionalLight, Transform)>,
    fogs: Vec<(Entity, DistanceFog)>,
    domes: Vec<(Entity, Transform, Option<bevy::mesh::VertexAttributeValues>)>,
}

type SunRow<'w> = (
    Entity,
    &'w mut DirectionalLight,
    &'w mut Transform,
    Option<&'w Name>,
);

/// The Sanctuary atmosphere owns only the Sanctuary sun (`SanctuarySun`).
/// Any other directional light (a zone's own sun or moon) is never read,
/// written, saved or restored by this module.
fn is_sanctuary_sun(name: Option<&Name>) -> bool {
    name.is_some_and(|n| n.as_str() == "SanctuarySun")
}

fn spawn_sun_disc(
    mut commands: Commands,
    meshes: Option<ResMut<Assets<Mesh>>>,
    materials: Option<ResMut<Assets<StandardMaterial>>>,
) {
    let (Some(mut meshes), Some(mut materials)) = (meshes, materials) else {
        return;
    };
    commands.spawn((
        Mesh3d(meshes.add(sun_disc_mesh())),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.86, 0.45),
            emissive: LinearRgba::new(3.0, 2.2, 0.8, 1.0),
            unlit: true,
            fog_enabled: false,
            ..default()
        })),
        Transform::from_translation(Vec3::new(0.0, 400.0, 0.0)),
        Visibility::Hidden,
        AtmosSunDisc,
        // VP- prefix: entity_policy declares VP- names NoCollide.
        Name::new("VP-ALS-1 sun disc"),
        NotShadowCaster,
        NotShadowReceiver,
    ));
}

fn paint_key(key: &AtmosKey) -> [f32; 9] {
    [
        key.zenith[0],
        key.zenith[1],
        key.zenith[2],
        key.mid[0],
        key.mid[1],
        key.mid[2],
        key.horizon[0],
        key.horizon[1],
        key.horizon[2],
    ]
}

#[derive(bevy::ecs::system::SystemParam)]
struct AtmosInputs<'w> {
    day: Option<Res<'w, LivingDay>>,
    realm: Option<Res<'w, SoftPlayerRealm>>,
    presence: Option<Res<'w, SoftPresence>>,
    settings: Option<Res<'w, LocalSettingsState>>,
    feel: Option<Res<'w, LocalFeedbackFeel>>,
    state: ResMut<'w, AtmosState>,
    clear: Option<ResMut<'w, ClearColor>>,
    ambient: Option<ResMut<'w, GlobalAmbientLight>>,
    meshes: Option<ResMut<'w, Assets<Mesh>>>,
    materials: Option<ResMut<'w, Assets<StandardMaterial>>>,
}

type DiscRow<'w> = (
    &'w mut Transform,
    &'w mut Visibility,
    &'w MeshMaterial3d<StandardMaterial>,
);
type DiscFilter = (With<AtmosSunDisc>, Without<DirectionalLight>);
type DomeRow<'w> = (Entity, &'w SkyBackdropPart, &'w Mesh3d, &'w mut Transform);
type DomeFilter = (Without<AtmosSunDisc>, Without<DirectionalLight>);

fn hide_discs(discs: &mut Query<DiscRow, DiscFilter>) {
    for (_, mut vis, _) in discs.iter_mut() {
        if *vis != Visibility::Hidden {
            *vis = Visibility::Hidden;
        }
    }
}

fn same_fog(a: &DistanceFog, b: &DistanceFog) -> bool {
    a.color == b.color
        && format!("{:?}", a.falloff) == format!("{:?}", b.falloff)
        && a.directional_light_exponent == b.directional_light_exponent
        && a.directional_light_color == b.directional_light_color
}

/// Put back the look saved when the Sanctuary atmosphere took over. A value
/// is restored only while it still equals what the atmosphere last wrote; a
/// value another writer (or the zone itself) set since then stays as it is.
fn restore_saved_look(
    saved: SavedLook,
    wrote: Option<SavedLook>,
    dome_painted: bool,
    inputs: &mut AtmosInputs,
    fogs: &mut Query<(Entity, &mut DistanceFog)>,
    suns: &mut Query<SunRow, Without<AtmosSunDisc>>,
    domes: &mut Query<DomeRow, DomeFilter>,
) {
    if let (Some(clear), Some(want), Some(last)) = (
        inputs.clear.as_mut(),
        saved.clear,
        wrote.as_ref().and_then(|w| w.clear),
    ) {
        if clear.0 == last && clear.0 != want {
            clear.0 = want;
        }
    }
    if let (Some(ambient), Some(want), Some(last)) = (
        inputs.ambient.as_mut(),
        saved.ambient,
        wrote.as_ref().and_then(|w| w.ambient.clone()),
    ) {
        if ambient.color == last.color && ambient.color != want.color {
            ambient.color = want.color;
        }
        if ambient.brightness == last.brightness && ambient.brightness != want.brightness {
            ambient.brightness = want.brightness;
        }
    }
    for (entity, want_light, want_tf) in saved.suns {
        let Some((_, last_light, last_tf)) = wrote
            .as_ref()
            .and_then(|w| w.suns.iter().find(|(e, _, _)| *e == entity))
        else {
            continue;
        };
        if let Ok((_, mut light, mut tf, name)) = suns.get_mut(entity) {
            if !is_sanctuary_sun(name) {
                continue;
            }
            if light.color == last_light.color && light.color != want_light.color {
                light.color = want_light.color;
            }
            if light.illuminance == last_light.illuminance
                && light.illuminance != want_light.illuminance
            {
                light.illuminance = want_light.illuminance;
            }
            if *tf == *last_tf && *tf != want_tf {
                *tf = want_tf;
            }
        }
    }
    for (entity, want) in saved.fogs {
        let Some((_, last)) = wrote
            .as_ref()
            .and_then(|w| w.fogs.iter().find(|(e, _)| *e == entity))
        else {
            continue;
        };
        if let Ok((_, mut fog)) = fogs.get_mut(entity) {
            if same_fog(&fog, last) && !same_fog(&fog, &want) {
                *fog = want;
            }
        }
    }
    for (entity, want_tf, want_cols) in saved.domes {
        let last_tf = wrote
            .as_ref()
            .and_then(|w| w.domes.iter().find(|(e, _, _)| *e == entity))
            .map(|(_, t, _)| *t);
        if let Ok((_, part, mesh, mut tf)) = domes.get_mut(entity) {
            if *part != SkyBackdropPart::Dome {
                continue;
            }
            if last_tf == Some(*tf) && *tf != want_tf {
                *tf = want_tf;
            }
            if dome_painted {
                if let (Some(want_cols), Some(meshes)) = (want_cols, inputs.meshes.as_mut()) {
                    if let Some(mut m) = meshes.get_mut(&mesh.0) {
                        if m.attribute(Mesh::ATTRIBUTE_COLOR) != Some(&want_cols) {
                            m.insert_attribute(Mesh::ATTRIBUTE_COLOR, want_cols);
                        }
                    }
                }
            }
        }
    }
}

/// Last-schedule atmosphere pass: runs after every Update fog/ambient writer
/// and after PostUpdate `lean_fog_toward_place`. Writes only in the Sanctuary.
fn apply_atmosphere(
    mut inputs: AtmosInputs,
    mut fogs: Query<(Entity, &mut DistanceFog)>,
    mut suns: Query<SunRow, Without<AtmosSunDisc>>,
    mut discs: Query<DiscRow, DiscFilter>,
    mut domes: Query<DomeRow, DomeFilter>,
) {
    let realm = inputs.realm.as_ref().and_then(|r| r.current);
    if !in_sanctuary(realm) {
        // Outside the Sanctuary: hide the sun disc, restore the saved look once
        // on the way out, and otherwise write nothing.
        hide_discs(&mut discs);
        if inputs.state.in_sanctuary {
            inputs.state.in_sanctuary = false;
            inputs.state.last_painted = None;
            let wrote = inputs.state.wrote.take();
            let dome_painted = inputs.state.dome_painted;
            inputs.state.dome_painted = false;
            if let Some(saved) = inputs.state.saved.take() {
                restore_saved_look(
                    saved,
                    wrote,
                    dome_painted,
                    &mut inputs,
                    &mut fogs,
                    &mut suns,
                    &mut domes,
                );
            }
        }
        return;
    }

    let preset = inputs
        .settings
        .as_ref()
        .map(|s| s.inner.graphics_preset)
        .unwrap_or(GraphicsPreset::Medium);
    let plan = atmos_plan(preset);
    let reduced = inputs
        .feel
        .as_ref()
        .is_some_and(|f| f.camera_punch_scale == 0.0);
    let phase = inputs.day.as_ref().map(|d| d.phase).unwrap_or(0.18);
    let mood = if reduced {
        REDUCED_MOTION_MOOD
    } else {
        mood_position(phase)
    };
    inputs.state.mood = mood;
    let key = atmos_key(mood);
    let player = inputs
        .presence
        .as_ref()
        .map(|p| p.position)
        .unwrap_or(Vec3::ZERO);

    if !inputs.state.in_sanctuary {
        // Entering the Sanctuary: remember what the other writers left.
        let meshes = inputs.meshes.as_deref();
        let saved = SavedLook {
            clear: inputs.clear.as_ref().map(|c| c.0),
            ambient: inputs.ambient.as_ref().map(|a| (**a).clone()),
            suns: suns
                .iter()
                .filter(|(_, _, _, name)| is_sanctuary_sun(*name))
                .map(|(e, l, t, _)| (e, *l, *t))
                .collect(),
            fogs: fogs.iter().map(|(e, f)| (e, f.clone())).collect(),
            domes: domes
                .iter()
                .filter(|(_, part, _, _)| **part == SkyBackdropPart::Dome)
                .map(|(e, _, mesh, tf)| {
                    let cols = meshes
                        .and_then(|m| m.get(&mesh.0))
                        .and_then(|m| m.attribute(Mesh::ATTRIBUTE_COLOR))
                        .cloned();
                    (e, *tf, cols)
                })
                .collect(),
        };
        inputs.state.saved = Some(saved);
        inputs.state.in_sanctuary = true;
        inputs.state.last_painted = None;
    }

    // Clear colour: vivid sky. Low / Mobile use the mid sky; others the zenith.
    if let Some(clear) = inputs.clear.as_mut() {
        let c = if plan.repaint_dome {
            key.zenith
        } else {
            key.mid
        };
        if preset == GraphicsPreset::Mobile {
            // Mobile keeps its flat desaturated sky contract (VISUAL_TARGET).
        } else {
            clear.0 = srgb(c);
        }
    }

    if let Some(ambient) = inputs.ambient.as_mut() {
        ambient.color = srgb(key.ambient);
        ambient.brightness = key.ambient_brightness;
    }

    for (_, mut light, mut tf, name) in &mut suns {
        if !is_sanctuary_sun(name) {
            continue;
        }
        light.color = srgb(key.sun_color);
        light.illuminance = key.sun_illuminance;
        *tf = sun_transform(&key, Vec3::new(player.x, 0.0, player.z));
    }

    let (fog_start, fog_end) = fog_range_for(&key, plan);
    let fog_rgb = fog_color_for(&key);
    for (_, mut fog) in &mut fogs {
        fog.color = srgb(fog_rgb);
        fog.falloff = FogFalloff::Linear {
            start: fog_start,
            end: fog_end,
        };
    }

    // Sun disc: Medium and up in the Sanctuary.
    let disc_on = plan.sun_disc;
    for (mut tf, mut vis, mat) in &mut discs {
        let want = if disc_on {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *vis != want {
            *vis = want;
        }
        if disc_on {
            tf.translation = sun_disc_translation(&key, player);
            if let Some(materials) = inputs.materials.as_mut() {
                if let Some(mut m) = materials.get_mut(&mat.0) {
                    let want_color = srgb(key.sun_disc);
                    if m.base_color != want_color {
                        m.base_color = want_color;
                    }
                }
            }
        }
    }

    // Dome: follow player XZ, repaint gradient when the palette changed.
    let stamp = paint_key(&key);
    let repaint = plan.repaint_dome && inputs.state.last_painted != Some(stamp);
    for (_, part, mesh, mut tf) in &mut domes {
        if *part != SkyBackdropPart::Dome {
            continue;
        }
        let want = Vec3::new(player.x, tf.translation.y, player.z);
        if tf.translation != want {
            tf.translation = want;
        }
        if repaint {
            if let Some(meshes) = inputs.meshes.as_mut() {
                if let Some(mut m) = meshes.get_mut(&mesh.0) {
                    let heights: Option<Vec<f32>> = m
                        .attribute(Mesh::ATTRIBUTE_POSITION)
                        .and_then(|a| a.as_float3())
                        .map(|ps| {
                            ps.iter()
                                .map(|p| p[1] / crate::sky_backdrop::DOME_RADIUS)
                                .collect()
                        });
                    if let Some(heights) = heights {
                        let cols: Vec<[f32; 4]> = heights
                            .iter()
                            .map(|h| {
                                let c = sky_color_at(&key, *h);
                                let f = |v: f32| v.clamp(0.0, 1.0).powf(2.2);
                                [f(c[0]), f(c[1]), f(c[2]), 1.0]
                            })
                            .collect();
                        m.insert_attribute(Mesh::ATTRIBUTE_COLOR, cols);
                    }
                }
            }
        }
    }
    if repaint {
        inputs.state.last_painted = Some(stamp);
        inputs.state.dome_painted = true;
    }

    // Remember exactly what this frame wrote, for the exit restore.
    let meshes = inputs.meshes.as_deref();
    inputs.state.wrote = Some(SavedLook {
        clear: inputs.clear.as_ref().map(|c| c.0),
        ambient: inputs.ambient.as_ref().map(|a| (**a).clone()),
        suns: suns
            .iter()
            .filter(|(_, _, _, name)| is_sanctuary_sun(*name))
            .map(|(e, l, t, _)| (e, *l, *t))
            .collect(),
        fogs: fogs.iter().map(|(e, f)| (e, f.clone())).collect(),
        domes: domes
            .iter()
            .filter(|(_, part, _, _)| **part == SkyBackdropPart::Dome)
            .map(|(e, _, mesh, tf)| {
                let cols = meshes
                    .and_then(|m| m.get(&mesh.0))
                    .and_then(|m| m.attribute(Mesh::ATTRIBUTE_COLOR))
                    .cloned();
                (e, *tf, cols)
            })
            .collect(),
    });
}

pub struct AtmosLightSkyPlugin;

impl Plugin for AtmosLightSkyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AtmosState>()
            .add_systems(Startup, spawn_sun_disc)
            .add_systems(Last, apply_atmosphere);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lum(c: [f32; 3]) -> f32 {
        0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
    }

    fn sat(c: [f32; 3]) -> f32 {
        let mx = c[0].max(c[1]).max(c[2]);
        let mn = c[0].min(c[1]).min(c[2]);
        if mx <= 0.0 {
            0.0
        } else {
            (mx - mn) / mx
        }
    }

    /// Muddy brown/grey: low saturation, or a dull brown (red >= green >= blue, dim).
    fn muddy(c: [f32; 3]) -> bool {
        sat(c) < 0.18 || (c[0] >= c[1] && c[1] >= c[2] && lum(c) < 0.55 && sat(c) < 0.45)
    }

    fn dist(a: [f32; 3], b: [f32; 3]) -> f32 {
        ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
    }

    #[test]
    fn als1_palette_curves_are_vivid_smooth_bounded_and_fog_matches_horizon() {
        assert!(muddy([0.45, 0.40, 0.32]), "detector catches muddy brown");
        assert!(muddy([0.5, 0.5, 0.5]), "detector catches grey");
        let mut prev: Option<AtmosKey> = None;
        let mut phases = [false; 3];
        let steps = 1200;
        for i in 0..=steps {
            let day = i as f32 / steps as f32;
            let m = mood_position(day);
            assert!((0.0..3.0).contains(&m), "mood {m}");
            match phase_for_mood(m) {
                AtmosPhase::RadiantDay => phases[0] = true,
                AtmosPhase::GoldenHour => phases[1] = true,
                AtmosPhase::TwilightGlow => phases[2] = true,
            }
            let k = atmos_key(m);
            for c in [k.zenith, k.mid, k.horizon, k.ambient, k.sun_disc] {
                assert!(!muddy(c), "day {day}: muddy colour {c:?} key {k:?}");
                for v in c {
                    assert!((0.0..=1.0).contains(&v));
                }
            }
            assert!((SUN_ILLUMINANCE_MIN..=SUN_ILLUMINANCE_MAX).contains(&k.sun_illuminance));
            assert!((AMBIENT_MIN..=AMBIENT_MAX).contains(&k.ambient_brightness));
            for plan in [
                atmos_plan(GraphicsPreset::Low),
                atmos_plan(GraphicsPreset::High),
            ] {
                let (s, e) = fog_range_for(&k, plan);
                assert!(
                    s >= FOG_START_MIN && e <= FOG_END_MAX && e >= s + 2.0,
                    "fog {s}..{e}"
                );
            }
            assert_eq!(
                fog_color_for(&k),
                sky_color_at(&k, 0.0),
                "fog == sky horizon band"
            );
            assert_eq!(fog_color_for(&k), k.horizon);
            // Ambient fill is cool (blue leads red) so shadows stay rich, never muddy.
            assert!(k.ambient[2] > k.ambient[0], "ambient cool");
            // Twilight Glow stays luminous, never black.
            assert!(lum(k.zenith) > 0.12 && lum(k.horizon) > 0.3, "luminous {m}");
            // Sky gradient is continuous in height.
            let mut last = sky_color_at(&k, -1.0);
            for j in 1..=200 {
                let c = sky_color_at(&k, -1.0 + 2.0 * j as f32 / 200.0);
                assert!(dist(c, last) < 0.07, "sky step {}", dist(c, last));
                last = c;
            }
            if let Some(p) = prev {
                // Smooth: small day steps give small palette steps (no strobing).
                assert!(dist(p.horizon, k.horizon) < 0.02, "horizon jump");
                assert!(dist(p.zenith, k.zenith) < 0.02, "zenith jump");
                assert!((p.sun_illuminance - k.sun_illuminance).abs() < 120.0);
                assert!((p.sun_elevation_deg - k.sun_elevation_deg).abs() < 1.0);
                assert!((p.fog_end - k.fog_end).abs() < 5.0);
            }
            prev = Some(k);
        }
        assert_eq!(phases, [true; 3], "visits all three phases");
        // Cyclic continuity across the day wrap.
        let a = atmos_key(mood_position(0.0));
        let b = atmos_key(mood_position(0.9999));
        assert!(dist(a.horizon, b.horizon) < 0.01, "wrap");
        // LivingDay bands map as designed: day -> Radiant, dusk -> Golden, night -> Twilight.
        assert_eq!(phase_for_mood(mood_position(0.18)), AtmosPhase::RadiantDay);
        assert_eq!(phase_for_mood(mood_position(0.47)), AtmosPhase::GoldenHour);
        assert_eq!(
            phase_for_mood(mood_position(0.70)),
            AtmosPhase::TwilightGlow
        );
        assert_eq!(phase_for_mood(mood_position(0.99)), AtmosPhase::RadiantDay);
        // mood_position is monotone non-decreasing through the day (until wrap).
        let mut last = 0.0;
        for i in 0..920 {
            let m = mood_position(i as f32 / 1000.0);
            assert!(m + 1e-5 >= last, "monotone at {i}");
            last = m;
        }
    }

    #[test]
    fn als1_sanctuary_moods_gold_azure_and_scope_is_sanctuary_only() {
        // Scope: Sanctuary (0 or no realm mirror) only.
        assert!(in_sanctuary(None));
        assert!(in_sanctuary(Some(0)));
        for outside in [1, 2, 3, 4] {
            assert!(!in_sanctuary(Some(outside)), "realm {outside} is outside");
        }
        for m in [0.0, 0.5, 1.0, 1.5] {
            let s = atmos_key(m);
            // Sanctuary radiant/golden: bright golden horizon over azure zenith.
            assert!(
                s.horizon[0] > s.horizon[2] && s.horizon[1] > s.horizon[2],
                "sanctuary gold horizon {m}"
            );
            assert!(
                s.zenith[2] > s.zenith[0] + 0.4,
                "sanctuary azure zenith {m}"
            );
        }
        // Golden Hour warms the key light versus Radiant Day.
        let day = atmos_key(0.0);
        let gold = atmos_key(1.0);
        assert!(gold.sun_color[2] < day.sun_color[2], "golden hour warmer");
        assert!(gold.sun_elevation_deg < day.sun_elevation_deg, "sun lowers");
        // Twilight brings royal purple into the Sanctuary zenith.
        let t = atmos_key(2.0);
        assert!(
            t.zenith[0] > t.zenith[1] && t.zenith[2] > t.zenith[1],
            "twilight royal purple"
        );
        assert!(lum(t.horizon) > 0.4, "twilight horizon luminous");
    }

    #[test]
    fn als1_preset_plan_and_sun_direction_track_player() {
        for p in [GraphicsPreset::Mobile, GraphicsPreset::Low] {
            let plan = atmos_plan(p);
            assert!(
                !plan.sun_disc && !plan.repaint_dome && !plan.atmospheric_fog,
                "{p:?}"
            );
        }
        for p in [
            GraphicsPreset::Medium,
            GraphicsPreset::High,
            GraphicsPreset::Ultra,
        ] {
            let plan = atmos_plan(p);
            assert!(
                plan.sun_disc && plan.repaint_dome && plan.atmospheric_fog,
                "{p:?}"
            );
        }
        let low = atmos_plan(GraphicsPreset::Low);
        let k = atmos_key(0.0);
        let (ls, le) = fog_range_for(&k, low);
        assert!(ls > k.fog_start && le > k.fog_end, "low fog lighter");
        let mut last_y = 1.0;
        for m in [0.0, 1.0, 2.0] {
            let k = atmos_key(m);
            let dir = sun_direction(&k);
            assert!((dir.length() - 1.0).abs() < 1e-4);
            assert!(
                dir.y > 0.0 && dir.y < last_y,
                "sun lowers from day to twilight"
            );
            last_y = dir.y;
            let player = Vec3::new(120.0, 3.0, -45.0);
            let disc = sun_disc_translation(&k, player);
            assert!((disc - player).length() - SUN_DISC_DISTANCE < 1e-2);
            assert!(disc.y > player.y);
            let tf = sun_transform(&k, player);
            let fwd = tf.forward();
            assert!(
                (fwd.as_vec3() + dir).length() < 1e-3,
                "light shines away from the sun"
            );
        }
        assert!(sun_disc_mesh().count_vertices() > 12);
    }

    fn app_with(preset: Option<GraphicsPreset>, realm: Option<u8>) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .insert_resource(ClearColor(Color::BLACK))
            .insert_resource(GlobalAmbientLight::default())
            .insert_resource(LivingDay::default())
            .insert_resource(SoftPresence {
                position: Vec3::ZERO,
                ..default()
            })
            .add_plugins(AtmosLightSkyPlugin);
        app.insert_resource(SoftPlayerRealm { current: realm });
        if let Some(p) = preset {
            let mut inner = shared::local_settings::LocalSettings::default();
            inner.graphics_preset = p;
            app.insert_resource(LocalSettingsState {
                inner,
                dirty: false,
            });
        }
        let dome = crate::sky_backdrop::gradient_dome(crate::sky_backdrop::DOME_RADIUS);
        let mesh = app.world_mut().resource_mut::<Assets<Mesh>>().add(dome);
        app.world_mut().spawn((
            Mesh3d(mesh),
            Transform::IDENTITY,
            SkyBackdropPart::Dome,
            Name::new("VP-SKY-1 backdrop"),
        ));
        app.world_mut().spawn((
            crate::climate_plane::SANCTUARY_SUN.bundle(),
            Name::new("SanctuarySun"),
        ));
        app.world_mut().spawn((
            Camera3d::default(),
            DistanceFog::default(),
            Transform::IDENTITY,
        ));
        app
    }

    fn fog_of(app: &mut App) -> DistanceFog {
        app.world_mut()
            .query::<&DistanceFog>()
            .single(app.world())
            .unwrap()
            .clone()
    }

    fn sun_of(app: &mut App) -> (DirectionalLight, Transform) {
        let world = app.world_mut();
        let mut q = world.query::<(&DirectionalLight, &Transform)>();
        let rows: Vec<_> = q.iter(world).map(|(l, t)| (l.clone(), *t)).collect();
        assert_eq!(rows.len(), 1);
        rows[0]
    }

    fn disc_vis(app: &mut App) -> Visibility {
        let world = app.world_mut();
        let mut q = world.query::<(&AtmosSunDisc, &Visibility)>();
        *q.single(world).unwrap().1
    }

    fn dome_handle(app: &mut App) -> Handle<Mesh> {
        let world = app.world_mut();
        let mut q = world.query::<(&SkyBackdropPart, &Mesh3d)>();
        q.iter(world)
            .find(|(p, _)| **p == SkyBackdropPart::Dome)
            .unwrap()
            .1
             .0
            .clone()
    }

    fn dome_cols(app: &mut App) -> Vec<[f32; 4]> {
        let h = dome_handle(app);
        let mesh = app.world().resource::<Assets<Mesh>>().get(&h).unwrap();
        match mesh.attribute(Mesh::ATTRIBUTE_COLOR).unwrap() {
            bevy::mesh::VertexAttributeValues::Float32x4(v) => v.clone(),
            _ => panic!("float4 colours"),
        }
    }

    fn dome_tf(app: &mut App) -> Transform {
        let world = app.world_mut();
        let mut q = world.query::<(&SkyBackdropPart, &Transform)>();
        *q.iter(world)
            .find(|(p, _)| **p == SkyBackdropPart::Dome)
            .unwrap()
            .1
    }

    /// Every value the atmosphere can touch, compared byte-for-byte.
    #[derive(Debug, Clone, PartialEq)]
    struct Look {
        clear: [u8; 16],
        ambient_color: [u8; 16],
        ambient_brightness: u32,
        sun_color: [u8; 16],
        sun_illuminance: u32,
        sun_tf: [u32; 10],
        fog_color: [u8; 16],
        fog_falloff: String,
        fog_dir: ([u8; 16], u32),
        dome_cols: Vec<[u32; 4]>,
        dome_tf: [u32; 10],
    }

    fn cb(c: Color) -> [u8; 16] {
        let c = c.to_srgba();
        let mut out = [0u8; 16];
        for (i, v) in [c.red, c.green, c.blue, c.alpha].iter().enumerate() {
            out[i * 4..i * 4 + 4].copy_from_slice(&v.to_bits().to_le_bytes());
        }
        out
    }

    fn tb(t: &Transform) -> [u32; 10] {
        let (tr, r, s) = (t.translation, t.rotation, t.scale);
        [
            tr.x.to_bits(),
            tr.y.to_bits(),
            tr.z.to_bits(),
            r.x.to_bits(),
            r.y.to_bits(),
            r.z.to_bits(),
            r.w.to_bits(),
            s.x.to_bits(),
            s.y.to_bits(),
            s.z.to_bits(),
        ]
    }

    fn look(app: &mut App) -> Look {
        let clear = app.world().resource::<ClearColor>().0;
        let amb = app.world().resource::<GlobalAmbientLight>().clone();
        let (sun, st) = sun_of(app);
        let fog = fog_of(app);
        let cols = dome_cols(app);
        let dt = dome_tf(app);
        Look {
            clear: cb(clear),
            ambient_color: cb(amb.color),
            ambient_brightness: amb.brightness.to_bits(),
            sun_color: cb(sun.color),
            sun_illuminance: sun.illuminance.to_bits(),
            sun_tf: tb(&st),
            fog_color: cb(fog.color),
            fog_falloff: format!("{:?}", fog.falloff),
            fog_dir: (
                cb(fog.directional_light_color),
                fog.directional_light_exponent.to_bits(),
            ),
            dome_cols: bits(cols),
            dome_tf: tb(&dt),
        }
    }

    fn bits(cols: Vec<[f32; 4]>) -> Vec<[u32; 4]> {
        cols.iter()
            .map(|c| {
                [
                    c[0].to_bits(),
                    c[1].to_bits(),
                    c[2].to_bits(),
                    c[3].to_bits(),
                ]
            })
            .collect()
    }

    fn set_realm(app: &mut App, realm: Option<u8>) {
        app.world_mut().resource_mut::<SoftPlayerRealm>().current = realm;
    }

    #[test]
    fn als1_app_updates_sun_ambient_fog_and_tracks_player_xz() {
        let mut app = app_with(Some(GraphicsPreset::Medium), Some(0));
        app.update();
        app.update();
        let mood = app.world().resource::<AtmosState>().mood;
        assert_eq!(phase_for_mood(mood), AtmosPhase::RadiantDay);
        let key = atmos_key(mood);
        let (sun, _) = sun_of(&mut app);
        assert_eq!(sun.color, srgb(key.sun_color));
        assert!((sun.illuminance - key.sun_illuminance).abs() < 1e-2);
        let amb = app.world().resource::<GlobalAmbientLight>();
        assert_eq!(amb.color, srgb(key.ambient));
        assert!((amb.brightness - key.ambient_brightness).abs() < 1e-2);
        let fog = fog_of(&mut app);
        assert_eq!(fog.color, srgb(fog_color_for(&key)));
        match fog.falloff {
            FogFalloff::Linear { start, end } => {
                assert!((start - key.fog_start).abs() < 1e-3 && (end - key.fog_end).abs() < 1e-3);
            }
            other => panic!("linear fog, got {other:?}"),
        }
        // Disc spawned once, visible on Medium in the Sanctuary, on the sun direction.
        assert_ne!(disc_vis(&mut app), Visibility::Hidden);
        let disc = {
            let world = app.world_mut();
            let mut q = world.query::<(&AtmosSunDisc, &Transform)>();
            let rows: Vec<_> = q.iter(world).map(|(_, t)| t.translation).collect();
            assert_eq!(rows.len(), 1);
            rows[0]
        };
        assert!((disc - sun_disc_translation(&key, Vec3::ZERO)).length() < 1e-2);

        // Move the player: dome and disc follow XZ.
        let moved = Vec3::new(80.0, 1.0, -30.0);
        app.world_mut().resource_mut::<SoftPresence>().position = moved;
        app.update();
        let dome = dome_tf(&mut app).translation;
        assert!(
            (dome.x - moved.x).abs() < 1e-4 && (dome.z - moved.z).abs() < 1e-4,
            "dome follows {dome:?}"
        );
        let d = {
            let world = app.world_mut();
            let mut q = world.query::<(&AtmosSunDisc, &Transform)>();
            q.single(world).unwrap().1.translation
        };
        assert!(
            (d - sun_disc_translation(&key, moved)).length() < 1e-2,
            "disc follows"
        );
        let (_, st) = sun_of(&mut app);
        assert!(
            (st.translation - sun_transform(&key, Vec3::new(moved.x, 0.0, moved.z)).translation)
                .length()
                < 1e-2
        );

        // Dome repainted: horizon vertices carry the horizon band colour.
        let h = dome_handle(&mut app);
        let mesh = app.world().resource::<Assets<Mesh>>().get(&h).unwrap();
        let pos = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .unwrap()
            .as_float3()
            .unwrap()
            .to_vec();
        let cols = dome_cols(&mut app);
        let (i, _) = pos
            .iter()
            .enumerate()
            .min_by(|a, b| a.1[1].abs().partial_cmp(&b.1[1].abs()).unwrap())
            .unwrap();
        let want = sky_color_at(&key, pos[i][1] / crate::sky_backdrop::DOME_RADIUS);
        let f = |v: f32| v.powf(2.2);
        for c in 0..3 {
            assert!(
                (cols[i][c] - f(want[c])).abs() < 1e-3,
                "dome repainted at horizon"
            );
        }
    }

    #[test]
    fn als1_app_low_preset_hides_disc_and_reduced_motion_locks_mood() {
        let mut app = app_with(Some(GraphicsPreset::Low), Some(0));
        let original_cols = dome_cols(&mut app);
        app.update();
        assert_eq!(disc_vis(&mut app), Visibility::Hidden, "Low: no sun disc");
        let key = atmos_key(app.world().resource::<AtmosState>().mood);
        assert_eq!(
            app.world().resource::<ClearColor>().0,
            srgb(key.mid),
            "Low vivid sky clear"
        );
        assert_eq!(dome_cols(&mut app), original_cols, "Low keeps VP-SKY dome");

        // Twilight phase, then reduced motion locks to Radiant Day.
        app.world_mut().resource_mut::<LivingDay>().phase = 0.70;
        app.update();
        assert_eq!(
            phase_for_mood(app.world().resource::<AtmosState>().mood),
            AtmosPhase::TwilightGlow
        );
        let mut feel = LocalFeedbackFeel::default();
        feel.camera_punch_scale = 0.0;
        app.insert_resource(feel);
        app.update();
        assert_eq!(
            app.world().resource::<AtmosState>().mood,
            REDUCED_MOTION_MOOD
        );

        // Depths realm from boot: nothing is written, disc stays hidden.
        let mut d = app_with(Some(GraphicsPreset::High), Some(3));
        let before = look(&mut d);
        d.update();
        d.update();
        assert_eq!(disc_vis(&mut d), Visibility::Hidden);
        assert_eq!(look(&mut d), before, "Depths boot look untouched");
    }

    /// Stand-in for a zone's own writers (climate look, weather bed, LivingDay):
    /// paints a distinct look for the realm the player is in.
    fn zone_writer(
        realm: Res<SoftPlayerRealm>,
        mut clear: ResMut<ClearColor>,
        mut ambient: ResMut<GlobalAmbientLight>,
        mut fogs: Query<&mut DistanceFog>,
        mut suns: Query<&mut DirectionalLight>,
    ) {
        let Some(id) = realm.current else {
            return;
        };
        if in_sanctuary(Some(id)) {
            return;
        }
        let k = id as f32;
        clear.0 = Color::srgb(0.11 * k, 0.07 * k, 0.20 + 0.05 * k);
        ambient.color = Color::srgb(0.30, 0.10 * k, 0.50);
        ambient.brightness = 90.0 + 7.0 * k;
        for mut fog in &mut fogs {
            fog.color = Color::srgb(0.20, 0.09 * k, 0.45);
            fog.falloff = FogFalloff::Linear {
                start: 3.0 * k,
                end: 14.0 * k,
            };
        }
        for mut sun in &mut suns {
            sun.illuminance = 4_000.0 + 100.0 * k;
        }
    }

    fn assert_sanctuary_applied(app: &mut App, label: &str) {
        let mood = app.world().resource::<AtmosState>().mood;
        let key = atmos_key(mood);
        let (sun, _) = sun_of(app);
        assert_eq!(sun.color, srgb(key.sun_color), "{label}: sanctuary sun");
        assert_eq!(
            app.world().resource::<GlobalAmbientLight>().color,
            srgb(key.ambient),
            "{label}: sanctuary ambient"
        );
        assert_eq!(
            fog_of(app).color,
            srgb(fog_color_for(&key)),
            "{label}: sanctuary fog"
        );
        assert_ne!(disc_vis(app), Visibility::Hidden, "{label}: disc shown");
    }

    #[test]
    fn als1_app_outside_sanctuary_keeps_zone_look_and_restores_dome() {
        let mut app = app_with(Some(GraphicsPreset::High), Some(0));
        app.add_systems(Update, zone_writer);
        let boot = look(&mut app);
        app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(60.0, 0.0, 25.0);
        app.update();
        app.update();
        assert_sanctuary_applied(&mut app, "Sanctuary");
        let painted = look(&mut app);
        assert_ne!(
            painted.dome_cols, boot.dome_cols,
            "dome repainted in Sanctuary"
        );
        assert_ne!(
            painted.dome_tf, boot.dome_tf,
            "dome follows player in Sanctuary"
        );

        // Sanctuary -> Heartwood (2) -> Threshold (1, 4) -> Depths (3) -> Sanctuary.
        for outside in [Some(2), Some(1), Some(4), Some(3)] {
            set_realm(&mut app, outside);
            app.update();
            let label = format!("realm {outside:?}");
            assert_eq!(
                disc_vis(&mut app),
                Visibility::Hidden,
                "{label}: disc hidden"
            );
            let after = look(&mut app);
            // The zone writer's own values survive the atmosphere untouched.
            let k = outside.unwrap() as f32;
            assert_eq!(
                app.world().resource::<ClearColor>().0,
                Color::srgb(0.11 * k, 0.07 * k, 0.20 + 0.05 * k),
                "{label}: clear colour is the zone's"
            );
            assert_eq!(
                app.world().resource::<GlobalAmbientLight>().brightness,
                90.0 + 7.0 * k,
                "{label}: ambient is the zone's"
            );
            match fog_of(&mut app).falloff {
                FogFalloff::Linear { start, end } => {
                    assert_eq!((start, end), (3.0 * k, 14.0 * k), "{label}: zone fog range");
                }
                other => panic!("linear fog, got {other:?}"),
            }
            assert_eq!(
                sun_of(&mut app).0.illuminance,
                4_000.0 + 100.0 * k,
                "{label}: zone sun"
            );
            // Original VP-SKY dome colours and pose are restored on leaving.
            assert_eq!(
                after.dome_cols, boot.dome_cols,
                "{label}: dome colours restored"
            );
            assert_eq!(after.dome_tf, boot.dome_tf, "{label}: dome pose restored");

            // Later frames outside: nothing the zone set is overwritten.
            app.update();
            app.update();
            assert_eq!(look(&mut app), after, "{label}: stable outside Sanctuary");
            assert_eq!(disc_vis(&mut app), Visibility::Hidden);

            // Back in the Sanctuary the atmosphere applies again.
            set_realm(&mut app, Some(0));
            app.update();
            assert_sanctuary_applied(&mut app, "back in Sanctuary");
            assert_eq!(
                bits(dome_cols(&mut app)),
                painted.dome_cols,
                "dome repainted again"
            );
        }
    }

    #[test]
    fn als1_app_leaving_sanctuary_restores_unwritten_sun_and_never_overwrites_zone() {
        // No zone writer at all: leaving restores the pre-Sanctuary sun, ambient,
        // fog and clear colour exactly (byte-for-byte).
        let mut app = app_with(Some(GraphicsPreset::Medium), Some(0));
        let boot = look(&mut app);
        app.update();
        app.update();
        assert_sanctuary_applied(&mut app, "Sanctuary");
        assert_ne!(look(&mut app), boot);
        set_realm(&mut app, Some(2));
        app.update();
        assert_eq!(
            disc_vis(&mut app),
            Visibility::Hidden,
            "Heartwood: disc hidden"
        );
        assert_eq!(
            look(&mut app),
            boot,
            "Heartwood: boot look restored exactly"
        );

        // Values a zone sets after the exit frame stay byte-for-byte intact.
        {
            let world = app.world_mut();
            world.resource_mut::<ClearColor>().0 = Color::srgb(0.21, 0.13, 0.47);
            let mut amb = world.resource_mut::<GlobalAmbientLight>();
            amb.color = Color::srgb(0.33, 0.25, 0.61);
            amb.brightness = 123.5;
            let mut q = world.query::<&mut DistanceFog>();
            for mut fog in q.iter_mut(world) {
                fog.color = Color::srgb(0.25, 0.17, 0.49);
                fog.falloff = FogFalloff::Linear {
                    start: 2.5,
                    end: 14.0,
                };
            }
            let mut q = world.query::<&mut DirectionalLight>();
            for mut sun in q.iter_mut(world) {
                sun.color = Color::srgb(0.51, 0.47, 0.83);
                sun.illuminance = 3_333.0;
            }
        }
        let marked = look(&mut app);
        for outside in [Some(2), Some(3), Some(1)] {
            set_realm(&mut app, outside);
            app.update();
            app.update();
            assert_eq!(
                look(&mut app),
                marked,
                "realm {outside:?}: zone values intact"
            );
            assert_eq!(disc_vis(&mut app), Visibility::Hidden);
        }
    }
}
