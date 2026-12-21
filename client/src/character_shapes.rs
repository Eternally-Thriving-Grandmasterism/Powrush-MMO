//! CHARACTER-LOOK-1: deterministic flat-shaded procedural stylized meshes for Sanctuary
//! characters, NPCs, and worker droids (Warden Vance Marshal silhouette, sculpted !/?
//! quest markers, and Coalition/Cydruid Mining Droid mechanical hover chassis).
//! Zero Bevy primitive constructors; every mesh is a non-indexed flat-shaded triangle soup
//! with finite normals and deterministic vertex order.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::PrimitiveTopology;
use bevy::prelude::*;

fn push_tri(pos: &mut Vec<[f32; 3]>, uv: &mut Vec<[f32; 2]>, a: Vec3, b: Vec3, c: Vec3) {
    pos.push(a.to_array());
    pos.push(b.to_array());
    pos.push(c.to_array());
    uv.push([0.0, 0.0]);
    uv.push([1.0, 0.0]);
    uv.push([0.5, 1.0]);
}

fn push_quad(pos: &mut Vec<[f32; 3]>, uv: &mut Vec<[f32; 2]>, a: Vec3, b: Vec3, c: Vec3, d: Vec3) {
    push_tri(pos, uv, a, b, c);
    push_tri(pos, uv, a, c, d);
}

fn flat_soup(pos: Vec<[f32; 3]>, uv: Vec<[f32; 2]>) -> Mesh {
    let mut normals = Vec::with_capacity(pos.len());
    for tri in pos.as_chunks::<3>().0 {
        let a = Vec3::from_array(tri[0]);
        let b = Vec3::from_array(tri[1]);
        let c = Vec3::from_array(tri[2]);
        let n = (b - a).cross(c - a).normalize_or(Vec3::Y).to_array();
        normals.push(n);
        normals.push(n);
        normals.push(n);
    }
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    m.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    m
}

/// Revolves an elliptical `(rx, rz, y)` profile around Y into a flat-shaded closed prism soup.
fn elliptical_lathe(profile: &[(f32, f32, f32)], sides: u32) -> Mesh {
    let mut pos = Vec::new();
    let mut uv = Vec::new();
    let tau = std::f32::consts::TAU;
    let pt = |rx: f32, rz: f32, y: f32, i: u32| -> Vec3 {
        if rx <= 0.0 && rz <= 0.0 {
            Vec3::new(0.0, y, 0.0)
        } else {
            let a = (i % sides) as f32 / sides as f32 * tau;
            Vec3::new(rx * a.cos(), y, rz * a.sin())
        }
    };
    for seg in profile.windows(2) {
        let (rx0, rz0, y0) = seg[0];
        let (rx1, rz1, y1) = seg[1];
        for i in 0..sides {
            let (b0, b1) = (pt(rx0, rz0, y0, i), pt(rx0, rz0, y0, i + 1));
            let (t0, t1) = (pt(rx1, rz1, y1, i), pt(rx1, rz1, y1, i + 1));
            if rx0 <= 0.0 && rz0 <= 0.0 {
                push_tri(&mut pos, &mut uv, b0, t0, t1);
            } else if rx1 <= 0.0 && rz1 <= 0.0 {
                push_tri(&mut pos, &mut uv, b0, t0, b1);
            } else {
                push_tri(&mut pos, &mut uv, b0, t0, b1);
                push_tri(&mut pos, &mut uv, t0, t1, b1);
            }
        }
    }
    flat_soup(pos, uv)
}

/// Pushes a closed, faceted tapered 8-corner prism into `pos`/`uv` with outward winding.
fn push_tapered_prism(
    pos: &mut Vec<[f32; 3]>,
    uv: &mut Vec<[f32; 2]>,
    bot_center: Vec3,
    bot_half: Vec2,
    top_center: Vec3,
    top_half: Vec2,
) {
    let b0 = Vec3::new(bot_center.x - bot_half.x, bot_center.y, bot_center.z - bot_half.y);
    let b1 = Vec3::new(bot_center.x + bot_half.x, bot_center.y, bot_center.z - bot_half.y);
    let b2 = Vec3::new(bot_center.x + bot_half.x, bot_center.y, bot_center.z + bot_half.y);
    let b3 = Vec3::new(bot_center.x - bot_half.x, bot_center.y, bot_center.z + bot_half.y);
    let t0 = Vec3::new(top_center.x - top_half.x, top_center.y, top_center.z - top_half.y);
    let t1 = Vec3::new(top_center.x + top_half.x, top_center.y, top_center.z - top_half.y);
    let t2 = Vec3::new(top_center.x + top_half.x, top_center.y, top_center.z + top_half.y);
    let t3 = Vec3::new(top_center.x - top_half.x, top_center.y, top_center.z + top_half.y);
    // Bottom (-Y) and Top (+Y)
    push_quad(pos, uv, b0, b1, b2, b3);
    push_quad(pos, uv, t0, t3, t2, t1);
    // Four sides (-Z, +X, +Z, -X)
    push_quad(pos, uv, b0, t0, t1, b1);
    push_quad(pos, uv, b1, t1, t2, b2);
    push_quad(pos, uv, b2, t2, t3, b3);
    push_quad(pos, uv, b3, t3, t0, b0);
}

// ============================================================================
// Warden Vance · Sanctuary Marshal Sculpted Meshes
// ============================================================================

/// Sculpted armored Marshal greave + forward-toed boot sitting cleanly on y = 0..height.
pub fn marshal_boot_mesh(height: f32) -> Mesh {
    let mut pos = Vec::new();
    let mut uv = Vec::new();
    // Foot & armoured sabaton toe extending forward (+Z)
    push_tapered_prism(
        &mut pos,
        &mut uv,
        Vec3::new(0.0, 0.0, 0.03),
        Vec2::new(0.085, 0.135),
        Vec3::new(0.0, height * 0.28, 0.015),
        Vec2::new(0.075, 0.105),
    );
    // Tapered faceted shin greave rising into flared knee guard
    push_tapered_prism(
        &mut pos,
        &mut uv,
        Vec3::new(0.0, height * 0.26, 0.0),
        Vec2::new(0.070, 0.078),
        Vec3::new(0.0, height, 0.01),
        Vec2::new(0.095, 0.095),
    );
    flat_soup(pos, uv)
}

/// Flared 8-sided Sanctuary Marshal greatcoat / armored surcoat skirt spanning y = 0..height.
pub fn marshal_coat_skirt_mesh(height: f32) -> Mesh {
    elliptical_lathe(
        &[
            (0.0, 0.0, 0.0),
            (0.36, 0.28, 0.0),
            (0.34, 0.26, height * 0.14),
            (0.28, 0.21, height * 0.62),
            (0.23, 0.17, height),
            (0.0, 0.0, height),
        ],
        8,
    )
}

/// Heroic V-tapered armored Marshal cuirass spanning y = 0..height (cinched waist, broad chest, gorget).
pub fn marshal_cuirass_mesh(height: f32) -> Mesh {
    elliptical_lathe(
        &[
            (0.0, 0.0, 0.0),
            (0.22, 0.16, 0.0),
            (0.27, 0.20, height * 0.38),
            (0.32, 0.22, height * 0.74),
            (0.27, 0.18, height * 0.90),
            (0.14, 0.13, height),
            (0.0, 0.0, height),
        ],
        8,
    )
}

/// Sculpted faceted Marshal waist sash / armored belt spanning y = 0..height.
pub fn marshal_belt_mesh(rx: f32, rz: f32, height: f32) -> Mesh {
    elliptical_lathe(
        &[
            (0.0, 0.0, 0.0),
            (rx * 0.95, rz * 0.95, 0.0),
            (rx, rz, height * 0.5),
            (rx * 0.95, rz * 0.95, height),
            (0.0, 0.0, height),
        ],
        8,
    )
}

/// Layered, curved armored Marshal pauldron (flared outer crest + inner shoulder dome), centred at origin.
/// `side` is `1.0` for the right shoulder (+X, crest flared outward) and `-1.0` for the left shoulder
/// (mirrored across X). CHARACTER-LOOK-1 r2: the left pauldron is mirrored in the mesh itself with each
/// triangle's winding swapped, so every face keeps outward CCW winding and the spawn never needs a
/// negative scale (which would flip the winding and cull the faces under default back-face culling).
pub fn marshal_pauldron_mesh(side: f32) -> Mesh {
    let mut pos = Vec::new();
    let mut uv = Vec::new();
    // Main beveled shoulder dome
    push_tapered_prism(
        &mut pos,
        &mut uv,
        Vec3::new(0.0, -0.09, 0.0),
        Vec2::new(0.155, 0.165),
        Vec3::new(0.015, 0.06, 0.0),
        Vec2::new(0.13, 0.135),
    );
    // Upper flared heraldic wing ridge
    push_tapered_prism(
        &mut pos,
        &mut uv,
        Vec3::new(0.02, 0.04, 0.0),
        Vec2::new(0.13, 0.13),
        Vec3::new(0.06, 0.14, 0.0),
        Vec2::new(0.065, 0.085),
    );
    if side < 0.0 {
        for v in &mut pos {
            v[0] = -v[0];
        }
        for tri in pos.as_chunks_mut::<3>().0 {
            tri.swap(1, 2);
        }
        for tri in uv.as_chunks_mut::<3>().0 {
            tri.swap(1, 2);
        }
    }
    flat_soup(pos, uv)
}

/// Faceted armored Marshal sleeve & flared gauntlet vambrace spanning y = -length..0.
pub fn marshal_arm_mesh(length: f32) -> Mesh {
    elliptical_lathe(
        &[
            (0.0, 0.0, -length),
            (0.065, 0.065, -length),
            (0.090, 0.085, -length * 0.62),
            (0.075, 0.075, -length * 0.25),
            (0.095, 0.095, 0.0),
            (0.0, 0.0, 0.0),
        ],
        6,
    )
}

/// Double-sided sculpted billowing royal Marshal cloak hanging from y = 0 down to y = -height.
pub fn marshal_cape_mesh(width: f32, height: f32) -> Mesh {
    let mut pos = Vec::new();
    let mut uv = Vec::new();
    let hw_top = width * 0.40;
    let hw_mid = width * 0.56;
    let hw_bot = width * 0.72;

    let tl = Vec3::new(-hw_top, 0.0, 0.0);
    let tc = Vec3::new(0.0, 0.02, -0.04);
    let tr = Vec3::new(hw_top, 0.0, 0.0);

    let ml = Vec3::new(-hw_mid, -height * 0.48, -0.14);
    let mc = Vec3::new(0.0, -height * 0.46, -0.20);
    let mr = Vec3::new(hw_mid, -height * 0.48, -0.14);

    let bl = Vec3::new(-hw_bot, -height, -0.22);
    let bc = Vec3::new(0.0, -height * 1.04, -0.30);
    let br = Vec3::new(hw_bot, -height, -0.22);

    for (a, b, c) in [
        (tl, ml, mc),
        (tl, mc, tc),
        (tc, mc, mr),
        (tc, mr, tr),
        (ml, bl, bc),
        (ml, bc, mc),
        (mc, bc, br),
        (mc, br, mr),
    ] {
        push_tri(&mut pos, &mut uv, a, b, c);
        push_tri(&mut pos, &mut uv, a, c, b);
    }
    flat_soup(pos, uv)
}

/// Faceted sculpted Marshal head & strong jawline spanning y = 0..0.34.
pub fn marshal_head_mesh() -> Mesh {
    elliptical_lathe(
        &[
            (0.0, 0.0, 0.0),
            (0.085, 0.095, 0.02),
            (0.135, 0.150, 0.11),
            (0.150, 0.160, 0.22),
            (0.125, 0.135, 0.30),
            (0.0, 0.0, 0.34),
        ],
        8,
    )
}

/// Open-face crested Sanctuary Marshal circlet & brow visor helm spanning y = 0..0.26.
pub fn marshal_helm_mesh() -> Mesh {
    let mut pos = Vec::new();
    let mut uv = Vec::new();
    // Domed upper helm crown & swept rear neck guard
    push_tapered_prism(
        &mut pos,
        &mut uv,
        Vec3::new(0.0, 0.02, -0.02),
        Vec2::new(0.165, 0.175),
        Vec3::new(0.0, 0.20, -0.01),
        Vec2::new(0.135, 0.145),
    );
    push_tapered_prism(
        &mut pos,
        &mut uv,
        Vec3::new(0.0, 0.19, -0.01),
        Vec2::new(0.135, 0.145),
        Vec3::new(0.0, 0.26, -0.01),
        Vec2::new(0.06, 0.08),
    );
    // Forward angled Marshal brow visor
    push_tapered_prism(
        &mut pos,
        &mut uv,
        Vec3::new(0.0, 0.04, 0.13),
        Vec2::new(0.155, 0.055),
        Vec3::new(0.0, 0.11, 0.16),
        Vec2::new(0.115, 0.045),
    );
    flat_soup(pos, uv)
}

/// Swept heroic Marshal helm crest plume rising and curving back along -Z (y = 0..0.24).
pub fn marshal_plume_mesh() -> Mesh {
    let mut pos = Vec::new();
    let mut uv = Vec::new();
    push_tapered_prism(
        &mut pos,
        &mut uv,
        Vec3::new(0.0, 0.0, 0.02),
        Vec2::new(0.045, 0.135),
        Vec3::new(0.0, 0.14, -0.04),
        Vec2::new(0.038, 0.175),
    );
    push_tapered_prism(
        &mut pos,
        &mut uv,
        Vec3::new(0.0, 0.12, -0.05),
        Vec2::new(0.036, 0.165),
        Vec3::new(0.0, 0.24, -0.14),
        Vec2::new(0.020, 0.110),
    );
    flat_soup(pos, uv)
}

/// Octagonal Sanctuary Marshal standard-staff shaft with grip collar & spearhead cradle (y = 0..height).
pub fn marshal_staff_mesh(height: f32) -> Mesh {
    elliptical_lathe(
        &[
            (0.0, 0.0, 0.0),
            (0.055, 0.055, 0.0),
            (0.036, 0.036, 0.12),
            (0.032, 0.032, height * 0.55),
            (0.048, 0.048, height * 0.59),
            (0.032, 0.032, height * 0.63),
            (0.036, 0.036, height * 0.92),
            (0.085, 0.085, height * 0.96),
            (0.055, 0.055, height),
            (0.0, 0.0, height),
        ],
        6,
    )
}

/// Sculpted beveled 3D `!` exclamation bar (tapered wider at top, spanning y = 0.16..0.64).
pub fn quest_exclaim_mesh() -> Mesh {
    let mut pos = Vec::new();
    let mut uv = Vec::new();
    push_tapered_prism(
        &mut pos,
        &mut uv,
        Vec3::new(0.0, 0.16, 0.0),
        Vec2::new(0.048, 0.048),
        Vec3::new(0.0, 0.64, 0.0),
        Vec2::new(0.082, 0.072),
    );
    flat_soup(pos, uv)
}

/// Sculpted faceted 3D `?` question-mark hook as a single clean mesh (y = 0.16..0.68).
pub fn quest_question_mesh() -> Mesh {
    let mut pos = Vec::new();
    let mut uv = Vec::new();
    // Stem
    push_tapered_prism(
        &mut pos,
        &mut uv,
        Vec3::new(0.0, 0.16, 0.0),
        Vec2::new(0.048, 0.048),
        Vec3::new(0.0, 0.34, 0.0),
        Vec2::new(0.056, 0.054),
    );
    // Mid-hook bar
    push_tapered_prism(
        &mut pos,
        &mut uv,
        Vec3::new(0.04, 0.29, 0.0),
        Vec2::new(0.11, 0.052),
        Vec3::new(0.05, 0.39, 0.0),
        Vec2::new(0.12, 0.054),
    );
    // Right curve pillar
    push_tapered_prism(
        &mut pos,
        &mut uv,
        Vec3::new(0.13, 0.33, 0.0),
        Vec2::new(0.055, 0.054),
        Vec3::new(0.14, 0.60, 0.0),
        Vec2::new(0.062, 0.056),
    );
    // Top arch bar
    push_tapered_prism(
        &mut pos,
        &mut uv,
        Vec3::new(0.0, 0.56, 0.0),
        Vec2::new(0.175, 0.056),
        Vec3::new(0.0, 0.68, 0.0),
        Vec2::new(0.155, 0.052),
    );
    // Left upper serif
    push_tapered_prism(
        &mut pos,
        &mut uv,
        Vec3::new(-0.13, 0.48, 0.0),
        Vec2::new(0.052, 0.052),
        Vec3::new(-0.13, 0.60, 0.0),
        Vec2::new(0.058, 0.054),
    );
    flat_soup(pos, uv)
}

// ============================================================================
// Coalition / Cydruid Mining Worker Droid Sculpted Mechanical Meshes
// ============================================================================

/// Beveled 8-sided armored industrial hover-chassis hull centred on y = 0 (y = -0.28..0.28).
pub fn droid_hull_mesh() -> Mesh {
    elliptical_lathe(
        &[
            (0.0, 0.0, -0.28),
            (0.24, 0.24, -0.26),
            (0.36, 0.38, -0.12),
            (0.33, 0.35, 0.0),
            (0.38, 0.40, 0.12),
            (0.28, 0.30, 0.26),
            (0.0, 0.0, 0.28),
        ],
        8,
    )
}

/// Sloped faceted upper sensor crown & telemetry fin sitting on y = 0..0.24.
pub fn droid_canopy_mesh() -> Mesh {
    let mut pos = Vec::new();
    let mut uv = Vec::new();
    // Sloped armored dome cap
    push_tapered_prism(
        &mut pos,
        &mut uv,
        Vec3::new(0.0, 0.0, 0.0),
        Vec2::new(0.26, 0.27),
        Vec3::new(0.0, 0.12, -0.02),
        Vec2::new(0.18, 0.19),
    );
    // Swept dorsal telemetry fin
    push_tapered_prism(
        &mut pos,
        &mut uv,
        Vec3::new(0.0, 0.10, -0.03),
        Vec2::new(0.04, 0.14),
        Vec3::new(0.0, 0.24, -0.09),
        Vec2::new(0.024, 0.085),
    );
    flat_soup(pos, uv)
}

/// Armored side stabilizer nacelle / repulsor thruster pod centred at origin.
pub fn droid_nacelle_mesh() -> Mesh {
    let mut pos = Vec::new();
    let mut uv = Vec::new();
    // Main beveled side casing
    push_tapered_prism(
        &mut pos,
        &mut uv,
        Vec3::new(0.0, -0.12, 0.0),
        Vec2::new(0.095, 0.19),
        Vec3::new(0.0, 0.14, -0.02),
        Vec2::new(0.075, 0.15),
    );
    // Lower downward repulsor nozzle bell
    push_tapered_prism(
        &mut pos,
        &mut uv,
        Vec3::new(0.0, -0.22, -0.02),
        Vec2::new(0.075, 0.11),
        Vec3::new(0.0, -0.11, -0.01),
        Vec2::new(0.055, 0.085),
    );
    flat_soup(pos, uv)
}

/// Hexagonal beveled glowing cyan cyclops scanner lens (extends along +Y so rotation_x(PI/2) faces +Z).
pub fn droid_visor_mesh() -> Mesh {
    elliptical_lathe(
        &[
            (0.0, 0.0, -0.04),
            (0.135, 0.115, -0.03),
            (0.145, 0.125, 0.02),
            (0.095, 0.080, 0.08),
            (0.0, 0.0, 0.095),
        ],
        6,
    )
}

/// Articulated mechanical mining emitter boom housing spanning z = 0..0.38.
pub fn droid_arm_mesh() -> Mesh {
    let mut pos = Vec::new();
    let mut uv = Vec::new();
    // Shoulder mount housing
    push_tapered_prism(
        &mut pos,
        &mut uv,
        Vec3::new(0.0, -0.065, 0.06),
        Vec2::new(0.072, 0.09),
        Vec3::new(0.0, 0.065, 0.06),
        Vec2::new(0.062, 0.08),
    );
    // Forward tapered laser-drill boom
    push_tapered_prism(
        &mut pos,
        &mut uv,
        Vec3::new(0.0, -0.05, 0.24),
        Vec2::new(0.056, 0.15),
        Vec3::new(0.0, 0.05, 0.24),
        Vec2::new(0.046, 0.14),
    );
    flat_soup(pos, uv)
}

/// Fluted 6-sided tapered gold mining drill / emitter nozzle spanning y = 0..0.22.
pub fn droid_drill_nozzle_mesh() -> Mesh {
    elliptical_lathe(
        &[
            (0.0, 0.0, 0.0),
            (0.095, 0.095, 0.0),
            (0.080, 0.080, 0.07),
            (0.058, 0.058, 0.15),
            (0.022, 0.022, 0.22),
            (0.0, 0.0, 0.22),
        ],
        6,
    )
}

/// 6-sided emissive mining laser beam spanning y = -0.5..0.5 (compatible with `scale.y = dist`).
pub fn droid_beam_mesh() -> Mesh {
    elliptical_lathe(
        &[
            (0.0, 0.0, -0.5),
            (0.048, 0.048, -0.5),
            (0.036, 0.036, 0.0),
            (0.048, 0.048, 0.5),
            (0.0, 0.0, 0.5),
        ],
        6,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;

    fn pts(m: &Mesh) -> Vec<[f32; 3]> {
        match m.attribute(Mesh::ATTRIBUTE_POSITION) {
            Some(VertexAttributeValues::Float32x3(p)) => p.clone(),
            _ => panic!("missing positions"),
        }
    }

    fn normals(m: &Mesh) -> Vec<[f32; 3]> {
        match m.attribute(Mesh::ATTRIBUTE_NORMAL) {
            Some(VertexAttributeValues::Float32x3(n)) => n.clone(),
            _ => panic!("missing normals"),
        }
    }

    fn y_span(p: &[[f32; 3]]) -> (f32, f32) {
        p.iter().fold((f32::MAX, f32::MIN), |(lo, hi), v| (lo.min(v[1]), hi.max(v[1])))
    }

    /// CL1-M1: Every sculpted character, marker, and droid mesh is a non-indexed flat-shaded
    /// triangle soup with finite positions, unit finite normals, deterministic geometry, and tight budgets.
    #[test]
    fn cl1_character_and_droid_meshes_are_flat_soups_finite_and_deterministic() {
        let cases: Vec<(&str, Mesh, Mesh, usize)> = vec![
            ("marshal_boot", marshal_boot_mesh(0.44), marshal_boot_mesh(0.44), 60),
            ("marshal_coat_skirt", marshal_coat_skirt_mesh(0.62), marshal_coat_skirt_mesh(0.62), 96),
            ("marshal_cuirass", marshal_cuirass_mesh(0.62), marshal_cuirass_mesh(0.62), 112),
            ("marshal_belt", marshal_belt_mesh(0.25, 0.19, 0.11), marshal_belt_mesh(0.25, 0.19, 0.11), 80),
            ("marshal_pauldron_right", marshal_pauldron_mesh(1.0), marshal_pauldron_mesh(1.0), 60),
            ("marshal_pauldron_left", marshal_pauldron_mesh(-1.0), marshal_pauldron_mesh(-1.0), 60),
            ("marshal_arm", marshal_arm_mesh(0.52), marshal_arm_mesh(0.52), 80),
            ("marshal_cape", marshal_cape_mesh(0.56, 1.08), marshal_cape_mesh(0.56, 1.08), 32),
            ("marshal_head", marshal_head_mesh(), marshal_head_mesh(), 96),
            ("marshal_helm", marshal_helm_mesh(), marshal_helm_mesh(), 80),
            ("marshal_plume", marshal_plume_mesh(), marshal_plume_mesh(), 60),
            ("marshal_staff", marshal_staff_mesh(1.88), marshal_staff_mesh(1.88), 140),
            ("quest_exclaim", quest_exclaim_mesh(), quest_exclaim_mesh(), 24),
            ("quest_question", quest_question_mesh(), quest_question_mesh(), 80),
            ("droid_hull", droid_hull_mesh(), droid_hull_mesh(), 112),
            ("droid_canopy", droid_canopy_mesh(), droid_canopy_mesh(), 60),
            ("droid_nacelle", droid_nacelle_mesh(), droid_nacelle_mesh(), 60),
            ("droid_visor", droid_visor_mesh(), droid_visor_mesh(), 72),
            ("droid_arm", droid_arm_mesh(), droid_arm_mesh(), 60),
            ("droid_drill_nozzle", droid_drill_nozzle_mesh(), droid_drill_nozzle_mesh(), 80),
            ("droid_beam", droid_beam_mesh(), droid_beam_mesh(), 60),
        ];

        for (name, m, again, budget) in cases {
            assert!(m.indices().is_none(), "{name} must be non-indexed flat soup");
            let p = pts(&m);
            let n = normals(&m);
            assert_eq!(p.len(), n.len(), "{name}: position/normal length mismatch");
            assert!(p.len().is_multiple_of(3) && !p.is_empty(), "{name}: valid triangle count");
            let tris = p.len() / 3;
            assert!(tris >= 12 && tris <= budget, "{name}: {tris} triangles (budget {budget})");
            assert_eq!(p, pts(&again), "{name} must be deterministic");
            for v in &p {
                assert!(v.iter().all(|c| c.is_finite()), "{name}: non-finite position {v:?}");
            }
            for nv in &n {
                assert!(nv.iter().all(|c| c.is_finite()), "{name}: non-finite normal {nv:?}");
                let len = Vec3::from_array(*nv).length();
                assert!((len - 1.0).abs() < 1e-3, "{name}: non-unit normal len {len}");
            }
        }
    }

    /// CL1-M2: Grounding bounds — Vance's boots and staff start cleanly at y = 0, cape hangs below 0,
    /// and the Mining Droid beam spans exactly y = -0.5..0.5 so `scale.y = dist` stays exact.
    #[test]
    fn cl1_grounding_and_beam_bounds_are_exact() {
        let (by0, by1) = y_span(&pts(&marshal_boot_mesh(0.44)));
        assert!(by0.abs() < 1e-4 && (by1 - 0.44).abs() < 1e-4, "boot span {by0}..{by1}");

        let (sy0, sy1) = y_span(&pts(&marshal_staff_mesh(1.88)));
        assert!(sy0.abs() < 1e-4 && (sy1 - 1.88).abs() < 1e-4, "staff span {sy0}..{sy1}");

        let (cy0, cy1) = y_span(&pts(&marshal_cape_mesh(0.56, 1.08)));
        assert!(cy0 < -1.0 && cy1 <= 0.03, "cape hangs downward: {cy0}..{cy1}");

        let (ly0, ly1) = y_span(&pts(&droid_beam_mesh()));
        assert!((ly0 + 0.5).abs() < 1e-4 && (ly1 - 0.5).abs() < 1e-4, "beam span {ly0}..{ly1}");
    }
    /// Signed volume (x6) of a closed triangle soup about the origin; positive means outward CCW winding.
    fn signed_volume6(p: &[[f32; 3]]) -> f32 {
        p.as_chunks::<3>().0.iter()
            .map(|t| {
                let (a, b, c) = (Vec3::from_array(t[0]), Vec3::from_array(t[1]), Vec3::from_array(t[2]));
                a.dot(b.cross(c))
            })
            .sum()
    }

    /// CL1-R2 (Clerk 7896921242): the left and right Marshal pauldrons are both built with outward-facing
    /// normals and finite, non-zero-area triangles, and the left is the exact X-mirror of the right, so
    /// neither shoulder needs a negative transform scale that would flip winding under back-face culling.
    #[test]
    fn cl1_r2_left_and_right_pauldrons_have_outward_normals_and_no_degenerate_faces() {
        let right = marshal_pauldron_mesh(1.0);
        let left = marshal_pauldron_mesh(-1.0);
        for (name, m) in [("right", &right), ("left", &left)] {
            let p = pts(m);
            let n = normals(m);
            assert!(p.len() >= 36 && p.len().is_multiple_of(3), "{name}: triangle soup");
            // Two closed prism shells (shoulder dome + wing ridge), 12 triangles each.
            let per_shell = p.len() / 2;
            for (k, shell) in p.chunks_exact(per_shell).enumerate() {
                let vol = signed_volume6(shell);
                assert!(vol > 1e-5, "{name} pauldron shell {k}: inward or flat winding (volume6 {vol})");
            }
            for (t, tri) in p.as_chunks::<3>().0.iter().enumerate() {
                assert!(tri.iter().flatten().all(|c| c.is_finite()), "{name}: non-finite vertex in tri {t}");
                let (a, b, c) = (Vec3::from_array(tri[0]), Vec3::from_array(tri[1]), Vec3::from_array(tri[2]));
                let cross = (b - a).cross(c - a);
                let area2 = cross.length();
                assert!(area2.is_finite() && area2 > 1e-6, "{name}: degenerate triangle {t} (2*area {area2})");
                let nv = Vec3::from_array(n[t * 3]);
                assert!(nv.is_finite() && (nv.length() - 1.0).abs() < 1e-3, "{name}: bad normal in tri {t}");
                assert!(nv.dot(cross / area2) > 0.999, "{name}: stored normal disagrees with CCW winding in tri {t}");
            }
        }
        // Left is the X-mirror of right: mirrored x extents, identical y/z extents.
        let (rp, lp) = (pts(&right), pts(&left));
        let span = |p: &[[f32; 3]], i: usize| p.iter().fold((f32::MAX, f32::MIN), |(lo, hi), v| (lo.min(v[i]), hi.max(v[i])));
        let (r0, r1) = span(&rp, 0);
        let (l0, l1) = span(&lp, 0);
        assert!((r0 + l1).abs() < 1e-5 && (r1 + l0).abs() < 1e-5, "left x {l0}..{l1} must mirror right x {r0}..{r1}");
        // The upper wing ridge (second shell) leans outward: +X on the right, -X on the left.
        let wing_cx = |p: &[[f32; 3]]| { let w = &p[p.len() / 2..]; w.iter().map(|v| v[0]).sum::<f32>() / w.len() as f32 };
        let (rw, lw) = (wing_cx(&rp), wing_cx(&lp));
        assert!(rw > 0.01, "right pauldron wing ridge leans outward (+X): centroid x {rw}");
        assert!(lw < -0.01, "left pauldron wing ridge leans outward (-X): centroid x {lw}");
        assert!((rw + lw).abs() < 1e-5, "wing ridges mirror: {rw} vs {lw}");
        for i in [1, 2] {
            let (a0, a1) = span(&rp, i);
            let (b0, b1) = span(&lp, i);
            assert!((a0 - b0).abs() < 1e-5 && (a1 - b1).abs() < 1e-5, "axis {i} extents differ");
        }
    }
}
