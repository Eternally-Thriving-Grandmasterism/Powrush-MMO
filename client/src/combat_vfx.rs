//! COMBAT-VFX-WEAPON-1 — the equipped weapon shows in the hero's right hand, wears its Conquer Online-style
//! Temper +N glow, and every strike sweeps a slash arc; a landed hit bursts sparks on the foe.
//! Presentation only: reads the equip slot (named find or crafted gear), the Temper map, `CombatState::strikes`
//! and the foes' damage counters. Never writes combat state, never reads or blocks input, adds no player text.
//! Emissive meshes only (no extra lights), so Low / Medium / High stay crisp and fast.

use bevy::asset::RenderAssetUsages;
use bevy::ecs::system::SystemParam;
use bevy::light::NotShadowCaster;
use bevy::mesh::PrimitiveTopology;
use bevy::prelude::*;

use crate::combat_core::{fight_home, CombatState, Predator};
use crate::droid::{Droid, DroidState};
use crate::forge::CraftedGear;
use crate::hex_travel::HexTravelState;
use crate::human_presence::{HumanPresence, SoftPresence};
use crate::loot_drops::FoundFinds;
use crate::loot_plus::{equipped_gear_name, LootPlusState};

/// The licensed rig's right wrist bone (ko-traveler.glb).
pub const RIGHT_WRIST: &str = "Wrist.R";
/// The wrist bone's ancestors carry a x100 scale; the held root cancels it so the weapon is sized in metres.
pub const BONE_SCALE_FIX: f32 = 0.01;
/// Right-hand grip for the capsule fallback body, in player-root space (root sits at hip height).
pub const FALLBACK_GRIP: Vec3 = Vec3::new(0.36, -0.36, 0.08);

pub const SWING_SECS: f32 = 0.30;
pub const ARC_SECS: f32 = 0.24;
pub const SPARK_SECS: f32 = 0.30;
pub const SPARK_COUNT: usize = 8;

/// Conquer Online-style glow tiers by Temper +N.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GlowTier {
    /// +0: clean forged steel, warm gold hilt, no aura.
    Plain,
    /// +1..+2: molten gold / amber edge sheen and a subtle golden shimmer.
    Molten,
    /// +3..+4: vibrant logo-orange / bright gold blade aura.
    Blazing,
    /// +5..+9: regal royal purple into rare ruby-gold radiant aura.
    Regal,
}

pub fn glow_tier(plus: u8) -> GlowTier {
    match plus {
        0 => GlowTier::Plain,
        1 | 2 => GlowTier::Molten,
        3 | 4 => GlowTier::Blazing,
        _ => GlowTier::Regal,
    }
}

/// Blade edge colour per tier.
pub fn blade_color(tier: GlowTier) -> [f32; 3] {
    match tier {
        GlowTier::Plain => [0.86, 0.90, 0.97],
        GlowTier::Molten => [1.0, 0.74, 0.26],
        GlowTier::Blazing => [1.0, 0.52, 0.10],
        GlowTier::Regal => [0.66, 0.30, 1.0],
    }
}

/// Aura shell colour per tier (Regal mixes ruby into royal purple).
pub fn aura_color(tier: GlowTier) -> [f32; 3] {
    match tier {
        GlowTier::Plain => [0.0, 0.0, 0.0],
        GlowTier::Molten => [1.0, 0.70, 0.20],
        GlowTier::Blazing => [1.0, 0.48, 0.06],
        GlowTier::Regal => [0.78, 0.26, 0.92],
    }
}

/// Slash arc tint per tier; +0 sweeps a bright steel-white arc.
pub fn arc_color(tier: GlowTier) -> [f32; 3] {
    match tier {
        GlowTier::Plain => [0.92, 0.96, 1.0],
        t => aura_color(t),
    }
}

/// Blade emissive strength per tier.
pub fn blade_emissive(tier: GlowTier) -> f32 {
    match tier {
        GlowTier::Plain => 0.35,
        GlowTier::Molten => 1.6,
        GlowTier::Blazing => 3.0,
        GlowTier::Regal => 3.6,
    }
}

/// Aura shell opacity per tier (0 = no aura at +0).
pub fn aura_alpha(tier: GlowTier) -> f32 {
    match tier {
        GlowTier::Plain => 0.0,
        GlowTier::Molten => 0.22,
        GlowTier::Blazing => 0.38,
        GlowTier::Regal => 0.50,
    }
}

/// Aura shell girth multiplier per tier.
pub fn aura_girth(tier: GlowTier) -> f32 {
    match tier {
        GlowTier::Plain => 1.0,
        GlowTier::Molten => 1.6,
        GlowTier::Blazing => 2.1,
        GlowTier::Regal => 2.6,
    }
}

/// Orbiting shimmer motes per tier.
pub fn mote_count(tier: GlowTier) -> usize {
    match tier {
        GlowTier::Plain => 0,
        GlowTier::Molten => 2,
        GlowTier::Blazing => 3,
        GlowTier::Regal => 5,
    }
}

pub const GOLD: [f32; 3] = [1.0, 0.76, 0.22];

/// The equipped weapon's shape: the Forged Blade is a straight sword; named finds keep a blade silhouette
/// with their own head (hook, pick, crate head, spindle, loom bar).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeaponShape {
    Sword,
    Hook,
    Pick,
    Crate,
    Spindle,
    Bar,
}

pub fn weapon_shape(name: &str) -> WeaponShape {
    match name {
        "Yard-Worn Tend Hook" | "Bookkeeper's Hook" => WeaponShape::Hook,
        "Steady Climate Pick" => WeaponShape::Pick,
        "Dawn-Fair Lane Crate" => WeaponShape::Crate,
        "Neighbour's Mend Spindle" => WeaponShape::Spindle,
        "Quiet Harmony Loom" => WeaponShape::Bar,
        _ => WeaponShape::Sword,
    }
}

/// What the hand holds right now: equipped gear shape and its Temper +N (None = empty hand).
pub fn held_weapon(
    finds: Option<&FoundFinds>,
    crafted: Option<&CraftedGear>,
    plus: Option<&LootPlusState>,
) -> Option<(WeaponShape, u8)> {
    let name = equipped_gear_name(finds, crafted)?;
    Some((weapon_shape(name), plus.map_or(0, |p| p.temper_of(name))))
}

/// Swing angle (radians) over the strike: windup back, fast slash through, return to rest.
pub fn swing_angle(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let back = -1.15;
    let through = 1.35;
    if t < 0.22 {
        let k = t / 0.22;
        back * (k * k * (3.0 - 2.0 * k))
    } else if t < 0.58 {
        let k = (t - 0.22) / 0.36;
        let k = 1.0 - (1.0 - k) * (1.0 - k);
        back + (through - back) * k
    } else {
        let k = (t - 0.58) / 0.42;
        let k = k * k * (3.0 - 2.0 * k);
        through * (1.0 - k)
    }
}

/// Slash arc fade: bright at once, gone by the end.
/// Slash arc fade: full brightness through the first 60% of its life, then a clean fade-out.
pub fn arc_alpha(age: f32) -> f32 {
    let t = (age / ARC_SECS).clamp(0.0, 1.0);
    let k = ((1.0 - t) / 0.4).clamp(0.0, 1.0);
    k * 0.9
}

pub fn arc_scale(age: f32) -> f32 {
    let t = (age / ARC_SECS).clamp(0.0, 1.0);
    0.75 + 0.35 * (1.0 - (1.0 - t) * (1.0 - t))
}

/// Spark travel and fade.
/// Spark fade: bright through the first 60% of the burst, then a clean fade-out.
pub fn spark_alpha(age: f32) -> f32 {
    let t = (age / SPARK_SECS).clamp(0.0, 1.0);
    ((1.0 - t) / 0.4).clamp(0.0, 1.0)
}

pub fn spark_reach(age: f32) -> f32 {
    let t = (age / SPARK_SECS).clamp(0.0, 1.0);
    0.95 * (1.0 - (1.0 - t).powi(3))
}

/// Radial spark directions (world space), biased upward and outward.
pub fn spark_dir(k: usize, n: usize) -> Vec3 {
    let a = k as f32 / n.max(1) as f32 * std::f32::consts::TAU + 0.35;
    let up = 0.25 + 0.55 * ((k * 7 % 5) as f32 / 4.0);
    Vec3::new(a.cos(), up, a.sin()).normalize_or_zero()
}

#[derive(Component)]
pub struct HeldWeapon {
    pub shape: WeaponShape,
    pub tier: GlowTier,
}

#[derive(Component)]
pub struct WeaponSwing {
    pub age: f32,
}

/// Rest orientation of the weapon in its parent's space, captured on the first posed frame.
#[derive(Component)]
pub struct WeaponRest(pub Quat);

#[derive(Component)]
pub struct WeaponAura;

#[derive(Component)]
pub struct WeaponMote {
    pub k: usize,
}

#[derive(Component)]
pub struct SlashArc {
    pub age: f32,
}

#[derive(Component)]
pub struct HitSpark {
    pub age: f32,
    pub origin: Vec3,
    pub dir: Vec3,
}

#[derive(Resource, Default)]
pub struct CombatVfxWatch {
    pub strikes: Option<u32>,
    pub predator_taken: Option<u32>,
    pub droid_taken: Option<u32>,
    pub held: Option<(WeaponShape, u8)>,
    pub synced: bool,
}

#[derive(Resource, Default)]
pub struct CombatVfxAssets {
    ready: bool,
    blade: Handle<Mesh>,
    aura: Handle<Mesh>,
    guard: Handle<Mesh>,
    grip: Handle<Mesh>,
    pommel: Handle<Mesh>,
    mote: Handle<Mesh>,
    heads: [Handle<Mesh>; 5],
    arc: Handle<Mesh>,
    spark: Handle<Mesh>,
    steel: Handle<StandardMaterial>,
    gold: Handle<StandardMaterial>,
    grip_mat: Handle<StandardMaterial>,
    blade_tier: [Handle<StandardMaterial>; 4],
    aura_tier: [Handle<StandardMaterial>; 4],
    mote_tier: [Handle<StandardMaterial>; 4],
    arc_tier: [Handle<StandardMaterial>; 4],
    spark_mat: Handle<StandardMaterial>,
}

fn tier_index(t: GlowTier) -> usize {
    match t {
        GlowTier::Plain => 0,
        GlowTier::Molten => 1,
        GlowTier::Blazing => 2,
        GlowTier::Regal => 3,
    }
}

// ---------- mesh building ----------

struct Builder {
    pos: Vec<[f32; 3]>,
    idx: Vec<u32>,
}

impl Builder {
    fn new() -> Self {
        Self { pos: Vec::new(), idx: Vec::new() }
    }

    fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3) {
        let base = self.pos.len() as u32;
        for p in [a, b, c, d] {
            self.pos.push(p.to_array());
        }
        self.idx.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3) {
        let base = self.pos.len() as u32;
        for p in [a, b, c] {
            self.pos.push(p.to_array());
        }
        self.idx.extend_from_slice(&[base, base + 1, base + 2]);
    }

    /// A box between two opposite corners.
    fn boxed(&mut self, lo: Vec3, hi: Vec3) {
        let (a, b) = (lo, hi);
        self.quad(Vec3::new(a.x, a.y, b.z), Vec3::new(b.x, a.y, b.z), Vec3::new(b.x, b.y, b.z), Vec3::new(a.x, b.y, b.z));
        self.quad(Vec3::new(b.x, a.y, a.z), Vec3::new(a.x, a.y, a.z), Vec3::new(a.x, b.y, a.z), Vec3::new(b.x, b.y, a.z));
        self.quad(Vec3::new(b.x, a.y, b.z), Vec3::new(b.x, a.y, a.z), Vec3::new(b.x, b.y, a.z), Vec3::new(b.x, b.y, b.z));
        self.quad(Vec3::new(a.x, a.y, a.z), Vec3::new(a.x, a.y, b.z), Vec3::new(a.x, b.y, b.z), Vec3::new(a.x, b.y, a.z));
        self.quad(Vec3::new(a.x, b.y, b.z), Vec3::new(b.x, b.y, b.z), Vec3::new(b.x, b.y, a.z), Vec3::new(a.x, b.y, a.z));
        self.quad(Vec3::new(a.x, a.y, a.z), Vec3::new(b.x, a.y, a.z), Vec3::new(b.x, a.y, b.z), Vec3::new(a.x, a.y, b.z));
    }

    /// A prism along +Y with a diamond cross-section, tapering to a point over `tip` metres (0 = flat end).
    fn diamond_prism(&mut self, y0: f32, y1: f32, w0: f32, t0: f32, tip: f32) {
        let ring = |y: f32, w: f32, t: f32| {
            [Vec3::new(w, y, 0.0), Vec3::new(0.0, y, t), Vec3::new(-w, y, 0.0), Vec3::new(0.0, y, -t)]
        };
        let a = ring(y0, w0, t0);
        if tip <= 0.001 {
            let b = ring(y1, w0, t0);
            for k in 0..4 {
                let n = (k + 1) % 4;
                self.quad(a[k], a[n], b[n], b[k]);
            }
            self.quad(b[0], b[1], b[2], b[3]);
        } else {
            let ym = y1 - tip;
            let b = ring(ym, w0 * 0.82, t0 * 0.82);
            for k in 0..4 {
                let n = (k + 1) % 4;
                self.quad(a[k], a[n], b[n], b[k]);
                self.tri(b[k], b[n], Vec3::new(0.0, y1, 0.0));
            }
        }
        self.quad(a[3], a[2], a[1], a[0]);
    }

    fn build(self) -> Mesh {
        // Flat-shaded and non-indexed: every face keeps its own crisp normal.
        let pos: Vec<[f32; 3]> = self.idx.iter().map(|&i| self.pos[i as usize]).collect();
        let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
        m.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
        m.compute_flat_normals();
        m
    }
}

/// Blade along +Y from the guard: bevelled diamond section, tapered point.
pub fn blade_mesh() -> Mesh {
    let mut b = Builder::new();
    b.diamond_prism(0.07, 1.02, 0.062, 0.02, 0.17);
    b.build()
}

/// Aura shell: the blade's silhouette swollen around it.
pub fn aura_mesh() -> Mesh {
    let mut b = Builder::new();
    b.diamond_prism(0.05, 1.10, 0.07, 0.045, 0.19);
    b.build()
}

pub fn guard_mesh() -> Mesh {
    let mut b = Builder::new();
    b.boxed(Vec3::new(-0.17, 0.035, -0.032), Vec3::new(0.17, 0.075, 0.032));
    b.build()
}

pub fn grip_mesh() -> Mesh {
    let mut b = Builder::new();
    b.diamond_prism(-0.17, 0.035, 0.024, 0.024, 0.0);
    b.build()
}

pub fn pommel_mesh() -> Mesh {
    let mut b = Builder::new();
    b.boxed(Vec3::new(-0.036, -0.215, -0.036), Vec3::new(0.036, -0.165, 0.036));
    b.build()
}

pub fn mote_mesh() -> Mesh {
    let mut b = Builder::new();
    b.boxed(Vec3::splat(-0.028), Vec3::splat(0.028));
    b.build()
}

/// Head pieces for named-find shapes, placed at the blade tip.
pub fn head_mesh(shape: WeaponShape) -> Mesh {
    let mut b = Builder::new();
    match shape {
        WeaponShape::Hook => {
            b.boxed(Vec3::new(-0.02, 0.95, -0.025), Vec3::new(0.26, 1.02, 0.025));
            b.boxed(Vec3::new(0.20, 0.80, -0.025), Vec3::new(0.26, 1.02, 0.025));
        }
        WeaponShape::Pick => {
            b.boxed(Vec3::new(-0.30, 0.93, -0.028), Vec3::new(0.30, 1.0, 0.028));
        }
        WeaponShape::Crate => {
            b.boxed(Vec3::new(-0.13, 0.86, -0.10), Vec3::new(0.13, 1.08, 0.10));
        }
        WeaponShape::Spindle => {
            b.diamond_prism(0.70, 1.04, 0.11, 0.11, 0.17);
        }
        WeaponShape::Bar | WeaponShape::Sword => {
            b.boxed(Vec3::new(-0.20, 0.93, -0.03), Vec3::new(0.20, 1.0, 0.03));
        }
    }
    b.build()
}

/// Crescent slash: a flat ring sector in the XZ plane opening toward +Z, spanning ~150 degrees.
pub fn arc_mesh() -> Mesh {
    let mut b = Builder::new();
    let segs = 22;
    let span = 2.6_f32;
    let (r_in, r_out) = (1.08, 1.55);
    for s in 0..segs {
        let a0 = -span / 2.0 + span * s as f32 / segs as f32;
        let a1 = -span / 2.0 + span * (s + 1) as f32 / segs as f32;
        let taper = |a: f32| 1.0 - 0.75 * (a / (span / 2.0)).abs().powi(2);
        let p = |a: f32, r: f32| Vec3::new(a.sin() * r, 0.0, a.cos() * r);
        let i0 = r_out - (r_out - r_in) * taper(a0);
        let i1 = r_out - (r_out - r_in) * taper(a1);
        b.quad(p(a0, i0), p(a0, r_out), p(a1, r_out), p(a1, i1));
    }
    b.build()
}

/// Spark shard: a thin streak along +Z.
pub fn spark_mesh() -> Mesh {
    let mut b = Builder::new();
    b.boxed(Vec3::new(-0.035, -0.035, 0.0), Vec3::new(0.035, 0.035, 0.38));
    b.build()
}

fn unlit(color: [f32; 3], emissive: f32, alpha: f32, add: bool) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgb(color[0], color[1], color[2]).with_alpha(alpha),
        emissive: LinearRgba::rgb(color[0] * emissive, color[1] * emissive, color[2] * emissive),
        unlit: true,
        alpha_mode: if alpha < 1.0 {
            if add { AlphaMode::Add } else { AlphaMode::Blend }
        } else {
            AlphaMode::Opaque
        },
        cull_mode: None,
        double_sided: true,
        ..default()
    }
}

fn lit(color: [f32; 3], emissive: f32, metallic: f32) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgb(color[0], color[1], color[2]),
        emissive: LinearRgba::rgb(color[0] * emissive, color[1] * emissive, color[2] * emissive),
        metallic,
        perceptual_roughness: 0.35,
        ..default()
    }
}

fn prepare_assets(
    mut a: ResMut<CombatVfxAssets>,
    meshes: Option<ResMut<Assets<Mesh>>>,
    mats: Option<ResMut<Assets<StandardMaterial>>>,
) {
    let (Some(mut meshes), Some(mut mats)) = (meshes, mats) else { return };
    if a.ready {
        return;
    }
    a.blade = meshes.add(blade_mesh());
    a.aura = meshes.add(aura_mesh());
    a.guard = meshes.add(guard_mesh());
    a.grip = meshes.add(grip_mesh());
    a.pommel = meshes.add(pommel_mesh());
    a.mote = meshes.add(mote_mesh());
    a.heads = [
        meshes.add(head_mesh(WeaponShape::Hook)),
        meshes.add(head_mesh(WeaponShape::Pick)),
        meshes.add(head_mesh(WeaponShape::Crate)),
        meshes.add(head_mesh(WeaponShape::Spindle)),
        meshes.add(head_mesh(WeaponShape::Bar)),
    ];
    a.arc = meshes.add(arc_mesh());
    a.spark = meshes.add(spark_mesh());
    a.steel = mats.add(lit([0.80, 0.84, 0.92], 0.25, 0.85));
    a.gold = mats.add(lit(GOLD, 0.9, 0.7));
    a.grip_mat = mats.add(lit([0.20, 0.13, 0.30], 0.05, 0.1));
    let tiers = [GlowTier::Plain, GlowTier::Molten, GlowTier::Blazing, GlowTier::Regal];
    for (i, t) in tiers.iter().enumerate() {
        a.blade_tier[i] = mats.add(lit(blade_color(*t), blade_emissive(*t), 0.8));
        a.aura_tier[i] = mats.add(unlit(aura_color(*t), 2.4, aura_alpha(*t).max(0.001), true));
        let mote = if *t == GlowTier::Regal { [1.0, 0.62, 0.30] } else { aura_color(*t) };
        a.mote_tier[i] = mats.add(unlit(mote, 4.0, 1.0, false));
        a.arc_tier[i] = mats.add(unlit(arc_color(*t), 3.2, 0.85, true));
    }
    a.spark_mat = mats.add(unlit([1.0, 0.86, 0.45], 5.0, 1.0, false));
    a.ready = true;
}

fn head_index(shape: WeaponShape) -> Option<usize> {
    match shape {
        WeaponShape::Sword => None,
        WeaponShape::Hook => Some(0),
        WeaponShape::Pick => Some(1),
        WeaponShape::Crate => Some(2),
        WeaponShape::Spindle => Some(3),
        WeaponShape::Bar => Some(4),
    }
}

/// The player's own right wrist: a descendant of the player root (townsfolk rigs share the bone names).
fn player_wrist(root: Entity, children: &Query<&Children>, names: &Query<&Name>) -> Option<Entity> {
    children
        .iter_descendants(root)
        .find(|&e| names.get(e).is_ok_and(|n| n.as_str() == RIGHT_WRIST))
}

// ---------- systems ----------

#[derive(SystemParam)]
struct WeaponScene<'w, 's> {
    roots: Query<'w, 's, Entity, With<HumanPresence>>,
    children: Query<'w, 's, &'static Children>,
    names: Query<'w, 's, &'static Name>,
    held: Query<'w, 's, Entity, With<HeldWeapon>>,
    held_parents: Query<'w, 's, &'static ChildOf, With<HeldWeapon>>,
}

type MotePose<'a> = (&'a WeaponMote, &'a mut Transform);

type HeldPose<'a> = (Entity, &'a mut Transform, &'a mut WeaponSwing, Option<&'a WeaponRest>, &'a ChildOf);

type BodyQuery<'w, 's> = Query<'w, 's, &'static Transform, (With<HumanPresence>, Without<HeldWeapon>)>;

#[derive(SystemParam)]
struct StrikeScene<'w, 's> {
    swings: Query<'w, 's, &'static mut WeaponSwing>,
    held: Query<'w, 's, &'static HeldWeapon>,
    body: BodyQuery<'w, 's>,
    arcs: Query<'w, 's, Entity, With<SlashArc>>,
}

#[derive(SystemParam)]
struct FoeScene<'w, 's> {
    foes: Query<'w, 's, &'static GlobalTransform, With<Predator>>,
    droids: Query<'w, 's, &'static GlobalTransform, With<Droid>>,
}

#[derive(SystemParam)]
pub struct GearRead<'w> {
    finds: Option<Res<'w, FoundFinds>>,
    crafted: Option<Res<'w, CraftedGear>>,
    plus: Option<Res<'w, LootPlusState>>,
}

/// Spawns / rebuilds / removes the held weapon so it always matches the equipped gear and its Temper +N.
fn sync_held_weapon(
    mut commands: Commands,
    assets: Res<CombatVfxAssets>,
    gear: GearRead,
    mut watch: ResMut<CombatVfxWatch>,
    scene: WeaponScene,
) {
    let WeaponScene { roots, children, names, held, held_parents } = scene;
    if !assets.ready {
        return;
    }
    let want = held_weapon(gear.finds.as_deref(), gear.crafted.as_deref(), gear.plus.as_deref());
    let existing: Vec<Entity> = held.iter().collect();
    let wrist_now = roots.iter().next().and_then(|root| player_wrist(root, &children, &names));
    let on_fallback = held_parents.iter().any(|c| roots.get(c.parent()).is_ok());
    let reattach = on_fallback && wrist_now.is_some();
    if watch.synced && want == watch.held && !reattach && (want.is_none() || !existing.is_empty()) {
        return;
    }
    for e in existing {
        commands.entity(e).despawn();
    }
    watch.held = want;
    watch.synced = true;
    let Some((shape, plus)) = want else { return };
    let Some(root) = roots.iter().next() else { return };
    let wrist = player_wrist(root, &children, &names);
    let tier = glow_tier(plus);
    let ti = tier_index(tier);
    let (parent, tf) = match wrist {
        Some(w) => (w, Transform::from_scale(Vec3::splat(BONE_SCALE_FIX))),
        None => (root, Transform::from_translation(FALLBACK_GRIP)),
    };
    let weapon = commands
        .spawn((
            HeldWeapon { shape, tier },
            WeaponSwing { age: SWING_SECS },
            tf,
            Visibility::default(),
            Name::new("HeldWeapon"),
            ChildOf(parent),
        ))
        .id();
    commands.entity(weapon).with_children(|w| {
        w.spawn((Mesh3d(assets.blade.clone()), MeshMaterial3d(assets.blade_tier[ti].clone()), Transform::default(), NotShadowCaster, Name::new("WeaponBlade")));
        w.spawn((Mesh3d(assets.guard.clone()), MeshMaterial3d(assets.gold.clone()), Transform::default(), NotShadowCaster, Name::new("WeaponGuard")));
        w.spawn((Mesh3d(assets.grip.clone()), MeshMaterial3d(assets.grip_mat.clone()), Transform::default(), NotShadowCaster, Name::new("WeaponGrip")));
        w.spawn((Mesh3d(assets.pommel.clone()), MeshMaterial3d(assets.gold.clone()), Transform::default(), NotShadowCaster, Name::new("WeaponPommel")));
        if let Some(h) = head_index(shape) {
            w.spawn((Mesh3d(assets.heads[h].clone()), MeshMaterial3d(assets.steel.clone()), Transform::default(), NotShadowCaster, Name::new("WeaponHead")));
        }
        if tier != GlowTier::Plain {
            let g = aura_girth(tier);
            w.spawn((
                WeaponAura,
                Mesh3d(assets.aura.clone()),
                MeshMaterial3d(assets.aura_tier[ti].clone()),
                Transform::from_scale(Vec3::new(g, 1.04, g)),
                NotShadowCaster,
                Name::new("WeaponAura"),
            ));
            for k in 0..mote_count(tier) {
                w.spawn((
                    WeaponMote { k },
                    Mesh3d(assets.mote.clone()),
                    MeshMaterial3d(assets.mote_tier[ti].clone()),
                    Transform::default(),
                    NotShadowCaster,
                    Name::new("WeaponMote"),
                ));
            }
        }
    });
}

fn player_forward(body: &BodyQuery) -> Vec3 {
    body.iter().next().map_or(Vec3::NEG_Z, |t| {
        let f = t.rotation * Vec3::Z;
        Vec3::new(f.x, 0.0, f.z).normalize_or(Vec3::NEG_Z)
    })
}

/// Every allowed strike (hit or whiff, Prowler or Sentry) starts the swing and sweeps a slash arc ahead.
fn strike_vfx(
    mut commands: Commands,
    assets: Res<CombatVfxAssets>,
    combat: Option<Res<CombatState>>,
    presence: Option<Res<SoftPresence>>,
    mut watch: ResMut<CombatVfxWatch>,
    mut scene: StrikeScene,
) {
    let (Some(combat), Some(presence)) = (combat, presence) else { return };
    let prev = watch.strikes.replace(combat.strikes);
    let Some(prev) = prev else { return };
    if prev == combat.strikes || !assets.ready {
        return;
    }
    for mut s in &mut scene.swings {
        s.age = 0.0;
    }
    for e in &scene.arcs {
        commands.entity(e).despawn();
    }
    let tier = scene.held.iter().next().map_or(GlowTier::Plain, |h| h.tier);
    let fwd = player_forward(&scene.body);
    let yaw = fwd.x.atan2(fwd.z);
    let at = presence.position + fwd * 0.35 + Vec3::Y * 0.15;
    commands.spawn((
        SlashArc { age: 0.0 },
        Mesh3d(assets.arc.clone()),
        MeshMaterial3d(assets.arc_tier[tier_index(tier)].clone()),
        Transform::from_translation(at).with_rotation(Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-0.35)),
        NotShadowCaster,
        Name::new("SlashArc"),
    ));
}

/// A landed hit on the Prowler or the Sentry bursts sparks at the foe.
fn hit_sparks(
    mut commands: Commands,
    assets: Res<CombatVfxAssets>,
    combat: Option<Res<CombatState>>,
    droid: Option<Res<DroidState>>,
    travel: Option<Res<HexTravelState>>,
    mut watch: ResMut<CombatVfxWatch>,
    scene: FoeScene,
) {
    let FoeScene { foes, droids } = &scene;
    if !assets.ready {
        return;
    }
    let mut bursts: Vec<Vec3> = Vec::new();
    if let Some(c) = combat.as_deref() {
        let prev = watch.predator_taken.replace(c.predator_taken);
        if prev.is_some_and(|p| c.predator_taken > p) {
            let at = foes.iter().next().map(|g| g.translation()).or_else(|| {
                travel.as_deref().map(|t| {
                    let h = fight_home(t.current);
                    Vec3::new(h[0], 0.0, h[1])
                })
            });
            if let Some(p) = at {
                bursts.push(p + Vec3::Y * 0.9);
            }
        }
    }
    if let Some(d) = droid.as_deref() {
        let prev = watch.droid_taken.replace(d.taken);
        if prev.is_some_and(|p| d.taken > p) {
            let at = droids
                .iter()
                .next()
                .map(|g| g.translation())
                .unwrap_or(Vec3::new(crate::droid::DROID_HOME[0], 0.0, crate::droid::DROID_HOME[1]));
            bursts.push(at + Vec3::Y * 0.9);
        }
    }
    for origin in bursts {
        for k in 0..SPARK_COUNT {
            let dir = spark_dir(k, SPARK_COUNT);
            commands.spawn((
                HitSpark { age: 0.0, origin, dir },
                Mesh3d(assets.spark.clone()),
                MeshMaterial3d(assets.spark_mat.clone()),
                Transform::from_translation(origin).with_rotation(Quat::from_rotation_arc(Vec3::Z, dir)),
                NotShadowCaster,
                Name::new("HitSpark"),
            ));
        }
    }
}

/// Holds the weapon in a ready carry aligned to the player's facing, and plays the swing on a strike.
fn pose_held_weapon(
    time: Res<Time>,
    mut commands: Commands,
    body: Query<&GlobalTransform, (With<HumanPresence>, Without<HeldWeapon>)>,
    parents: Query<&GlobalTransform, Without<HeldWeapon>>,
    mut held: Query<HeldPose, With<HeldWeapon>>,
    mut motes: Query<MotePose, (Without<HeldWeapon>, Without<HumanPresence>)>,
) {
    let dt = time.delta_secs();
    let now = time.elapsed_secs();
    let Some(root) = body.iter().next() else { return };
    let (_, root_rot, _) = root.to_scale_rotation_translation();
    let f = root_rot * Vec3::Z;
    let fwd = Vec3::new(f.x, 0.0, f.z).normalize_or(Vec3::NEG_Z);
    let right = fwd.cross(Vec3::Y).normalize_or(Vec3::X);
    // Ready carry: blade forward, angled out to the weapon side and slightly up, so the full blade,
    // guard and glow read from the high Conquer Online-style camera (a blade held upright foreshortens to a blob).
    let carry = Quat::from_rotation_arc(Vec3::Y, (fwd * 0.80 + right * 0.48 + Vec3::Y * 0.22).normalize());
    for (e, mut tf, mut swing, rest, parent) in &mut held {
        swing.age = (swing.age + dt).min(SWING_SECS);
        let Some(p) = parents.get(parent.parent()).ok() else { continue };
        let (_, prot, _) = p.to_scale_rotation_translation();
        let rest_rot = match rest {
            Some(r) => r.0,
            None => {
                let r = prot.inverse() * carry;
                commands.entity(e).insert(WeaponRest(r));
                r
            }
        };
        let ang = swing_angle(swing.age / SWING_SECS);
        // Horizontal slash about the world up axis, expressed in parent space, so the sweep reads
        // from the high play camera.
        let axis_local = (prot.inverse() * Vec3::Y).normalize_or(Vec3::Y);
        tf.rotation = Quat::from_axis_angle(axis_local, ang) * rest_rot;
    }
    for (m, mut tf) in &mut motes {
        let a = now * 2.4 + m.k as f32 * std::f32::consts::TAU / 5.0;
        let y = 0.25 + 0.6 * (0.5 + 0.5 * (now * 1.7 + m.k as f32).sin());
        tf.translation = Vec3::new(a.cos() * 0.16, y, a.sin() * 0.16);
        tf.rotation = Quat::from_rotation_y(a);
    }
}

fn fade_arcs(
    time: Res<Time>,
    mut commands: Commands,
    mats: Option<ResMut<Assets<StandardMaterial>>>,
    mut arcs: Query<(Entity, &mut SlashArc, &mut Transform, &MeshMaterial3d<StandardMaterial>)>,
) {
    let Some(mut mats) = mats else { return };
    for (e, mut arc, mut tf, mat) in &mut arcs {
        arc.age += time.delta_secs();
        if arc.age >= ARC_SECS {
            commands.entity(e).despawn();
            continue;
        }
        let s = arc_scale(arc.age);
        tf.scale = Vec3::new(s, 1.0, s);
        if let Some(mut m) = mats.get_mut(&mat.0) {
            m.base_color.set_alpha(arc_alpha(arc.age));
        }
    }
}

fn fade_sparks(
    time: Res<Time>,
    mut commands: Commands,
    mut sparks: Query<(Entity, &mut HitSpark, &mut Transform)>,
) {
    for (e, mut s, mut tf) in &mut sparks {
        s.age += time.delta_secs();
        if s.age >= SPARK_SECS {
            commands.entity(e).despawn();
            continue;
        }
        tf.translation = s.origin + s.dir * spark_reach(s.age);
        let k = spark_alpha(s.age).max(0.05);
        tf.scale = Vec3::new(k, k, 0.6 + 0.8 * k);
    }
}

pub struct CombatVfxPlugin;

impl Plugin for CombatVfxPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CombatVfxAssets>()
            .init_resource::<CombatVfxWatch>()
            .add_systems(Update, (prepare_assets, sync_held_weapon, strike_vfx, hit_sparks, pose_held_weapon, fade_arcs, fade_sparks).chain());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::forge::FORGED_BLADE;
    use std::time::Duration;

    fn tick(app: &mut App, dt: f32) {
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(dt)));
        app.update();
    }

    fn app_with() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(Duration::ZERO))
            .init_resource::<CombatState>()
            .init_resource::<SoftPresence>()
            .init_resource::<CraftedGear>()
            .init_resource::<FoundFinds>()
            .init_resource::<LootPlusState>()
            .init_resource::<HexTravelState>()
            .add_plugins(CombatVfxPlugin);
        app.world_mut().spawn((HumanPresence, Transform::from_xyz(0.0, 0.9, 0.0), Visibility::default()));
        app.update();
        app
    }

    fn count<C: Component>(app: &mut App) -> usize {
        app.world_mut().query_filtered::<Entity, With<C>>().iter(app.world()).count()
    }

    fn equip_forged(app: &mut App, plus: u8) {
        {
            let mut g = app.world_mut().resource_mut::<CraftedGear>();
            if g.count(FORGED_BLADE) == 0 {
                g.add(FORGED_BLADE);
            }
            g.equip(FORGED_BLADE);
        }
        app.world_mut().resource_mut::<LootPlusState>().gear_temper.insert(FORGED_BLADE.to_string(), plus);
    }

    fn held(app: &mut App) -> Option<HeldWeapon> {
        let mut q = app.world_mut().query::<&HeldWeapon>();
        q.iter(app.world()).next().map(|h| HeldWeapon { shape: h.shape, tier: h.tier })
    }

    #[test]
    fn cvw1_held_weapon_spawns_tracks_equipped_gear_and_temper_and_clears_when_unequipped() {
        let mut app = app_with();
        tick(&mut app, 0.016);
        assert_eq!(count::<HeldWeapon>(&mut app), 0, "empty hand before any gear is equipped");
        equip_forged(&mut app, 0);
        tick(&mut app, 0.016);
        let h = held(&mut app).expect("equipped Forged Blade shows in hand");
        assert_eq!((h.shape, h.tier), (WeaponShape::Sword, GlowTier::Plain));
        assert_eq!(count::<WeaponAura>(&mut app), 0, "+0 wears no aura");
        // The held root hangs off the player (capsule fallback here: no rig loaded in tests).
        let root = app.world_mut().query_filtered::<Entity, With<HumanPresence>>().single(app.world()).unwrap();
        let parent = app.world_mut().query_filtered::<&ChildOf, With<HeldWeapon>>().single(app.world()).unwrap().parent();
        assert_eq!(parent, root);
        // Upgrade +0 -> +5: the same hand now wears the regal glow.
        equip_forged(&mut app, 5);
        tick(&mut app, 0.016);
        assert_eq!(held(&mut app).map(|h| h.tier), Some(GlowTier::Regal));
        assert_eq!(count::<HeldWeapon>(&mut app), 1, "rebuild never stacks weapons");
        assert_eq!(count::<WeaponAura>(&mut app), 1);
        assert_eq!(count::<WeaponMote>(&mut app), mote_count(GlowTier::Regal));
        // Named find equipped instead: its own silhouette.
        app.world_mut().resource_mut::<CraftedGear>().equipped = None;
        {
            let mut f = app.world_mut().resource_mut::<FoundFinds>();
            let name = shared::temper::NAMED_FINDS[3].name;
            f.names.push(name);
            assert!(f.equip_named(name));
        }
        tick(&mut app, 0.016);
        assert_eq!(held(&mut app).map(|h| h.shape), Some(WeaponShape::Spindle));
        // Unequip everything: the hand is empty again.
        app.world_mut().resource_mut::<FoundFinds>().equipped = None;
        tick(&mut app, 0.016);
        assert_eq!(count::<HeldWeapon>(&mut app), 0);
        assert_eq!(count::<WeaponAura>(&mut app), 0);
        assert_eq!(count::<WeaponMote>(&mut app), 0);
    }

    #[test]
    fn cvw1_glow_tier_mapping_plus0_plus1_2_plus3_4_plus5_9() {
        assert_eq!(glow_tier(0), GlowTier::Plain);
        for p in [1, 2] {
            assert_eq!(glow_tier(p), GlowTier::Molten, "+{p}");
        }
        for p in [3, 4] {
            assert_eq!(glow_tier(p), GlowTier::Blazing, "+{p}");
        }
        for p in 5..=9 {
            assert_eq!(glow_tier(p), GlowTier::Regal, "+{p}");
        }
        assert_eq!(aura_alpha(GlowTier::Plain), 0.0);
        assert!(aura_alpha(GlowTier::Molten) < aura_alpha(GlowTier::Blazing));
        assert!(aura_alpha(GlowTier::Blazing) < aura_alpha(GlowTier::Regal));
        assert_eq!(mote_count(GlowTier::Plain), 0);
        // Regal palette stays vivid: never brown / beige / mud (every tier colour has a clearly dominant channel).
        for t in [GlowTier::Molten, GlowTier::Blazing, GlowTier::Regal] {
            for c in [blade_color(t), aura_color(t)] {
                let max = c.iter().copied().fold(0.0_f32, f32::max);
                let min = c.iter().copied().fold(1.0_f32, f32::min);
                assert!(max >= 0.9 && max - min >= 0.35, "{t:?} {c:?} is vivid");
            }
        }
        let regal = aura_color(GlowTier::Regal);
        assert!(regal[2] > regal[0] && regal[0] > regal[1], "regal aura is royal purple / ruby");
    }

    #[test]
    fn cvw1_swing_arc_spawns_on_strike_sweeps_forward_and_despawns_clean() {
        let mut app = app_with();
        equip_forged(&mut app, 3);
        tick(&mut app, 0.016);
        tick(&mut app, 0.016);
        assert_eq!(count::<SlashArc>(&mut app), 0);
        app.world_mut().resource_mut::<CombatState>().strikes = 1;
        tick(&mut app, 0.016);
        assert_eq!(count::<SlashArc>(&mut app), 1, "one arc per strike");
        let (tf, arc_parent) = {
            let mut q = app.world_mut().query_filtered::<(&Transform, Option<&ChildOf>), With<SlashArc>>();
            let (t, c) = q.single(app.world()).unwrap();
            (*t, c.is_some())
        };
        assert!(!arc_parent, "arc is a world entity");
        let open = tf.rotation * Vec3::Z;
        assert!(open.z > 0.8, "arc opens along the player's facing (+Z here): {open:?}");
        // Swing started on the held weapon.
        let age = app.world_mut().query::<&WeaponSwing>().single(app.world()).unwrap().age;
        assert!(age < SWING_SECS);
        assert!(swing_angle(0.0).abs() < 1e-6 && swing_angle(1.0).abs() < 1e-6);
        assert!(swing_angle(0.2) < 0.0 && swing_angle(0.58) > 0.0, "windup back, then slash through");
        // A second strike replaces the arc, never stacks.
        app.world_mut().resource_mut::<CombatState>().strikes = 2;
        tick(&mut app, 0.016);
        assert_eq!(count::<SlashArc>(&mut app), 1);
        for _ in 0..40 {
            tick(&mut app, 0.05);
        }
        assert_eq!(count::<SlashArc>(&mut app), 0, "arc despawns after its lifetime");
        const { assert!(ARC_SECS >= 0.18 && ARC_SECS <= 0.28) };
    }

    #[test]
    fn cvw1_hit_sparks_burst_on_landed_hit_and_despawn_clean() {
        let mut app = app_with();
        tick(&mut app, 0.016);
        tick(&mut app, 0.016);
        assert_eq!(count::<HitSpark>(&mut app), 0);
        // A whiff (strike without damage) bursts nothing.
        app.world_mut().resource_mut::<CombatState>().strikes = 1;
        tick(&mut app, 0.016);
        assert_eq!(count::<HitSpark>(&mut app), 0);
        app.world_mut().resource_mut::<CombatState>().predator_taken = 15;
        tick(&mut app, 0.016);
        assert_eq!(count::<HitSpark>(&mut app), SPARK_COUNT, "landed hit bursts the spark shards");
        const { assert!(SPARK_COUNT >= 6 && SPARK_COUNT <= 10) };
        let start: Vec<Vec3> = {
            let mut q = app.world_mut().query::<&HitSpark>();
            q.iter(app.world()).map(|s| s.origin).collect()
        };
        assert!(start.iter().all(|o| o.distance(start[0]) < 1e-5), "all shards leave the same hit point");
        tick(&mut app, 0.1);
        let moved = {
            let mut q = app.world_mut().query::<(&HitSpark, &Transform)>();
            q.iter(app.world()).all(|(s, t)| t.translation.distance(s.origin) > 0.2)
        };
        assert!(moved, "shards expand outward");
        for _ in 0..20 {
            tick(&mut app, 0.05);
        }
        assert_eq!(count::<HitSpark>(&mut app), 0, "sparks despawn after their lifetime, nothing leaks");
        const { assert!(SPARK_SECS >= 0.22 && SPARK_SECS <= 0.35) };
        // Sentry hits burst too.
        app.insert_resource(DroidState { taken: 0, shot_timer: 0.0, down_secs: 0.0 });
        tick(&mut app, 0.016);
        app.world_mut().resource_mut::<DroidState>().taken = 8;
        tick(&mut app, 0.016);
        assert_eq!(count::<HitSpark>(&mut app), SPARK_COUNT);
        for _ in 0..20 {
            tick(&mut app, 0.05);
        }
        assert_eq!(count::<HitSpark>(&mut app), 0);
    }
}
