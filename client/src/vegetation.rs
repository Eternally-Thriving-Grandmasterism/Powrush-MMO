//! CARD VP-VEG-1 — dense vegetation, instanced, LOD by preset.
//!
//! A Sanctuary field of tufts, shrubs, and trees between the yard and the
//! VP-SKY-2 conifer belt. Each part and LOD tier is one mesh and one
//! material. Every plant in that tier clones those handles, which is Bevy's
//! GPU instance batch. The field is not merged into one mesh (that is the
//! distant belt) and it does not add a render node.
//!
//! Density and mesh segments follow [`GraphicsPreset`]. Mobile, Low, and
//! Medium stay under [`CHEAP_INSTANCE_CAP`] and use one coarse mesh per
//! part. High and Ultra are the dense tiers: a finer mesh inside
//! [`VegPlan::near_radius`], the coarse mesh past it. Trunks use the earth
//! pass-through. Ground hues are not retuned.
//!
//! Contact: info@Rathor.ai

use std::f32::consts::TAU;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use shared::local_settings::GraphicsPreset;

use crate::living_practice_loop::SoftPlayerRealm;
use crate::local_settings::LocalSettingsState;
use crate::painterly_mat::{
    paint_height_ramp, painterly_material, painterly_shade, remember_ramp, PainterlyMat,
    PainterlyRampMeshes, PainterlyRole,
};
use crate::painterly_shader::PainterlyMaterial;

/// Plants stay outside this radius so the well, the path stones, and the
/// five yard trees keep the middle of the plate.
pub const YARD_CLEAR: f32 = 8.0;
/// Boot camera (`main` places it at xz `(0, 14)`). The field leaves a pad
/// around that pose so the first frame is not inside a trunk.
pub const CAMERA_XZ: Vec2 = Vec2::new(0.0, 14.0);
pub const CAMERA_CLEAR: f32 = 3.5;
/// CARD AREA-FIXED-1 — Medium's on-plate field trees `(x, z, scale, yaw)`. Index 4 moved from (-5.0787816, 19.00453) to (-4, 20) so it clears SITES[3].
pub const FIELD_TREES: [(f32, f32, f32, f32); 11] = [
    (17.05229, 4.9707484, 1.1020373, 0.6993568),
    (-23.160284, 2.6975183, 1.0499687, 4.6129804),
    (8.546237, 9.991444, 0.9333809, 5.0855203),
    (2.3413286, -24.607092, 1.1062529, 6.27478),
    (-4.0, 20.0, 1.6484184, 2.8240364),
    (19.47901, -2.0900872, 1.2478663, 2.8375225),
    // LEVEL-DRESS-1: the fence tree line along the far edge, out of the lanes. Five keep Medium at the cheap instance cap.
    // YARD-TREES-1: the line alternates tall, short, mid, short, tall (was 0.95..1.08, near-uniform), so it reads as a planted edge, not a fence of copies.
    (-21.0, -25.4, 1.30, 0.4),
    (-12.5, -25.6, 0.82, 1.9),
    (7.5, -25.5, 1.18, 4.4),
    (14.5, -25.3, 0.88, 5.6),
    (21.5, -25.6, 1.35, 0.9),
];
/// Sit just above the yard plate (`y = 0`) and the valley floor (`y = -0.02`).
/// On a lower VP-TERRAIN-1 shelf, [`seated_y`] adds the shelf drop.
const GROUND_LIFT: f32 = 0.03;
/// Trunk prototype height, metres. The canopy base overlaps the top.
pub const TRUNK_HEIGHT: f32 = 1.35;
pub const CANOPY_SIT: f32 = 0.78;
const VEG_SEED: u32 = 0x56E6_1D01;

/// CARD LEVEL-DRESS-1 — a tree is a layered conifer: this many canopy tiers on one trunk, each a smaller copy of the one under it.
pub const CANOPY_TIERS: u32 = 3;
/// CARD LEVEL-DRESS-1 — tier k sits this far (times the plant scale) above the first tier and is this much of its size.
pub const TIER_RISE: [f32; 3] = [0.0, 0.80, 1.45];
pub const TIER_SCALE: [f32; 3] = [1.0, 0.74, 0.50];
/// CARD LEVEL-DRESS-1 — the four walking lanes out of the yard (along the x and z axes: toward the fence and the mountains,
/// back toward the boot camera, and to either side) stay free of plants for this half-width, metres.
pub const LANE_HALF: f32 = 2.6;
/// CARD LEVEL-DRESS-1 — groves sit on these bearings (radians, between the lanes), so plants gather into clumps that frame the view.
pub const GROVE_BEARINGS: [f32; 8] = [0.52, 1.05, 2.09, 2.62, 3.67, 4.19, 5.24, 5.76];
/// CARD LEVEL-DRESS-1 — grove centres repeat outward every GROVE_STEP metres along each bearing; a plant sits within the spread of one.
pub const GROVE_STEP: f32 = 7.0;
pub const GROVE_SPREAD: (f32, f32) = (0.6, 3.6);

/// Mobile, Low, and Medium instance counts stay at or under this.
pub const CHEAP_INSTANCE_CAP: u32 = 96;
/// High and Ultra plant counts are at least this multiple of Medium.
pub const DENSE_MIN_FACTOR: u32 = 4;

/// Tuft / shrub / canopy authored sRGB. [`PainterlyRole::Foliage`] walks
/// these toward valley green. They are not ground hues.
const TUFT_SRGB: [f32; 3] = [0.20, 0.42, 0.18];
const SHRUB_SRGB: [f32; 3] = [0.14, 0.36, 0.16];
pub(crate) const CANOPY_SRGB: [f32; 3] = [0.10, 0.36, 0.20];
/// CARD YARD-TREES-1 — the broadleaf crown: a brighter green, so a stand reads as two species. HEARTWOOD-LOOK-2: a jewel emerald
/// (was lime 0.30, 0.54, 0.13, which read yellow-green against the purple room and the lime meadow); still brighter than the spruce.
const ROUND_SRGB: [f32; 3] = [0.08, 0.56, 0.34];
/// Bark. Earth pass-through, so the hue is the one that ships. LEVEL-DRESS-1 / TREE-UPGRADE-1: deep crimson-mahogany wood (blue over green), never mud brown.
pub(crate) const TRUNK_SRGB: [f32; 3] = [0.30, 0.13, 0.16];
/// TREE-UPGRADE-1: outer radius of the Forge and Ore Vein trim pads in Sanctuary plus clearance margin so no tree crown or shrub overlaps them.
pub const FORGE_PAD_RADIUS: f32 = 2.0;
pub const VEIN_PAD_RADIUS: f32 = crate::ore_vein::OUTCROP_RADIUS;
pub const PROP_CLEAR_MARGIN: f32 = 0.25;
/// TREE-UPGRADE-1: reserved distance switch threshold (metres) for the future distant-tree impostor tier (DISTANT-TREE-SPEC-1).
pub const IMPOSTOR_SWITCH_DISTANCE: f32 = 42.0;

/// What a plant is before it becomes instance parts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VegKind {
    Tuft,
    Shrub,
    Tree,
}

/// One shared mesh. A tree is a trunk plus a canopy.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum VegPart {
    Tuft = 0,
    Shrub = 1,
    Trunk = 2,
    Canopy = 3,
    /// CARD YARD-TREES-1 — a broadleaf crown lobe (a second species beside the layered spruce).
    Round = 4,
}

/// Coarse is the only tier on cheap presets. Fine is the inner ring on
/// High and Ultra. Impostor is reserved for distant trees (DISTANT-TREE-SPEC-1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum VegLodTier {
    Coarse = 0,
    Fine = 1,
    Impostor = 2,
}

/// Preset → density and LOD. Cheap tiers set every `fine_*` count to 0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VegPlan {
    pub tufts: u32,
    pub shrubs: u32,
    pub trees: u32,
    pub fine_tufts: u32,
    pub fine_shrubs: u32,
    pub fine_trees: u32,
    /// Radial segments of the far / cheap prototype.
    pub coarse_segments: u32,
    /// Radial segments of the inner prototype. Equals coarse when `fine_*` is 0.
    pub fine_segments: u32,
    /// Inner ring uses the fine mesh. `0` on cheap tiers.
    pub near_radius: f32,
    /// Outer edge of the field, metres from the yard origin.
    pub reach: f32,
    /// High and Ultra only.
    pub dense: bool,
}

impl VegPlan {
    pub const fn plants(self) -> u32 {
        self.tufts + self.shrubs + self.trees
    }

    /// Tuft and shrub are one instance each. A tree is a trunk plus CANOPY_TIERS canopy tiers (LEVEL-DRESS-1).
    pub const fn instances(self) -> u32 {
        self.tufts + self.shrubs + self.trees * (1 + CANOPY_TIERS)
    }

    pub const fn fine_plants(self) -> u32 {
        self.fine_tufts + self.fine_shrubs + self.fine_trees
    }
}

/// One planted tuft, shrub, or tree.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VegPlant {
    pub kind: VegKind,
    pub lod: VegLodTier,
    pub x: f32,
    pub z: f32,
    pub scale: f32,
    pub yaw: f32,
}

/// One GPU instance. Same [`VegPart`] and [`VegLodTier`] share one mesh.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VegInstance {
    pub part: VegPart,
    pub lod: VegLodTier,
    pub translation: Vec3,
    pub yaw: f32,
    pub scale: f32,
}

/// The batch key. One key is one mesh handle and one material handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct VegBatchKey {
    pub part: VegPart,
    pub lod: VegLodTier,
}

/// Instances that clone one prototype.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VegBatch {
    pub key: VegBatchKey,
    pub indices: Vec<usize>,
}

/// Density and LOD for one graphics preset.
///
/// | Preset | Plants (tuft/shrub/tree) | Fine share | Segments coarse/fine | Reach |
/// |---|---|---|---|---|
/// | Mobile | 16/4/2 | none | 4/4 | 16 |
/// | Low | 24/8/4 | none | 4/4 | 22 |
/// | Medium | 40/12/6 | none | 5/5 | 28 |
/// | High | 280/72/28 | 80/24/8 | 4/8 | 48 |
/// | Ultra | 520/120/48 | 180/48/16 | 5/12 | 64 |
///
/// The tree column is the scatter budget. On-plate solids are [`FIELD_TREES`] on every preset.
pub const fn vegetation_plan(preset: GraphicsPreset) -> VegPlan {
    match preset {
        GraphicsPreset::Mobile => VegPlan {
            tufts: 16,
            shrubs: 4,
            trees: 2,
            fine_tufts: 0,
            fine_shrubs: 0,
            fine_trees: 0,
            coarse_segments: 4,
            fine_segments: 4,
            near_radius: 0.0,
            reach: 16.0,
            dense: false,
        },
        GraphicsPreset::Low => VegPlan {
            tufts: 24,
            shrubs: 8,
            trees: 4,
            fine_tufts: 0,
            fine_shrubs: 0,
            fine_trees: 0,
            coarse_segments: 4,
            fine_segments: 4,
            near_radius: 0.0,
            reach: 22.0,
            dense: false,
        },
        GraphicsPreset::Medium => VegPlan {
            tufts: 40,
            shrubs: 12,
            trees: 6,
            fine_tufts: 0,
            fine_shrubs: 0,
            fine_trees: 0,
            coarse_segments: 5,
            fine_segments: 5,
            near_radius: 0.0,
            reach: 28.0,
            dense: false,
        },
        GraphicsPreset::High => VegPlan {
            tufts: 280,
            shrubs: 72,
            trees: 28,
            fine_tufts: 80,
            fine_shrubs: 24,
            fine_trees: 8,
            coarse_segments: 4,
            fine_segments: 8,
            near_radius: 18.0,
            reach: 48.0,
            dense: true,
        },
        GraphicsPreset::Ultra => VegPlan {
            tufts: 520,
            shrubs: 120,
            trees: 48,
            fine_tufts: 180,
            fine_shrubs: 48,
            fine_trees: 16,
            coarse_segments: 5,
            fine_segments: 12,
            near_radius: 24.0,
            reach: 64.0,
            dense: true,
        },
    }
}

/// Sanctuary only (`None` or `Some(0)`), same gate as the sky backdrop.
pub const fn vegetation_shown(realm: Option<u8>) -> bool {
    matches!(realm, None | Some(0))
}

pub const fn lod_segments(plan: VegPlan, lod: VegLodTier) -> u32 {
    match lod {
        VegLodTier::Coarse => plan.coarse_segments,
        VegLodTier::Fine => plan.fine_segments,
        VegLodTier::Impostor => plan.coarse_segments,
    }
}

/// TREE-UPGRADE-1: distance (metres) past which a distant tree may switch to `VegLodTier::Impostor` once DISTANT-TREE-SPEC-1 lands.
pub const fn impostor_switch_distance(plan: VegPlan) -> f32 {
    let min_far = plan.near_radius + 16.0;
    if IMPOSTOR_SWITCH_DISTANCE > min_far { IMPOSTOR_SWITCH_DISTANCE } else { min_far }
}

/// TREE-UPGRADE-1: clean LOD distance switch helper (hook only; current presets do not spawn impostors yet).
pub const fn lod_tier_for_distance(plan: VegPlan, distance: f32) -> VegLodTier {
    if plan.dense && distance < plan.near_radius {
        VegLodTier::Fine
    } else if distance >= impostor_switch_distance(plan) {
        VegLodTier::Impostor
    } else {
        VegLodTier::Coarse
    }
}

pub const fn part_role(part: VegPart) -> PainterlyRole {
    match part {
        VegPart::Trunk => PainterlyRole::Earth,
        VegPart::Tuft | VegPart::Shrub | VegPart::Canopy | VegPart::Round => PainterlyRole::Foliage,
    }
}

pub const fn part_authored(part: VegPart) -> [f32; 3] {
    match part {
        VegPart::Tuft => TUFT_SRGB,
        VegPart::Shrub => SHRUB_SRGB,
        VegPart::Trunk => TRUNK_SRGB,
        VegPart::Canopy => CANOPY_SRGB,
        VegPart::Round => ROUND_SRGB,
    }
}


/// CARD YARD-TREES-1 — one flat-shaded low-poly mesh made of triangles, so a tree, a bush and a clump of grass read as shapes with
/// ledges, scalloped hems and lumps, not as cones. Every vertex is above y = 0. Same inputs, same mesh.
pub(crate) struct Soup {
    pos: Vec<[f32; 3]>,
    uv: Vec<[f32; 2]>,
}

impl Soup {
    pub(crate) fn new() -> Self {
        Self { pos: Vec::new(), uv: Vec::new() }
    }

    /// FIRST-FIGHT-SIGNPOST-1 — adds another soup's triangles moved by at (a creature built from lumps and lathes).
    pub(crate) fn place(&mut self, other: Soup, at: Vec3) {
        self.pos.extend(other.pos.into_iter().map(|p| (Vec3::from_array(p) + at).to_array()));
        self.uv.extend(other.uv);
    }

    /// One triangle, wound so its face points away from `centre` (radial only when `radial`).
    fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3, centre: Vec3, radial: bool, uvs: [[f32; 2]; 3]) {
        let n = (b - a).cross(c - a);
        if n.length_squared() < 1.0e-12 {
            return; // a pinched pole makes a zero-area triangle; drop it
        }
        let mid = (a + b + c) / 3.0 - centre;
        let mid = if radial { Vec3::new(mid.x, 0.0, mid.z) } else { mid };
        let flip = n.dot(mid) < 0.0;
        let order = if flip { [0, 2, 1] } else { [0, 1, 2] };
        let pts = [a, b, c];
        for i in order {
            self.pos.push(pts[i].max(Vec3::new(f32::MIN, 0.0, f32::MIN)).to_array());
            self.uv.push(uvs[i]);
        }
    }

    pub(crate) fn into_mesh(self) -> Mesh {
        let mut mesh = Mesh::new(bevy::mesh::PrimitiveTopology::TriangleList, bevy::asset::RenderAssetUsages::default());
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.pos);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, self.uv);
        mesh.compute_flat_normals();
        mesh
    }
}

fn hash01(a: u32, b: u32, c: u32) -> f32 {
    let mut h = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA6B) ^ c.wrapping_mul(0xC2B2_AE35);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    (h & 0xFFFF) as f32 / 65535.0
}

/// A lathe: `profile` is (radius, height) rings from the bottom up; a ring of radius 0 is the apex. `n` points a ring, every other ring turned half a step.
/// `wobble` is the radial jitter share; `ragged` scallops the first ring (tips on the ground, notches pulled in and lifted).
pub(crate) fn lathe(profile: &[(f32, f32)], n: u32, wobble: f32, ragged: bool, seed: u32) -> Soup {
    let mut s = Soup::new();
    let top = profile.iter().fold(0.0_f32, |m, p| m.max(p.1)).max(1e-4);
    let at = |ring: usize, i: u32| -> Vec3 {
        let (r, y) = profile[ring];
        if r <= 0.0 {
            return Vec3::new(0.0, y, 0.0);
        }
        let ang = (i as f32 + if ring % 2 == 1 { 0.5 } else { 0.0 }) / n as f32 * TAU;
        let (mut rr, mut yy) = (r, y);
        if ragged && ring == 0 {
            if i % 2 == 1 { rr *= 0.78; yy += 0.16; }
        } else if wobble > 0.0 {
            rr *= 1.0 + wobble * (hash01(seed, ring as u32, i % n) * 2.0 - 1.0);
        }
        Vec3::new(rr * ang.cos(), yy, rr * ang.sin())
    };
    for ring in 0..profile.len() - 1 {
        for i in 0..n {
            let (a, b, c, d) = (at(ring, i), at(ring, (i + 1) % n), at(ring + 1, i), at(ring + 1, (i + 1) % n));
            let (u0, u1) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
            let (v0, v1) = (profile[ring].1 / top, profile[ring + 1].1 / top);
            let ctr = Vec3::ZERO;
            s.tri(a, b, c, ctr, true, [[u0, v0], [u1, v0], [u0, v1]]);
            if profile[ring + 1].0 > 0.0 {
                s.tri(b, d, c, ctr, true, [[u1, v0], [u1, v1], [u0, v1]]);
            }
        }
    }
    s
}

/// A lumpy ellipsoid (broadleaf crown, bush): `rings` bands of `n` points, radial jitter `wobble`, bottom clipped flat at y = 0.
pub(crate) fn lump(s: &mut Soup, centre: Vec3, (rx, ry): (f32, f32), (rings, n): (u32, u32), (wobble, seed): (f32, u32)) {
    let pt = |ring: u32, i: u32| -> Vec3 {
        let phi = ring as f32 / rings as f32 * std::f32::consts::PI;
        let ang = (i as f32 + if ring % 2 == 1 { 0.5 } else { 0.0 }) / n as f32 * TAU;
        let j = if ring == 0 || ring == rings { 1.0 } else { 1.0 + wobble * (hash01(seed, ring, i % n) * 2.0 - 1.0) };
        centre + Vec3::new(rx * phi.sin() * ang.cos(), ry * phi.cos(), rx * phi.sin() * ang.sin()) * j
    };
    for ring in 0..rings {
        for i in 0..n {
            let (a, b, c, d) = (pt(ring, i), pt(ring, (i + 1) % n), pt(ring + 1, i), pt(ring + 1, (i + 1) % n));
            let uv = |r: u32| (centre.y + ry * (r as f32 / rings as f32 * std::f32::consts::PI).cos()) / (ry * 2.0).max(1e-3);
            if ring > 0 { s.tri(a, b, c, centre, false, [[0.0, uv(ring)], [1.0, uv(ring)], [0.0, uv(ring + 1)]]); }
            if ring + 1 < rings { s.tri(b, d, c, centre, false, [[1.0, uv(ring)], [1.0, uv(ring + 1)], [0.0, uv(ring + 1)]]); }
        }
    }
}

/// A clump of grass: `blades` tapered three-sided blades that fan outward at varied heights.
fn blades(count: u32, s: &mut Soup) {
    for k in 0..count {
        let ang = k as f32 * 2.399_963;
        let r0 = 0.04 + 0.08 * hash01(7, k, 1);
        let h = 0.32 + 0.30 * hash01(7, k, 2);
        let base = Vec3::new(r0 * ang.cos(), 0.0, r0 * ang.sin());
        let tip = base + Vec3::new(ang.cos(), 0.0, ang.sin()) * (0.11 + 0.15 * hash01(7, k, 3)) + Vec3::Y * h;
        let w = 0.052;
        let corners = [0.0_f32, 2.094, 4.189].map(|a| base + Vec3::new((ang + a).cos(), 0.0, (ang + a).sin()) * w);
        let mid = (base + tip) * 0.5;
        for j in 0..3 {
            s.tri(corners[j], corners[(j + 1) % 3], tip, mid, false, [[0.0, 0.0], [1.0, 0.0], [0.5, 1.0]]);
        }
    }
}

/// TREE-UPGRADE-1: a tapered 3D branch limb or root buttress from `base` to `tip`, wound outward from its centerline.
fn limb(s: &mut Soup, base: Vec3, tip: Vec3, r_base: f32, r_tip: f32, sides: u32) {
    let dir = tip - base;
    if dir.length_squared() < 1e-6 { return; }
    let axis = dir.normalize();
    let ref_v = if axis.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
    let u = axis.cross(ref_v).normalize();
    let v = axis.cross(u).normalize();
    let mid = (base + tip) * 0.5;
    let ring = |c: Vec3, r: f32, i: u32| -> Vec3 {
        let a = i as f32 / sides as f32 * TAU;
        c + (u * a.cos() + v * a.sin()) * r
    };
    for i in 0..sides {
        let j = (i + 1) % sides;
        let (a, b, c, d) = (ring(base, r_base, i), ring(base, r_base, j), ring(tip, r_tip, i), ring(tip, r_tip, j));
        s.tri(a, b, c, mid, false, [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]]);
        if r_tip > 1e-4 {
            s.tri(b, d, c, mid, false, [[1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]);
            s.tri(c, d, tip, mid, false, [[0.0, 1.0], [1.0, 1.0], [0.5, 1.0]]);
        }
    }
}


/// CARD YARD-TREES-1 — a fallen log: a tapered, slightly swelling trunk lying on its side along +Y (the caller turns it), with a ringed cut end.
pub fn log_mesh(segments: u32) -> Mesh {
    lathe(&[(0.0, 0.0), (0.20, 0.0), (0.26, 0.10), (0.27, 1.0), (0.24, 2.0), (0.22, 2.2), (0.15, 2.2), (0.0, 2.2)], segments.max(3) * 2, 0.04, false, 17).into_mesh()
}

/// CARD YARD-TREES-1 — broadleaf trees are about two in five, chosen from where the tree stands, so a stand mixes both crowns.
pub fn tree_is_round(x: f32, z: f32) -> bool {
    hash01(x.to_bits(), z.to_bits(), 5) < 0.4
}

/// CARD YARD-TREES-1 — where the three crown parts of a broadleaf tree sit, as (sideways x, rise, sideways z, scale) of the plant scale: a cluster, not a stack.
pub const CROWN_LOBES: [(f32, f32, f32, f32); 3] = [(0.0, 0.0, 0.0, 1.0), (0.55, 0.50, 0.15, 0.74), (-0.45, 0.85, -0.25, 0.58)];

/// CARD YARD-TREES-2 — the numbers the tree meshes are cut from. A reach or height bound is read from these (and measured against the
/// built meshes by tests), never typed in by hand.
pub const SPRUCE_R: f32 = 0.95;
pub const SPRUCE_H: f32 = 2.05;
pub const ROUND_RX: f32 = 0.95;
pub const ROUND_RY: f32 = 0.80;
/// Height of the broadleaf lobe's centre above its own base.
pub const ROUND_CY: f32 = 0.50;
pub const ROUND_WOBBLE: f32 = 0.14;
/// The trunk's widest point near the ground (the root swell just above the ground ring of TRUNK_RADIUS).
pub const TRUNK_FLARE_R: f32 = 0.17;
/// TREE-UPGRADE-1: maximum horizontal reach of the upper branching limbs on a scale-1 trunk.
pub const TRUNK_BRANCH_R: f32 = 0.44;

/// How far from the trunk axis a whole tree's crown can reach at `scale`: the spruce's hem tips (its widest ring, never jittered), or the
/// broadleaf lobe that stands farthest out (its offset plus its largest wobbled radius).
pub fn crown_reach(scale: f32, round: bool) -> f32 {
    if !round {
        return SPRUCE_R * scale;
    }
    CROWN_LOBES.iter().map(|&(dx, _, dz, lobe)| (dx.hypot(dz) + ROUND_RX * (1.0 + ROUND_WOBBLE) * lobe) * scale).fold(0.0, f32::max)
}

/// The highest point of a whole tree's crown above its trunk's ground, at `scale`.
pub fn crown_top(scale: f32, round: bool) -> f32 {
    let first = TRUNK_HEIGHT * CANOPY_SIT;
    if round {
        CROWN_LOBES.iter().map(|&(_, rise, _, lobe)| (first + rise + (ROUND_CY + ROUND_RY * (1.0 + ROUND_WOBBLE)) * lobe) * scale).fold(0.0, f32::max)
    } else {
        (0..CANOPY_TIERS as usize).map(|k| (first + TIER_RISE[k] + SPRUCE_H * TIER_SCALE[k]) * scale).fold(0.0, f32::max)
    }
}

/// The three crown parts of one tree at scale 1 as (sideways x, height above the trunk's ground, sideways z, part scale).
pub fn tree_layout(round: bool) -> [(f32, f32, f32, f32); 3] {
    let first = TRUNK_HEIGHT * CANOPY_SIT;
    if round {
        CROWN_LOBES.map(|(dx, rise, dz, lobe)| (dx, first + rise, dz, lobe))
    } else {
        [0, 1, 2].map(|k| (0.0, first + TIER_RISE[k], 0.0, TIER_SCALE[k]))
    }
}

/// CARD YARD-TREES-2 — the far conifer belt's tier and trunk (sky_backdrop.rs): the same ledged spruce silhouette in a hexagonal, few-triangle form for
/// trees 30 to 150 m out. Same footprint as the cone and cylinder they replace.
pub const FAR_TIER_R: f32 = 1.1;
pub const FAR_TIER_H: f32 = 2.2;
pub const FAR_TRUNK_R: f32 = 0.18;
pub const FAR_TRUNK_H: f32 = 1.2;
pub fn far_conifer_tier_mesh() -> Mesh {
    lathe(&[(FAR_TIER_R, 0.0), (0.62, 1.15), (0.80, 1.2), (0.0, FAR_TIER_H)], 6, 0.0, false, 41).into_mesh()
}
pub fn far_conifer_trunk_mesh() -> Mesh {
    lathe(&[(FAR_TRUNK_R, 0.0), (0.12, FAR_TRUNK_H), (0.0, FAR_TRUNK_H)], 5, 0.0, false, 42).into_mesh()
}

/// NITS-1 — the four handles one spruce is drawn with. Built once per preset (spruce_handles) and reused on every respawn,
/// so a sapling that comes and goes adds no new mesh or material assets.
#[derive(Clone)]
pub(crate) struct SpruceHandles {
    pub trunk: Handle<Mesh>,
    pub crown: Handle<Mesh>,
    pub leaf: Handle<crate::painterly_shader::PainterlyMaterial>,
    pub wood: Handle<StandardMaterial>,
}

/// NITS-1 — builds the spruce's trunk and crown meshes and its painterly foliage once; wood is the trunk material.
pub(crate) fn spruce_handles(
    meshes: &mut Assets<Mesh>,
    painted: &mut Assets<crate::painterly_shader::PainterlyMaterial>,
    ramps: &mut Option<ResMut<crate::painterly_mat::PainterlyRampMeshes>>,
    preset: GraphicsPreset,
    wood: Handle<StandardMaterial>,
) -> SpruceHandles {
    let segments = lod_segments(vegetation_plan(preset), VegLodTier::Fine);
    let crown = meshes.add(prototype_mesh(VegPart::Canopy, segments, preset));
    remember_ramp(ramps, &crown, PainterlyRole::Foliage);
    let leaf = painted.add(painterly_material(PainterlyRole::Foliage, part_authored(VegPart::Canopy), preset));
    let trunk = meshes.add(veg_mesh(VegPart::Trunk, segments));
    SpruceHandles { trunk, crown, leaf, wood }
}

/// CARD YARD-TREES-2 — one whole spruce for a player-owned tree or its regrowing sapling: a trunk entity with the three crown tiers as children,
/// scaled by scale as one. Same meshes, same wine wood and same painterly foliage as the yard and field spruces.
/// NITS-1: the handles come in already built, so a respawn only clones them.
pub(crate) fn spawn_spruce(commands: &mut Commands, handles: &SpruceHandles, at: Vec3, scale: f32, marker: impl Bundle) -> Entity {
    let tiers = tree_layout(false);
    commands
        .spawn((Mesh3d(handles.trunk.clone()), MeshMaterial3d(handles.wood.clone()), Transform::from_translation(at).with_scale(Vec3::splat(scale)), marker))
        .with_children(|parent| {
            for (dx, up, dz, tier) in tiers {
                parent.spawn((
                    Mesh3d(handles.crown.clone()),
                    MeshMaterial3d(handles.leaf.clone()),
                    Transform::from_xyz(dx, up, dz).with_scale(Vec3::splat(tier)),
                    PainterlyMat { role: PainterlyRole::Foliage, authored: part_authored(VegPart::Canopy) },
                ));
            }
        })
        .id()
}

/// Prototype mesh. `segments` is the radial resolution (at least 3).
pub fn veg_mesh(part: VegPart, segments: u32) -> Mesh {
    let segments = segments.max(3);
    // TREE-UPGRADE-1: stylized multi-cluster canopies, branching trunks with root flare, and leafy shrubs while holding bounds.
    match part {
        VegPart::Tuft => {
            let mut s = Soup::new();
            blades(segments + 5, &mut s);
            s.into_mesh()
        }
        VegPart::Shrub => {
            // SANCTUARY-ART-PASS-2: lush 7-lump layered rounded foliage cluster (replaces spiky star-ball fronds).
            let mut s = Soup::new();
            let seg = segments + 2;
            let rings_core = 3 + segments / 4;
            // Central fuller bush dome
            lump(&mut s, Vec3::new(0.0, 0.44, 0.0), (0.44, 0.48), (rings_core, seg), (0.10, 31));
            // Four staggered lower-skirt rounded foliage billows for a grounded, organic bush silhouette
            let skirt: [(Vec3, (f32, f32), u32); 4] = [
                (Vec3::new(0.36, 0.30, 0.16), (0.34, 0.30), 32),
                (Vec3::new(-0.34, 0.32, 0.20), (0.33, 0.31), 33),
                (Vec3::new(0.14, 0.28, -0.36), (0.34, 0.29), 34),
                (Vec3::new(-0.26, 0.31, -0.28), (0.32, 0.30), 35),
            ];
            for (ctr, radii, seed) in skirt {
                lump(&mut s, ctr, radii, (3, seg), (0.10, seed));
            }
            // Two upper sunlit crown puffs (crest at ~1.00m..1.04m, strictly inside [0.95, 1.10])
            lump(&mut s, Vec3::new(0.13, 0.62, 0.08), (0.30, 0.34), (3, seg), (0.09, 36));
            lump(&mut s, Vec3::new(-0.14, 0.64, -0.10), (0.29, 0.34), (3, seg), (0.09, 37));
            s.into_mesh()
        }
        VegPart::Trunk => {
            // Tapered stem: exact TRUNK_RADIUS at y = 0, root swell TRUNK_FLARE_R at y = 0.05, tapering to TRUNK_HEIGHT.
            let mut s = lathe(
                &[
                    (TRUNK_RADIUS, 0.0),
                    (TRUNK_FLARE_R, 0.05),
                    (0.115, 0.28),
                    (0.095, 0.65),
                    (0.082, 1.00),
                    (0.068, TRUNK_HEIGHT),
                    (0.0, TRUNK_HEIGHT),
                ],
                segments.max(5),
                0.0,
                false,
                11,
            );
            let sides = (segments / 2).clamp(3, 5);
            // Four sculpted root buttresses staying inside TRUNK_FLARE_R and above y = 0.015 (preserves ground ring TRUNK_RADIUS)
            for k in 0..4u32 {
                let a = k as f32 * TAU / 4.0 + 0.35;
                let dir = Vec3::new(a.cos(), 0.0, a.sin());
                limb(&mut s, dir * 0.135 + Vec3::Y * 0.045, dir * 0.05 + Vec3::Y * 0.30, 0.032, 0.022, sides);
            }
            // Four visible branching limbs reaching into the crown (staying <= TRUNK_BRANCH_R and <= TRUNK_HEIGHT)
            let branches: [(f32, f32, f32, f32, f32); 4] = [
                (0.45, 0.68, 0.40, 1.10, 0.046),
                (2.05, 0.74, 0.42, 1.16, 0.044),
                (3.65, 0.80, 0.38, 1.22, 0.042),
                (5.15, 0.86, 0.36, 1.26, 0.040),
            ];
            for (ang, y0, r_out, y1, rb) in branches {
                let dir = Vec3::new(ang.cos(), 0.0, ang.sin());
                let b0 = dir * 0.04 + Vec3::Y * y0;
                let b1 = dir * r_out + Vec3::Y * y1;
                limb(&mut s, b0, b1, rb, 0.016, sides);
            }
            s.into_mesh()
        }
        VegPart::Canopy => {
            // SANCTUARY-ART-PASS-2: deeply scalloped 4-tier conifer spire + 3 staggered rings of layered
            // low-poly bough pillows so conifers read as lush layered evergreens, never bare stacked cones.
            let mut s = lathe(
                &[
                    (SPRUCE_R, 0.0),
                    (0.50, 0.46),
                    (0.76, 0.52),
                    (0.40, 0.96),
                    (0.60, 1.02),
                    (0.28, 1.42),
                    (0.42, 1.48),
                    (0.16, 1.78),
                    (0.22, 1.82),
                    (0.0, SPRUCE_H),
                ],
                segments * 2,
                0.05,
                true,
                13,
            );
            // Three staggered tiers of rounded foliage bough pillows rotated out of phase (staying <= SPRUCE_R - 0.01)
            let bough_seg = (segments + 1).clamp(4, 8);
            let tiers: [(f32, f32, f32, f32, u32, u32); 3] = [
                (0.32, 0.54, 0.34, 0.20, (segments + 2).min(7), 14),
                (0.86, 0.42, 0.29, 0.18, (segments + 1).min(6), 15),
                (1.36, 0.26, 0.22, 0.15, (segments).clamp(4, 5), 16),
            ];
            for (tier_i, (y, dist, rx, ry, count, seed_base)) in tiers.into_iter().enumerate() {
                for k in 0..count {
                    let ang = (k as f32 + tier_i as f32 * 0.45) / count as f32 * TAU + 0.16 * hash01(seed_base, k, 1);
                    let r_out = dist * (0.92 + 0.08 * hash01(seed_base, k, 2));
                    let ctr = Vec3::new(ang.cos() * r_out, y + 0.04 * (hash01(seed_base, k, 3) - 0.5), ang.sin() * r_out);
                    lump(&mut s, ctr, (rx, ry), (2, bough_seg), (0.08, seed_base * 10 + k));
                }
            }
            s.into_mesh()
        }
        VegPart::Round => {
            // SANCTUARY-ART-PASS-2: rich 8-billow asymmetrically layered broadleaf crown inside the ROUND_* envelope.
            let mut s = Soup::new();
            let r_rings = 3 + segments / 4;
            let r_seg = (segments * 2).max(6);
            let clusters: [(Vec3, (f32, f32), u32); 8] = [
                (Vec3::new(0.0, ROUND_CY + 0.06, 0.0), (0.64, 0.56), 21),
                (Vec3::new(0.45, ROUND_CY - 0.05, 0.16), (0.47, 0.41), 22),
                (Vec3::new(-0.43, ROUND_CY - 0.03, 0.20), (0.46, 0.41), 23),
                (Vec3::new(0.16, ROUND_CY - 0.06, -0.45), (0.45, 0.39), 24),
                (Vec3::new(-0.30, ROUND_CY + 0.12, -0.34), (0.44, 0.39), 25),
                (Vec3::new(0.32, ROUND_CY + 0.22, -0.22), (0.40, 0.38), 27),
                (Vec3::new(-0.22, ROUND_CY + 0.28, 0.24), (0.39, 0.37), 28),
                (Vec3::new(0.04, ROUND_CY + 0.42, 0.02), (0.46, 0.47), 26),
            ];
            for (ctr, radii, seed) in clusters {
                lump(&mut s, ctr, radii, (r_rings, r_seg), (ROUND_WOBBLE, seed));
            }
            s.into_mesh()
        }
    }
}

/// Spawn mesh. Foliage bakes the painterly height ramp plus subtle cluster depth shading.
/// Trunks stay flat so the earth hue is not tinted.
pub fn prototype_mesh(part: VegPart, segments: u32, preset: GraphicsPreset) -> Mesh {
    let mut mesh = veg_mesh(part, segments);
    if part_role(part) == PainterlyRole::Foliage {
        paint_height_ramp(&mut mesh, &painterly_shade(PainterlyRole::Foliage, preset));
        // Subtle spatial cluster variation: outer/upper foliage lifts slightly brighter while inner crevices deepen.
        let positions: Option<Vec<[f32; 3]>> = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .and_then(|a| a.as_float3())
            .map(|p| p.to_vec());
        if let (Some(pos), Some(bevy::mesh::VertexAttributeValues::Float32x4(cols))) =
            (positions, mesh.attribute_mut(Mesh::ATTRIBUTE_COLOR))
        {
            for (p, c) in pos.iter().zip(cols.iter_mut()) {
                let r = p[0].hypot(p[2]);
                let wave = (p[0] * 3.7 + p[2] * 2.9 + p[1] * 2.3).sin();
                let shift = (r * 0.08 + wave * 0.05).clamp(-0.08, 0.10);
                c[0] = (c[0] + shift).clamp(0.0, 1.0);
                c[1] = (c[1] + shift * 0.7).clamp(0.0, 1.0);
                c[2] = (c[2] + shift * 0.4).clamp(0.0, 1.0);
            }
        }
    }
    mesh
}

/// CARD PT-COLLIDE-1 — field trunk radius at scale 1, same as `VegPart::Trunk` in `veg_mesh`.
pub const TRUNK_RADIUS: f32 = 0.11;

/// STONE-FOLIAGE-CLEAR-1 (t3543u): true iff a wild scattered plant clears Sanctuary's +-28m
/// cobblestone plate (plus rim) and the Endgame Arena encounter floor pad.
/// Shared hard-surface clearance predicate (Sanctuary +-28m cobblestone plate + rim, and Endgame Arena pad).
pub fn clears_hard_surfaces_xz(xz: Vec2, r: f32) -> bool {
    let outer = crate::terrain::PLAY_HALF + crate::climate_plane::PLATE_EDGE_T;
    let outside_plate = (xz.abs() - Vec2::splat(outer)).max(Vec2::ZERO).length() > r;
    let arena = Vec2::from_array(crate::endgame_arena::ARENA_CENTER);
    let outside_arena = xz.distance(arena) > crate::endgame_arena::ARENA_FLOOR_RADIUS + r;
    outside_plate && outside_arena
}

pub fn clears_hard_surfaces(p: &VegPlant) -> bool {
    clears_hard_surfaces_xz(Vec2::new(p.x, p.z), footprint(p.kind, p.scale))
}
/// Deterministic field for `preset`. Same preset, same plants.
pub fn vegetation_plants(preset: GraphicsPreset) -> Vec<VegPlant> {
    let plan = vegetation_plan(preset);
    let mut rng = Rng::new(VEG_SEED);
    let mut out = Vec::with_capacity(plan.plants() as usize);
    scatter(
        &mut rng,
        &mut out,
        VegKind::Tuft,
        plan.tufts,
        plan.fine_tufts,
        &plan,
    );
    scatter(
        &mut rng,
        &mut out,
        VegKind::Shrub,
        plan.shrubs,
        plan.fine_shrubs,
        &plan,
    );
    scatter(
        &mut rng,
        &mut out,
        VegKind::Tree,
        plan.trees,
        plan.fine_trees,
        &plan,
    );
    // CARD AREA-FIXED-1 + STONE-FOLIAGE-CLEAR-1 (t3543u) — zero wild scattered tufts, shrubs, or trees
    // may overlap Sanctuary's +-28m cobblestone plate or the Endgame Arena floor pad.
    // On-plate courtyard trees come solely from FIELD_TREES (seated in sculpted stone planters).
    out.retain(clears_hard_surfaces);
    // LEDGE-ESCAPE-1 — no tuft, shrub or tree on a ramp step (hard-surface law).
    // The ramps sit between the lanes and the grove bearings, so this drops nothing
    // today; ledge_escape_1 tests pin that.
    out.retain(|p| !crate::terrain::court_ramp_near(p.x, p.z, footprint(p.kind, p.scale)));
    for (x, z, scale, yaw) in FIELD_TREES {
        let r = Vec2::new(x, z).length();
        out.push(VegPlant { kind: VegKind::Tree, lod: if plan.dense && r < plan.near_radius { VegLodTier::Fine } else { VegLodTier::Coarse }, x, z, scale, yaw });
    }
    out
}

/// CARD PT-COLLIDE-1 — trunk circles (x/z, radius) of the spawned field; empty when hidden. Read by the push-out.
#[derive(Resource, Default, Clone, Debug)]
pub struct FieldTrunks(pub Vec<(Vec2, f32)>);

/// Expand plants into trunk / canopy / tuft / shrub instances.
pub fn vegetation_instances(plants: &[VegPlant]) -> Vec<VegInstance> {
    let mut out = Vec::with_capacity(plants.len() * 2);
    for plant in plants {
        match plant.kind {
            VegKind::Tuft => {
                push_instance(plant, VegPart::Tuft, seated_y(plant.x, plant.z), &mut out)
            }
            VegKind::Shrub => {
                push_instance(plant, VegPart::Shrub, seated_y(plant.x, plant.z), &mut out)
            }
            VegKind::Tree => {
                let ground = seated_y(plant.x, plant.z);
                push_instance(plant, VegPart::Trunk, ground, &mut out);
                let first = ground + TRUNK_HEIGHT * plant.scale * CANOPY_SIT;
                if tree_is_round(plant.x, plant.z) {
                    // YARD-TREES-1 + TREE-UPGRADE-1: a broadleaf tree is a rotated cluster of three multi-tuft crown lobes.
                    for (k, (dx, rise, dz, lobe)) in CROWN_LOBES.into_iter().enumerate() {
                        let at = Vec3::new(plant.x + dx * plant.scale, first + rise * plant.scale, plant.z + dz * plant.scale);
                        out.push(VegInstance { part: VegPart::Round, lod: plant.lod, translation: at, yaw: plant.yaw + k as f32 * 1.15, scale: plant.scale * lobe });
                    }
                } else {
                    for k in 0..CANOPY_TIERS as usize {
                        let tier = VegPlant { scale: plant.scale * TIER_SCALE[k], yaw: plant.yaw + k as f32 * 0.72, ..*plant };
                        push_instance(&tier, VegPart::Canopy, first + TIER_RISE[k] * plant.scale, &mut out);
                    }
                }
            }
        }
    }
    out
}

/// Group instance indices by part and LOD.
///
/// The spawn path clones one mesh and one material per batch. That is the
/// instance batch: many transforms, one prototype.
pub fn instance_batches(instances: &[VegInstance]) -> Vec<VegBatch> {
    let mut batches: Vec<VegBatch> = Vec::new();
    for (index, inst) in instances.iter().enumerate() {
        let key = VegBatchKey {
            part: inst.part,
            lod: inst.lod,
        };
        if let Some(batch) = batches.iter_mut().find(|batch| batch.key == key) {
            batch.indices.push(index);
        } else {
            batches.push(VegBatch {
                key,
                indices: vec![index],
            });
        }
    }
    batches.sort_by_key(|batch| (batch.key.part as u8, batch.key.lod as u8));
    batches
}

/// World Y of a plant base. Court and yard stay at [`GROUND_LIFT`].
/// A lower shelf keeps the same gap above its tread.
fn seated_y(x: f32, z: f32) -> f32 {
    GROUND_LIFT + crate::terrain::shelf_offset(x, z)
}

pub(crate) fn seated_ground(x: f32, z: f32) -> f32 {
    seated_y(x, z)
}

fn push_instance(plant: &VegPlant, part: VegPart, y: f32, out: &mut Vec<VegInstance>) {
    out.push(VegInstance {
        part,
        lod: plant.lod,
        translation: Vec3::new(plant.x, y, plant.z),
        yaw: plant.yaw,
        scale: plant.scale,
    });
}

fn scatter(
    rng: &mut Rng,
    out: &mut Vec<VegPlant>,
    kind: VegKind,
    total: u32,
    fine: u32,
    plan: &VegPlan,
) {
    let fine = fine.min(total);
    for i in 0..total {
        let lod = if i < fine {
            VegLodTier::Fine
        } else {
            VegLodTier::Coarse
        };
        let (inner, outer) = ring_for(plan, lod);
        // The widest scale any kind draws (`scale_for`), since scale comes after.
        let xz = ring_point(rng, inner, outer, footprint(kind, 1.70));
        out.push(VegPlant {
            kind,
            lod,
            x: xz.x,
            z: xz.y,
            scale: scale_for(kind, rng),
            yaw: rng.next_f32() * TAU,
        });
    }
}

fn ring_for(plan: &VegPlan, lod: VegLodTier) -> (f32, f32) {
    if plan.dense && lod == VegLodTier::Fine {
        (YARD_CLEAR, plan.near_radius)
    } else if plan.dense {
        (plan.near_radius, plan.reach)
    } else {
        (YARD_CLEAR, plan.reach)
    }
}

fn scale_for(kind: VegKind, rng: &mut Rng) -> f32 {
    let (lo, hi) = match kind {
        VegKind::Tuft => (0.75, 1.35),
        VegKind::Shrub => (0.85, 1.55),
        VegKind::Tree => (0.90, 1.70),
    };
    lo + rng.next_f32() * (hi - lo)
}

/// Uniform point in the annulus. Reject the boot-camera pad, and (CARD
/// TREE-SEAT-1) a footprint of radius `margin` over the moat or a riser band
/// ([`crate::terrain::seat_clear`]). Mobile, Low, and Medium never reach a
/// band, so their fields are unchanged. A band reject retries on a spare
/// stream, so `main` spends what it always did and only banded plants move.
/// If every try is rejected, place the plant on the far side of the ring.
fn ring_point(main: &mut Rng, inner: f32, outer: f32, margin: f32) -> Vec2 {
    let mut spare: Option<Rng> = None;
    for _ in 0..32 {
        let rng = match spare.as_mut() { Some(spare) => spare, None => &mut *main };
        let pick = rng.next_f32();
        let t = rng.next_f32();
        let point = grove_point(pick, t, inner, outer);
        let camera_ok = point.distance(CAMERA_XZ) >= CAMERA_CLEAR;
        let in_ring = point.length() >= inner && point.length() <= outer && !in_lane(point, margin);
        if camera_ok && in_ring && clears_sanctuary_props(point, margin) && crate::terrain::seat_clear(point.x, point.y, margin) {
            return point;
        }
        if camera_ok && in_ring && spare.is_none() { // LEVEL-DRESS-1: a lane or ring miss retries on the main stream, like the camera pad
            spare = Some(Rng::new(main.0 ^ 0x5EED_5EED));
        }
    }
    let mid = (inner + outer) * 0.5;
    Vec2::new(0.0, -1.0) * mid
}

/// CARD LEVEL-DRESS-1 — inside a walking lane (with the plant's footprint).
pub fn in_lane(p: Vec2, margin: f32) -> bool {
    p.x.abs() < LANE_HALF + margin || p.y.abs() < LANE_HALF + margin
}

/// CARD LEVEL-DRESS-1 — grove centres for a ring: every bearing, every GROVE_STEP from the inner edge outward.
pub fn grove_centres(inner: f32, outer: f32) -> Vec<Vec2> {
    let mut out = Vec::new();
    let mut r = inner + GROVE_SPREAD.1;
    while r <= outer - GROVE_SPREAD.0 {
        for b in GROVE_BEARINGS { out.push(Vec2::new(b.cos(), b.sin()) * r); }
        r += GROVE_STEP;
    }
    if out.is_empty() { for b in GROVE_BEARINGS { out.push(Vec2::new(b.cos(), b.sin()) * (inner + outer) * 0.5); } }
    out
}

/// CARD LEVEL-DRESS-1 — one draw picks the grove and the bearing around it, the other the distance from its centre.
pub fn grove_point(pick: f32, t: f32, inner: f32, outer: f32) -> Vec2 {
    let centres = grove_centres(inner, outer);
    let scaled = pick.clamp(0.0, 0.999_999) * centres.len() as f32;
    let i = (scaled as usize).min(centres.len() - 1);
    let around = scaled.fract() * TAU;
    let d = GROVE_SPREAD.0 + t * (GROVE_SPREAD.1 - GROVE_SPREAD.0);
    centres[i] + Vec2::new(around.cos(), around.sin()) * d
}

/// Fully inside the plate: Chebyshev distance of the footprint is under [`crate::terrain::PLAY_HALF`].
pub(crate) fn trunk_on_plate(x: f32, z: f32, scale: f32) -> bool {
    Vec2::new(x, z).abs().max_element() + footprint(VegKind::Tree, scale) < crate::terrain::PLAY_HALF
}

pub(crate) fn footprint(kind: VegKind, scale: f32) -> f32 {
    let (base, lean) = match kind {
        VegKind::Tuft => (0.38, 0.06),
        VegKind::Shrub => (0.75, 0.06),
        VegKind::Tree => (0.95, 0.06),
    };
    let foliage = base * scale * (1.0 + 0.04 + lean);
    let trunk = if kind == VegKind::Tree { TRUNK_RADIUS * scale * (1.0 + 0.08) } else { 0.0 };
    foliage.max(trunk)
}

/// TREE-UPGRADE-1: Sanctuary Forge and Ore Vein trim pad centres and keep-out radii.
pub fn sanctuary_prop_keepouts() -> [(Vec2, f32); 4] {
    let f = crate::forge::SANCTUARY_FORGE_SPOT;
    let v = crate::ore_vein::SANCTUARY_VEINS;
    [
        (Vec2::new(f[0], f[1]), FORGE_PAD_RADIUS),
        (Vec2::new(v[0][0], v[0][1]), VEIN_PAD_RADIUS),
        (Vec2::new(v[1][0], v[1][1]), VEIN_PAD_RADIUS),
        (Vec2::new(v[2][0], v[2][1]), VEIN_PAD_RADIUS),
    ]
}

/// TREE-UPGRADE-1: true when a plant with horizontal reach `reach` at `xz` stays clear of the Forge and every Ore Vein pad.
pub fn clears_sanctuary_props(xz: Vec2, reach: f32) -> bool {
    sanctuary_prop_keepouts().iter().all(|&(c, pad_r)| xz.distance(c) >= pad_r + reach + PROP_CLEAR_MARGIN)
}

fn place_ok_with_hard(
    xz: Vec2,
    fp: f32,
    disk: &crate::wood_expedition::WoodClearance,
    inner: f32,
    outer: f32,
    must_clear_hard: bool,
) -> bool {
    xz.distance(disk.center) >= disk.radius + fp
        && xz.distance(CAMERA_XZ) >= CAMERA_CLEAR + fp
        && clears_sanctuary_props(xz, fp)
        && (!must_clear_hard || clears_hard_surfaces_xz(xz, fp))
        && xz.length() - fp >= inner
        && xz.length() + fp <= outer
}

#[cfg(test)]
fn place_ok(xz: Vec2, fp: f32, disk: &crate::wood_expedition::WoodClearance, inner: f32, outer: f32) -> bool {
    place_ok_with_hard(xz, fp, disk, inner, outer, false)
}

/// Scatter stays as it is. A clearance disk then moves only the plants whose
/// full footprint overlaps it. No extra `Rng` draw. `None` is exhaustion.
pub(crate) fn cleared_plants(preset: GraphicsPreset, disk: Option<&crate::wood_expedition::WoodClearance>) -> Option<Vec<VegPlant>> {
    let mut plants = vegetation_plants(preset);
    let Some(disk) = disk else { return Some(plants) };
    let plan = vegetation_plan(preset);
    for plant in &mut plants {
        let fp = footprint(plant.kind, plant.scale);
        let xz = Vec2::new(plant.x, plant.z);
        if xz.distance(disk.center) >= disk.radius + fp { continue; }
        let must_clear_hard = clears_hard_surfaces(plant);
        let (inner, outer) = ring_for(&plan, plant.lod);
        let mut placed = None;
        for i in 0..32 {
            let pos = if i + 1 == 32 {
                Vec2::new(0.0, -1.0) * (inner + outer) * 0.5
            } else {
                let angle = (i % 8) as f32 * TAU / 8.0;
                let step = (i / 8) as f32;
                disk.center + Vec2::new(angle.cos(), angle.sin()) * (disk.radius + fp + 0.02 + step * 0.25)
            };
            if place_ok_with_hard(pos, fp, disk, inner, outer, must_clear_hard) { placed = Some(pos); break; }
        }
        let Some(pos) = placed else { return None };
        plant.x = pos.x;
        plant.z = pos.y;
    }
    Some(plants)
}

/// Same xorshift the sky belt uses, so the field does not depend on that module.
struct Rng(u32);

impl Rng {
    fn new(seed: u32) -> Self {
        Self(seed.max(1))
    }

    fn next_f32(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x as f32 / u32::MAX as f32
    }
}

fn instance_transform(inst: &VegInstance) -> Transform {
    Transform {
        translation: inst.translation,
        rotation: Quat::from_rotation_y(inst.yaw),
        scale: Vec3::splat(inst.scale),
    }
}

#[derive(Resource, Default)]
struct VegHeld {
    meshes: Vec<Handle<Mesh>>,
    materials: Vec<Handle<StandardMaterial>>,
    painted: Vec<Handle<PainterlyMaterial>>,
}

#[derive(Clone)]
enum VegMat {
    Plain(Handle<StandardMaterial>),
    Painted(Handle<PainterlyMaterial>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ClearKey {
    on: bool,
    x: u32,
    z: u32,
    r: u32,
}

fn clearance_key(disk: Option<&crate::wood_expedition::WoodClearance>) -> ClearKey {
    match disk {
        None => ClearKey { on: false, x: 0, z: 0, r: 0 },
        Some(disk) => ClearKey { on: true, x: disk.center.x.to_bits(), z: disk.center.y.to_bits(), r: disk.radius.to_bits() },
    }
}

#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
struct VegLive {
    preset: GraphicsPreset,
    realm: Option<u8>,
    clear: ClearKey,
}

#[derive(Component, Clone, Copy, Debug)]
struct VegMark {
    /// The spawn test groups instance handles by these.
    #[allow(dead_code)]
    part: VegPart,
    /// The spawn test groups instance handles by these.
    #[allow(dead_code)]
    lod: VegLodTier,
}

/// CARD PT-CAM-TRUNK-1 T-a — trunk-only marker (yard + field); canopies never carry it.
#[derive(Component)]
pub(crate) struct CamTrunk;

/// CARD PT-CAM-TRUNK-1 A2 — one faded clone per source trunk material. Field clones drop in `release`.
#[derive(Resource, Default)]
pub(crate) struct TrunkFadeCache(pub(crate) Vec<(AssetId<StandardMaterial>, Handle<StandardMaterial>)>);

pub struct VegetationPlugin;

impl Plugin for VegetationPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<VegHeld>()
            .init_resource::<TrunkFadeCache>()
            .add_systems(Update, sync_vegetation);
    }
}

#[derive(SystemParam)]
struct VegCtx<'w, 's> {
    commands: Commands<'w, 's>,
    meshes: Option<ResMut<'w, Assets<Mesh>>>,
    materials: Option<ResMut<'w, Assets<StandardMaterial>>>,
    painted: Option<ResMut<'w, Assets<PainterlyMaterial>>>,
    settings: Option<Res<'w, LocalSettingsState>>,
    realm: Option<Res<'w, SoftPlayerRealm>>,
    ramps: Option<ResMut<'w, PainterlyRampMeshes>>,
    held: ResMut<'w, VegHeld>,
    live: Option<ResMut<'w, VegLive>>,
    existing: Query<'w, 's, Entity, With<VegMark>>,
    fade: Option<ResMut<'w, TrunkFadeCache>>,
    clearance: Option<Res<'w, crate::wood_expedition::WoodClearance>>,
}

fn sync_vegetation(mut ctx: VegCtx) {
    if ctx.meshes.is_none() || ctx.materials.is_none() || ctx.painted.is_none() {
        return;
    }
    let preset = ctx
        .settings
        .as_ref()
        .map(|settings| settings.inner.graphics_preset)
        .unwrap_or(GraphicsPreset::Medium);
    let realm = ctx
        .realm
        .as_ref()
        .map(|realm| realm.current)
        .unwrap_or(None);
    let clear = ctx.clearance.as_deref().copied();
    let key = clearance_key(clear.as_ref());
    if ctx.live.as_ref().is_some_and(|live| live.preset == preset && live.realm == realm && live.clear == key) {
        return;
    }
    let shown = vegetation_shown(realm);
    let plants = if shown {
        let Some(plants) = cleared_plants(preset, clear.as_ref()) else { return };
        plants
    } else {
        Vec::new()
    };
    let stale: Vec<Entity> = ctx.existing.iter().collect();
    for entity in stale {
        ctx.commands.entity(entity).despawn();
    }
    let meshes = ctx.meshes.as_mut().unwrap();
    let materials = ctx.materials.as_mut().unwrap();
    let painted = ctx.painted.as_mut().unwrap();
    release(
        meshes,
        materials,
        painted,
        &mut ctx.ramps,
        &mut ctx.held,
        &mut ctx.fade,
    );
    let trunks = plants.iter().filter(|plant| plant.kind == VegKind::Tree).map(|plant| (Vec2::new(plant.x, plant.z), TRUNK_RADIUS * plant.scale)).collect();
    ctx.commands.insert_resource(FieldTrunks(trunks));
    if shown {
        spawn_field(meshes, materials, painted, &mut ctx.ramps, &mut ctx.held, &mut ctx.commands, &plants, preset);
    }
    ctx.commands.insert_resource(VegLive { preset, realm, clear: key });
}

fn release(
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    painted: &mut Assets<PainterlyMaterial>,
    ramps: &mut Option<ResMut<PainterlyRampMeshes>>,
    held: &mut VegHeld,
    fade: &mut Option<ResMut<TrunkFadeCache>>,
) {
    if let Some(fade) = fade.as_mut() {
        let held_ids: Vec<_> = held.materials.iter().map(|handle| handle.id()).collect();
        fade.0.retain(|(src, faded)| !held_ids.contains(src) || materials.remove(faded).is_none());
    }
    if let Some(ramps) = ramps.as_mut() {
        let drop_ids: Vec<_> = held.meshes.iter().map(|handle| handle.id()).collect();
        ramps
            .meshes
            .retain(|(handle, _)| !drop_ids.contains(&handle.id()));
    }
    for handle in held.meshes.drain(..) {
        meshes.remove(&handle);
    }
    for handle in held.materials.drain(..) {
        materials.remove(&handle);
    }
    for handle in held.painted.drain(..) {
        painted.remove(&handle);
    }
}

fn spawn_field(
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    painted: &mut Assets<PainterlyMaterial>,
    ramps: &mut Option<ResMut<PainterlyRampMeshes>>,
    held: &mut VegHeld,
    commands: &mut Commands,
    plants: &[VegPlant],
    preset: GraphicsPreset,
) {
    let plan = vegetation_plan(preset);
    let instances = vegetation_instances(plants);
    let batches = instance_batches(&instances);
    let mut materials_by_part: Vec<(VegPart, VegMat)> = Vec::new();
    for batch in &batches {
        let mesh = remember_mesh(
            meshes,
            ramps,
            held,
            batch.key.part,
            lod_segments(plan, batch.key.lod),
            preset,
        );
        let material = material_for(
            materials,
            painted,
            held,
            &mut materials_by_part,
            batch.key.part,
            preset,
        );
        for index in &batch.indices {
            let inst = &instances[*index];
            let mark = VegMark {
                part: inst.part,
                lod: inst.lod,
            };
            let transform = instance_transform(inst);
            let mut entity = match material.clone() {
                VegMat::Plain(handle) => commands.spawn((
                    (Mesh3d(mesh.clone()), MeshMaterial3d(handle), transform),
                    mark,
                    Name::new("VP-VEG-1"),
                    bevy::light::NotShadowCaster,
                )),
                VegMat::Painted(handle) => commands.spawn((
                    (Mesh3d(mesh.clone()), MeshMaterial3d(handle), transform),
                    mark,
                    Name::new("VP-VEG-1"),
                    bevy::light::NotShadowCaster,
                )),
            };
            if inst.part == VegPart::Trunk {
                entity.insert(CamTrunk);
            }
            if part_role(inst.part) == PainterlyRole::Foliage {
                entity.insert(PainterlyMat {
                    role: PainterlyRole::Foliage,
                    authored: part_authored(inst.part),
                });
            }
        }
    }
}

fn remember_mesh(
    meshes: &mut Assets<Mesh>,
    ramps: &mut Option<ResMut<PainterlyRampMeshes>>,
    held: &mut VegHeld,
    part: VegPart,
    segments: u32,
    preset: GraphicsPreset,
) -> Handle<Mesh> {
    let handle = meshes.add(prototype_mesh(part, segments, preset));
    if part_role(part) == PainterlyRole::Foliage {
        remember_ramp(ramps, &handle, PainterlyRole::Foliage);
    }
    held.meshes.push(handle.clone());
    handle
}

fn material_for(
    materials: &mut Assets<StandardMaterial>,
    painted: &mut Assets<PainterlyMaterial>,
    held: &mut VegHeld,
    cache: &mut Vec<(VegPart, VegMat)>,
    part: VegPart,
    preset: GraphicsPreset,
) -> VegMat {
    if let Some((_, handle)) = cache.iter().find(|(cached, _)| *cached == part) {
        return handle.clone();
    }
    let made = painterly_material(part_role(part), part_authored(part), preset);
    // Earth trunks stay a plain material so trunk fade still clones alpha.
    let stored = if part_role(part) == PainterlyRole::Earth {
        let handle = materials.add(made.base);
        held.materials.push(handle.clone());
        VegMat::Plain(handle)
    } else {
        let handle = painted.add(made);
        held.painted.push(handle.clone());
        VegMat::Painted(handle)
    };
    cache.push((part, stored.clone()));
    stored
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every ground height that would explain this crown instance: one per spruce tier, or one per broadleaf lobe.
    fn crown_bases(inst: &VegInstance) -> Vec<f32> {
        if inst.part == VegPart::Round {
            CROWN_LOBES.iter().map(|l| { let s = inst.scale / l.3; inst.translation.y - TRUNK_HEIGHT * s * CANOPY_SIT - l.1 * s }).collect()
        } else {
            (0..CANOPY_TIERS as usize).map(|k| { let s = inst.scale / TIER_SCALE[k]; inst.translation.y - TRUNK_HEIGHT * s * CANOPY_SIT - TIER_RISE[k] * s }).collect()
        }
    }
    use crate::painterly_mat::painterly_srgb;
    use std::collections::{HashMap, HashSet};

    fn field(preset: GraphicsPreset) -> Vec<VegInstance> {
        vegetation_instances(&vegetation_plants(preset))
    }

    fn draws(preset: GraphicsPreset) -> usize {
        instance_batches(&field(preset)).len()
    }

    #[test]
    fn low_and_medium_stay_cheap() {
        let medium = vegetation_plan(GraphicsPreset::Medium);
        for preset in [
            GraphicsPreset::Mobile,
            GraphicsPreset::Low,
            GraphicsPreset::Medium,
        ] {
            let plan = vegetation_plan(preset);
            assert!(!plan.dense, "{preset:?}");
            assert_eq!(plan.fine_plants(), 0, "{preset:?}");
            assert_eq!(plan.near_radius, 0.0, "{preset:?}");
            assert_eq!(plan.fine_segments, plan.coarse_segments, "{preset:?}");
            assert!(plan.coarse_segments <= 5, "{preset:?}");
            assert!(plan.instances() <= CHEAP_INSTANCE_CAP, "{preset:?}");
            assert!(plan.instances() < medium.instances() * DENSE_MIN_FACTOR);
            let instances = field(preset);
            assert!(instances.len() as u32 <= CHEAP_INSTANCE_CAP && instances.len() as u32 == expected_instances(preset), "{preset:?}");
            assert!(instances.iter().all(|inst| inst.lod == VegLodTier::Coarse));
            // STONE-FOLIAGE-CLEAR-1: Mobile/Low/Medium reach <= 28m cobblestone plate, so 0 wild tufts/shrubs spawn inside; 3 tree parts (Trunk, Canopy, Round).
            assert_eq!(draws(preset), 3, "{preset:?}");
        }
        assert!(
            vegetation_plan(GraphicsPreset::Mobile).instances()
                < vegetation_plan(GraphicsPreset::Low).instances()
        );
        assert!(
            vegetation_plan(GraphicsPreset::Low).instances()
                < vegetation_plan(GraphicsPreset::Medium).instances()
        );
        assert!(
            vegetation_plan(GraphicsPreset::Low).reach
                < vegetation_plan(GraphicsPreset::Medium).reach
        );
    }

    #[test]
    fn high_and_ultra_are_dense() {
        let medium = vegetation_plan(GraphicsPreset::Medium);
        let high = vegetation_plan(GraphicsPreset::High);
        let ultra = vegetation_plan(GraphicsPreset::Ultra);
        for plan in [high, ultra] {
            assert!(plan.dense);
            assert!(plan.plants() >= medium.plants() * DENSE_MIN_FACTOR);
            assert!(plan.instances() >= medium.instances() * DENSE_MIN_FACTOR);
            assert!(plan.instances() > CHEAP_INSTANCE_CAP);
            assert!(plan.fine_plants() > 0);
            assert!(plan.fine_plants() < plan.plants());
            assert!(plan.fine_segments > plan.coarse_segments);
            assert!(plan.near_radius > YARD_CLEAR);
            assert!(plan.reach > plan.near_radius);
            // Far plants stay at or under Medium's segment count.
            assert!(plan.coarse_segments <= medium.coarse_segments);
        }
        assert!(ultra.plants() > high.plants());
        assert!(ultra.instances() > high.instances());
        assert!(ultra.fine_segments > high.fine_segments);
        assert!(ultra.reach > high.reach);
        assert_eq!(field(GraphicsPreset::High).len() as u32, expected_instances(GraphicsPreset::High));
        assert_eq!(field(GraphicsPreset::Ultra).len() as u32, expected_instances(GraphicsPreset::Ultra));
        // STONE-FOLIAGE-CLEAR-1: Fine-LOD tufts/shrubs inside near_radius (< 28m stone plate) are cleared; Coarse off-plate tufts/shrubs remain.
        assert_eq!(draws(GraphicsPreset::High), 7);
        assert_eq!(draws(GraphicsPreset::Ultra), 8);
        let high_field = field(GraphicsPreset::High);
        assert!(high_field.iter().any(|inst| inst.lod == VegLodTier::Fine));
        assert!(high_field.iter().any(|inst| inst.lod == VegLodTier::Coarse));
    }

    #[test]
    fn lod_segments_follow_the_preset() {
        assert_eq!(
            lod_segments(vegetation_plan(GraphicsPreset::Low), VegLodTier::Coarse),
            4
        );
        assert_eq!(
            lod_segments(vegetation_plan(GraphicsPreset::Medium), VegLodTier::Coarse),
            5
        );
        assert_eq!(
            lod_segments(vegetation_plan(GraphicsPreset::High), VegLodTier::Fine),
            8
        );
        assert_eq!(
            lod_segments(vegetation_plan(GraphicsPreset::High), VegLodTier::Coarse),
            4
        );
        assert_eq!(
            lod_segments(vegetation_plan(GraphicsPreset::Ultra), VegLodTier::Fine),
            12
        );
        for part in [
            VegPart::Tuft,
            VegPart::Shrub,
            VegPart::Trunk,
            VegPart::Canopy,
            VegPart::Round,
        ] {
            let coarse = veg_mesh(part, 4).count_vertices();
            let fine = veg_mesh(part, 12).count_vertices();
            assert!(fine > coarse, "{part:?} {coarse} -> {fine}");
        }
        let canopy = prototype_mesh(VegPart::Canopy, 4, GraphicsPreset::Low);
        assert_eq!(
            canopy.attribute(Mesh::ATTRIBUTE_COLOR).map(|c| c.len()),
            Some(canopy.count_vertices())
        );
        assert!(prototype_mesh(VegPart::Trunk, 4, GraphicsPreset::Ultra)
            .attribute(Mesh::ATTRIBUTE_COLOR)
            .is_none());
    }

    #[test]
    fn instance_batches_share_one_mesh_per_part_and_lod() {
        let hand = [
            VegInstance {
                part: VegPart::Tuft,
                lod: VegLodTier::Coarse,
                translation: Vec3::ZERO,
                yaw: 0.0,
                scale: 1.0,
            },
            VegInstance {
                part: VegPart::Tuft,
                lod: VegLodTier::Coarse,
                translation: Vec3::X,
                yaw: 0.2,
                scale: 1.1,
            },
            VegInstance {
                part: VegPart::Tuft,
                lod: VegLodTier::Fine,
                translation: Vec3::Z,
                yaw: 0.4,
                scale: 1.2,
            },
            VegInstance {
                part: VegPart::Trunk,
                lod: VegLodTier::Coarse,
                translation: Vec3::Y,
                yaw: 0.1,
                scale: 1.0,
            },
            VegInstance {
                part: VegPart::Canopy,
                lod: VegLodTier::Coarse,
                translation: Vec3::Y,
                yaw: 0.1,
                scale: 1.0,
            },
        ];
        let batches = instance_batches(&hand);
        assert_eq!(batches.len(), 4);
        assert_eq!(
            batches
                .iter()
                .map(|batch| batch.indices.len())
                .sum::<usize>(),
            hand.len()
        );
        assert_eq!(
            batches[0].key,
            VegBatchKey {
                part: VegPart::Tuft,
                lod: VegLodTier::Coarse,
            }
        );
        assert_eq!(batches[0].indices, vec![0, 1]);

        for preset in GraphicsPreset::ALL {
            let instances = field(preset);
            let batches = instance_batches(&instances);
            let mut seen = vec![false; instances.len()];
            for batch in &batches {
                assert!(
                    batch.indices.len() >= 2,
                    "{preset:?} {:?} is a single",
                    batch.key
                );
                for index in &batch.indices {
                    assert!(!seen[*index]);
                    seen[*index] = true;
                    assert_eq!(instances[*index].part, batch.key.part);
                    assert_eq!(instances[*index].lod, batch.key.lod);
                }
            }
            assert!(seen.into_iter().all(|hit| hit));
            assert!(batches.len() < instances.len() / 4);
        }
    }

    #[test]
    fn field_stays_outside_the_yard_and_is_deterministic() {
        assert_eq!(field(GraphicsPreset::Ultra), field(GraphicsPreset::Ultra));
        assert_ne!(
            vegetation_plan(GraphicsPreset::Low).tufts,
            vegetation_plan(GraphicsPreset::High).tufts
        );
        for preset in GraphicsPreset::ALL {
            let plan = vegetation_plan(preset);
            for inst in field(preset) {
                let xz = Vec2::new(inst.translation.x, inst.translation.z);
                assert!(xz.length() + 1.0e-3 >= YARD_CLEAR, "{preset:?} {xz:?}");
                assert!(xz.length() <= plan.reach + 1.0e-3 || (matches!(inst.part, VegPart::Trunk | VegPart::Canopy | VegPart::Round) && FIELD_TREES.iter().any(|&(x, z, s, _)| (inst.translation.x.to_bits() == x.to_bits() && inst.translation.z.to_bits() == z.to_bits() && TIER_SCALE.iter().any(|k| inst.scale.to_bits() == (s * k).to_bits())) || (inst.part == VegPart::Round && CROWN_LOBES.iter().any(|l| inst.scale.to_bits() == (s * l.3).to_bits()))) && matches!(preset, GraphicsPreset::Mobile | GraphicsPreset::Low | GraphicsPreset::Medium)), "{preset:?} {xz:?}");
                assert!(
                    xz.distance(CAMERA_XZ) + 1.0e-3 >= CAMERA_CLEAR,
                    "{preset:?} {xz:?}"
                );
                assert!(inst.scale > 0.0);
                // YARD-TREES-1: a broadleaf lobe stands up to 0.6 of the tree's scale to the side of its trunk.
                let lobe_slack = if inst.part == VegPart::Round { 1.1 * inst.scale } else { 0.0 };
                if inst.lod == VegLodTier::Fine {
                    assert!(xz.length() <= plan.near_radius + 1.0e-3 + lobe_slack);
                } else if plan.dense {
                    assert!(xz.length() + 1.0e-3 >= plan.near_radius);
                }
            }
        }
    }

    #[test]
    fn plants_sit_on_the_shaped_surface() {
        use crate::terrain::{play_footprint, shelf_offset, COURT_RADIUS, PLAY_FLOOR_Y};

        for preset in GraphicsPreset::ALL {
            let plants = vegetation_plants(preset);
            let instances = vegetation_instances(&plants);
            assert_eq!(instances.len() as u32, expected_instances(preset));
            for inst in &instances {
                let ground = seated_y(inst.translation.x, inst.translation.z);
                match inst.part {
                    VegPart::Tuft | VegPart::Shrub | VegPart::Trunk => {
                        assert!(
                            (inst.translation.y - ground).abs() < 1.0e-4,
                            "{preset:?} {:?} {}",
                            inst.part,
                            inst.translation.y
                        );
                    }
                    VegPart::Canopy | VegPart::Round => {
                        // LEVEL-DRESS-1: tier k of a tree of scale s has scale s * TIER_SCALE[k] and sits TIER_RISE[k] * s above the first tier.
                        // YARD-TREES-1: lobe k of a broadleaf tree has scale s * CROWN_LOBES[k].3 and sits CROWN_LOBES[k].1 * s above it.
                        let on_tier = crown_bases(inst).iter().any(|b| (b - ground).abs() < 1.0e-4);
                        assert!(
                            on_tier,
                            "{preset:?} canopy {}",
                            inst.translation.y
                        );
                    }
                }
                if play_footprint(inst.translation.x, inst.translation.z) {
                    let base = match inst.part {
                        VegPart::Canopy | VegPart::Round => {
                            // LEVEL-DRESS-1: the lowest tier (YARD-TREES-1: or lobe) that explains this instance (see the check above).
                            crown_bases(inst).into_iter()
                                .min_by(|a, b| (a - GROUND_LIFT).abs().total_cmp(&(b - GROUND_LIFT).abs())).unwrap()
                        }
                        _ => inst.translation.y,
                    };
                    assert!(
                        (base - GROUND_LIFT).abs() < 1.0e-4,
                        "{preset:?} footprint plant moved"
                    );
                }
            }
            // Cheap reaches stay inside the court, so the old lift holds.
            if matches!(
                preset,
                GraphicsPreset::Mobile | GraphicsPreset::Low | GraphicsPreset::Medium
            ) {
                assert!(vegetation_plan(preset).reach < COURT_RADIUS);
                assert!(instances.iter().all(|inst| {
                    let base = match inst.part {
                        VegPart::Canopy | VegPart::Round => {
                            // LEVEL-DRESS-1: the lowest tier (YARD-TREES-1: or lobe) that explains this instance (see the check above).
                            crown_bases(inst).into_iter()
                                .min_by(|a, b| (a - GROUND_LIFT).abs().total_cmp(&(b - GROUND_LIFT).abs())).unwrap()
                        }
                        _ => inst.translation.y,
                    };
                    (base - GROUND_LIFT).abs() < 1.0e-4
                }));
            }
        }

        let ultra = field(GraphicsPreset::Ultra);
        assert!(ultra.iter().any(|inst| {
            let r = Vec2::new(inst.translation.x, inst.translation.z).length();
            r > COURT_RADIUS && shelf_offset(inst.translation.x, inst.translation.z) < -0.5
        }));
        assert!(ultra
            .iter()
            .any(|inst| { inst.part == VegPart::Trunk && inst.translation.y < GROUND_LIFT - 0.5 }));
        // The drop is the shelf, not a new floor height on the yard.
        assert_eq!(seated_y(0.0, 0.0), GROUND_LIFT);
        assert!(seated_y(COURT_RADIUS + 2.0, 0.0) < PLAY_FLOOR_Y);
    }

    #[test]
    fn sanctuary_only() {
        assert!(vegetation_shown(None));
        assert!(vegetation_shown(Some(0)));
        for realm in [Some(1u8), Some(2), Some(3), Some(4)] {
            assert!(!vegetation_shown(realm));
        }
    }

    #[test]
    fn ground_and_earth_hues_stay() {
        // Valley earth is the yard / floor hue. This card does not retune it.
        assert_eq!(
            painterly_srgb(PainterlyRole::Ground, [0.33, 0.40, 0.20]),
            [0.33, 0.40, 0.20]
        );
        assert_eq!(painterly_srgb(PainterlyRole::Earth, TRUNK_SRGB), TRUNK_SRGB);
        assert_eq!(part_role(VegPart::Trunk), PainterlyRole::Earth);
        let leaf = painterly_srgb(PainterlyRole::Foliage, CANOPY_SRGB);
        assert!(leaf[1] > leaf[0] && leaf[1] > leaf[2]);
    }

    #[test]
    fn spawn_instances_share_handles_and_track_the_preset() {
        use bevy::asset::AssetPlugin;
        use shared::local_settings::LocalSettings;

        fn boot(preset: GraphicsPreset) -> App {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, AssetPlugin::default()))
                .init_asset::<Mesh>()
                .init_asset::<StandardMaterial>()
                .init_asset::<PainterlyMaterial>()
                .add_plugins(VegetationPlugin)
                .insert_resource(SoftPlayerRealm { current: Some(0) });
            let mut inner = LocalSettings::default();
            inner.set_graphics_preset(preset);
            app.insert_resource(LocalSettingsState {
                inner,
                dirty: false,
            });
            app
        }

        fn veg_rows(world: &mut World) -> Vec<(VegMark, Handle<Mesh>, bevy::asset::UntypedAssetId)> {
            let mut plain =
                world.query::<(&VegMark, &Mesh3d, &MeshMaterial3d<StandardMaterial>)>();
            let mut rows: Vec<_> = plain
                .iter(world)
                .map(|(mark, mesh, material)| (*mark, mesh.0.clone(), material.0.id().untyped()))
                .collect();
            let mut painted =
                world.query::<(&VegMark, &Mesh3d, &MeshMaterial3d<PainterlyMaterial>)>();
            rows.extend(painted.iter(world).map(|(mark, mesh, material)| {
                (*mark, mesh.0.clone(), material.0.id().untyped())
            }));
            rows
        }

        fn tally(app: &mut App) -> (usize, usize, usize) {
            let rows = veg_rows(app.world_mut());
            let meshes: HashSet<_> = rows.iter().map(|row| row.1.id()).collect();
            let materials: HashSet<_> = rows.iter().map(|row| row.2).collect();
            (rows.len(), meshes.len(), materials.len())
        }

        let mut app = boot(GraphicsPreset::Low);
        app.update();
        // STONE-FOLIAGE-CLEAR-1: Low reach <= 28m cobblestone plate, so only the 3 tree parts spawn (0 tufts/shrubs on paving).
        assert_eq!(tally(&mut app), (expected_instances(GraphicsPreset::Low) as usize, 3, 3));
        app.update();
        assert_eq!(tally(&mut app).0, expected_instances(GraphicsPreset::Low) as usize);

        app.world_mut()
            .resource_mut::<LocalSettingsState>()
            .inner
            .set_graphics_preset(GraphicsPreset::Ultra);
        app.update();
        let ultra = vegetation_plan(GraphicsPreset::Ultra);
        assert_eq!(tally(&mut app), (expected_instances(GraphicsPreset::Ultra) as usize, 8, 5)); // STONE-FOLIAGE-CLEAR-1: 5 Coarse + 3 Fine tree meshes (0 Fine tufts/shrubs on cobblestone)

        let world = app.world_mut();
        let rows = veg_rows(world);
        let mut mesh_by_key: HashMap<VegBatchKey, AssetId<Mesh>> = HashMap::new();
        let mut material_by_part: HashMap<VegPart, bevy::asset::UntypedAssetId> = HashMap::new();
        for (mark, mesh, material) in &rows {
            let key = VegBatchKey {
                part: mark.part,
                lod: mark.lod,
            };
            if let Some(prev) = mesh_by_key.get(&key) {
                assert_eq!(*prev, mesh.id());
            } else {
                mesh_by_key.insert(key, mesh.id());
            }
            if let Some(prev) = material_by_part.get(&mark.part) {
                assert_eq!(*prev, *material);
            } else {
                material_by_part.insert(mark.part, *material);
            }
        }
        assert_eq!(mesh_by_key.len(), 8); // STONE-FOLIAGE-CLEAR-1: 5 Coarse + 3 Fine tree meshes
        assert_eq!(material_by_part.len(), 5); // YARD-TREES-1: was 4
        assert_ne!(
            mesh_by_key[&VegBatchKey {
                part: VegPart::Canopy,
                lod: VegLodTier::Fine,
            }],
            mesh_by_key[&VegBatchKey {
                part: VegPart::Canopy,
                lod: VegLodTier::Coarse,
            }]
        );
        let assets = world.resource::<Assets<Mesh>>();
        let fine = rows
            .iter()
            .find(|row| row.0.part == VegPart::Canopy && row.0.lod == VegLodTier::Fine)
            .unwrap();
        let coarse = rows
            .iter()
            .find(|row| row.0.part == VegPart::Canopy && row.0.lod == VegLodTier::Coarse)
            .unwrap();
        let fine_verts = assets.get(&fine.1).unwrap().count_vertices();
        let coarse_verts = assets.get(&coarse.1).unwrap().count_vertices();
        assert_eq!(
            fine_verts,
            veg_mesh(VegPart::Canopy, ultra.fine_segments).count_vertices()
        );
        assert_eq!(
            coarse_verts,
            veg_mesh(VegPart::Canopy, ultra.coarse_segments).count_vertices()
        );
        assert!(fine_verts > coarse_verts);

        app.world_mut().resource_mut::<SoftPlayerRealm>().current = Some(3);
        app.update();
        assert_eq!(tally(&mut app).0, 0);
        app.world_mut().resource_mut::<SoftPlayerRealm>().current = Some(0);
        app.update();
        assert_eq!(tally(&mut app).0, expected_instances(GraphicsPreset::Ultra) as usize);
    }

    #[test]
    fn proc_kit_veg_mesh_is_byte_identical_per_part_and_segments() {
        for part in [VegPart::Tuft, VegPart::Shrub, VegPart::Trunk, VegPart::Canopy, VegPart::Round] {
            for segments in [3, 4, 8, 12] {
                let a = veg_mesh(part, segments);
                let b = veg_mesh(part, segments);
                assert_eq!(
                    format!("{:?}", a.attribute(Mesh::ATTRIBUTE_POSITION)),
                    format!("{:?}", b.attribute(Mesh::ATTRIBUTE_POSITION)),
                    "{part:?} {segments}"
                );
                assert_eq!(
                    format!("{:?}", a.attribute(Mesh::ATTRIBUTE_NORMAL)),
                    format!("{:?}", b.attribute(Mesh::ATTRIBUTE_NORMAL)),
                    "{part:?} {segments}"
                );
            }
        }
    }

    /// YARD-TREES-1: was a count match against Bevy's cone and cylinder builders. The meshes are no longer cones or cylinders, so this
    /// pins what the field relies on instead: height and reach windows, a flat base, non-indexed flat-shaded triangles, unit normals.
    #[test]
    fn proc_kit_veg_mesh_keeps_trunk_radius_and_bounds() {
        // (part, lowest allowed top, highest allowed top, widest allowed reach)
        let windows = [
            (VegPart::Tuft, 0.40_f32, 0.66_f32, 0.45_f32),
            (VegPart::Shrub, 0.95, 1.10, 0.90),
            (VegPart::Trunk, TRUNK_HEIGHT - 1e-5, TRUNK_HEIGHT + 1e-5, TRUNK_BRANCH_R + 1e-5),
            (VegPart::Canopy, 2.04, 2.06, 0.95 * 1.05),
            (VegPart::Round, 1.25, 1.45, 0.95 * 1.15),
        ];
        for (part, lo, hi, reach) in windows {
            let mut last = 0;
            for segments in [3, 4, 8, 12] {
                let mesh = veg_mesh(part, segments);
                assert!(mesh.indices().is_none(), "{part:?} is flat-shaded triangles, not an indexed primitive");
                let n = mesh.count_vertices();
                assert!(n > 0 && n.is_multiple_of(3) && n >= last, "{part:?} {segments} {n}");
                last = n;
                let Some(bevy::mesh::VertexAttributeValues::Float32x3(positions)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else { panic!("{part:?} positions") };
                let Some(bevy::mesh::VertexAttributeValues::Float32x3(normals)) = mesh.attribute(Mesh::ATTRIBUTE_NORMAL) else { panic!("{part:?} normals") };
                assert!(normals.iter().all(|v| (Vec3::from(*v).length() - 1.0).abs() < 1e-3), "{part:?} unit normals");
                let (mut top, mut wide) = (0.0_f32, 0.0_f32);
                for p in positions {
                    assert!(p.iter().all(|c| c.is_finite()) && p[1] >= 0.0, "{part:?} below base");
                    top = top.max(p[1]);
                    wide = wide.max((p[0] * p[0] + p[2] * p[2]).sqrt());
                }
                assert!(top >= lo && top <= hi, "{part:?} {segments} height {top}");
                assert!(wide <= reach, "{part:?} {segments} reach {wide}");
            }
        }
        // The trunk keeps its ground radius at the field's scale-1 contract (collision reads TRUNK_RADIUS).
        let Some(bevy::mesh::VertexAttributeValues::Float32x3(p)) = veg_mesh(VegPart::Trunk, 8).attribute(Mesh::ATTRIBUTE_POSITION).cloned() else { panic!() };
        let base_r = p.iter().filter(|v| v[1] <= 1e-6).map(|v| (v[0] * v[0] + v[2] * v[2]).sqrt()).fold(0.0_f32, f32::max);
        assert!((base_r - TRUNK_RADIUS).abs() < 1e-5, "trunk base {base_r}");
    }

    fn mesh_points(mesh: &Mesh) -> Vec<Vec3> {
        let Some(bevy::mesh::VertexAttributeValues::Float32x3(p)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else { panic!("positions") };
        p.iter().map(|v| Vec3::from(*v)).collect()
    }

    /// YARD-TREES-1 RIG TEST (new meshes): the crowns and the trunk are shaped, not a cone or a stick. The spruce tier has at least two
    /// ledges where the silhouette widens again going up, its hem is scalloped, the broadleaf lobe is lumpy, the trunk flares at the root and tapers.
    #[test]
    fn yard_trees_1_crowns_have_ledges_scallops_lumps_and_the_trunk_tapers() {
        let spruce = mesh_points(&veg_mesh(VegPart::Canopy, 8));
        // Widest radius at each distinct ring height, bottom to top; a ledge is a ring that is clearly wider than the ring below it.
        let mut levels: std::collections::BTreeMap<i32, f32> = std::collections::BTreeMap::new();
        for p in &spruce {
            let w = levels.entry((p.y * 100.0).round() as i32).or_insert(0.0);
            *w = w.max((p.x * p.x + p.z * p.z).sqrt());
        }
        let widest: Vec<f32> = levels.values().copied().collect();
        let ledges = widest.windows(2).filter(|w| w[1] > w[0] + 0.04).count();
        assert!(ledges >= 2, "a spruce tier is stepped, found {ledges} ledges in {widest:?}");
        let mut hem: Vec<f32> = spruce.iter().filter(|p| p.y < 0.3).map(|p| (p.y * 100.0).round() / 100.0).collect();
        hem.sort_by(f32::total_cmp);
        hem.dedup();
        assert!(hem.len() >= 2 && hem.last().unwrap() - hem[0] > 0.1, "the spruce hem is scalloped, not one flat ring: {hem:?}");
        let lobe = mesh_points(&veg_mesh(VegPart::Round, 8));
        // Against the smooth ellipsoid the lobe was cut from (centre 0.5 up, radii 0.95 and 0.80; the clipped floor is skipped), the lumps push vertices off it.
        let off = lobe.iter().filter(|p| p.y > 1e-4).map(|p| ((p.x / 0.95).powi(2) + ((p.y - 0.5) / 0.80).powi(2) + (p.z / 0.95).powi(2) - 1.0).abs()).fold(0.0_f32, f32::max);
        assert!(off > 0.15, "the broadleaf lobe is lumpy, not a smooth ball: {off}");
        let trunk = mesh_points(&veg_mesh(VegPart::Trunk, 8));
        let r_at = |y0: f32, y1: f32| trunk.iter().filter(|p| p.y >= y0 && p.y <= y1).map(|p| (p.x * p.x + p.z * p.z).sqrt()).fold(0.0_f32, f32::max);
        assert!(r_at(0.0, 0.06) > r_at(0.32, 0.62) * 1.3, "the trunk flares at the root");
        assert!(r_at(0.48, 0.62) < r_at(0.20, 0.35), "the lower stem tapers upward");
        assert!(r_at(0.80, TRUNK_HEIGHT) > TRUNK_FLARE_R * 1.5, "the upper trunk carries visible branching limbs");
    }

    /// YARD-TREES-1: the field mixes two species, a stand is never all one shape, and every kind of tree is a lathe mesh.
    #[test]
    fn yard_trees_1_a_stand_mixes_spruce_and_broadleaf() {
        let round = FIELD_TREES.iter().filter(|t| tree_is_round(t.0, t.1)).count();
        assert!((3..=8).contains(&round), "{round} of {} field trees are broadleaf", FIELD_TREES.len());
        let sizes: std::collections::BTreeSet<u32> = FIELD_TREES.iter().map(|t| (t.2 * 100.0) as u32).collect();
        assert!(sizes.len() >= 5, "field trees come in several sizes: {sizes:?}");
        assert_eq!(CROWN_LOBES.len() as u32, CANOPY_TIERS, "a broadleaf tree has as many crown parts as a spruce has tiers, so the counts hold");
        assert!(CROWN_LOBES.windows(2).all(|w| w[1].1 > w[0].1 && w[1].3 < w[0].3), "lobes climb and shrink");
        for preset in GraphicsPreset::ALL {
            let parts = vegetation_instances(&vegetation_plants(preset));
            assert!(parts.iter().any(|i| i.part == VegPart::Canopy) && parts.iter().any(|i| i.part == VegPart::Round), "{preset:?} shows both species");
        }
    }

    /// YARD-TREES-2: no bare Bevy primitive is a tree anywhere in the client. Scans the production text of every client source file for
    /// primitive mesh constructors and compares the per-file count with this list, where each file carries the reason its primitives are not trees.
    /// A new primitive anywhere fails this test until it is listed with a reason. The one place that still shapes a tree from primitives
    /// (light_gen.rs, the POWRUSH_GEN=light scatter, off by default) is listed apart and flagged.
    #[test]
    fn yard_trees_2_primitive_mesh_allowlist_covers_the_whole_client() {
        const TOKENS: [&str; 18] = [
            "Cone {", "Cone::", "ConeMeshBuilder", "CylinderMeshBuilder", "Cylinder::new", "Cylinder {", "Capsule3d", "Capsule::", "Sphere::new", "Sphere {",
            "Cuboid::new", "Cuboid {", "Torus", "Plane3d", "Tetrahedron", "Triangle3d", "Mesh::from(Sphere", "Mesh::from(Cuboid",
        ];
        // (file, lines of production code that build a primitive, reason it is not a tree)
        const NOT_TREES: [(&str, usize, &str); 40] = [
            ("atmos_light_sky.rs", 1, "ATMOS-LIGHT-SKY-1: the luminous sun disc sphere on the sky dome"),
            ("aim_assist.rs", 1, "AIM-ASSIST-1: the thin gold aim line from the player to the assisted target"),
            ("class_kits.rs", 1, "the Vaultlance's flat strike strip"),
            ("climate_plane.rs", 4, "the plate ground plane and the plate-edge fence posts and rails"),
            ("combat_core.rs", 3, "the lunge and rise telegraph discs (FIRST-FIGHT-SIGNPOST-1: the foe is a built mesh, foe_body.rs)"),
            ("creator_preview.rs", 6, "CREATOR-PREVIEW-1: the creator preview stage plinth and gold rim, and the no-file fallback body capsule and head, shown only in the creator; CREATOR-APPEARANCE-LOOK-1: freckle spheres on the hero face; CREATOR-HAIR-LOOK-1: sculpted hair curl lobes on the hero Head bone"),
            ("depths_landing.rs", 5, "the Depths landing disc, node sphere, crystal vein cone, bulb and glow sphere"),
            ("droid.rs", 4, "the droid body block and its telegraph discs"),
            ("endgame_arena.rs", 12, "ENDGAME-ARENA-1 + ARENA-ART-PASS-1: arena floor pad, boundary pylons, perimeter stones, sentry/warden/pillar meshes and overhead HP bars"),
            ("fight_end.rs", 2, "the defeat ring and the find gem"),
            ("flow_weather.rs", 2, "the weather motes"),
            ("grazer.rs", 1, "the grazer body sphere"),
            ("heartwood_lip.rs", 5, "the Heartwood walkway, rib, threshold node and pond"),
            ("heartwood_wards.rs", 1, "the ward posts"),
            ("homeland.rs", 18, "the Coalition Reach beacon, road, gate, lift pad, flag and lamp (plinth, crown, finial and banners are sculpted meshes)"),
            ("human_presence.rs", 7, "the player person's capsule-and-sphere rig"),
            ("level_up.rs", 2, "the level-up light column and its sparks"),
            ("tend_feel.rs", 2, "the tend halo and its rising motes"),
            ("living_ecology.rs", 2, "the crystal spire and the mycelium thread (Threshold, Horizon and Depths only, not the yard; listed as the next card)"),
            ("local_human_sim.rs", 1, "the practice traveler capsule"),
            ("loot_glow.rs", 2, "the loot disc and pillar"),
            ("mercy_harvest_nodes.rs", 0, "none: WORLD-PROPS-POLISH-1 replaced the sphere with a faceted crystal gem mesh"),
            ("sky_backdrop.rs", 2, "the sky dome sphere and the snow cap cone on a mountain peak, not a conifer"),
            ("stone_foliage_clear.rs", 3, "STONE-FOLIAGE-CLEAR-1: sculpted octagonal stone-curbed soil planters for courtyard trees"),
            ("stone_ground.rs", 1, "the stone ground tile plane"),
            ("waypoint.rs", 0, "none: WORLD-ART-HERO-1 replaced the waypoint cylinder shaft with a sculpted floating runestone beacon"),
            ("hero_armour.rs", 0, "none: WORLD-ART-HERO-1 hero armour silhouette and Sanctuary plaza lanterns use sculpted flat-shaded meshes"),
            ("world_props.rs", 13, "WORLD-PROPS-POLISH-1: Forge pillars/arch/anvil/hammer, Ore Vein seams, and Vance banner crossbar/emblem (plinths, rings, embers, shards, shrines and pennant are sculpted meshes), not trees"),
            ("starting_quests.rs", 0, "none: CHARACTER-LOOK-1 replaced Warden Vance and the 3D !/? marker with sculpted flat-shaded meshes"),
            ("worker_droid.rs", 0, "none: CHARACTER-LOOK-1 replaced the Mining Worker Droid chassis, nacelles, visor, beam and sparks with sculpted meshes"),
            ("character_shapes.rs", 0, "none: CHARACTER-LOOK-1 sculpted Warden Vance and Mining Droid meshes are flat-shaded soups"),
            ("wood_expedition.rs", 2, "the carried bark chip (an item in hand) and the import for it, not a tree"),
            ("vegetation.rs", 0, "none: the field trees, tufts and shrubs are shaped meshes"),
            ("prop_shapes.rs", 0, "none: the deer, the rock and the stepping stone are shaped meshes"),
            ("yard_regrowth.rs", 0, "none: the sapling is the shaped spruce"),
            ("unbound_camp.rs", 13, "UNBOUND-CAMP-1: angular salvaged deck plates, shelter plates, posts, mast, seams and crate of the Unbound camp, not trees"),
            ("salvage_compact.rs", 21, "SALVAGE-COMPACT-1: rectangular steel yard deck, stacked salvaged plates, gantry crane, barter bench, scale and banner poles of Rustgate, not trees"),
            ("cell_rack.rs", 6, "CELL-RACK-1: slate deck, steel base, posts, shelves, glow strip and steel-blue cells of the Power Cell Rack, not trees"),
            ("ledge_ramps.rs", 1, "LEDGE-ESCAPE-1: stepped stone ramp blocks through the Sanctuary court riser, not trees"),
            ("bladehold.rs", 30, "BLADEHOLD-1: iron-slate bastion deck, broken-blade palisade, framed honour duel ring, war banner, forge-pit and four-armed Korrath figures of Bladehold, not trees"),
        ];
        // Tree-shaped primitives that are still primitives, flagged for the lead: the experimental light-gen scatter.
        const TREE_SHAPED_LEFT: [(&str, usize, &str); 1] = [("light_gen.rs", 4, "POWRUSH_GEN=light scatter (off by default): trunk cylinder, canopy and bush spheres and a rock sphere; not in the normal game")];
        fn prod(text: &str) -> &str {
            text.find("mod tests {").map_or(text, |at| &text[..at])
        }
        fn rs_files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            for entry in std::fs::read_dir(dir).expect("client src dir").flatten() {
                let path = entry.path();
                if path.is_dir() {
                    rs_files(&path, out);
                } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
                    out.push(path);
                }
            }
        }
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut files = Vec::new();
        rs_files(&root, &mut files);
        assert!(files.len() > 100, "the whole client is scanned: {} files", files.len());
        let words = ["tree", "trunk", "canopy", "conifer", "sapling", "spruce", "foliage", "leaf"];
        let mut found: Vec<(String, usize)> = Vec::new();
        let mut tree_context: Vec<String> = Vec::new();
        for path in files {
            let rel = path.strip_prefix(&root).unwrap().to_string_lossy().replace('\\', "/");
            let text = std::fs::read_to_string(&path).unwrap();
            let lines: Vec<&str> = prod(&text).lines().collect();
            let mut hits = 0;
            for (n, line) in lines.iter().enumerate() {
                if line.trim_start().starts_with("//") || !TOKENS.iter().any(|t| line.contains(t)) {
                    continue;
                }
                hits += 1;
                let from = n.saturating_sub(2);
                let near = lines[from..=n].join(" ").to_lowercase();
                if words.iter().any(|w| near.contains(w)) {
                    tree_context.push(format!("{rel}:{}", n + 1));
                }
            }
            if hits > 0 {
                found.push((rel, hits));
            }
        }
        found.sort();
        let mut expected: Vec<(String, usize)> = NOT_TREES.iter().filter(|e| e.1 > 0).map(|e| (e.0.to_string(), e.1)).collect();
        expected.extend(TREE_SHAPED_LEFT.iter().map(|e| (e.0.to_string(), e.1)));
        expected.sort();
        assert_eq!(found, expected, "primitive mesh lines per file differ from the list: justify a new one or delete the stale entry");
        // The tree-context rule: outside the flagged light-gen file, no primitive sits on or just under a line that names a tree part.
        tree_context.retain(|at| !at.starts_with("light_gen.rs"));
        assert!(tree_context.is_empty(), "a primitive mesh next to tree wording: {tree_context:?}");
        assert!(NOT_TREES.iter().all(|e| !e.2.is_empty()) && TREE_SHAPED_LEFT.iter().all(|e| !e.2.is_empty()));
    }

    fn raw_points(mesh: &Mesh) -> Vec<[f32; 3]> {
        match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
            Some(bevy::mesh::VertexAttributeValues::Float32x3(v)) => v.clone(),
            _ => panic!("positions"),
        }
    }

    /// The reach and the top of a whole built crown (every part at its layout place, scaled by the tree's scale), from the real meshes.
    fn built_crown(round: bool, segments: u32, scale: f32) -> (f32, f32) {
        let mesh = veg_mesh(if round { VegPart::Round } else { VegPart::Canopy }, segments);
        let points = raw_points(&mesh);
        let (mut reach, mut top) = (0.0_f32, 0.0_f32);
        for (dx, up, dz, part) in tree_layout(round) {
            for p in &points {
                let (x, y, z) = (dx + p[0] * part, up + p[1] * part, dz + p[2] * part);
                reach = reach.max(x.hypot(z) * scale);
                top = top.max(y * scale);
            }
        }
        (reach, top)
    }

    /// YARD-TREES-2: the crown reach and top the expedition and the yard rely on are read from the code and hold against the built meshes at every
    /// preset's resolution (both detail tiers), at scale 1 (the owned tree), the yard scale and the sapling's smallest scale. The yard's worst case is
    /// the broadleaf cluster at about 1.714 m, which the old hand-typed 1.7 did not cover.
    #[test]
    fn yard_trees_2_crown_reach_and_top_are_measured_from_the_meshes() {
        let mut seen = std::collections::BTreeSet::new();
        for preset in GraphicsPreset::ALL {
            let plan = vegetation_plan(preset);
            for lod in [VegLodTier::Coarse, VegLodTier::Fine] {
                seen.insert(lod_segments(plan, lod));
            }
        }
        assert!(seen.len() >= 3, "several resolutions: {seen:?}");
        let mut widest_yard = 0.0_f32;
        for &segments in &seen {
            for scale in [crate::yard_regrowth::SAPLING_MIN, 1.0, crate::living_ecology::YARD_TREE_SCALE] {
                for round in [false, true] {
                    let (reach, top) = built_crown(round, segments, scale);
                    assert!(reach <= crown_reach(scale, round) + 1e-4, "round {round} seg {segments} scale {scale}: built reach {reach} over bound {}", crown_reach(scale, round));
                    assert!(top <= crown_top(scale, round) + 1e-4, "round {round} seg {segments} scale {scale}: built top {top} over bound {}", crown_top(scale, round));
                    assert!(reach >= crown_reach(scale, round) * 0.80, "the reach bound is not loose: built {reach} vs {}", crown_reach(scale, round));
                    assert!(top >= crown_top(scale, round) * 0.97, "the top bound is not loose: built {top} vs {}", crown_top(scale, round));
                    if scale == crate::living_ecology::YARD_TREE_SCALE {
                        widest_yard = widest_yard.max(reach);
                    }
                }
            }
        }
        let yard = crate::living_ecology::yard_crown_reach();
        assert!(widest_yard <= yard + 1e-4, "built yard crowns ({widest_yard}) fit the yard reach {yard}");
        assert!(yard > 1.7, "the old hand-typed 1.7 m was too small: {yard}");
        assert!((yard - 1.714).abs() < 0.002, "the yard reach is the broadleaf cluster at yard scale: {yard}");
        // The spruce hem is its widest ring, exactly.
        let (hem, _) = built_crown(false, 6, 1.0);
        assert!((hem - SPRUCE_R).abs() < 1e-4, "spruce hem {hem}");
        // The yard's own numbers still describe the layout: crown base, scale.
        assert_eq!(crate::living_ecology::YARD_TREE_SCALE, 1.25);
        assert!((crate::living_ecology::YARD_CROWN_BASE - TRUNK_HEIGHT * CANOPY_SIT * crate::living_ecology::YARD_TREE_SCALE).abs() < 0.01);
        // The trunk's root flare, ground collider ring, upper branch reach and height.
        let trunk = raw_points(&veg_mesh(VegPart::Trunk, 6));
        let root_flare = trunk.iter().filter(|p| p[1] <= 0.10).map(|p| p[0].hypot(p[2])).fold(0.0_f32, f32::max);
        let widest = trunk.iter().map(|p| p[0].hypot(p[2])).fold(0.0_f32, f32::max);
        let ground = trunk.iter().filter(|p| p[1].abs() < 1e-5).map(|p| p[0].hypot(p[2])).fold(0.0_f32, f32::max);
        let high = trunk.iter().map(|p| p[1]).fold(0.0_f32, f32::max);
        assert!((root_flare - TRUNK_FLARE_R).abs() < 1e-4 && widest <= TRUNK_BRANCH_R + 1e-4 && (ground - TRUNK_RADIUS).abs() < 1e-4 && (high - TRUNK_HEIGHT).abs() < 1e-4, "{root_flare} {widest} {ground} {high}");
    }

    /// YARD-TREES-2: the shared layout is where the field trees' crown instances really stand, for a spruce and a broadleaf tree.
    #[test]
    fn yard_trees_2_layout_matches_the_field_instances() {
        let (mut spruce, mut round) = (None, None);
        for i in 0..200 {
            let (x, z) = (3.0 + i as f32 * 0.7, -4.0 + i as f32 * 0.3);
            if tree_is_round(x, z) { round.get_or_insert((x, z)); } else { spruce.get_or_insert((x, z)); }
        }
        for (kind, (x, z)) in [(false, spruce.unwrap()), (true, round.unwrap())] {
            let scale = 1.3;
            let plant = VegPlant { kind: VegKind::Tree, lod: VegLodTier::Fine, x, z, scale, yaw: 0.0 };
            let crowns: Vec<_> = vegetation_instances(&[plant]).into_iter().filter(|i| i.part != VegPart::Trunk).collect();
            let ground = seated_y(x, z);
            let layout = tree_layout(kind);
            assert_eq!(crowns.len(), layout.len());
            for (inst, (dx, up, dz, part)) in crowns.iter().zip(layout) {
                let want = Vec3::new(x + dx * scale, ground + up * scale, z + dz * scale);
                assert!(inst.translation.distance(want) < 1e-4, "{kind}: {:?} vs {want:?}", inst.translation);
                assert!((inst.scale - scale * part).abs() < 1e-5);
            }
        }
    }

    /// YARD-TREES-2: the far belt's shaped tier and trunk hold the footprint of the cone and cylinder they replace (so the belt does not move or thin out),
    /// are ledged like the near spruce, and are flat-shaded triangles.
    #[test]
    fn yard_trees_2_far_conifer_meshes_hold_the_old_footprint() {
        let tier = far_conifer_tier_mesh();
        let pts = raw_points(&tier);
        let reach = pts.iter().map(|p| p[0].hypot(p[2])).fold(0.0_f32, f32::max);
        let top = pts.iter().map(|p| p[1]).fold(0.0_f32, f32::max);
        let base = pts.iter().map(|p| p[1]).fold(f32::MAX, f32::min);
        assert!((reach - FAR_TIER_R).abs() < 1e-4 && (top - FAR_TIER_H).abs() < 1e-4 && base.abs() < 1e-5, "{reach} {top} {base}");
        assert!(tier.indices().is_none(), "flat-shaded triangles");
        let ledge = pts.iter().filter(|p| (p[1] - 1.15).abs() < 1e-4).map(|p| p[0].hypot(p[2])).fold(0.0_f32, f32::max);
        assert!(ledge > 0.55 && ledge < 0.7, "a waist ring under the ledge: {ledge}");
        let trunk = raw_points(&far_conifer_trunk_mesh());
        let (r, h) = (trunk.iter().map(|p| p[0].hypot(p[2])).fold(0.0_f32, f32::max), trunk.iter().map(|p| p[1]).fold(0.0_f32, f32::max));
        assert!((r - FAR_TRUNK_R).abs() < 1e-4 && (h - FAR_TRUNK_H).abs() < 1e-4, "{r} {h}");
    }

    fn bits_eq(left: &[VegPlant], right: &[VegPlant]) -> bool {
        left.len() == right.len() && left.iter().zip(right).all(|(a, b)| {
            a.kind == b.kind && a.lod == b.lod && a.x.to_bits() == b.x.to_bits() && a.z.to_bits() == b.z.to_bits()
                && a.scale.to_bits() == b.scale.to_bits() && a.yaw.to_bits() == b.yaw.to_bits()
        })
    }

    #[test]
    fn clearance_keeps_an_absent_disk_bitwise_and_moves_only_the_overlap() {
        for preset in GraphicsPreset::ALL {
            let raw = vegetation_plants(preset);
            let same = cleared_plants(preset, None).unwrap();
            assert!(bits_eq(&raw, &same), "{preset:?}");
            let site = crate::wood_expedition::first_passing_site().unwrap();
            let disk = crate::wood_expedition::WoodClearance::reserve(site);
            let cleared = cleared_plants(preset, Some(&disk)).unwrap_or_else(|| panic!("{preset:?} exhausted"));
            assert_eq!(cleared.len(), raw.len());
            for (before, after) in raw.iter().zip(&cleared) {
                assert_eq!(before.scale.to_bits(), after.scale.to_bits());
                assert_eq!(before.yaw.to_bits(), after.yaw.to_bits());
                let fp = footprint(after.kind, after.scale);
                let xz = Vec2::new(after.x, after.z);
                let overlapped = Vec2::new(before.x, before.z).distance(disk.center) < disk.radius + fp;
                if !overlapped {
                    assert_eq!(before.x.to_bits(), after.x.to_bits());
                    assert_eq!(before.z.to_bits(), after.z.to_bits());
                } else {
                    let (inner, outer) = ring_for(&vegetation_plan(preset), after.lod);
                    assert!(place_ok(xz, fp, &disk, inner, outer), "{preset:?} {xz:?}");
                }
            }
            assert_eq!(cleared.iter().filter(|p| p.kind == VegKind::Tree).count(), raw.iter().filter(|p| p.kind == VegKind::Tree).count());
        }
        assert!(cleared_plants(GraphicsPreset::Medium, Some(&crate::wood_expedition::WoodClearance { center: Vec2::ZERO, radius: 10_000.0 })).is_none());
        let raw = vegetation_plants(GraphicsPreset::Medium);
        let tree = raw.iter().find(|plant| plant.kind == VegKind::Tree).unwrap();
        let disk = crate::wood_expedition::WoodClearance { center: Vec2::new(tree.x, tree.z), radius: 0.4 };
        let moved = cleared_plants(GraphicsPreset::Medium, Some(&disk)).unwrap();
        assert_ne!(moved[raw.iter().position(|plant| plant.x.to_bits() == tree.x.to_bits()).unwrap()].x.to_bits(), tree.x.to_bits());
        for (before, after) in raw.iter().zip(&moved) {
            assert_eq!(before.scale.to_bits(), after.scale.to_bits());
            assert_eq!(before.yaw.to_bits(), after.yaw.to_bits());
        }
    }

    #[test]
    fn one_cleared_list_feeds_trunks_and_instances_and_the_cache() {
        use bevy::asset::AssetPlugin;
        use shared::local_settings::LocalSettings;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_asset::<PainterlyMaterial>()
            .add_plugins(VegetationPlugin)
            .insert_resource(SoftPlayerRealm { current: Some(0) });
        let mut inner = LocalSettings::default();
        inner.set_graphics_preset(GraphicsPreset::Medium);
        app.insert_resource(LocalSettingsState { inner, dirty: false });
        let site = crate::wood_expedition::first_passing_site().unwrap();
        let reserved = crate::wood_expedition::WoodClearance::reserve(site);
        app.insert_resource(reserved);
        app.update();
        let expect = cleared_plants(GraphicsPreset::Medium, Some(&reserved)).unwrap();
        let trunks: Vec<_> = expect.iter().filter(|p| p.kind == VegKind::Tree).map(|p| (Vec2::new(p.x, p.z), TRUNK_RADIUS * p.scale)).collect();
        assert_eq!(app.world().resource::<FieldTrunks>().0, trunks);
        assert_eq!(trunks.len(), vegetation_plants(GraphicsPreset::Medium).iter().filter(|p| p.kind == VegKind::Tree).count());
        let mut query = app.world_mut().query::<(&VegMark, &Transform)>();
        let spawned: Vec<_> = query.iter(app.world()).filter(|(mark, _)| mark.part == VegPart::Trunk).map(|(_, tf)| tf.translation.xz()).collect();
        assert_eq!(spawned.len(), trunks.len());
        for (center, _) in &trunks { assert!(spawned.iter().any(|xz| xz.distance(*center) < 1e-4)); }
        let live = *app.world().resource::<VegLive>();
        app.insert_resource(crate::wood_expedition::WoodClearance { center: Vec2::ZERO, radius: 10_000.0 });
        app.update();
        assert_eq!(app.world().resource::<FieldTrunks>().0, trunks);
        assert_eq!(*app.world().resource::<VegLive>(), live);
        let tree = vegetation_plants(GraphicsPreset::Medium).into_iter().find(|p| p.kind == VegKind::Tree).unwrap();
        app.insert_resource(crate::wood_expedition::WoodClearance { center: Vec2::new(tree.x, tree.z), radius: 0.5 });
        app.update();
        assert_ne!(app.world().resource::<FieldTrunks>().0, trunks);
        app.world_mut().resource_mut::<SoftPlayerRealm>().current = Some(4);
        app.update();
        assert!(app.world().resource::<FieldTrunks>().0.is_empty());
        app.world_mut().resource_mut::<SoftPlayerRealm>().current = Some(0);
        app.update();
        assert!(!app.world().resource::<FieldTrunks>().0.is_empty());
    }

    /// (plants, trees) whose footprint touches the moat or a riser band [R·cos(π/12) − fp, R + fp].
    fn banded(plants: &[VegPlant]) -> (usize, usize) {
        let chord = (std::f32::consts::PI / 12.0).cos();
        let hit: Vec<&VegPlant> = plants.iter().filter(|p| {
            let (r, m) = (Vec2::new(p.x, p.z).length(), footprint(p.kind, p.scale));
            (r >= crate::water::BATH_INNER - m && r <= crate::water::BATH_OUTER + m)
                || crate::terrain::SHELF_OUTER[..3].iter().any(|&rim| r >= rim * chord - m && r <= rim + m)
        }).collect();
        (hit.len(), hit.iter().filter(|p| p.kind == VegKind::Tree).count())
    }

    /// CARD TREE-SEAT-1 — no plant footprint in a band; counts hold; Mobile, Low,
    /// and Medium tufts and shrubs match the camera-pad scatter within 1e-4 on every OS.
    /// The exact-bit FNV snapshot per preset is Linux-only (libm sin/cos bits).
    #[test]
    fn tree_seat_1_field_clears_moat_and_risers_per_preset() {
        let (mut got, mut snaps) = (Vec::new(), Vec::new());
        for preset in GraphicsPreset::ALL {
            let (plan, plants) = (vegetation_plan(preset), vegetation_plants(preset));
            let count = |kind| plants.iter().filter(|p| p.kind == kind).count() as u32;
            let (dt, ds, dr) = hard_surface_drop(preset);
            assert_eq!((count(VegKind::Tuft), count(VegKind::Shrub), count(VegKind::Tree)), (plan.tufts - dt, plan.shrubs - ds, plan.trees - dr + FIELD_TREES.len() as u32), "{preset:?}");
            let mut rng = Rng::new(VEG_SEED);
            for p in plants.iter().filter(|p| !plan.dense && p.kind != VegKind::Tree) {
                let (lo, hi) = (YARD_CLEAR * YARD_CLEAR, plan.reach * plan.reach);
                let margin = footprint(p.kind, 1.70);
                let mut xz = Vec2::new(0.0, -0.5 * (YARD_CLEAR + plan.reach));
                let mut spare: Option<Rng> = None;
                for _ in 0..32 {
                    let r = match spare.as_mut() { Some(s) => s, None => &mut rng };
                    let (pick, t) = (r.next_f32(), r.next_f32());
                    let at = grove_point(pick, t, lo.sqrt(), hi.sqrt()); // LEVEL-DRESS-1: the grove draw, same two draws as before
                    let ok = at.distance(CAMERA_XZ) >= CAMERA_CLEAR && at.length() >= lo.sqrt() && at.length() <= hi.sqrt() && !in_lane(at, margin);
                    if ok && clears_sanctuary_props(at, margin) { xz = at; break; }
                    if ok && spare.is_none() { spare = Some(Rng::new(rng.0 ^ 0x5EED_5EED)); }
                }
                let (scale, yaw) = (scale_for(p.kind, &mut rng), rng.next_f32() * TAU);
                let near = xz.distance(Vec2::new(p.x, p.z)) <= 1e-4 && (scale - p.scale).abs() <= 1e-4 && (yaw - p.yaw).abs() <= 1e-4;
                assert!(near, "{preset:?} moved from main: {p:?}");
            }
            got.push((preset, banded(&plants)));
            snaps.push(plants.iter().flat_map(|p| [p.x, p.z, p.scale, p.yaw]).fold(0xcbf2_9ce4_8422_2325_u64, |h, v| (h ^ u64::from(v.to_bits())).wrapping_mul(0x100_0000_01b3)));
        }
        use GraphicsPreset::*;
        assert_eq!(got, [(Mobile, (0, 0)), (Low, (0, 0)), (Medium, (0, 0)), (High, (0, 0)), (Ultra, (0, 0))], "R-A moat, R-B riser bands (preset, (plants, trees))");
        #[cfg(target_os = "linux")]
        assert_eq!(snaps, [9497030826480837191_u64, 9497030826480837191, 9497030826480837191, 13332889203727810893, 11643353723278168417], "fnv per preset"); // STONE-FOLIAGE-CLEAR-1: re-pinned after hard-surface foliage clearance
        #[cfg(target_os = "linux")]
        assert_eq!(GraphicsPreset::ALL.map(|preset| vegetation_plants(preset).into_iter().filter(|p| p.kind != VegKind::Tree || decor_outside(p)).flat_map(|p| [p.x, p.z, p.scale, p.yaw]).fold(0xcbf2_9ce4_8422_2325_u64, |h, v| (h ^ u64::from(v.to_bits())).wrapping_mul(0x100_0000_01b3))), [14695981039346656037_u64, 14695981039346656037, 14695981039346656037, 15487136961982608655, 1136779125581623835], "AF3 decor fnv"); // STONE-FOLIAGE-CLEAR-1: re-pinned after hard-surface foliage clearance
    }

    /// CARD TREE-SEAT-1 (c) / WOOD-RELOC-BAND-1 — the fields after the wood
    /// clearance at every SITES disk and every preset, relocated plants included,
    /// keep out of every band and off the rim strip. F-A3 pins High/Ultra bits.
    #[test]
    fn tree_seat_1_cleared_field_clears_bands() {
        let (inner, outer) = (crate::terrain::PLAY_HALF, crate::terrain::PLAY_HALF + crate::climate_plane::PLATE_EDGE_T);
        let rim_hit = |p: &VegPlant| { let (c, r) = (Vec2::new(p.x, p.z).abs(), footprint(p.kind, p.scale)); p.kind == VegKind::Tree && !(c.max_element() + r < inner || (c - Vec2::splat(outer)).max(Vec2::ZERO).length() > r) };
        let combos: Vec<(Vec2, GraphicsPreset)> = crate::wood_expedition::SITES.into_iter().flat_map(|s| GraphicsPreset::ALL.map(move |p| (s, p))).collect();
        let pass = crate::wood_expedition::first_passing_site();
        let nones: Vec<(Vec2, GraphicsPreset)> = combos.iter().copied().filter(|(s, p)| cleared_plants(*p, Some(&crate::wood_expedition::WoodClearance::reserve(*s))).is_none()).collect();
        assert!(nones.is_empty() && pass.is_some() && !nones.iter().any(|(s, _)| Some(*s) == pass), "relocation None vs first_passing_site {pass:?}: {nones:?}");
        let mut snaps = Vec::new();
        for &(site, preset) in &combos {
            let disk = crate::wood_expedition::WoodClearance::reserve(site);
            let plants = cleared_plants(preset, Some(&disk)).unwrap();
            assert_eq!(plants.len() as u32, expected_plants(preset), "{preset:?}");
            assert_eq!(banded(&plants), (0, 0), "{preset:?} after the wood clearance (plants, trees)");
            assert!(!plants.iter().any(&rim_hit), "{site:?} {preset:?} relocated tree touches the rim strip");
            if matches!(preset, GraphicsPreset::High | GraphicsPreset::Ultra) {
                snaps.push(plants.iter().flat_map(|p| [p.x, p.z, p.scale, p.yaw]).fold(0xcbf2_9ce4_8422_2325_u64, |h, v| (h ^ u64::from(v.to_bits())).wrapping_mul(0x100_0000_01b3)));
            }
        }
        #[cfg(target_os = "linux")]
        assert_eq!(snaps, [13332889203727810893_u64, 11643353723278168417, 13332889203727810893, 11643353723278168417, 13332889203727810893, 11643353723278168417, 13332889203727810893, 11643353723278168417], "fnv per site x {{High, Ultra}}"); // STONE-FOLIAGE-CLEAR-1: re-pinned after hard-surface foliage clearance
        #[cfg(target_os = "linux")]
        assert_eq!(snaps[2], 13332889203727810893, "SITES[1] High cross-check == TREE-SEAT-1 High pin"); // STONE-FOLIAGE-CLEAR-1: re-pinned
    }

    /// CARD AREA-FIXED-1 — scattered trees dropped because they are not fully outside the outer square.
    fn rim_drop(preset: GraphicsPreset) -> u32 {
        [2, 4, 6, 21, 38][GraphicsPreset::ALL.iter().position(|p| *p == preset).unwrap()]
    }

    /// STONE-FOLIAGE-CLEAR-1 — scattered (tufts, shrubs, trees) dropped because their footprint
    /// overlaps Sanctuary's +-28m cobblestone plate or the Endgame Arena floor pad.
    fn hard_surface_drop(preset: GraphicsPreset) -> (u32, u32, u32) {
        let plan = vegetation_plan(preset);
        let mut rng = Rng::new(VEG_SEED);
        let mut raw = Vec::with_capacity(plan.plants() as usize);
        scatter(&mut rng, &mut raw, VegKind::Tuft, plan.tufts, plan.fine_tufts, &plan);
        scatter(&mut rng, &mut raw, VegKind::Shrub, plan.shrubs, plan.fine_shrubs, &plan);
        scatter(&mut rng, &mut raw, VegKind::Tree, plan.trees, plan.fine_trees, &plan);
        let dropped = |kind| raw.iter().filter(|p| p.kind == kind && !clears_hard_surfaces(p)).count() as u32;
        (dropped(VegKind::Tuft), dropped(VegKind::Shrub), dropped(VegKind::Tree))
    }

    fn expected_instances(preset: GraphicsPreset) -> u32 {
        let plan = vegetation_plan(preset);
        let (dt, ds, dr) = hard_surface_drop(preset);
        plan.instances() - dt - ds - (1 + CANOPY_TIERS) * dr + (1 + CANOPY_TIERS) * FIELD_TREES.len() as u32
    }

    fn expected_plants(preset: GraphicsPreset) -> u32 {
        let plan = vegetation_plan(preset);
        let (dt, ds, dr) = hard_surface_drop(preset);
        plan.plants() - dt - ds - dr + FIELD_TREES.len() as u32
    }

    /// CARD PLATE-EDGE-CUE-1 V1 — trees per tier are [`FIELD_TREES`] plus the off-plate scatter; no trunk disc meets a rail.
    #[test]
    fn plate_edge_v1_tree_drop_and_zero_trunk_rail_overlap() {
        use crate::{climate_plane::PLATE_EDGE_T, terrain::PLAY_HALF};
        let o = PLAY_HALF + PLATE_EDGE_T;
        let rails = [(-o, PLAY_HALF, o, o), (-o, -o, o, -PLAY_HALF), (PLAY_HALF, -PLAY_HALF, o, PLAY_HALF), (-o, -PLAY_HALF, -PLAY_HALF, PLAY_HALF)];
        let trees = |preset| vegetation_plants(preset).into_iter().filter(|p| p.kind == VegKind::Tree).collect::<Vec<_>>();
        let got: Vec<u32> = GraphicsPreset::ALL.iter().map(|&preset| trees(preset).len() as u32).collect();
        let want: Vec<u32> = GraphicsPreset::ALL.iter().map(|&preset| vegetation_plan(preset).trees - rim_drop(preset) + FIELD_TREES.len() as u32).collect();
        assert_eq!(got, [11, 11, 11, 18, 21], "trees per tier"); // LEVEL-DRESS-1: grove placement
        assert_eq!(got, want, "plan minus rim drop");
        for preset in GraphicsPreset::ALL {
            for p in trees(preset) {
                let (c, r) = (Vec2::new(p.x, p.z), TRUNK_RADIUS * p.scale);
                for (x0, z0, x1, z1) in rails {
                    let near = Vec2::new(c.x.clamp(x0, x1), c.y.clamp(z0, z1));
                    assert!(c.distance(near) > r, "{preset:?} trunk {c:?} r {r} on rail ({x0},{z0})-({x1},{z1})");
                }
            }
        }
    }

    fn decor_outside(p: &VegPlant) -> bool {
        (Vec2::new(p.x, p.z).abs() - Vec2::splat(crate::terrain::PLAY_HALF + crate::climate_plane::PLATE_EDGE_T)).max(Vec2::ZERO).length() > footprint(p.kind, p.scale)
    }
    fn plant_bits(p: &VegPlant) -> (u32, u32, u32, u32) {
        (p.x.to_bits(), p.z.to_bits(), p.scale.to_bits(), p.yaw.to_bits())
    }

    #[test]
    fn area_fixed_1_af1_af2_solids_and_no_scattered_on_plate() {
        use crate::wood_expedition::{first_passing_site, WoodClearance};
        let table: Vec<_> = FIELD_TREES.iter().map(|(x, z, s, y)| (x.to_bits(), z.to_bits(), s.to_bits(), y.to_bits())).collect();
        let disk = WoodClearance::reserve(first_passing_site().unwrap());
        for preset in GraphicsPreset::ALL {
            for clear in [None, Some(&disk)] {
                let solids: Vec<_> = cleared_plants(preset, clear).unwrap().iter().filter(|p| p.kind == VegKind::Tree && trunk_on_plate(p.x, p.z, p.scale)).map(|p| plant_bits(p)).collect();
                assert_eq!(solids, table, "AF1 {preset:?} clear {}", clear.is_some());
            }
            for p in vegetation_plants(preset).iter().filter(|p| p.kind == VegKind::Tree && !table.contains(&plant_bits(p))) {
                assert!(decor_outside(p), "AF2 {preset:?} scattered tree at {}", p.x);
            }
        }
    }

    #[test]
    fn area_fixed_1_af1_field_trunks_are_one_vec() {
        use bevy::asset::AssetPlugin;
        use shared::local_settings::LocalSettings;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default())).init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<PainterlyMaterial>().add_plugins(VegetationPlugin).insert_resource(SoftPlayerRealm { current: Some(0) });
        let site = crate::wood_expedition::WoodClearance::reserve(crate::wood_expedition::first_passing_site().unwrap());
        let table: Vec<_> = FIELD_TREES.iter().map(|&(x, z, s, _)| (Vec2::new(x, z), TRUNK_RADIUS * s)).collect();
        for preset in GraphicsPreset::ALL {
            for clear in [false, true] {
                let mut inner = LocalSettings::default();
                inner.set_graphics_preset(preset);
                app.insert_resource(LocalSettingsState { inner, dirty: false });
                if clear { app.insert_resource(site); } else { app.world_mut().remove_resource::<crate::wood_expedition::WoodClearance>(); }
                app.update();
                let disk = if clear { Some(&site) } else { None };
                let expect = if matches!(
                    preset,
                    GraphicsPreset::Mobile | GraphicsPreset::Low | GraphicsPreset::Medium
                ) {
                    table.clone()
                } else {
                    cleared_plants(preset, disk)
                        .unwrap()
                        .iter()
                        .filter(|p| p.kind == VegKind::Tree)
                        .map(|p| (Vec2::new(p.x, p.z), TRUNK_RADIUS * p.scale))
                        .collect()
                };
                assert_eq!(&app.world().resource::<FieldTrunks>().0, &expect, "AF1 {preset:?} clear {clear}");
            }
        }
    }

    /// CARD COLLIDE-CORE-1 CC1 — off-plate trunks land in [`FieldTrunks`] on High and Ultra.
    #[test]
    fn collide_core_1_cc1_off_plate_trunks_on_high_ultra() {
        use bevy::asset::AssetPlugin;
        use shared::local_settings::LocalSettings;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_asset::<PainterlyMaterial>()
            .add_plugins(VegetationPlugin)
            .insert_resource(SoftPlayerRealm { current: Some(0) });
        let site = crate::wood_expedition::WoodClearance::reserve(crate::wood_expedition::first_passing_site().unwrap());
        for preset in [GraphicsPreset::High, GraphicsPreset::Ultra] {
            let mut inner = LocalSettings::default();
            inner.set_graphics_preset(preset);
            app.insert_resource(LocalSettingsState { inner, dirty: false });
            app.insert_resource(site);
            app.update();
            let got = &app.world().resource::<FieldTrunks>().0;
            let plants = cleared_plants(preset, Some(&site)).unwrap();
            let want: Vec<_> = plants
                .iter()
                .filter(|p| p.kind == VegKind::Tree)
                .map(|p| (Vec2::new(p.x, p.z), TRUNK_RADIUS * p.scale))
                .collect();
            assert_eq!(got, &want, "{preset:?}");
            let off = plants
                .iter()
                .filter(|p| p.kind == VegKind::Tree && !trunk_on_plate(p.x, p.z, p.scale))
                .count();
            assert_eq!(off, if preset == GraphicsPreset::High { 7 } else { 10 }, "{preset:?}"); // LEVEL-DRESS-1: grove placement
        }
    }

    /// CARD COLLIDE-CORE-1 CC3 — cheap presets keep [`FieldTrunks`] on the table set only.
    #[test]
    fn collide_core_1_cc3_cheap_field_trunks_match_field_trees() {
        use bevy::asset::AssetPlugin;
        use shared::local_settings::LocalSettings;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_asset::<PainterlyMaterial>()
            .add_plugins(VegetationPlugin)
            .insert_resource(SoftPlayerRealm { current: Some(0) });
        let want: Vec<_> = FIELD_TREES.iter().map(|&(x, z, s, _)| (Vec2::new(x, z), TRUNK_RADIUS * s)).collect();
        for preset in [GraphicsPreset::Mobile, GraphicsPreset::Low, GraphicsPreset::Medium] {
            let mut inner = LocalSettings::default();
            inner.set_graphics_preset(preset);
            app.insert_resource(LocalSettingsState { inner, dirty: false });
            app.update();
            assert_eq!(&app.world().resource::<FieldTrunks>().0, &want, "{preset:?}");
        }
    }

    #[test]
    fn area_fixed_1_af4_solids_clear_and_never_move() {
        use crate::living_ecology::{YARD_ROCK_R, YARD_ROCK_SPOTS, YARD_TREE_SPOTS, YARD_TRUNK_R};
        use crate::wood_expedition::{SITES, WoodClearance};
        let (disk, yard, half) = (WoodClearance::reserve(SITES[0]).radius, (1.05_f32 * 1.04).max(YARD_TRUNK_R), crate::terrain::PLAY_HALF);
        for preset in GraphicsPreset::ALL {
            let raw = vegetation_plants(preset);
            for p in raw.iter().filter(|p| p.kind == VegKind::Tree && trunk_on_plate(p.x, p.z, p.scale)) {
                let (fp, xz) = (footprint(VegKind::Tree, p.scale), Vec2::new(p.x, p.z));
                let clear = xz.length() >= YARD_CLEAR + fp && xz.distance(CAMERA_XZ) >= CAMERA_CLEAR + fp && xz.abs().max_element() + fp < half
                    && YARD_TREE_SPOTS.iter().all(|s| xz.distance(s.xz()) >= yard + fp) && YARD_ROCK_SPOTS.iter().all(|s| xz.distance(s.xz()) >= YARD_ROCK_R + fp)
                    && SITES.iter().all(|s| xz.distance(*s) >= disk + fp + 0.02);
                assert!(clear, "AF4 {preset:?} {xz:?}");
            }
            for site in SITES {
                let cleared = cleared_plants(preset, Some(&WoodClearance::reserve(site))).unwrap();
                for (a, b) in raw.iter().zip(&cleared).filter(|(a, _)| a.kind == VegKind::Tree && trunk_on_plate(a.x, a.z, a.scale)) {
                    assert_eq!((a.x.to_bits(), a.z.to_bits()), (b.x.to_bits(), b.z.to_bits()), "AF4 moved {preset:?} {site:?}");
                }
            }
        }
    }

    /// LEVEL-DRESS-1. The four walking lanes stay clear, every scattered plant stands in a grove, the plaza centre is open,
    /// and a tree is a trunk plus three tiers, each smaller and higher than the one under it.
    #[test]
    fn ld1_lanes_clear_plants_in_groves_and_layered_trees() {
        for preset in GraphicsPreset::ALL {
            let plan = vegetation_plan(preset);
            let plants = vegetation_plants(preset);
            for p in plants.iter().filter(|p| !FIELD_TREES.iter().any(|&(x, z, _, _)| x == p.x && z == p.z)) {
                let xz = Vec2::new(p.x, p.z);
                assert!(!in_lane(xz, 0.0), "{preset:?} plant in a lane at {xz:?}");
                assert!(xz.length() >= YARD_CLEAR, "{preset:?} plant in the open centre at {xz:?}");
                let (inner, outer) = ring_for(&plan, p.lod);
                let fallback = Vec2::new(0.0, -1.0) * (inner + outer) * 0.5;
                if xz.distance(fallback) > 1e-3 {
                    assert!(grove_centres(inner, outer).iter().any(|c| c.distance(xz) <= GROVE_SPREAD.1 + 1e-3), "{preset:?} plant {xz:?} stands in no grove");
                }
            }
            let tree = plants.iter().find(|p| p.kind == VegKind::Tree && !tree_is_round(p.x, p.z)).copied().expect("a spruce");
            let parts = vegetation_instances(&[tree]);
            assert_eq!(parts.iter().filter(|i| i.part == VegPart::Trunk).count(), 1);
            let tiers: Vec<&VegInstance> = parts.iter().filter(|i| i.part == VegPart::Canopy).collect();
            assert_eq!(tiers.len(), TIER_SCALE.len(), "{preset:?} three canopy tiers per tree");
            assert!(tiers.windows(2).all(|w| w[1].translation.y > w[0].translation.y && w[1].scale < w[0].scale), "{preset:?} tiers climb and shrink");
            assert!(plan.instances() <= CHEAP_INSTANCE_CAP || plan.dense, "{preset:?} cheap tiers stay under the cap");
        }
        assert!(in_lane(Vec2::new(0.5, -15.0), 0.0) && in_lane(Vec2::new(-15.0, 1.0), 0.0) && !in_lane(Vec2::new(9.0, -9.0), 0.0));
    }

    /// LEVEL-DRESS-1 RIG TEST. The one new colour is the trunk wood. It is not leaf, green, bark or mud brown, and no character rig
    /// material (the three traveler glbs on disk, the player's capsule and every lineage tint) sits within the 0.03 hue tolerance of it.
    #[test]
    fn ld1_trunk_wood_is_not_bark_brown_or_green_and_no_rig_wears_it() {
        // Every new LEVEL-DRESS-1 colour: the vegetation trunk, the yard trunk and log wood, and the grove-edge rock slate.
        let colours = [("vegetation trunk", TRUNK_SRGB), ("yard wood", crate::living_ecology::YARD_WOOD_SRGB), ("grove rock", crate::living_ecology::DECOR_STONE_SRGB), ("grove log", crate::living_ecology::LOG_WOOD_SRGB), ("yard bark tint", crate::living_ecology::YARD_WOOD_TEX_TINT)];
        assert_eq!(TRUNK_SRGB, crate::living_ecology::YARD_WOOD_SRGB, "one wine wood for every trunk and log");
        let lin = |c: Color| { let l = c.to_linear(); [l.red, l.green, l.blue] };
        let hue = |l: [f32; 3]| { let m = l[0].max(l[1]).max(l[2]).max(1e-6); [l[0] / m, l[1] / m, l[2] / m] };
        let mut checked = 0;
        for (name, c) in colours {
            assert!(!(c[0] >= c[1] && c[1] >= c[2] && c[0] - c[2] >= 14.0 / 255.0), "{name} is not in the warm-brown family");
            assert!(c[1] < c[0].max(c[2]) && c[1] < c[2], "{name} is not green-led: blue over green");
            let own = hue(lin(Color::srgb(c[0], c[1], c[2])));
            let near = |l: [f32; 3]| l[0].max(l[1]).max(l[2]) > 0.02 && hue(l).iter().zip(own).all(|(a, b)| (a - b).abs() < 0.03);
            assert!(near(lin(Color::srgb(c[0], c[1], c[2]))) && !near(lin(Color::srgb(0.9, 0.8, 0.1))), "the check flags {name}, passes gold");
            let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../assets/models/quaternius-modular-men");
            for f in std::fs::read_dir(&dir).expect("rig dir").flatten() {
                if f.path().extension().and_then(|e| e.to_str()) != Some("glb") { continue; }
                let bytes = std::fs::read(f.path()).unwrap();
                let len = u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]) as usize;
                let json: serde_json::Value = serde_json::from_slice(&bytes[20..20 + len]).unwrap();
                for m in json["materials"].as_array().into_iter().flatten() {
                    let f = &m["pbrMetallicRoughness"]["baseColorFactor"];
                    let l = if f.is_array() { [f[0].as_f64().unwrap() as f32, f[1].as_f64().unwrap() as f32, f[2].as_f64().unwrap() as f32] } else { [1.0; 3] };
                    assert!(!near(l), "rig material {} in {:?} sits in the {name} hue", m["name"], f);
                    checked += 1;
                }
            }
            for l in [crate::player_lineage::Lineage::Human, crate::player_lineage::Lineage::Cydruid, crate::player_lineage::Lineage::Quellorian, crate::player_lineage::Lineage::Draek, crate::player_lineage::Lineage::Ambrosian] {
                assert!(!near(lin(l.tint())), "{l:?} tint sits in the {name} hue");
                checked += 1;
            }
        }
        assert!(checked >= 50, "rig materials checked: {checked}");
    }

    /// HEARTWOOD-LOOK-2 T5 (rig colour pinned; the rig walk is yard_trees_1 below) — the broadleaf crown is a jewel emerald, no longer
    /// lime: red nearly absent, blue lifted, far from the meadow's yellow-green, and still brighter than the spruce.
    #[test]
    fn hwl2_t5_broadleaf_crown_is_jewel_emerald_not_lime() {
        assert_eq!(ROUND_SRGB, [0.08, 0.56, 0.34]);
        let c = ROUND_SRGB;
        assert!(c[0] <= 0.12 && c[2] >= 0.3 && c[1] > c[2], "emerald, not lime: {c:?}");
        let d = |a: [f32; 3], b: [f32; 3]| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt();
        assert!(d(c, [0.30, 0.54, 0.13]) > 0.3, "not the old lime");
        assert!(d(c, [0.30, 0.58, 0.16]) > 0.25, "not the meadow");
        assert!(d(c, CANOPY_SRGB) > 0.15 && c[1] > CANOPY_SRGB[1], "a second species: brighter than the spruce");
    }

    /// YARD-TREES-1 RIG TEST (new colour): the broadleaf green and the retuned spruce teal are vivid greens, not mud, olive or beige, and no
    /// character rig material (the three traveler glbs on disk and every lineage tint) sits within the 0.03 hue tolerance of either.
    #[test]
    fn yard_trees_1_crown_greens_are_vivid_and_no_rig_wears_them() {
        let lin = |c: Color| { let l = c.to_linear(); [l.red, l.green, l.blue] };
        let hue = |l: [f32; 3]| { let m = l[0].max(l[1]).max(l[2]).max(1e-6); [l[0] / m, l[1] / m, l[2] / m] };
        let mut checked = 0;
        for (name, c) in [("broadleaf crown", ROUND_SRGB), ("spruce crown", CANOPY_SRGB)] {
            let (hi, lo) = (c[0].max(c[1]).max(c[2]), c[0].min(c[1]).min(c[2]));
            assert!(c[1] == hi && (hi - lo) / hi >= 0.55, "{name} is a saturated green, not olive, mud or beige: {c:?}");
            assert!(c[0] < c[1] * 0.65, "{name} is not yellow-brown: red stays well under green");
            let own = hue(lin(Color::srgb(c[0], c[1], c[2])));
            let near = |l: [f32; 3]| l[0].max(l[1]).max(l[2]) > 0.02 && hue(l).iter().zip(own).all(|(a, b)| (a - b).abs() < 0.03);
            assert!(near(lin(Color::srgb(c[0], c[1], c[2]))) && !near(lin(Color::srgb(0.9, 0.1, 0.1))), "the check flags {name}, passes red");
            let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../assets/models/quaternius-modular-men");
            for f in std::fs::read_dir(&dir).expect("rig dir").flatten() {
                if f.path().extension().and_then(|e| e.to_str()) != Some("glb") { continue; }
                let bytes = std::fs::read(f.path()).unwrap();
                let len = u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]) as usize;
                let json: serde_json::Value = serde_json::from_slice(&bytes[20..20 + len]).unwrap();
                for m in json["materials"].as_array().into_iter().flatten() {
                    let f = &m["pbrMetallicRoughness"]["baseColorFactor"];
                    let l = if f.is_array() { [f[0].as_f64().unwrap() as f32, f[1].as_f64().unwrap() as f32, f[2].as_f64().unwrap() as f32] } else { [1.0; 3] };
                    assert!(!near(l), "rig material {} sits in the {name} hue", m["name"]);
                    checked += 1;
                }
            }
            for l in [crate::player_lineage::Lineage::Human, crate::player_lineage::Lineage::Cydruid, crate::player_lineage::Lineage::Quellorian, crate::player_lineage::Lineage::Draek, crate::player_lineage::Lineage::Ambrosian] {
                assert!(!near(lin(l.tint())), "{l:?} tint sits in the {name} hue");
                checked += 1;
            }
        }
        assert!(checked >= 30, "rig materials checked: {checked}");
    }

    /// TREE-UPGRADE-1: no yard tree crown, field tree crown, shrub or tuft overlaps the Sanctuary Forge pad or any Ore Vein pad.
    #[test]
    fn tu1_no_tree_crown_or_shrub_overlaps_forge_or_ore_vein_pads() {
        let keepouts = sanctuary_prop_keepouts();
        let yard_r = crate::living_ecology::yard_crown_reach();
        for spot in crate::living_ecology::YARD_TREE_SPOTS {
            let xz = Vec2::new(spot.x, spot.z);
            for &(c, pad_r) in &keepouts {
                let d = xz.distance(c);
                assert!(d >= pad_r + yard_r, "yard tree {xz:?} crown ({yard_r:.2}) overlaps prop pad {c:?} ({pad_r:.2}), dist={d:.2}");
            }
        }
        for (x, z, scale, _) in FIELD_TREES {
            let xz = Vec2::new(x, z);
            let reach = crown_reach(scale, tree_is_round(x, z));
            for &(c, pad_r) in &keepouts {
                let d = xz.distance(c);
                assert!(d >= pad_r + reach, "field tree {xz:?} crown ({reach:.2}) overlaps prop pad {c:?} ({pad_r:.2}), dist={d:.2}");
            }
        }
        for preset in GraphicsPreset::ALL {
            for p in vegetation_plants(preset) {
                let xz = Vec2::new(p.x, p.z);
                let reach = match p.kind {
                    VegKind::Tree => crown_reach(p.scale, tree_is_round(p.x, p.z)),
                    VegKind::Shrub | VegKind::Tuft => footprint(p.kind, p.scale),
                };
                for &(c, pad_r) in &keepouts {
                    let d = xz.distance(c);
                    assert!(d >= pad_r + reach, "{preset:?} {:?} at {xz:?} overlaps prop pad {c:?}, dist={d:.2}", p.kind);
                }
            }
        }
    }

    /// TREE-UPGRADE-1: bark/foliage palette compliance (zero brown/beige/mud, zero green-on-bark) and richer layered silhouettes.
    #[test]
    fn tu1_palette_and_richer_tree_shrub_silhouettes() {
        let b = TRUNK_SRGB;
        assert!(b[1] < b[2] && b[1] < b[0], "bark is twilight-aubergine, never green-led or mud: {b:?}");
        assert!(!(b[0] >= b[1] && b[1] >= b[2]), "bark is never warm brown/beige: {b:?}");
        for f in [CANOPY_SRGB, ROUND_SRGB, SHRUB_SRGB, TUFT_SRGB] {
            assert!(f[1] > f[0] && f[1] > f[2], "foliage stays vivid green-led: {f:?}");
        }
        // Richer multi-cluster geometry: branching trunk, fronded conifer, multi-cluster broadleaf, and leafy shrub.
        assert!(veg_mesh(VegPart::Trunk, 5).count_vertices() >= 300, "trunk carries root buttresses and limbs");
        assert!(veg_mesh(VegPart::Canopy, 5).count_vertices() >= 500, "spruce tier carries layered bough fronds");
        assert!(veg_mesh(VegPart::Round, 5).count_vertices() >= 600, "broadleaf lobe is a multi-cluster crown");
        assert!(veg_mesh(VegPart::Shrub, 5).count_vertices() >= 350, "shrub carries radiating leaf fronds");
    }

    /// TREE-UPGRADE-1: VegLodTier::Impostor distance switch helper works cleanly while current presets still emit zero impostors.
    #[test]
    fn tu1_impostor_lod_tier_distance_switch_and_hook() {
        for preset in GraphicsPreset::ALL {
            let plan = vegetation_plan(preset);
            let sw = impostor_switch_distance(plan);
            assert!(sw >= IMPOSTOR_SWITCH_DISTANCE && sw > plan.near_radius);
            assert_eq!(lod_tier_for_distance(plan, sw), VegLodTier::Impostor);
            assert_eq!(lod_tier_for_distance(plan, sw + 20.0), VegLodTier::Impostor);
            assert_eq!(lod_tier_for_distance(plan, sw - 1.0), VegLodTier::Coarse);
            if plan.dense {
                assert_eq!(lod_tier_for_distance(plan, plan.near_radius - 1.0), VegLodTier::Fine);
            } else {
                assert_eq!(lod_tier_for_distance(plan, 5.0), VegLodTier::Coarse);
            }
            assert_eq!(lod_segments(plan, VegLodTier::Impostor), plan.coarse_segments);
            // Hook only: no preset spawns Impostor instances yet.
            assert!(vegetation_plants(preset).iter().all(|p| p.lod != VegLodTier::Impostor));
        }
    }

    /// SANCTUARY-ART-PASS-2: Shrubs are fuller rounded multi-lump foliage clusters (no spiky star-ball
    /// blades) and footprint(Shrub, 1.0) >= 0.82m cleanly encloses every shrub vertex.
    #[test]
    fn sap2_shrub_is_rounded_cluster_and_footprint_covers_leaf_reach() {
        let fp = footprint(VegKind::Shrub, 1.0);
        assert!(fp >= 0.82, "shrub footprint safety radius must be >= 0.82m, got {fp}");
        for segments in [4, 5, 8, 12] {
            let pts = mesh_points(&veg_mesh(VegPart::Shrub, segments));
            let max_r = pts.iter().map(|p| p.x.hypot(p.z)).fold(0.0_f32, f32::max);
            assert!(max_r <= fp, "shrub mesh reach {max_r} must stay within footprint {fp} (seg={segments})");
            assert!(pts.len() >= 500, "layered rounded shrub cluster has rich geometry (seg={segments}): {}", pts.len());
        }
    }

    /// SANCTUARY-ART-PASS-2: Layered conifer canopies and 8-billow broadleaf crowns stay within
    /// locked reach/height bounds while carrying richer multi-tier silhouette geometry.
    #[test]
    fn sap2_layered_canopy_and_broadleaf_stay_within_bounds() {
        for segments in [4, 5, 8, 12] {
            let canopy = veg_mesh(VegPart::Canopy, segments);
            let round = veg_mesh(VegPart::Round, segments);
            assert!(canopy.count_vertices() >= 700, "layered conifer carries bough pillows (seg={segments}): {}", canopy.count_vertices());
            assert!(round.count_vertices() >= 900, "8-billow broadleaf crown has rich geometry (seg={segments}): {}", round.count_vertices());
            let (sr, st) = built_crown(false, segments, 1.0);
            assert!(sr <= crown_reach(1.0, false) + 1e-4 && st <= crown_top(1.0, false) + 1e-4);
            let (rr, rt) = built_crown(true, segments, 1.0);
            assert!(rr <= crown_reach(1.0, true) + 1e-4 && rt <= crown_top(1.0, true) + 1e-4);
        }
    }

    /// SANCTUARY-ART-PASS-2: cleared_plants relocation shares clears_hard_surfaces_xz so a clearance
    /// disk near the cobblestone rim never pushes a wild plant onto Sanctuary's plate or the Arena pad.
    #[test]
    fn sap2_cleared_plants_relocation_respects_hard_surfaces() {
        for preset in [GraphicsPreset::High, GraphicsPreset::Ultra] {
            let raw = vegetation_plants(preset);
            // Pick a wild off-plate plant closest to Sanctuary's +-28m plate rim and place a disk right outside it
            let rim_plant = raw
                .iter()
                .filter(|p| clears_hard_surfaces(p))
                .min_by(|a, b| a.x.hypot(a.z).total_cmp(&b.x.hypot(b.z)))
                .expect("off-plate wild plant");
            let dir = Vec2::new(rim_plant.x, rim_plant.z).normalize_or_zero();
            let disk = crate::wood_expedition::WoodClearance {
                center: Vec2::new(rim_plant.x, rim_plant.z) + dir * 0.4,
                radius: 1.5,
            };
            let cleared = cleared_plants(preset, Some(&disk)).expect("relocation succeeds");
            for (before, after) in raw.iter().zip(&cleared) {
                if clears_hard_surfaces(before) {
                    assert!(
                        clears_hard_surfaces(after),
                        "{preset:?} relocated wild plant drifted onto hard surface: ({}, {})",
                        after.x,
                        after.z
                    );
                }
            }
        }
    }
}
