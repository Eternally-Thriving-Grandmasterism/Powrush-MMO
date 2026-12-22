//! PLACEHOLDER-SWEEP-1 — the yard's loose props as shapes, not primitives: the resonant deer, the grove-edge rock and the stepping
//! stone. Built from the vegetation.rs triangle soup, so they share the trees' flat-shaded look and need no asset. Each mesh sits where
//! the primitive it replaces sat (same centre, same footprint), so spawns, colliders and push-outs are unchanged.

use bevy::prelude::*;

use crate::vegetation::{lathe, lump, Soup};

/// The deer's coat: logo orange [VETO], not the old ochre-brown capsule (0.42, 0.30, 0.18).
pub const DEER_SRGB: [f32; 3] = [0.96, 0.52, 0.10];
/// The stepping stones: a royal-purple slate [VETO], so the path does not read beige under the gold sun (was a pale grey disc).
pub const STEP_STONE_SRGB: [f32; 3] = [0.46, 0.40, 0.78];

/// A slender low-poly deer facing +Z: a four-lump body, four long tapered legs, a forward neck, a head with a snout, two ears and a tail.
/// Its hooves sit at y = -stand, so a transform at the old capsule centre keeps its feet on the ground.
pub fn deer_mesh(stand: f32) -> Mesh {
    let mut s = Soup::new();
    let leg = [(0.035, 0.0), (0.03, 0.22), (0.045, 0.42), (0.06, 0.62)];
    for (x, z) in [(0.09, 0.24), (-0.09, 0.24), (0.09, -0.24), (-0.09, -0.24)] {
        s.place(lathe(&leg, 5, 0.0, false, 1), Vec3::new(x, 0.0, z));
    }
    for (i, z) in [-0.21_f32, -0.07, 0.07, 0.21].into_iter().enumerate() {
        lump(&mut s, Vec3::new(0.0, 0.70, z), (0.14, 0.13), (4, 7), (0.06, 20 + i as u32));
    }
    // The neck rises forward from the chest in three overlapping lumps.
    for (i, (y, z)) in [(0.80_f32, 0.28_f32), (0.90, 0.33), (0.99, 0.37)].into_iter().enumerate() {
        lump(&mut s, Vec3::new(0.0, y, z), (0.06, 0.07), (3, 6), (0.0, 40 + i as u32));
    }
    lump(&mut s, Vec3::new(0.0, 1.06, 0.39), (0.075, 0.07), (3, 6), (0.06, 30));
    lump(&mut s, Vec3::new(0.0, 1.03, 0.47), (0.045, 0.04), (3, 6), (0.0, 31));
    for x in [0.055, -0.055] {
        s.place(lathe(&[(0.025, 0.0), (0.0, 0.11)], 4, 0.0, false, 3), Vec3::new(x, 1.10, 0.36));
    }
    lump(&mut s, Vec3::new(0.0, 0.76, -0.38), (0.035, 0.05), (3, 5), (0.0, 32));
    let mut out = Soup::new();
    out.place(s, Vec3::new(0.0, -stand, 0.0));
    out.into_mesh()
}

/// A lumpy flat-shaded boulder centred on the origin. Its widest reach on +X, -X, +Z and -Z is exactly r, and it spans y in [-r, r],
/// so it fills the same collider box the jittered sphere (radius r) did.
pub fn rock_mesh(r: f32) -> Mesh {
    let mut s = Soup::new();
    lump(&mut s, Vec3::new(0.0, r, 0.0), (r, r), (5, 9), (0.22, 7));
    let mut out = Soup::new();
    out.place(s, Vec3::new(0.0, -r, 0.0));
    let mut mesh = out.into_mesh();
    fit_reach(&mut mesh, r);
    mesh
}

/// A flat, uneven stepping slab centred on the origin, at most h tall and about r across (it replaces the old r by h disc).
pub fn step_stone_mesh(r: f32, h: f32) -> Mesh {
    let mut s = Soup::new();
    lump(&mut s, Vec3::new(0.0, h * 0.5, 0.0), (r, h * 0.5), (3, 7), (0.25, 11));
    let mut out = Soup::new();
    out.place(s, Vec3::new(0.0, -h * 0.5, 0.0));
    out.into_mesh()
}

/// Scales each half-axis (+X, -X, +Z, -Z) so the mesh reaches exactly r on it. Heights are untouched.
fn fit_reach(mesh: &mut Mesh, r: f32) {
    let Some(bevy::mesh::VertexAttributeValues::Float32x3(pos)) = mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION) else { return };
    let ext = |f: &dyn Fn(&[f32; 3]) -> f32| pos.iter().map(f).fold(0.0_f32, f32::max).max(1e-4);
    let (px, nx, pz, nz) = (ext(&|p| p[0]), ext(&|p| -p[0]), ext(&|p| p[2]), ext(&|p| -p[2]));
    for p in pos.iter_mut() {
        p[0] *= r / if p[0] >= 0.0 { px } else { nx };
        p[2] *= r / if p[2] >= 0.0 { pz } else { nz };
    }
    mesh.compute_flat_normals();
}

/// Builds a flat-shaded non-indexed mesh from a triangle position/UV list.
fn flat_soup(pos: Vec<[f32; 3]>, uv: Vec<[f32; 2]>) -> Mesh {
    let mut mesh = Mesh::new(
        bevy::mesh::PrimitiveTopology::TriangleList,
        bevy::asset::RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    mesh.compute_flat_normals();
    mesh
}

fn push_tri(pos: &mut Vec<[f32; 3]>, uv: &mut Vec<[f32; 2]>, a: Vec3, b: Vec3, c: Vec3) {
    if (b - a).cross(c - a).length_squared() < 1.0e-12 {
        return;
    }
    pos.push(a.to_array());
    pos.push(b.to_array());
    pos.push(c.to_array());
    uv.push([0.0, 0.0]);
    uv.push([1.0, 0.0]);
    uv.push([0.5, 1.0]);
}

/// Un-twisted architectural n-gon lathe from bottom to top; rings of radius 0 close the cap cleanly.
fn prism_lathe(profile: &[(f32, f32)], sides: u32) -> Mesh {
    let mut pos = Vec::new();
    let mut uv = Vec::new();
    let tau = std::f32::consts::TAU;
    let pt = |r: f32, y: f32, i: u32| -> Vec3 {
        if r <= 0.0 {
            Vec3::new(0.0, y, 0.0)
        } else {
            let a = (i % sides) as f32 / sides as f32 * tau;
            Vec3::new(r * a.cos(), y, r * a.sin())
        }
    };
    for seg in profile.windows(2) {
        let (r0, y0) = seg[0];
        let (r1, y1) = seg[1];
        for i in 0..sides {
            let (b0, b1) = (pt(r0, y0, i), pt(r0, y0, i + 1));
            let (t0, t1) = (pt(r1, y1, i), pt(r1, y1, i + 1));
            if r0 <= 0.0 {
                push_tri(&mut pos, &mut uv, b0, t0, t1);
            } else if r1 <= 0.0 {
                push_tri(&mut pos, &mut uv, b0, t0, b1);
            } else {
                push_tri(&mut pos, &mut uv, b0, t0, b1);
                push_tri(&mut pos, &mut uv, t0, t1, b1);
            }
        }
    }
    flat_soup(pos, uv)
}

/// WORLD-PROPS-POLISH-1: sculpted 8-sided chamfered stone plinth sitting on y = 0..height.
pub fn octagonal_plinth_mesh(radius: f32, height: f32, bevel: f32) -> Mesh {
    let b = bevel.min(height * 0.45).min(radius * 0.25).max(0.005);
    prism_lathe(
        &[
            (0.0, 0.0),
            (radius, 0.0),
            (radius, height - b),
            (radius - b, height),
            (0.0, height),
        ],
        8,
    )
}

/// WORLD-PROPS-POLISH-1: crisp 8-sided hollow stone/gold trim ring spanning y = 0..height.
pub fn octagonal_ring_mesh(inner_r: f32, outer_r: f32, height: f32) -> Mesh {
    prism_lathe(
        &[
            (inner_r, 0.0),
            (outer_r, 0.0),
            (outer_r, height),
            (inner_r, height),
            (inner_r, 0.0),
        ],
        8,
    )
}

/// WORLD-PROPS-POLISH-1: 6-sided faceted mineral crystal shard rising from y = 0 to y = height.
pub fn crystal_shard_mesh(radius: f32, height: f32) -> Mesh {
    prism_lathe(
        &[
            (0.0, 0.0),
            (radius * 0.82, 0.0),
            (radius, height * 0.24),
            (radius * 0.78, height * 0.72),
            (0.0, height),
        ],
        6,
    )
}

/// WORLD-PROPS-POLISH-1: double-terminated 8-sided floating crystal gem centred on y = 0.
pub fn faceted_gem_mesh(radius: f32, height: f32) -> Mesh {
    let h = height * 0.5;
    prism_lathe(
        &[
            (0.0, -h),
            (radius * 0.74, -h * 0.46),
            (radius, 0.0),
            (radius * 0.74, h * 0.46),
            (0.0, h),
        ],
        8,
    )
}

/// WORLD-PROPS-POLISH-1: double-sided heraldic swallowtail banner hanging from y = 0 to y = -height.
pub fn banner_cloth_mesh(width: f32, height: f32, notch: f32) -> Mesh {
    let mut pos = Vec::new();
    let mut uv = Vec::new();
    let hw = width * 0.5;
    let mid_y = -height * 0.52;
    let notch_y = -height + notch.min(height * 0.45);
    let tl = Vec3::new(-hw, 0.0, 0.0);
    let tr = Vec3::new(hw, 0.0, 0.0);
    let ml = Vec3::new(-hw * 0.96, mid_y, 0.045);
    let mr = Vec3::new(hw * 0.96, mid_y, 0.045);
    let bl = Vec3::new(-hw * 0.90, -height, -0.025);
    let br = Vec3::new(hw * 0.90, -height, -0.025);
    let nc = Vec3::new(0.0, notch_y, 0.015);
    for (a, b, c) in [
        (tl, ml, mr),
        (tl, mr, tr),
        (ml, bl, nc),
        (ml, nc, mr),
        (mr, nc, br),
    ] {
        push_tri(&mut pos, &mut uv, a, b, c);
        push_tri(&mut pos, &mut uv, a, c, b);
    }
    flat_soup(pos, uv)
}

/// The yaw that faces a body along the ground step from before to after, or None when it barely moved (it keeps its facing).
pub fn face_motion(before: Vec3, after: Vec3) -> Option<Quat> {
    let d = Vec2::new(after.x - before.x, after.z - before.z);
    (d.length_squared() > 1.0e-8).then(|| Quat::from_rotation_y(d.x.atan2(d.y)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::living_ecology::DEER_STAND_Y;
    use crate::vegetation::{CANOPY_SRGB, TRUNK_SRGB};

    fn pts(m: &Mesh) -> Vec<[f32; 3]> {
        match m.attribute(Mesh::ATTRIBUTE_POSITION) {
            Some(bevy::mesh::VertexAttributeValues::Float32x3(p)) => p.clone(),
            _ => panic!("positions"),
        }
    }
    fn span(p: &[[f32; 3]], i: usize) -> (f32, f32) {
        p.iter().fold((f32::MAX, f32::MIN), |(lo, hi), v| (lo.min(v[i]), hi.max(v[i])))
    }
    fn far(a: [f32; 3], b: [f32; 3]) -> f32 {
        ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
    }

    /// Shaped, not primitive: a non-indexed flat-shaded soup with normals, under a small triangle budget, the same on every build.
    #[test]
    fn ps1_meshes_are_flat_soups_in_budget_and_deterministic() {
        for (name, m, again, budget) in [
            ("deer", deer_mesh(DEER_STAND_Y), deer_mesh(DEER_STAND_Y), 500),
            ("rock", rock_mesh(0.42), rock_mesh(0.42), 120),
            ("stone", step_stone_mesh(0.18, 0.08), step_stone_mesh(0.18, 0.08), 60),
        ] {
            assert!(m.indices().is_none(), "{name} is not an indexed primitive");
            assert!(m.attribute(Mesh::ATTRIBUTE_NORMAL).is_some(), "{name} has flat normals");
            let tris = pts(&m).len() / 3;
            assert!(tris >= 12 && tris <= budget, "{name}: {tris} triangles");
            assert_eq!(pts(&m), pts(&again), "{name} is deterministic");
        }
    }

    /// WORLD-PROPS-POLISH-1: new sculpted Sanctuary prop meshes are non-indexed flat soups, deterministic, and within budget.
    #[test]
    fn wpp1_sculpted_prop_meshes_are_flat_soups_and_deterministic() {
        for (name, m, again, budget) in [
            ("plinth", octagonal_plinth_mesh(1.8, 0.14, 0.04), octagonal_plinth_mesh(1.8, 0.14, 0.04), 80),
            ("ring", octagonal_ring_mesh(1.6, 1.85, 0.08), octagonal_ring_mesh(1.6, 1.85, 0.08), 80),
            ("shard", crystal_shard_mesh(0.14, 0.64), crystal_shard_mesh(0.14, 0.64), 60),
            ("gem", faceted_gem_mesh(0.38, 0.62), faceted_gem_mesh(0.38, 0.62), 80),
            ("banner", banner_cloth_mesh(0.56, 1.05, 0.24), banner_cloth_mesh(0.56, 1.05, 0.24), 20),
        ] {
            assert!(m.indices().is_none(), "{name} is not an indexed primitive");
            assert!(m.attribute(Mesh::ATTRIBUTE_NORMAL).is_some(), "{name} has flat normals");
            let tris = pts(&m).len() / 3;
            assert!(tris >= 10 && tris <= budget, "{name}: {tris} triangles");
            assert_eq!(pts(&m), pts(&again), "{name} is deterministic");
        }
    }

    /// The deer stands on its hooves at the old capsule foot, is longer than wide, and carries its head high at the front.
    #[test]
    fn ps1_deer_stands_long_and_heads_forward() {
        let p = pts(&deer_mesh(DEER_STAND_Y));
        let (y0, y1) = span(&p, 1);
        assert!((y0 + DEER_STAND_Y).abs() < 1e-4, "hooves at {y0}");
        assert!(y1 - y0 > 1.0 && y1 - y0 < 1.3, "height {}", y1 - y0);
        let (x0, x1) = span(&p, 0);
        let (z0, z1) = span(&p, 2);
        assert!(z1 - z0 > 2.5 * (x1 - x0), "length {} vs width {}", z1 - z0, x1 - x0);
        let top = p.iter().fold(p[0], |a, v| if v[1] > a[1] { *v } else { a });
        assert!(top[2] > 0.25, "the highest point (ears and head) is at the front, z {}", top[2]);
        // Four legs: at a knee height the soup is cut by four separate leg rings, one per quarter.
        for (sx, sz) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
            assert!(p.iter().any(|v| v[1] < 0.2 - DEER_STAND_Y && v[0] * sx > 0.04 && v[2] * sz > 0.15), "leg in quarter {sx},{sz}");
        }
    }

    /// The boulder fills the old sphere's collider box exactly on each half-axis, is lumpy, and stays inside y [-r, r].
    #[test]
    fn ps1_rock_fits_the_collider_box_and_is_lumpy() {
        let p = pts(&rock_mesh(0.42));
        for (i, (lo, hi)) in [(0, span(&p, 0)), (2, span(&p, 2))] {
            assert!((lo + 0.42).abs() < 1e-4 && (hi - 0.42).abs() < 1e-4, "axis {i}: {lo}..{hi}");
        }
        let (y0, y1) = span(&p, 1);
        assert!(y0 >= -0.42 - 1e-4 && y1 <= 0.42 + 1e-4, "{y0}..{y1}");
        let radii: Vec<f32> = p.iter().filter(|v| v[1].abs() < 0.2).map(|v| (v[0] * v[0] + v[2] * v[2]).sqrt()).collect();
        let (lo, hi) = radii.iter().fold((f32::MAX, 0.0_f32), |(a, b), r| (a.min(*r), b.max(*r)));
        assert!(hi / lo > 1.15, "not a sphere: equator reach {lo}..{hi}");
    }

    /// The slab keeps the old disc's height and footprint and is uneven, not round.
    #[test]
    fn ps1_step_stone_is_a_low_uneven_slab() {
        let p = pts(&step_stone_mesh(0.18, 0.08));
        let (y0, y1) = span(&p, 1);
        assert!(y0 >= -0.04 - 1e-4 && y1 <= 0.04 + 1e-4 && y1 - y0 > 0.05, "{y0}..{y1}");
        let reach: Vec<f32> = p.iter().map(|v| (v[0] * v[0] + v[2] * v[2]).sqrt()).collect();
        let max = reach.iter().cloned().fold(0.0_f32, f32::max);
        assert!((0.18 * 0.9..=0.18 * 1.26).contains(&max), "reach {max}");
        let rim: Vec<f32> = p.iter().filter(|v| v[1].abs() < 0.03).map(|v| (v[0] * v[0] + v[2] * v[2]).sqrt()).filter(|r| *r > 0.05).collect();
        let lo = rim.iter().cloned().fold(f32::MAX, f32::min);
        assert!(max / lo > 1.15, "uneven rim {lo}..{max}");
    }

    /// The deer turns to face its step; a step it barely took keeps its old facing.
    #[test]
    fn ps1_face_motion_faces_the_step() {
        let f = |b: Vec3, a: Vec3| face_motion(b, a).map(|q| q * Vec3::Z);
        assert!(f(Vec3::ZERO, Vec3::new(1.0, 0.3, 0.0)).unwrap().abs_diff_eq(Vec3::X, 1e-5));
        assert!(f(Vec3::ZERO, Vec3::new(0.0, 0.0, -2.0)).unwrap().abs_diff_eq(Vec3::NEG_Z, 1e-5));
        assert!(f(Vec3::ONE, Vec3::ONE + Vec3::new(0.0, 5.0, 0.00001)).is_none(), "a climb in place does not turn it");
    }

    /// Rig test for the new colours: vivid (not the banned brown or beige family), not a tree's leaf or bark (no tree creatures),
    /// and not the player's lineage blue.
    #[test]
    fn ps1_new_colours_are_vivid_and_apart_from_trees_and_the_player() {
        let body = crate::human_presence::BODY_EARTH.to_srgba();
        for c in [DEER_SRGB, STEP_STONE_SRGB] {
            assert!(!crate::climate_plane::is_brown_beige_family(Color::srgb(c[0], c[1], c[2])), "{c:?} is in the banned family");
            for tree in [CANOPY_SRGB, TRUNK_SRGB, [body.red, body.green, body.blue]] {
                assert!(far(c, tree) > 0.3, "{c:?} too near {tree:?}");
            }
        }
        const { assert!(DEER_SRGB[0] > 0.9 && DEER_SRGB[2] < 0.2, "the deer is logo orange") };
        const { assert!(STEP_STONE_SRGB[2] > STEP_STONE_SRGB[0] && STEP_STONE_SRGB[0] > STEP_STONE_SRGB[1], "the stones lean royal purple") };
    }
}
