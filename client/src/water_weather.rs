//! WATER-WEATHER-1 (Phase A Card 4) — Animated stylized water polish & living
//! Sanctuary weather / ambient particles.
//!
//! Sanctuary weather is Sanctuary-only (`atmos_place(realm, place)` ==
//! `AtmosPlace::Sanctuary`, i.e. `None | Some(0)`):
//! - Heartwood (`Some(2)`) keeps its `docs/ART_BIBLE.md:79` indigo-violet dusk
//!   and its sapphire `HeartwoodWater` pond untouched.
//! - Threshold (`Some(1) | Some(4)`) keeps its grey pipe-air untouched.
//! - Depths (`Some(3)`) keeps its wet-stone night untouched.
//!
//! HUB-AMBIENT-FX-1: `in_sanctuary(realm)` only excluded realms 1 to 4, so the
//! four racial capital hubs (The Well 5, TAUN 6, The Brood Spire 7, Stalactite
//! City 8) leaked Sanctuary rain, cobblestone splashes, breeze petals and the
//! Sanctuary water polish. Those now follow `atmos_place` and stay strictly
//! Sanctuary-only. Each capital hub instead reuses the `WeatherMote` pool (no
//! new mesh entities) for its own ambient air motes on Medium and up:
//! - The Well: prism-cyan and alabaster crystalline resonance motes, rising.
//! - TAUN: electric-cyan and aurora-violet orbital telemetry motes, drifting.
//! - The Brood Spire: amber-crimson forge embers and psionic sparks, rising.
//! - Stalactite City: amber-copper conduit sparks and steel-slate mineral
//!   motes (C0: no green-dominant tints, no petals, no rain).
//! - Never writes `DistanceFog`, `GlobalAmbientLight`, `DirectionalLight`, or
//!   `ClearColor`, so it never fights `atmos_light_sky.rs`, `climate_plane.rs`,
//!   `shard_climate.rs`, or `world_answer.rs`.
//!
//! Features:
//! 1. Animated Sanctuary water polish:
//!    - Syncs the Sanctuary `VP-WATER-1` moat/fall/spray material tint & subtle
//!      emissive shimmer with `atmos_light_sky::atmos_key` and a bounded
//!      dual-harmonic wave curve (never muddy, brown, or flat).
//!    - Spawns lightweight flat-shaded moat overlays (`NoCollide`, named
//!      `VP-WW1-*`): inner/outer shoreline foam rings, dual counter-rotating
//!      caustic ripple bands with gentle buoyancy, a directional sun-specular
//!      glint ribbon aligned with `sun_azimuth_rad()`, and a soft waterfall
//!      mist plume on Medium+.
//! 2. Living Sanctuary weather & ambient particles:
//!    - Smooth 3-state cycle (`ClearBreeze` -> `PetalDrift` -> `SunShower`)
//!      with ramp-in/ramp-out blending and bounded pre-allocated particle pools:
//!      sunlit champagne/ivory air motes, stylized lavender/gold breeze petals,
//!      diagonal azure-silver rain streaks, and expanding cobblestone splash
//!      ripple rings.
//!    - Scales cleanly across `GraphicsPreset` (Mobile through Ultra) and
//!      calms/freezes under reduced motion (`camera_punch_scale() <= 0.0`).
//!
//! Contact: info@Rathor.ai | Yoi ⚡

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use bevy::asset::RenderAssetUsages;
use bevy::ecs::system::SystemParam;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::material::AlphaMode;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;

use shared::local_settings::GraphicsPreset;

use crate::atmos_light_sky::{
    atmos_key, atmos_place, mood_position, sun_azimuth_rad, AtmosKey, AtmosPlace,
    REDUCED_MOTION_MOOD,
};
use crate::heartwood_lip::HeartwoodWater;
use crate::hex_travel::HexTravelState;
use crate::human_presence::SoftPresence;
use crate::living_day::LivingDay;
use crate::living_practice_loop::SoftPlayerRealm;
use crate::local_settings::{LocalFeedbackFeel, LocalSettingsState};
use crate::terrain::PLAY_FLOOR_Y;
use crate::water::{BATH_INNER, BATH_OUTER, BATH_Y};

/// Total duration of one natural Sanctuary weather cycle (seconds).
pub const WEATHER_CYCLE_SECS: f32 = 180.0;
const CLEAR_END_SECS: f32 = 75.0;
const PETAL_END_SECS: f32 = 130.0;
const TRANSITION_SECS: f32 = 6.0;

/// Maximum pool sizes across all graphics presets (Ultra caps).
pub const MAX_MOTES: usize = 36;
pub const MAX_PETALS: usize = 28;
pub const MAX_RAIN: usize = 48;
pub const MAX_SPLASHES: usize = 18;
/// SANCTUARY-ART-PASS-2: delicate SunShower rain threads & subtle cobblestone splash ripples
/// (replaces thick chalky white O-rings and heavy white sticks that read as ground artifacts).
pub const RAIN_LENGTH: f32 = 0.52;
pub const RAIN_HALF_WIDTH: f32 = 0.0035;
pub const RAIN_ALPHA: f32 = 0.16;
pub const SPLASH_INNER_R: f32 = 0.10;
pub const SPLASH_OUTER_R: f32 = 0.124;
pub const SPLASH_ALPHA: f32 = 0.20;
pub const SPLASH_MAX_SCALE: f32 = 1.05;

/// Stylized Sanctuary weather states.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeatherState {
    ClearBreeze,
    PetalDrift,
    SunShower,
}

/// Quality-preset budgets for water polish and weather particles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WaterWeatherPlan {
    pub water_shimmer: bool,
    pub water_overlays: bool,
    pub waterfall_mist: bool,
    pub mote_count: usize,
    pub petal_count: usize,
    pub rain_count: usize,
    pub splash_count: usize,
}

pub const fn water_weather_plan(preset: GraphicsPreset) -> WaterWeatherPlan {
    match preset {
        GraphicsPreset::Mobile => WaterWeatherPlan {
            water_shimmer: true,
            water_overlays: false,
            waterfall_mist: false,
            mote_count: 0,
            petal_count: 0,
            rain_count: 0,
            splash_count: 0,
        },
        GraphicsPreset::Low => WaterWeatherPlan {
            water_shimmer: true,
            water_overlays: true,
            waterfall_mist: false,
            mote_count: 10,
            petal_count: 8,
            rain_count: 14,
            splash_count: 0,
        },
        GraphicsPreset::Medium => WaterWeatherPlan {
            water_shimmer: true,
            water_overlays: true,
            waterfall_mist: true,
            mote_count: 20,
            petal_count: 16,
            rain_count: 28,
            splash_count: 10,
        },
        GraphicsPreset::High => WaterWeatherPlan {
            water_shimmer: true,
            water_overlays: true,
            waterfall_mist: true,
            mote_count: 30,
            petal_count: 24,
            rain_count: 40,
            splash_count: 14,
        },
        GraphicsPreset::Ultra => WaterWeatherPlan {
            water_shimmer: true,
            water_overlays: true,
            waterfall_mist: true,
            mote_count: MAX_MOTES,
            petal_count: MAX_PETALS,
            rain_count: MAX_RAIN,
            splash_count: MAX_SPLASHES,
        },
    }
}

/// Bounded dual-harmonic wave signal in `[-1.0, 1.0]`.
pub fn dual_wave(time_secs: f32, phase: f32) -> f32 {
    if !time_secs.is_finite() || !phase.is_finite() {
        return 0.0;
    }
    let w1 = (time_secs * 1.35 + phase).sin();
    let w2 = (time_secs * 2.17 - phase * 1.40).sin();
    (0.62 * w1 + 0.38 * w2).clamp(-1.0, 1.0)
}

/// Animated Sanctuary water palette derived from the live `AtmosKey` and dual-wave signal.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WaterSurfacePalette {
    pub base_rgb: [f32; 3],
    pub shimmer_rgb: [f32; 3],
    pub foam_rgb: [f32; 3],
    pub glint_rgb: [f32; 3],
}

fn lerp3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

fn clamp_rgb(rgb: [f32; 3]) -> [f32; 3] {
    [
        rgb[0].clamp(0.0, 1.0),
        rgb[1].clamp(0.0, 1.0),
        rgb[2].clamp(0.0, 1.0),
    ]
}

/// Computes vivid, luminous turquoise-azure water colours synced to the Sanctuary sky mood.
/// Always stays cool-luminous (`B > R + 0.25` for water body, crisp bright foam & sun glint).
pub fn water_surface_palette(key: &AtmosKey, wave: f32) -> WaterSurfacePalette {
    let w = 0.5 + 0.5 * wave.clamp(-1.0, 1.0);
    let deep_aqua = [0.06, 0.46, 0.72];
    let bright_cerulean = [0.14, 0.68, 0.90];
    let base_core = lerp3(deep_aqua, bright_cerulean, 0.35 + 0.30 * w);
    let base_rgb = clamp_rgb(lerp3(base_core, key.mid, 0.28));

    let caustic_hi = [0.24, 0.84, 0.98];
    let shimmer_rgb = clamp_rgb(lerp3(base_rgb, caustic_hi, 0.45 + 0.25 * w));

    let foam_base = [0.78, 0.95, 1.00];
    let foam_rgb = clamp_rgb(lerp3(foam_base, key.horizon, 0.14 + 0.08 * w));

    let glint_rgb = clamp_rgb(lerp3(key.sun_disc, [1.0, 0.96, 0.82], 0.35 + 0.20 * w));

    WaterSurfacePalette {
        base_rgb,
        shimmer_rgb,
        foam_rgb,
        glint_rgb,
    }
}

/// Smooth weather sample for a given cycle time `elapsed_secs`.
/// Returns `(state, intensity)` where `intensity` ramps smoothly in `[0.0, 1.0]`.
pub fn weather_at(elapsed_secs: f32) -> (WeatherState, f32) {
    let t = if elapsed_secs.is_finite() {
        elapsed_secs.rem_euclid(WEATHER_CYCLE_SECS)
    } else {
        0.0
    };
    let (state, start, end) = if t < CLEAR_END_SECS {
        (WeatherState::ClearBreeze, 0.0, CLEAR_END_SECS)
    } else if t < PETAL_END_SECS {
        (WeatherState::PetalDrift, CLEAR_END_SECS, PETAL_END_SECS)
    } else {
        (WeatherState::SunShower, PETAL_END_SECS, WEATHER_CYCLE_SECS)
    };
    let fade_in = ((t - start) / TRANSITION_SECS).clamp(0.0, 1.0);
    let fade_out = ((end - t) / TRANSITION_SECS).clamp(0.0, 1.0);
    let smooth = |x: f32| x * x * (3.0 - 2.0 * x);
    let intensity = smooth(fade_in.min(fade_out));
    (state, intensity)
}

/// Live Sanctuary weather resource. Tests or captures can set `override_state`.
#[derive(Resource, Debug, Clone)]
pub struct WeatherControl {
    pub state: WeatherState,
    pub intensity: f32,
    pub elapsed: f32,
    pub wave_time: f32,
    pub override_state: Option<WeatherState>,
    pub active_in_sanctuary: bool,
}

impl Default for WeatherControl {
    fn default() -> Self {
        let override_state = std::env::var("POWRUSH_WW1_WEATHER").ok().and_then(|v| {
            match v.trim().to_ascii_lowercase().as_str() {
                "clear" | "breeze" => Some(WeatherState::ClearBreeze),
                "petal" | "petals" => Some(WeatherState::PetalDrift),
                "shower" | "rain" | "sunshower" => Some(WeatherState::SunShower),
                _ => None,
            }
        });
        let (state, intensity) = match override_state {
            Some(s) => (s, 1.0),
            None => (WeatherState::ClearBreeze, 1.0),
        };
        Self {
            state,
            intensity,
            elapsed: 12.0,
            wave_time: 0.0,
            override_state,
            active_in_sanctuary: false,
        }
    }
}

/// Snapshot of a Sanctuary `VP-WATER-1` material before `WW1` tinted it, for clean exit restore.
#[derive(Debug, Clone)]
struct SavedWaterMat {
    base_color: Color,
    emissive: LinearRgba,
    last_written_base: Color,
    last_written_emissive: LinearRgba,
}

#[derive(Resource, Default)]
struct WaterMaterialRestore {
    entries: Vec<(AssetId<StandardMaterial>, SavedWaterMat)>,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum WaterOverlayKind {
    ShoreInner,
    ShoreOuter,
    WaveBandA,
    WaveBandB,
    SunGlint,
    FallMist,
}

#[derive(Component, Clone, Copy, Debug)]
struct WeatherMote {
    slot: usize,
    seed: f32,
}

#[derive(Component, Clone, Copy, Debug)]
struct WeatherPetal {
    slot: usize,
    seed: f32,
}

#[derive(Component, Clone, Copy, Debug)]
struct WeatherRain {
    slot: usize,
    seed: f32,
}

#[derive(Component, Clone, Copy, Debug)]
struct WeatherSplash {
    slot: usize,
    seed: f32,
}

#[derive(Resource)]
struct Ww1Materials {
    shore: Handle<StandardMaterial>,
    wave_a: Handle<StandardMaterial>,
    wave_b: Handle<StandardMaterial>,
    glint: Handle<StandardMaterial>,
    mist: Handle<StandardMaterial>,
    mote: Handle<StandardMaterial>,
    petal_lavender: Handle<StandardMaterial>,
    petal_gold: Handle<StandardMaterial>,
    rain: Handle<StandardMaterial>,
    splash: Handle<StandardMaterial>,
    /// HUB-AMBIENT-FX-1: two mote tints per capital hub, in hub order
    /// (The Well, TAUN, The Brood Spire, Stalactite City).
    hub_motes: [[Handle<StandardMaterial>; 2]; 4],
}

/// HUB-AMBIENT-FX-1: capital hub ambient mote tints (sRGB), slot parity picks
/// the first or second tint.
/// r2: deep prism cyan-cerulean and cool prism violet-sapphire. The r1 pair
/// (pale prism-cyan and alabaster) washed out on The Well's bright sunlit
/// alabaster and teal stone, and alabaster tripped the brown-beige family.
pub const WELL_MOTE_RGB: [[f32; 3]; 2] = [[0.00, 0.50, 0.98], [0.50, 0.16, 0.98]];
pub const TAUN_MOTE_RGB: [[f32; 3]; 2] = [[0.10, 0.86, 1.00], [0.62, 0.40, 1.00]];
pub const BROOD_MOTE_RGB: [[f32; 3]; 2] = [[1.00, 0.56, 0.16], [0.96, 0.20, 0.26]];
pub const STALACTITE_MOTE_RGB: [[f32; 3]; 2] = [[0.96, 0.60, 0.28], [0.58, 0.64, 0.74]];
const HUB_MOTE_ALPHA: f32 = 0.86;
const HUB_MOTE_SCALE: f32 = 2.2;

/// Capital hub index for mote tints and motion, or `None` outside the hubs.
pub const fn hub_mote_index(place: AtmosPlace) -> Option<usize> {
    match place {
        AtmosPlace::TheWell => Some(0),
        AtmosPlace::Taun => Some(1),
        AtmosPlace::BroodSpire => Some(2),
        AtmosPlace::StalactiteCity => Some(3),
        AtmosPlace::Sanctuary | AtmosPlace::Zone => None,
    }
}

/// The two ambient mote tints of a capital hub, or `None` outside the hubs.
pub const fn hub_mote_palette(place: AtmosPlace) -> Option<[[f32; 3]; 2]> {
    match hub_mote_index(place) {
        Some(0) => Some(WELL_MOTE_RGB),
        Some(1) => Some(TAUN_MOTE_RGB),
        Some(2) => Some(BROOD_MOTE_RGB),
        Some(3) => Some(STALACTITE_MOTE_RGB),
        _ => None,
    }
}

/// Which mote tint set the shared pool currently wears.
#[derive(Resource, Default, Debug, Clone, Copy, PartialEq, Eq)]
struct MoteTint(Option<usize>);

#[derive(Resource, Default)]
struct Ww1Spawned(bool);

fn flat_mesh(positions: Vec<[f32; 3]>) -> Mesh {
    let count = positions.len() as u32;
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_indices(Indices::U32((0..count).collect()));
    mesh.duplicate_vertices();
    mesh.compute_flat_normals();
    mesh
}

fn push_tri(out: &mut Vec<[f32; 3]>, a: [f32; 3], b: [f32; 3], c: [f32; 3]) {
    out.push(a);
    out.push(b);
    out.push(c);
}

/// Flat annular ribbon at `y = 0.0` between `r_inner` and `r_outer`.
pub fn ring_strip_mesh(r_inner: f32, r_outer: f32, segments: u32, broken_arcs: bool) -> Mesh {
    let n = segments.max(6);
    let mut pos = Vec::with_capacity((n * 6) as usize);
    for i in 0..n {
        if broken_arcs && i % 3 == 2 {
            continue;
        }
        let a0 = i as f32 / n as f32 * TAU;
        let a1 = (i + 1) as f32 / n as f32 * TAU;
        let i0 = [a0.cos() * r_inner, 0.0, a0.sin() * r_inner];
        let i1 = [a1.cos() * r_inner, 0.0, a1.sin() * r_inner];
        let o0 = [a0.cos() * r_outer, 0.0, a0.sin() * r_outer];
        let o1 = [a1.cos() * r_outer, 0.0, a1.sin() * r_outer];
        push_tri(&mut pos, i0, o1, o0);
        push_tri(&mut pos, i0, i1, o1);
    }
    flat_mesh(pos)
}

/// Directional specular glint path stretched radially along +X (rotated by sun azimuth).
pub fn glint_ribbon_mesh(r_inner: f32, r_outer: f32, half_width: f32) -> Mesh {
    let mut pos = Vec::with_capacity(24);
    let bands = 4usize;
    for b in 0..bands {
        let t0 = b as f32 / bands as f32;
        let t1 = (b + 1) as f32 / bands as f32;
        let x0 = r_inner + (r_outer - r_inner) * t0;
        let x1 = r_inner + (r_outer - r_inner) * t1;
        let w0 = half_width * (0.45 + 0.55 * (t0 * PI).sin());
        let w1 = half_width * (0.45 + 0.55 * (t1 * PI).sin());
        let a = [x0, 0.0, -w0];
        let b_pt = [x0, 0.0, w0];
        let c = [x1, 0.0, w1];
        let d = [x1, 0.0, -w1];
        push_tri(&mut pos, a, c, b_pt);
        push_tri(&mut pos, a, d, c);
    }
    flat_mesh(pos)
}

/// Small faceted octahedron mote (zero primitive builders).
pub fn mote_diamond_mesh(radius: f32) -> Mesh {
    let r = radius.max(0.01);
    let top = [0.0, r * 1.25, 0.0];
    let bot = [0.0, -r * 1.25, 0.0];
    let px = [r, 0.0, 0.0];
    let nx = [-r, 0.0, 0.0];
    let pz = [0.0, 0.0, r];
    let nz = [0.0, 0.0, -r];
    let mut pos = Vec::with_capacity(24);
    for &(a, b) in &[(px, pz), (pz, nx), (nx, nz), (nz, px)] {
        push_tri(&mut pos, top, b, a);
        push_tri(&mut pos, bot, a, b);
    }
    flat_mesh(pos)
}

/// Stylized curved blossom petal flake.
pub fn petal_flake_mesh(length: f32, width: f32) -> Mesh {
    let l = length.max(0.02);
    let w = width.max(0.01);
    let tip = [0.0, 0.015, l];
    let base = [0.0, 0.0, -l * 0.7];
    let left = [-w, 0.02, l * 0.15];
    let right = [w, 0.02, l * 0.15];
    let mut pos = Vec::with_capacity(12);
    push_tri(&mut pos, base, left, tip);
    push_tri(&mut pos, base, tip, right);
    push_tri(&mut pos, base, tip, left);
    push_tri(&mut pos, base, right, tip);
    flat_mesh(pos)
}

/// Crisp crossed vertical rain streak ribbon.
pub fn rain_streak_mesh(length: f32, half_width: f32) -> Mesh {
    let l = length.max(0.1);
    let w = half_width.max(0.005);
    let mut pos = Vec::with_capacity(24);
    push_tri(&mut pos, [-w, 0.0, 0.0], [w, 0.0, 0.0], [w, l, 0.0]);
    push_tri(&mut pos, [-w, 0.0, 0.0], [w, l, 0.0], [-w, l, 0.0]);
    push_tri(&mut pos, [w, 0.0, 0.0], [-w, 0.0, 0.0], [w, l, 0.0]);
    push_tri(&mut pos, [-w, 0.0, 0.0], [-w, l, 0.0], [w, l, 0.0]);
    push_tri(&mut pos, [0.0, 0.0, -w], [0.0, 0.0, w], [0.0, l, w]);
    push_tri(&mut pos, [0.0, 0.0, -w], [0.0, l, w], [0.0, l, -w]);
    push_tri(&mut pos, [0.0, 0.0, w], [0.0, 0.0, -w], [0.0, l, w]);
    push_tri(&mut pos, [0.0, 0.0, -w], [0.0, l, -w], [0.0, l, w]);
    flat_mesh(pos)
}

/// Single Mesh3d spawn helper so entity_policy.rs tracks exactly 1 site.
fn spawn_ww1_mesh(
    commands: &mut Commands,
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
    transform: Transform,
    name: &'static str,
) -> Entity {
    commands
        .spawn((
            Mesh3d(mesh),
            MeshMaterial3d(material),
            transform,
            Visibility::Hidden,
            Name::new(name),
            NotShadowCaster,
            NotShadowReceiver,
        ))
        .id()
}

fn unlit_blend(rgb: [f32; 3], alpha: f32) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgba(rgb[0], rgb[1], rgb[2], alpha),
        emissive: LinearRgba::rgb(rgb[0] * 0.65, rgb[1] * 0.65, rgb[2] * 0.65),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        ..default()
    }
}

fn weather_mist_blend(rgb: [f32; 3], alpha: f32) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgba(rgb[0], rgb[1], rgb[2], alpha),
        emissive: LinearRgba::rgb(rgb[0] * 0.18, rgb[1] * 0.18, rgb[2] * 0.18),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        ..default()
    }
}

fn ensure_ww1_pool(
    mut commands: Commands,
    meshes: Option<ResMut<Assets<Mesh>>>,
    materials: Option<ResMut<Assets<StandardMaterial>>>,
    mut spawned: ResMut<Ww1Spawned>,
) {
    if spawned.0 {
        return;
    }
    let (Some(mut meshes), Some(mut materials)) = (meshes, materials) else {
        return;
    };

    let mats = Ww1Materials {
        shore: materials.add(unlit_blend([0.82, 0.96, 1.00], 0.52)),
        wave_a: materials.add(unlit_blend([0.28, 0.86, 0.98], 0.34)),
        wave_b: materials.add(unlit_blend([0.42, 0.90, 1.00], 0.28)),
        glint: materials.add(unlit_blend([1.00, 0.92, 0.64], 0.44)),
        mist: materials.add(unlit_blend([0.80, 0.94, 1.00], 0.32)),
        mote: materials.add(unlit_blend([1.00, 0.93, 0.68], 0.82)),
        petal_lavender: materials.add(unlit_blend([0.86, 0.72, 1.00], 0.88)),
        petal_gold: materials.add(unlit_blend([1.00, 0.88, 0.62], 0.88)),
        rain: materials.add(weather_mist_blend([0.62, 0.84, 0.98], RAIN_ALPHA)),
        splash: materials.add(weather_mist_blend([0.56, 0.80, 0.98], SPLASH_ALPHA)),
        hub_motes: [
            WELL_MOTE_RGB,
            TAUN_MOTE_RGB,
            BROOD_MOTE_RGB,
            STALACTITE_MOTE_RGB,
        ]
        .map(|pair| pair.map(|rgb| materials.add(unlit_blend(rgb, HUB_MOTE_ALPHA)))),
    };

    let shore_in = meshes.add(ring_strip_mesh(
        BATH_INNER + 0.25,
        BATH_INNER + 1.55,
        36,
        false,
    ));
    let id = spawn_ww1_mesh(
        &mut commands,
        shore_in,
        mats.shore.clone(),
        Transform::from_xyz(0.0, BATH_Y + 0.04, 0.0),
        "VP-WW1-ShoreInner",
    );
    commands.entity(id).insert(WaterOverlayKind::ShoreInner);

    let shore_out = meshes.add(ring_strip_mesh(
        BATH_OUTER - 1.50,
        BATH_OUTER - 0.25,
        36,
        false,
    ));
    let id = spawn_ww1_mesh(
        &mut commands,
        shore_out,
        mats.shore.clone(),
        Transform::from_xyz(0.0, BATH_Y + 0.04, 0.0),
        "VP-WW1-ShoreOuter",
    );
    commands.entity(id).insert(WaterOverlayKind::ShoreOuter);

    let wave_a = meshes.add(ring_strip_mesh(
        BATH_INNER + 2.8,
        BATH_INNER + 7.2,
        36,
        true,
    ));
    let id = spawn_ww1_mesh(
        &mut commands,
        wave_a,
        mats.wave_a.clone(),
        Transform::from_xyz(0.0, BATH_Y + 0.06, 0.0),
        "VP-WW1-WaveBandA",
    );
    commands.entity(id).insert(WaterOverlayKind::WaveBandA);

    let wave_b = meshes.add(ring_strip_mesh(
        BATH_INNER + 9.2,
        BATH_OUTER - 2.6,
        36,
        true,
    ));
    let id = spawn_ww1_mesh(
        &mut commands,
        wave_b,
        mats.wave_b.clone(),
        Transform::from_xyz(0.0, BATH_Y + 0.07, 0.0),
        "VP-WW1-WaveBandB",
    );
    commands.entity(id).insert(WaterOverlayKind::WaveBandB);

    let glint = meshes.add(glint_ribbon_mesh(BATH_INNER + 1.0, BATH_OUTER - 1.0, 4.2));
    let id = spawn_ww1_mesh(
        &mut commands,
        glint,
        mats.glint.clone(),
        Transform::from_xyz(0.0, BATH_Y + 0.085, 0.0),
        "VP-WW1-SunGlint",
    );
    commands.entity(id).insert(WaterOverlayKind::SunGlint);

    let mist = meshes.add(glint_ribbon_mesh(BATH_INNER + 0.6, BATH_INNER + 5.8, 3.6));
    let id = spawn_ww1_mesh(
        &mut commands,
        mist,
        mats.mist.clone(),
        Transform::from_xyz(0.0, BATH_Y + 0.72, 0.0)
            .with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
        "VP-WW1-FallMist",
    );
    commands.entity(id).insert(WaterOverlayKind::FallMist);

    let mote_mesh = meshes.add(mote_diamond_mesh(0.075));
    for slot in 0..MAX_MOTES {
        let id = spawn_ww1_mesh(
            &mut commands,
            mote_mesh.clone(),
            mats.mote.clone(),
            Transform::IDENTITY,
            "VP-WW1-Mote",
        );
        commands.entity(id).insert(WeatherMote {
            slot,
            seed: (slot as f32 + 0.37) * 1.317,
        });
    }

    let petal_mesh = meshes.add(petal_flake_mesh(0.14, 0.075));
    for slot in 0..MAX_PETALS {
        let mat = if slot % 2 == 0 {
            mats.petal_lavender.clone()
        } else {
            mats.petal_gold.clone()
        };
        let id = spawn_ww1_mesh(
            &mut commands,
            petal_mesh.clone(),
            mat,
            Transform::IDENTITY,
            "VP-WW1-Petal",
        );
        commands.entity(id).insert(WeatherPetal {
            slot,
            seed: (slot as f32 + 0.73) * 2.193,
        });
    }

    let rain_mesh = meshes.add(rain_streak_mesh(RAIN_LENGTH, RAIN_HALF_WIDTH));
    for slot in 0..MAX_RAIN {
        let id = spawn_ww1_mesh(
            &mut commands,
            rain_mesh.clone(),
            mats.rain.clone(),
            Transform::IDENTITY,
            "VP-WW1-Rain",
        );
        commands.entity(id).insert(WeatherRain {
            slot,
            seed: (slot as f32 + 0.19) * 1.471,
        });
    }

    let splash_mesh = meshes.add(ring_strip_mesh(SPLASH_INNER_R, SPLASH_OUTER_R, 18, false));
    for slot in 0..MAX_SPLASHES {
        let id = spawn_ww1_mesh(
            &mut commands,
            splash_mesh.clone(),
            mats.splash.clone(),
            Transform::IDENTITY,
            "VP-WW1-Splash",
        );
        commands.entity(id).insert(WeatherSplash {
            slot,
            seed: (slot as f32 + 0.51) * 1.819,
        });
    }

    commands.insert_resource(mats);
    spawned.0 = true;
}

fn fract_pos(x: f32) -> f32 {
    x.rem_euclid(1.0)
}

fn restore_sanctuary_water_materials(
    materials: &mut Assets<StandardMaterial>,
    restore: &mut WaterMaterialRestore,
) {
    for (id, saved) in restore.entries.drain(..) {
        if let Some(mut mat) = materials.get_mut(id) {
            if mat.base_color == saved.last_written_base {
                mat.base_color = saved.base_color;
            }
            if mat.emissive == saved.last_written_emissive {
                mat.emissive = saved.emissive;
            }
        }
    }
}

#[derive(SystemParam)]
struct Ww1Inputs<'w> {
    time: Res<'w, Time>,
    realm: Option<Res<'w, SoftPlayerRealm>>,
    day: Option<Res<'w, LivingDay>>,
    settings: Option<Res<'w, LocalSettingsState>>,
    feel: Option<Res<'w, LocalFeedbackFeel>>,
    presence: Option<Res<'w, SoftPresence>>,
    travel: Option<Res<'w, HexTravelState>>,
    ww1_mats: Option<Res<'w, Ww1Materials>>,
    materials: Option<ResMut<'w, Assets<StandardMaterial>>>,
    control: ResMut<'w, WeatherControl>,
    restore: ResMut<'w, WaterMaterialRestore>,
    mote_tint: ResMut<'w, MoteTint>,
}

type WaterRow = (&'static MeshMaterial3d<StandardMaterial>, &'static Name);
type OverlayRow = (
    &'static WaterOverlayKind,
    &'static mut Transform,
    &'static mut Visibility,
);
type OverlayFilter = (
    Without<WeatherMote>,
    Without<WeatherPetal>,
    Without<WeatherRain>,
    Without<WeatherSplash>,
);
type MoteRow = (
    &'static WeatherMote,
    &'static mut Transform,
    &'static mut Visibility,
    &'static mut MeshMaterial3d<StandardMaterial>,
);
type MoteFilter = (
    Without<WaterOverlayKind>,
    Without<WeatherPetal>,
    Without<WeatherRain>,
    Without<WeatherSplash>,
);
type PetalRow = (
    &'static WeatherPetal,
    &'static mut Transform,
    &'static mut Visibility,
);
type PetalFilter = (
    Without<WaterOverlayKind>,
    Without<WeatherMote>,
    Without<WeatherRain>,
    Without<WeatherSplash>,
);
type RainRow = (
    &'static WeatherRain,
    &'static mut Transform,
    &'static mut Visibility,
);
type RainFilter = (
    Without<WaterOverlayKind>,
    Without<WeatherMote>,
    Without<WeatherPetal>,
    Without<WeatherSplash>,
);
type SplashRow = (
    &'static WeatherSplash,
    &'static mut Transform,
    &'static mut Visibility,
);
type SplashFilter = (
    Without<WaterOverlayKind>,
    Without<WeatherMote>,
    Without<WeatherPetal>,
    Without<WeatherRain>,
);

#[derive(SystemParam)]
struct Ww1Queries<'w, 's> {
    sanctuary_water: Query<'w, 's, WaterRow, (Without<HeartwoodWater>, Without<WeatherMote>)>,
    overlays: Query<'w, 's, OverlayRow, OverlayFilter>,
    motes: Query<'w, 's, MoteRow, MoteFilter>,
    petals: Query<'w, 's, PetalRow, PetalFilter>,
    rain: Query<'w, 's, RainRow, RainFilter>,
    splashes: Query<'w, 's, SplashRow, SplashFilter>,
    /// World camera, used to keep The Well motes inside the view in front of
    /// the player (r2).
    cameras: Query<
        'w,
        's,
        &'static GlobalTransform,
        (
            With<Camera3d>,
            Without<crate::ui_above_world::LivedUiCamera>,
        ),
    >,
}

fn update_water_weather(mut inp: Ww1Inputs, mut q: Ww1Queries) {
    let cur_realm = inp.realm.as_ref().and_then(|r| r.current);
    let cur_place = inp.travel.as_ref().map(|t| t.current);
    let place = atmos_place(cur_realm, cur_place);
    let active = place == AtmosPlace::Sanctuary;

    if let Some(hub) = hub_mote_index(place) {
        update_hub_ambient(&mut inp, &mut q, hub);
        return;
    }

    if !active {
        if inp.mote_tint.0.is_some() {
            restore_sanctuary_mote_tint(&mut inp, &mut q.motes);
            for (_, _, mut vis, _) in q.motes.iter_mut() {
                *vis = Visibility::Hidden;
            }
        }
        if inp.control.active_in_sanctuary {
            if let Some(mats) = inp.materials.as_deref_mut() {
                restore_sanctuary_water_materials(mats, &mut inp.restore);
            }
            for (_, _, mut vis) in q.overlays.iter_mut() {
                *vis = Visibility::Hidden;
            }
            for (_, _, mut vis, _) in q.motes.iter_mut() {
                *vis = Visibility::Hidden;
            }
            for (_, _, mut vis) in q.petals.iter_mut() {
                *vis = Visibility::Hidden;
            }
            for (_, _, mut vis) in q.rain.iter_mut() {
                *vis = Visibility::Hidden;
            }
            for (_, _, mut vis) in q.splashes.iter_mut() {
                *vis = Visibility::Hidden;
            }
            inp.control.active_in_sanctuary = false;
        }
        return;
    }

    inp.control.active_in_sanctuary = true;
    if inp.mote_tint.0.is_some() {
        restore_sanctuary_mote_tint(&mut inp, &mut q.motes);
    }

    let preset = inp
        .settings
        .as_ref()
        .map(|s| s.inner.graphics_preset)
        .unwrap_or(GraphicsPreset::Medium);
    let plan = water_weather_plan(preset);

    let reduced_motion = inp
        .feel
        .as_ref()
        .map(|f| f.camera_punch_scale <= 0.0)
        .unwrap_or(false);

    let dt = inp.time.delta_secs().clamp(0.0, 0.25);
    if !reduced_motion {
        inp.control.elapsed = (inp.control.elapsed + dt).rem_euclid(WEATHER_CYCLE_SECS);
        inp.control.wave_time += dt;
    }

    let (state, intensity) = if reduced_motion {
        (WeatherState::ClearBreeze, 0.0)
    } else if let Some(forced) = inp.control.override_state {
        (forced, 1.0)
    } else {
        weather_at(inp.control.elapsed)
    };
    inp.control.state = state;
    inp.control.intensity = intensity;

    let mood = if reduced_motion {
        REDUCED_MOTION_MOOD
    } else {
        mood_position(inp.day.as_ref().map(|d| d.phase).unwrap_or(0.18))
    };
    let key = atmos_key(mood);
    let wave_t = if reduced_motion {
        0.0
    } else {
        inp.control.wave_time
    };
    let w_main = dual_wave(wave_t, 0.0);
    let w_alt = dual_wave(wave_t, 1.7);
    let pal = water_surface_palette(&key, w_main);

    if let Some(mats) = inp.materials.as_deref_mut() {
        if plan.water_shimmer {
            for (handle, name) in q.sanctuary_water.iter() {
                if !name.as_str().starts_with("VP-WATER-1") {
                    continue;
                }
                let asset_id = handle.0.id();
                if let Some(mut mat) = mats.get_mut(asset_id) {
                    let alpha = mat.base_color.alpha();
                    let new_base =
                        Color::srgba(pal.base_rgb[0], pal.base_rgb[1], pal.base_rgb[2], alpha);
                    let glow = 0.22 + 0.12 * (0.5 + 0.5 * w_main);
                    let new_emissive = LinearRgba::rgb(
                        pal.shimmer_rgb[0] * glow,
                        pal.shimmer_rgb[1] * glow,
                        pal.shimmer_rgb[2] * glow,
                    );
                    if let Some((_, entry)) = inp
                        .restore
                        .entries
                        .iter_mut()
                        .find(|(id, _)| *id == asset_id)
                    {
                        entry.last_written_base = new_base;
                        entry.last_written_emissive = new_emissive;
                    } else {
                        inp.restore.entries.push((
                            asset_id,
                            SavedWaterMat {
                                base_color: mat.base_color,
                                emissive: mat.emissive,
                                last_written_base: new_base,
                                last_written_emissive: new_emissive,
                            },
                        ));
                    }
                    mat.base_color = new_base;
                    mat.emissive = new_emissive;
                }
            }
        }

        if let Some(hm) = inp.ww1_mats.as_ref() {
            let foam_alpha = 0.44 + 0.14 * (0.5 + 0.5 * w_main);
            if let Some(mut m) = mats.get_mut(&hm.shore) {
                m.base_color = Color::srgba(
                    pal.foam_rgb[0],
                    pal.foam_rgb[1],
                    pal.foam_rgb[2],
                    foam_alpha,
                );
                m.emissive = LinearRgba::rgb(
                    pal.foam_rgb[0] * 0.55,
                    pal.foam_rgb[1] * 0.55,
                    pal.foam_rgb[2] * 0.55,
                );
            }
            if let Some(mut m) = mats.get_mut(&hm.wave_a) {
                m.base_color = Color::srgba(
                    pal.shimmer_rgb[0],
                    pal.shimmer_rgb[1],
                    pal.shimmer_rgb[2],
                    0.26 + 0.12 * (0.5 + 0.5 * w_main),
                );
                m.emissive = LinearRgba::rgb(
                    pal.shimmer_rgb[0] * 0.50,
                    pal.shimmer_rgb[1] * 0.50,
                    pal.shimmer_rgb[2] * 0.50,
                );
            }
            if let Some(mut m) = mats.get_mut(&hm.wave_b) {
                m.base_color = Color::srgba(
                    pal.shimmer_rgb[0],
                    pal.shimmer_rgb[1],
                    pal.shimmer_rgb[2],
                    0.22 + 0.12 * (0.5 + 0.5 * w_alt),
                );
                m.emissive = LinearRgba::rgb(
                    pal.shimmer_rgb[0] * 0.45,
                    pal.shimmer_rgb[1] * 0.45,
                    pal.shimmer_rgb[2] * 0.45,
                );
            }
            if let Some(mut m) = mats.get_mut(&hm.glint) {
                let g_alpha = 0.34 + 0.18 * (0.5 + 0.5 * w_main);
                m.base_color = Color::srgba(
                    pal.glint_rgb[0],
                    pal.glint_rgb[1],
                    pal.glint_rgb[2],
                    g_alpha,
                );
                m.emissive = LinearRgba::rgb(
                    pal.glint_rgb[0] * 0.85,
                    pal.glint_rgb[1] * 0.85,
                    pal.glint_rgb[2] * 0.85,
                );
            }
            if let Some(mut m) = mats.get_mut(&hm.mist) {
                m.base_color = Color::srgba(
                    pal.foam_rgb[0],
                    pal.foam_rgb[1],
                    pal.foam_rgb[2],
                    0.24 + 0.12 * (0.5 + 0.5 * w_alt),
                );
            }
            if let Some(mut m) = mats.get_mut(&hm.rain) {
                m.base_color = Color::srgba(0.80, 0.93, 1.00, 0.58 * intensity.max(0.2));
            }
            if let Some(mut m) = mats.get_mut(&hm.splash) {
                m.base_color = Color::srgba(0.84, 0.96, 1.00, 0.52 * intensity.max(0.2));
            }
        }
    }

    let sun_az = sun_azimuth_rad();
    for (kind, mut tf, mut vis) in q.overlays.iter_mut() {
        let show = match kind {
            WaterOverlayKind::FallMist => plan.water_overlays && plan.waterfall_mist,
            _ => plan.water_overlays,
        };
        *vis = if show {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if !show {
            continue;
        }
        match kind {
            WaterOverlayKind::ShoreInner => {
                let s = 1.0 + 0.008 * w_main;
                tf.translation.y = BATH_Y + 0.04 + 0.015 * w_main;
                tf.scale = Vec3::new(s, 1.0, s);
            }
            WaterOverlayKind::ShoreOuter => {
                let s = 1.0 - 0.006 * w_alt;
                tf.translation.y = BATH_Y + 0.04 + 0.015 * w_alt;
                tf.scale = Vec3::new(s, 1.0, s);
            }
            WaterOverlayKind::WaveBandA => {
                tf.translation.y = BATH_Y + 0.06 + 0.025 * w_main;
                tf.rotation = Quat::from_rotation_y(wave_t * 0.045);
            }
            WaterOverlayKind::WaveBandB => {
                tf.translation.y = BATH_Y + 0.07 + 0.025 * w_alt;
                tf.rotation = Quat::from_rotation_y(-wave_t * 0.032);
            }
            WaterOverlayKind::SunGlint => {
                tf.translation.y = BATH_Y + 0.085 + 0.018 * w_main;
                tf.rotation = Quat::from_rotation_y(-sun_az + 0.02 * w_alt);
                tf.scale = Vec3::new(1.0, 1.0, 0.92 + 0.16 * (0.5 + 0.5 * w_main));
            }
            WaterOverlayKind::FallMist => {
                tf.translation.y = BATH_Y + 0.72 + 0.12 * w_alt;
                tf.rotation = Quat::from_rotation_y(FRAC_PI_2);
                let s = 0.94 + 0.10 * (0.5 + 0.5 * w_main);
                tf.scale = Vec3::new(s, 1.0, s);
            }
        }
    }

    let anchor = inp
        .presence
        .as_ref()
        .map(|p| p.position)
        .unwrap_or(Vec3::new(0.0, PLAY_FLOOR_Y, 0.0));
    let show_motes = !reduced_motion
        && matches!(state, WeatherState::ClearBreeze | WeatherState::PetalDrift)
        && intensity > 0.05;
    let show_petals = !reduced_motion && state == WeatherState::PetalDrift && intensity > 0.05;
    let show_rain = !reduced_motion && state == WeatherState::SunShower && intensity > 0.05;

    for (mote, mut tf, mut vis, _) in q.motes.iter_mut() {
        if !show_motes || mote.slot >= plan.mote_count {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Inherited;
        let angle = mote.seed * TAU + wave_t * (0.14 + 0.04 * (mote.slot % 5) as f32);
        let radius = 2.6 + fract_pos(mote.seed * 3.17) * 16.0;
        let height =
            0.8 + fract_pos(mote.seed * 5.41) * 4.8 + 0.45 * (wave_t * 0.9 + mote.seed * 4.0).sin();
        tf.translation = Vec3::new(
            anchor.x + angle.cos() * radius,
            PLAY_FLOOR_Y + height,
            anchor.z + angle.sin() * radius,
        );
        tf.rotation = Quat::from_rotation_y(wave_t * 0.8 + mote.seed);
        let pulse = (0.75 + 0.35 * (wave_t * 1.8 + mote.seed * 6.0).sin()) * intensity;
        tf.scale = Vec3::splat(pulse.max(0.25));
    }

    for (petal, mut tf, mut vis) in q.petals.iter_mut() {
        if !show_petals || petal.slot >= plan.petal_count {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Inherited;
        let cycle = fract_pos(wave_t * 0.14 + petal.seed);
        let spread_x = (fract_pos(petal.seed * 7.13) - 0.5) * 24.0;
        let spread_z = (fract_pos(petal.seed * 11.37) - 0.5) * 24.0;
        let drift = (cycle - 0.5) * 10.0;
        let sway = (wave_t * 2.2 + petal.seed * 5.0).sin() * 0.65;
        let y = PLAY_FLOOR_Y + 0.35 + (1.0 - cycle) * 6.2;
        tf.translation = Vec3::new(
            anchor.x + spread_x + drift + sway,
            y,
            anchor.z + spread_z + drift * 0.45,
        );
        tf.rotation = Quat::from_euler(
            EulerRot::YXZ,
            wave_t * 1.6 + petal.seed * 3.0,
            (wave_t * 2.1 + petal.seed).sin() * 0.7,
            wave_t * 1.1 + petal.seed,
        );
        tf.scale = Vec3::splat(0.85 + 0.30 * intensity);
    }

    for (drop, mut tf, mut vis) in q.rain.iter_mut() {
        if !show_rain || drop.slot >= plan.rain_count {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Inherited;
        let speed = 1.45 + 0.35 * fract_pos(drop.seed * 2.91);
        let fall = fract_pos(wave_t * speed + drop.seed);
        let ox = (fract_pos(drop.seed * 9.71) - 0.5) * 22.0;
        let oz = (fract_pos(drop.seed * 13.19) - 0.5) * 22.0;
        let y = PLAY_FLOOR_Y + (1.0 - fall) * 11.5;
        tf.translation = Vec3::new(anchor.x + ox + fall * 1.4, y, anchor.z + oz);
        tf.rotation = Quat::from_rotation_z(-0.12);
        tf.scale = Vec3::new(1.0, 0.85 + 0.45 * intensity, 1.0);
    }

    for (splash, mut tf, mut vis) in q.splashes.iter_mut() {
        if !show_rain || splash.slot >= plan.splash_count {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Inherited;
        let phase = fract_pos(wave_t * 1.35 + splash.seed);
        let ox = (fract_pos(splash.seed * 6.31) - 0.5) * 18.0;
        let oz = (fract_pos(splash.seed * 8.87) - 0.5) * 18.0;
        tf.translation = Vec3::new(anchor.x + ox, PLAY_FLOOR_Y + 0.04, anchor.z + oz);
        let radius_scale = 0.25 + phase * (SPLASH_MAX_SCALE - 0.25);
        tf.scale = Vec3::new(radius_scale, 1.0, radius_scale);
    }
}

/// Puts the shared mote pool back on the Sanctuary champagne mote material.
fn restore_sanctuary_mote_tint(inp: &mut Ww1Inputs, motes: &mut Query<MoteRow, MoteFilter>) {
    if let Some(hm) = inp.ww1_mats.as_ref() {
        for (_, _, _, mut mat) in motes.iter_mut() {
            if mat.0 != hm.mote {
                mat.0 = hm.mote.clone();
            }
        }
    }
    inp.mote_tint.0 = None;
}

/// HUB-AMBIENT-FX-1: a capital hub never shows Sanctuary rain, splashes,
/// petals or water polish. It shows its own ambient motes on the shared
/// `WeatherMote` pool (Medium and up, never under reduced motion).
fn update_hub_ambient(inp: &mut Ww1Inputs, q: &mut Ww1Queries, hub: usize) {
    if inp.control.active_in_sanctuary {
        if let Some(mats) = inp.materials.as_deref_mut() {
            restore_sanctuary_water_materials(mats, &mut inp.restore);
        }
        inp.control.active_in_sanctuary = false;
    }
    for (_, _, mut vis) in q.overlays.iter_mut() {
        *vis = Visibility::Hidden;
    }
    for (_, _, mut vis) in q.petals.iter_mut() {
        *vis = Visibility::Hidden;
    }
    for (_, _, mut vis) in q.rain.iter_mut() {
        *vis = Visibility::Hidden;
    }
    for (_, _, mut vis) in q.splashes.iter_mut() {
        *vis = Visibility::Hidden;
    }

    let preset = inp
        .settings
        .as_ref()
        .map(|s| s.inner.graphics_preset)
        .unwrap_or(GraphicsPreset::Medium);
    let plan = water_weather_plan(preset);
    let reduced_motion = inp
        .feel
        .as_ref()
        .map(|f| f.camera_punch_scale <= 0.0)
        .unwrap_or(false);
    let dt = inp.time.delta_secs().clamp(0.0, 0.25);
    if !reduced_motion {
        inp.control.wave_time += dt;
    }
    let wave_t = if reduced_motion {
        0.0
    } else {
        inp.control.wave_time
    };
    // Low and Mobile keep hub air still (Mobile already has mote_count 0).
    let hub_budget = match preset {
        GraphicsPreset::Medium | GraphicsPreset::High | GraphicsPreset::Ultra => plan.mote_count,
        GraphicsPreset::Low | GraphicsPreset::Mobile => 0,
    };
    let show = !reduced_motion && hub_budget > 0;

    if show {
        if let Some(hm) = inp.ww1_mats.as_ref() {
            if inp.mote_tint.0 != Some(hub) {
                for (mote, _, _, mut mat) in q.motes.iter_mut() {
                    let want = hm.hub_motes[hub][mote.slot % 2].clone();
                    if mat.0 != want {
                        mat.0 = want;
                    }
                }
                inp.mote_tint.0 = Some(hub);
            }
        }
    }

    let anchor = inp
        .presence
        .as_ref()
        .map(|p| p.position)
        .unwrap_or(Vec3::new(0.0, PLAY_FLOOR_Y, 0.0));
    // Ground-plane view direction from the camera toward the player. The Well
    // spawn faces north (-Z) with the camera south of it, so -Z is the
    // fallback when no world camera exists (headless tests).
    let view_fwd = q
        .cameras
        .iter()
        .next()
        .map(|cam| {
            let d = anchor - cam.translation();
            Vec3::new(d.x, 0.0, d.z)
        })
        .filter(|d| d.length_squared() > 0.01)
        .map(|d| d.normalize())
        .unwrap_or(Vec3::NEG_Z);
    let view_right = Vec3::new(-view_fwd.z, 0.0, view_fwd.x);

    for (mote, mut tf, mut vis, _) in q.motes.iter_mut() {
        if !show || mote.slot >= hub_budget {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Inherited;
        let angle = mote.seed * TAU + wave_t * (0.05 + 0.02 * (mote.slot % 4) as f32);
        let radius = 2.4 + fract_pos(mote.seed * 3.17) * 14.0;
        let lane = fract_pos(mote.seed * 5.41);
        // The Well and The Brood Spire rise; TAUN drifts level; Stalactite
        // City sparks climb a short conduit column.
        let (base, span, rise) = match hub {
            0 => (0.6, 5.4, 0.22),
            1 => (1.6, 2.6, 0.0),
            2 => (0.4, 6.0, 0.34),
            _ => (0.5, 4.2, 0.28),
        };
        let height = if rise > 0.0 {
            base + fract_pos(lane + wave_t * rise * (0.6 + 0.4 * lane)) * span
        } else {
            base + lane * span + 0.35 * (wave_t * 0.6 + mote.seed * 4.0).sin()
        };
        let drift = if hub == 1 {
            1.2 * (wave_t * 0.35 + mote.seed * 2.0).sin()
        } else {
            0.3 * (wave_t * 1.3 + mote.seed * 3.0).sin()
        };
        if hub == 0 {
            // r2: The Well motes sit in the camera's view in front of the
            // player (the full ring left all but one mote out of frame or
            // behind the flanking spawn pylons), rising gently and swaying.
            let ahead = 1.2 + fract_pos(mote.seed * 3.17) * 7.6;
            let side = (fract_pos(mote.seed * 7.91) - 0.5) * 9.0
                + 0.35 * (wave_t * 0.7 + mote.seed * 3.0).sin();
            let xz = anchor + view_fwd * ahead + view_right * side;
            tf.translation = Vec3::new(xz.x, PLAY_FLOOR_Y + height, xz.z);
        } else {
            tf.translation = Vec3::new(
                anchor.x + angle.cos() * radius + drift,
                PLAY_FLOOR_Y + height,
                anchor.z + angle.sin() * radius,
            );
        }
        tf.rotation = Quat::from_rotation_y(wave_t * 0.6 + mote.seed);
        let flicker = if hub == 2 || hub == 3 { 2.6 } else { 1.4 };
        let pulse = 0.75 + 0.30 * (wave_t * flicker + mote.seed * 6.0).sin();
        // Hub motes read a little larger than the Sanctuary air motes so the
        // hub tint is legible at play camera distance.
        tf.scale = Vec3::splat(pulse.max(0.25) * HUB_MOTE_SCALE);
    }
}

pub struct WaterWeatherPlugin;

impl Plugin for WaterWeatherPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WeatherControl>()
            .init_resource::<WaterMaterialRestore>()
            .init_resource::<MoteTint>()
            .init_resource::<Ww1Spawned>()
            .add_systems(Startup, ensure_ww1_pool)
            .add_systems(Update, (ensure_ww1_pool, update_water_weather).chain());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::heartwood_lip::heartwood_pond_material;
    use crate::water::bath_material;

    #[test]
    fn ww1_dual_wave_is_bounded_smooth_and_finite() {
        let mut prev = dual_wave(0.0, 0.0);
        let mut min_v = prev;
        let mut max_v = prev;
        for step in 1..=600 {
            let t = step as f32 * 0.05;
            let v = dual_wave(t, 0.0);
            assert!(v.is_finite(), "wave must stay finite at t={t}");
            assert!((-1.0..=1.0).contains(&v), "wave out of bounds: {v}");
            assert!(
                (v - prev).abs() < 0.25,
                "wave jumped too far between frames: {prev} -> {v}"
            );
            min_v = min_v.min(v);
            max_v = max_v.max(v);
            prev = v;
        }
        assert!(
            max_v - min_v > 1.2,
            "dual wave must actually oscillate: [{min_v}, {max_v}]"
        );
        assert_eq!(dual_wave(f32::NAN, 0.0), 0.0);
        assert_eq!(dual_wave(1.0, f32::INFINITY), 0.0);
    }

    #[test]
    fn ww1_water_palette_stays_vivid_non_muddy_across_all_moods() {
        for i in 0..30 {
            let mood = i as f32 * 0.1;
            let key = atmos_key(mood);
            for wave in [-1.0, 0.0, 1.0] {
                let p = water_surface_palette(&key, wave);
                assert!(
                    p.base_rgb[2] > p.base_rgb[0] + 0.25,
                    "mood {mood} wave {wave}: base must be cool blue/aqua, got {:?}",
                    p.base_rgb
                );
                assert!(
                    p.shimmer_rgb[2] > p.shimmer_rgb[0] + 0.25,
                    "shimmer must stay luminous aqua/blue, got {:?}",
                    p.shimmer_rgb
                );
                let foam_lum = (p.foam_rgb[0] + p.foam_rgb[1] + p.foam_rgb[2]) / 3.0;
                assert!(foam_lum > 0.75, "foam too dark: {:?}", p.foam_rgb);
                assert!(
                    p.glint_rgb[0] >= 0.85 && p.glint_rgb[1] >= 0.70,
                    "glint too dull: {:?}",
                    p.glint_rgb
                );
            }
        }
    }

    #[test]
    fn ww1_weather_cycle_transitions_smoothly_across_all_three_states() {
        assert_eq!(weather_at(20.0).0, WeatherState::ClearBreeze);
        assert!(weather_at(20.0).1 > 0.99);
        assert_eq!(weather_at(100.0).0, WeatherState::PetalDrift);
        assert!(weather_at(100.0).1 > 0.99);
        assert_eq!(weather_at(155.0).0, WeatherState::SunShower);
        assert!(weather_at(155.0).1 > 0.99);

        let before = weather_at(74.9).1;
        let after = weather_at(75.1).1;
        assert!(
            before < 0.05 && after < 0.05,
            "boundary must ramp smoothly: {before}, {after}"
        );
        assert_eq!(weather_at(f32::NAN).0, WeatherState::ClearBreeze);
    }

    #[test]
    fn ww1_preset_plans_scale_monotonically_and_mobile_is_zero_particles() {
        let mobile = water_weather_plan(GraphicsPreset::Mobile);
        assert!(mobile.water_shimmer && !mobile.water_overlays && !mobile.waterfall_mist);
        assert_eq!(
            mobile.mote_count + mobile.petal_count + mobile.rain_count + mobile.splash_count,
            0
        );

        let tiers = [
            GraphicsPreset::Mobile,
            GraphicsPreset::Low,
            GraphicsPreset::Medium,
            GraphicsPreset::High,
            GraphicsPreset::Ultra,
        ];
        for pair in tiers.windows(2) {
            let a = water_weather_plan(pair[0]);
            let b = water_weather_plan(pair[1]);
            assert!(a.mote_count <= b.mote_count);
            assert!(a.petal_count <= b.petal_count);
            assert!(a.rain_count <= b.rain_count);
            assert!(a.splash_count <= b.splash_count);
            assert!(b.mote_count <= MAX_MOTES && b.petal_count <= MAX_PETALS);
            assert!(b.rain_count <= MAX_RAIN && b.splash_count <= MAX_SPLASHES);
        }
    }

    fn ww1_test_app(realm: Option<u8>, preset: GraphicsPreset) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .insert_resource(SoftPlayerRealm { current: realm })
            .insert_resource(LivingDay::default())
            .insert_resource(SoftPresence::default())
            .insert_resource(LocalFeedbackFeel::default());
        let mut inner = shared::local_settings::LocalSettings::default();
        inner.set_graphics_preset(preset);
        app.insert_resource(LocalSettingsState {
            inner,
            dirty: false,
        });
        app.add_plugins(WaterWeatherPlugin);
        crate::test_env::single_thread(&mut app);
        app
    }

    #[test]
    fn ww1_sanctuary_app_animates_water_and_weather_and_respects_reduced_motion() {
        let mut app = ww1_test_app(Some(0), GraphicsPreset::Medium);
        app.world_mut()
            .resource_mut::<WeatherControl>()
            .override_state = Some(WeatherState::SunShower);
        app.update();
        app.update();

        let mut shown_rain = 0usize;
        let mut shown_splashes = 0usize;
        let mut shown_overlays = 0usize;
        {
            let mut q = app.world_mut().query::<(&WeatherRain, &Visibility)>();
            for (_, v) in q.iter(app.world()) {
                if *v != Visibility::Hidden {
                    shown_rain += 1;
                }
            }
        }
        {
            let mut q = app.world_mut().query::<(&WeatherSplash, &Visibility)>();
            for (_, v) in q.iter(app.world()) {
                if *v != Visibility::Hidden {
                    shown_splashes += 1;
                }
            }
        }
        {
            let mut q = app.world_mut().query::<(&WaterOverlayKind, &Visibility)>();
            for (_, v) in q.iter(app.world()) {
                if *v != Visibility::Hidden {
                    shown_overlays += 1;
                }
            }
        }
        let plan = water_weather_plan(GraphicsPreset::Medium);
        assert_eq!(shown_rain, plan.rain_count);
        assert_eq!(shown_splashes, plan.splash_count);
        assert_eq!(shown_overlays, 6);

        app.world_mut()
            .resource_mut::<LocalFeedbackFeel>()
            .camera_punch_scale = 0.0;
        app.update();
        assert_eq!(
            app.world().resource::<WeatherControl>().state,
            WeatherState::ClearBreeze
        );
        assert_eq!(app.world().resource::<WeatherControl>().intensity, 0.0);
        let mut visible_rain = 0usize;
        {
            let mut q = app.world_mut().query::<(&WeatherRain, &Visibility)>();
            for (_, v) in q.iter(app.world()) {
                if *v != Visibility::Hidden {
                    visible_rain += 1;
                }
            }
        }
        assert_eq!(visible_rain, 0, "reduced motion must hide rain streaks");
    }

    #[test]
    fn ww1_leaving_sanctuary_hides_overlays_restores_water_and_preserves_heartwood_pond() {
        let mut app = ww1_test_app(Some(0), GraphicsPreset::Medium);
        let orig_bath = bath_material(GraphicsPreset::Medium);
        let orig_hw = heartwood_pond_material(GraphicsPreset::Medium);
        let (sanctuary_handle, hw_handle) = {
            let mut mats = app.world_mut().resource_mut::<Assets<StandardMaterial>>();
            (mats.add(orig_bath.clone()), mats.add(orig_hw.clone()))
        };
        app.world_mut().spawn((
            MeshMaterial3d(sanctuary_handle.clone()),
            Name::new("VP-WATER-1 bath"),
        ));
        app.world_mut().spawn((
            MeshMaterial3d(hw_handle.clone()),
            HeartwoodWater,
            Name::new("HeartwoodBath"),
        ));

        app.update();
        app.update();

        {
            let mats = app.world().resource::<Assets<StandardMaterial>>();
            assert_ne!(
                mats.get(&sanctuary_handle).unwrap().base_color,
                orig_bath.base_color,
                "Sanctuary bath should receive live water shimmer"
            );
            assert_eq!(
                mats.get(&hw_handle).unwrap().base_color,
                orig_hw.base_color,
                "Heartwood pond must NEVER be touched by WATER-WEATHER-1"
            );
            assert_eq!(
                mats.get(&hw_handle).unwrap().emissive,
                orig_hw.emissive,
                "Heartwood pond emissive must NEVER be touched by WATER-WEATHER-1"
            );
        }

        app.world_mut().resource_mut::<SoftPlayerRealm>().current = Some(2);
        app.update();

        {
            let mats = app.world().resource::<Assets<StandardMaterial>>();
            assert_eq!(
                mats.get(&sanctuary_handle).unwrap().base_color,
                orig_bath.base_color,
                "Sanctuary bath must restore on leaving Sanctuary"
            );
            assert_eq!(
                mats.get(&sanctuary_handle).unwrap().emissive,
                orig_bath.emissive,
                "Sanctuary bath emissive must restore on leaving Sanctuary"
            );
            assert_eq!(mats.get(&hw_handle).unwrap().base_color, orig_hw.base_color);
        }
        let mut q = app.world_mut().query::<(&WaterOverlayKind, &Visibility)>();
        for (_, v) in q.iter(app.world()) {
            assert_eq!(*v, Visibility::Hidden, "overlays must hide in Heartwood");
        }
    }

    #[test]
    fn ww1_non_sanctuary_realms_stay_completely_hidden() {
        for realm in [Some(1), Some(2), Some(3), Some(4)] {
            let mut app = ww1_test_app(realm, GraphicsPreset::Ultra);
            app.world_mut()
                .resource_mut::<WeatherControl>()
                .override_state = Some(WeatherState::SunShower);
            app.update();
            app.update();
            assert!(!app.world().resource::<WeatherControl>().active_in_sanctuary);
            let mut q = app.world_mut().query::<(&WaterOverlayKind, &Visibility)>();
            for (_, v) in q.iter(app.world()) {
                assert_eq!(*v, Visibility::Hidden, "realm {realm:?} must hide overlays");
            }
            let mut qr = app.world_mut().query::<(&WeatherRain, &Visibility)>();
            for (_, v) in qr.iter(app.world()) {
                assert_eq!(*v, Visibility::Hidden, "realm {realm:?} must hide rain");
            }
        }
    }

    /// SANCTUARY-ART-PASS-2: SunShower rain threads and cobblestone splash ripples stay thin,
    /// translucent, and compact so they never read as chalky white ground rings or sticks.
    #[test]
    fn sap2_sunshower_ripples_and_rain_stay_delicate() {
        let splash = ring_strip_mesh(SPLASH_INNER_R, SPLASH_OUTER_R, 18, false);
        let Some(bevy::mesh::VertexAttributeValues::Float32x3(pts)) =
            splash.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("splash ring positions");
        };
        let (mut r_min, mut r_max) = (f32::MAX, 0.0_f32);
        for p in pts {
            let r = p[0].hypot(p[2]);
            r_min = r_min.min(r);
            r_max = r_max.max(r);
        }
        assert!(
            r_max - r_min <= 0.03,
            "splash ripple band must stay crisp and thin: {}",
            r_max - r_min
        );
        assert!(
            r_max * SPLASH_MAX_SCALE <= 0.16,
            "splash ripple max outer radius stays compact: {}",
            r_max * SPLASH_MAX_SCALE
        );
        let rain = rain_streak_mesh(RAIN_LENGTH, RAIN_HALF_WIDTH);
        let Some(bevy::mesh::VertexAttributeValues::Float32x3(rpts)) =
            rain.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("rain streak positions");
        };
        let max_half_w = rpts
            .iter()
            .map(|p| p[0].abs().max(p[2].abs()))
            .fold(0.0_f32, f32::max);
        assert!(
            max_half_w <= 0.0055,
            "rain streak stays razor-fine: {max_half_w}"
        );
        let splash_mat = weather_mist_blend([0.56, 0.80, 0.98], SPLASH_ALPHA);
        let rain_mat = weather_mist_blend([0.62, 0.84, 0.98], RAIN_ALPHA);
        assert!(splash_mat.base_color.alpha() <= 0.25);
        assert!(rain_mat.base_color.alpha() <= 0.20);
    }

    // ----- HUB-AMBIENT-FX-1 -----
    const HFX1_HUBS: [(Option<u8>, AtmosPlace); 4] = [
        (Some(5), AtmosPlace::TheWell),
        (Some(6), AtmosPlace::Taun),
        (Some(7), AtmosPlace::BroodSpire),
        (Some(8), AtmosPlace::StalactiteCity),
    ];

    fn hfx1_count_visible<C: Component>(app: &mut App) -> usize {
        let mut q = app.world_mut().query::<(&C, &Visibility)>();
        q.iter(app.world())
            .filter(|(_, v)| **v != Visibility::Hidden)
            .count()
    }

    fn hfx1_visible_mote_colours(app: &mut App) -> Vec<[f32; 3]> {
        let handles: Vec<Handle<StandardMaterial>> = {
            let mut q =
                app.world_mut()
                    .query::<(&WeatherMote, &Visibility, &MeshMaterial3d<StandardMaterial>)>();
            q.iter(app.world())
                .filter(|(_, v, _)| **v != Visibility::Hidden)
                .map(|(_, _, m)| m.0.clone())
                .collect()
        };
        let mats = app.world().resource::<Assets<StandardMaterial>>();
        handles
            .iter()
            .map(|h| {
                let c = mats.get(h).expect("mote material").base_color.to_srgba();
                [c.red, c.green, c.blue]
            })
            .collect()
    }

    fn hfx1_set_realm(app: &mut App, realm: Option<u8>) {
        app.world_mut().resource_mut::<SoftPlayerRealm>().current = realm;
    }

    fn hfx1_assert_no_sanctuary_weather(app: &mut App, label: &str) {
        assert!(
            !app.world().resource::<WeatherControl>().active_in_sanctuary,
            "{label}: active_in_sanctuary must be false"
        );
        assert_eq!(hfx1_count_visible::<WeatherRain>(app), 0, "{label}: rain");
        assert_eq!(
            hfx1_count_visible::<WeatherPetal>(app),
            0,
            "{label}: petals"
        );
        assert_eq!(
            hfx1_count_visible::<WeatherSplash>(app),
            0,
            "{label}: splashes"
        );
        assert_eq!(
            hfx1_count_visible::<WaterOverlayKind>(app),
            0,
            "{label}: Sanctuary water overlays"
        );
    }

    fn hfx1_near(a: [f32; 3], b: [f32; 3]) -> bool {
        (0..3).all(|i| (a[i] - b[i]).abs() < 1e-4)
    }

    #[test]
    fn hfx1_capital_hubs_never_show_sanctuary_rain_petals_or_splashes() {
        for (realm, place) in HFX1_HUBS {
            for state in [
                WeatherState::ClearBreeze,
                WeatherState::PetalDrift,
                WeatherState::SunShower,
            ] {
                let mut app = ww1_test_app(realm, GraphicsPreset::Ultra);
                app.world_mut()
                    .resource_mut::<WeatherControl>()
                    .override_state = Some(state);
                for _ in 0..3 {
                    app.update();
                }
                let label = format!("{place:?} {state:?}");
                hfx1_assert_no_sanctuary_weather(&mut app, &label);
            }
        }
    }

    #[test]
    fn hfx1_hub_motes_visible_on_medium_plus_with_distinct_palettes() {
        let sanctuary = [1.00, 0.93, 0.68];
        let mut seen: Vec<[[f32; 3]; 2]> = Vec::new();
        for preset in [
            GraphicsPreset::Medium,
            GraphicsPreset::High,
            GraphicsPreset::Ultra,
        ] {
            let plan = water_weather_plan(preset);
            for (realm, place) in HFX1_HUBS {
                let mut app = ww1_test_app(realm, preset);
                app.world_mut()
                    .resource_mut::<WeatherControl>()
                    .override_state = Some(WeatherState::SunShower);
                app.update();
                app.update();
                let colours = hfx1_visible_mote_colours(&mut app);
                assert_eq!(
                    colours.len(),
                    plan.mote_count,
                    "{place:?} {preset:?}: hub motes up to mote_count"
                );
                let pal = hub_mote_palette(place).expect("hub palette");
                for c in &colours {
                    assert!(
                        c.iter().all(|v| v.is_finite() && (0.0..=1.0).contains(v)),
                        "{place:?}: mote colour out of bounds {c:?}"
                    );
                    assert!(
                        hfx1_near(*c, pal[0]) || hfx1_near(*c, pal[1]),
                        "{place:?}: unexpected mote colour {c:?}"
                    );
                    assert!(!hfx1_near(*c, sanctuary), "{place:?}: Sanctuary mote tint");
                }
                assert!(
                    colours.iter().any(|c| hfx1_near(*c, pal[0]))
                        && colours.iter().any(|c| hfx1_near(*c, pal[1])),
                    "{place:?}: both hub tints should appear"
                );
                if preset == GraphicsPreset::Medium {
                    seen.push(pal);
                }
            }
        }
        for i in 0..seen.len() {
            for j in (i + 1)..seen.len() {
                assert!(
                    !(hfx1_near(seen[i][0], seen[j][0]) && hfx1_near(seen[i][1], seen[j][1])),
                    "hub palettes {i} and {j} must differ"
                );
            }
        }
        for preset in [GraphicsPreset::Low, GraphicsPreset::Mobile] {
            for (realm, place) in HFX1_HUBS {
                let mut app = ww1_test_app(realm, preset);
                app.update();
                app.update();
                assert_eq!(
                    hfx1_count_visible::<WeatherMote>(&mut app),
                    0,
                    "{place:?} {preset:?}: Low/Mobile hide hub motes"
                );
            }
        }
    }

    #[test]
    fn hfx1_stalactite_city_motes_are_c0_clean() {
        let pal = hub_mote_palette(AtmosPlace::StalactiteCity).expect("palette");
        for c in pal {
            assert!(
                !(c[1] > c[0] && c[1] > c[2]),
                "Stalactite City mote tint must not be green-dominant: {c:?}"
            );
        }
        let mut app = ww1_test_app(Some(8), GraphicsPreset::Ultra);
        for state in [WeatherState::PetalDrift, WeatherState::SunShower] {
            app.world_mut()
                .resource_mut::<WeatherControl>()
                .override_state = Some(state);
            app.update();
            app.update();
            hfx1_assert_no_sanctuary_weather(&mut app, "Stalactite City");
            for c in hfx1_visible_mote_colours(&mut app) {
                assert!(
                    !(c[1] > c[0] && c[1] > c[2]),
                    "live Stalactite mote green-dominant: {c:?}"
                );
            }
        }
    }

    #[test]
    fn hfx1_hub_motes_hide_under_reduced_motion() {
        for (realm, place) in HFX1_HUBS {
            let mut app = ww1_test_app(realm, GraphicsPreset::High);
            app.world_mut()
                .resource_mut::<LocalFeedbackFeel>()
                .camera_punch_scale = 0.0;
            app.update();
            app.update();
            assert_eq!(
                hfx1_count_visible::<WeatherMote>(&mut app),
                0,
                "{place:?}: reduced motion hides hub motes"
            );
            hfx1_assert_no_sanctuary_weather(&mut app, "reduced motion hub");
        }
    }

    #[test]
    fn hfx1_transitions_across_sanctuary_hubs_and_heartwood_leave_no_stale_fx() {
        let mut app = ww1_test_app(Some(0), GraphicsPreset::Ultra);
        let sanctuary = [1.00, 0.93, 0.68];
        let plan = water_weather_plan(GraphicsPreset::Ultra);

        let assert_sanctuary_motes = |app: &mut App| {
            app.world_mut()
                .resource_mut::<WeatherControl>()
                .override_state = Some(WeatherState::ClearBreeze);
            app.update();
            let colours = hfx1_visible_mote_colours(app);
            assert_eq!(colours.len(), plan.mote_count, "Sanctuary motes restored");
            assert!(
                colours.iter().all(|c| hfx1_near(*c, sanctuary)),
                "Sanctuary motes must wear the champagne tint again: {colours:?}"
            );
            assert!(app.world().resource::<WeatherControl>().active_in_sanctuary);
        };

        app.update();
        app.update();
        assert_sanctuary_motes(&mut app);

        for (realm, place) in HFX1_HUBS {
            hfx1_set_realm(&mut app, realm);
            app.world_mut()
                .resource_mut::<WeatherControl>()
                .override_state = Some(WeatherState::SunShower);
            app.update();
            app.update();
            hfx1_assert_no_sanctuary_weather(&mut app, &format!("{place:?}"));
            let pal = hub_mote_palette(place).expect("palette");
            let colours = hfx1_visible_mote_colours(&mut app);
            assert_eq!(colours.len(), plan.mote_count, "{place:?} motes");
            assert!(
                colours
                    .iter()
                    .all(|c| hfx1_near(*c, pal[0]) || hfx1_near(*c, pal[1])),
                "{place:?}: stale mote tint {colours:?}"
            );
        }

        hfx1_set_realm(&mut app, Some(0));
        app.update();
        assert_sanctuary_motes(&mut app);
        for state in [WeatherState::PetalDrift, WeatherState::SunShower] {
            app.world_mut()
                .resource_mut::<WeatherControl>()
                .override_state = Some(state);
            app.update();
            if state == WeatherState::PetalDrift {
                assert_eq!(
                    hfx1_count_visible::<WeatherPetal>(&mut app),
                    plan.petal_count,
                    "Sanctuary petals restored"
                );
            } else {
                assert_eq!(
                    hfx1_count_visible::<WeatherRain>(&mut app),
                    plan.rain_count,
                    "Sanctuary rain restored"
                );
                assert_eq!(
                    hfx1_count_visible::<WeatherSplash>(&mut app),
                    plan.splash_count,
                    "Sanctuary splashes restored"
                );
            }
            assert_eq!(
                hfx1_count_visible::<WaterOverlayKind>(&mut app),
                6,
                "Sanctuary water overlays restored"
            );
        }

        // Hub straight into Heartwood hides everything, hub motes included.
        hfx1_set_realm(&mut app, Some(7));
        app.update();
        assert!(hfx1_count_visible::<WeatherMote>(&mut app) > 0);
        hfx1_set_realm(&mut app, Some(2));
        app.update();
        hfx1_assert_no_sanctuary_weather(&mut app, "Heartwood");
        assert_eq!(
            hfx1_count_visible::<WeatherMote>(&mut app),
            0,
            "Heartwood motes"
        );

        // And Sanctuary after Heartwood is still the Sanctuary look.
        hfx1_set_realm(&mut app, Some(0));
        app.update();
        assert_sanctuary_motes(&mut app);
    }

    #[test]
    fn hfx1_place_fallback_routes_hubs_when_realm_mirror_is_missing() {
        use shared::hex_travel::PlaceId;
        let mut app = ww1_test_app(None, GraphicsPreset::Medium);
        app.insert_resource(HexTravelState {
            current: PlaceId::StalactiteCity,
        });
        app.world_mut()
            .resource_mut::<WeatherControl>()
            .override_state = Some(WeatherState::SunShower);
        app.update();
        app.update();
        hfx1_assert_no_sanctuary_weather(&mut app, "place Stalactite City");
        assert!(hfx1_count_visible::<WeatherMote>(&mut app) > 0);

        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Heartwood;
        app.update();
        hfx1_assert_no_sanctuary_weather(&mut app, "place Heartwood");
        assert_eq!(hfx1_count_visible::<WeatherMote>(&mut app), 0);

        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Sanctuary;
        app.update();
        assert!(app.world().resource::<WeatherControl>().active_in_sanctuary);
        assert_eq!(
            hfx1_count_visible::<WeatherRain>(&mut app),
            water_weather_plan(GraphicsPreset::Medium).rain_count
        );
    }

    // ----- HUB-AMBIENT-FX-1 r2 -----
    fn hfx1_visible_mote_positions(app: &mut App) -> Vec<Vec3> {
        let mut q = app
            .world_mut()
            .query::<(&WeatherMote, &Visibility, &Transform)>();
        q.iter(app.world())
            .filter(|(_, v, _)| **v != Visibility::Hidden)
            .map(|(_, _, t)| t.translation)
            .collect()
    }

    #[test]
    fn hfx1_r2_no_hub_mote_colour_trips_brown_beige_family() {
        for (_, place) in HFX1_HUBS {
            let pal = hub_mote_palette(place).expect("hub palette");
            for c in pal {
                assert!(
                    !crate::climate_plane::is_brown_beige_family(Color::srgb(c[0], c[1], c[2])),
                    "{place:?}: mote tint {c:?} trips is_brown_beige_family"
                );
            }
        }
        // The r1 Well alabaster is exactly the colour the check must catch.
        assert!(crate::climate_plane::is_brown_beige_family(Color::srgb(
            0.97, 0.95, 0.90
        )));
        let well = hub_mote_palette(AtmosPlace::TheWell).expect("well palette");
        for c in well {
            assert!(c[2] > c[0] + 0.40, "Well mote tint must stay cool: {c:?}");
        }
    }

    #[test]
    fn hfx1_r2_well_motes_sit_in_front_of_the_player_in_view() {
        let mut app = ww1_test_app(Some(5), GraphicsPreset::High);
        let anchor = app.world().resource::<SoftPresence>().position;
        app.update();
        app.update();
        let pts = hfx1_visible_mote_positions(&mut app);
        assert_eq!(
            pts.len(),
            water_weather_plan(GraphicsPreset::High).mote_count
        );
        for p in pts {
            // No camera in the headless app: the view fallback is north (-Z),
            // matching The Well spawn facing.
            let ahead = anchor.z - p.z;
            assert!(
                (1.0..=9.0).contains(&ahead),
                "Well mote must sit in front of the player, ahead={ahead}"
            );
            assert!(
                (p.x - anchor.x).abs() <= 5.0,
                "Well mote must stay near the view centre line, dx={}",
                p.x - anchor.x
            );
        }
    }
}
