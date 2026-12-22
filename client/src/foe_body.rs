//! FIRST-FIGHT-SIGNPOST-1 — the yard's first foe reads as a creature, not a capsule: a flat-shaded low-poly prowler (chest and haunch
//! lumps, a head with a snout and two ears, four tapered legs), built from the vegetation.rs triangle soup. It faces the player and keeps
//! a stand-off distance, so its body never sits on top of the player. The predator collider is FOE_COLLIDER_R (1.1 m, was 0.35 m) so a walk-in
//! stops at STANDOFF; the strike reach (REACH, measured to the fight home) is unchanged.

use bevy::prelude::*;

use crate::vegetation::{lathe, lump, Soup};

/// The old capsule's centre height (Capsule3d::new(0.35, 0.9) at y 0.8). The mesh is moved down by this, so the feet stay on the ground
/// at the same transform height and the hit pulse and wind-up crouch keep working on the same transform.
pub const BODY_SEAT_Y: f32 = 0.8;
/// Nose to tail and the shoulder line, metres (measured from the mesh by a test).
pub const BODY_LEN: f32 = 1.76;
pub const BODY_TOP: f32 = 1.30;
/// Centre to snout tip along +Z (the end that faces the player), metres (measured by a test).
pub const BODY_NOSE: f32 = 0.99;
/// The body's centre stays at least this far from the player's centre: the snout reach plus the player's 0.3 m radius, plus a margin.
pub const STANDOFF: f32 = 1.4;
const _: () = assert!(STANDOFF >= BODY_NOSE + 0.3);
/// The foe's body collider (collide.rs), so a walk-in stops at STANDOFF and never passes through: 1.1 m (was 0.35 m, the capsule radius).
pub const FOE_COLLIDER_R: f32 = STANDOFF - crate::collide::PLAYER_TRUNK_RADIUS;

/// The prowler mesh: feet at y = -BODY_SEAT_Y, nose toward +Z.
pub fn prowler_mesh() -> Mesh {
    let mut s = Soup::new();
    // Chest and haunch: two overlapping lumps make one long body.
    lump(&mut s, Vec3::new(0.0, 0.78, 0.26), (0.36, 0.33), (5, 10), (0.10, 61));
    lump(&mut s, Vec3::new(0.0, 0.74, -0.30), (0.32, 0.30), (5, 10), (0.10, 62));
    // Head and snout, ahead of the chest and a little higher.
    lump(&mut s, Vec3::new(0.0, 0.98, 0.66), (0.22, 0.20), (4, 8), (0.08, 63));
    lump(&mut s, Vec3::new(0.0, 0.90, 0.88), (0.11, 0.09), (3, 6), (0.05, 64));
    // A short tail tuft behind the haunch.
    lump(&mut s, Vec3::new(0.0, 0.86, -0.70), (0.10, 0.08), (3, 6), (0.05, 65));
    // Two pointed ears.
    for x in [-0.11_f32, 0.11] {
        s.place(lathe(&[(0.06, 0.0), (0.0, 0.18)], 4, 0.0, false, 66), Vec3::new(x, 1.12, 0.62));
    }
    // Four legs, tapering into the body.
    for (x, z) in [(-0.19_f32, 0.32_f32), (0.19, 0.32), (-0.18, -0.34), (0.18, -0.34)] {
        s.place(lathe(&[(0.07, 0.0), (0.10, 0.30), (0.12, 0.58), (0.0, 0.64)], 5, 0.0, false, 67), Vec3::new(x, 0.0, z));
    }
    s.into_mesh().translated_by(Vec3::new(0.0, -BODY_SEAT_Y, 0.0))
}

/// Where the body stands, given where the fight would put it (to), the player and the fight home (all x/z). Closer than STANDOFF to
/// the player, it steps straight back from the player (on the player's spot: along the player-to-home line), so it never overlaps.
pub fn standoff(to: Vec2, player: Vec2, home: Vec2) -> Vec2 {
    let off = to - player;
    if off.length() >= STANDOFF {
        return to;
    }
    let dir = off.try_normalize().or_else(|| (home - player).try_normalize()).unwrap_or(Vec2::Y);
    player + dir * STANDOFF
}

/// The body turns to face the player (nose along +Z toward them); no turn when they stand on its centre.
pub fn face_player(body: Vec2, player: Vec2) -> Option<Quat> {
    let to = player - body;
    (to.length_squared() > 1e-6).then(|| Quat::from_rotation_y(to.x.atan2(to.y)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::mesh::VertexAttributeValues;

    fn verts() -> Vec<Vec3> {
        match prowler_mesh().attribute(Mesh::ATTRIBUTE_POSITION) {
            Some(VertexAttributeValues::Float32x3(v)) => v.iter().map(|p| Vec3::from_array(*p)).collect(),
            _ => panic!("positions"),
        }
    }

    /// FFS1-B1 — a creature, not a capsule: longer nose to tail than wide, feet on the ground, four separate leg columns.
    #[test]
    fn ffs1_b1_the_prowler_is_a_four_legged_body_not_a_capsule() {
        let v = verts();
        assert!(v.len() > 600 && v.len().is_multiple_of(3), "a built low-poly soup: {}", v.len());
        let (lo, hi) = v.iter().fold((Vec3::MAX, Vec3::MIN), |(lo, hi), p| (lo.min(*p), hi.max(*p)));
        assert!((lo.y + BODY_SEAT_Y).abs() < 1e-4, "feet on the ground at the old capsule foot: {}", lo.y);
        assert!((hi.y + BODY_SEAT_Y - BODY_TOP).abs() < 0.03, "top {}", hi.y + BODY_SEAT_Y);
        assert!(((hi.z - lo.z) - BODY_LEN).abs() < 0.03, "length {}", hi.z - lo.z);
        assert!(hi.x - lo.x < (hi.z - lo.z) * 0.6, "longer than wide, so it reads as a beast from the side");
        assert!(hi.z > -lo.z, "the head end (+Z) reaches further than the tail");
        assert!((hi.z - BODY_NOSE).abs() < 0.03, "snout {}", hi.z);
        // Near the ground only the legs exist: four columns, one per quarter.
        let feet: Vec<&Vec3> = v.iter().filter(|p| p.y < -BODY_SEAT_Y + 0.15).collect();
        for (sx, sz) in [(-1.0f32, 1.0f32), (1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] {
            assert!(feet.iter().any(|p| p.x * sx > 0.08 && p.z * sz > 0.15), "a leg in quarter {sx},{sz}");
        }
        assert!(feet.iter().all(|p| p.x.abs() > 0.05 && p.z.abs() > 0.15), "no body touches the ground between the legs");
        // Not a capsule: a capsule of radius 0.35 has every vertex within 0.35 of the y axis.
        assert!(v.iter().any(|p| Vec2::new(p.x, p.z).length() > 0.6));
    }

    /// FFS1-B2 — the stand-off: never closer than STANDOFF, untouched when already far, steps back along the player-to-home line.
    #[test]
    fn ffs1_b2_standoff_keeps_the_body_off_the_player() {
        let home = Vec2::new(0.0, -17.0);
        let far = Vec2::new(0.0, -14.0);
        assert_eq!(standoff(home, far, home), home, "3 m away: no change");
        let edge = Vec2::new(0.0, -17.0 + STANDOFF);
        assert_eq!(standoff(home, edge, home), home, "exactly STANDOFF: no change");
        let near = Vec2::new(0.0, -16.5);
        let got = standoff(home, near, home);
        assert!((got.distance(near) - STANDOFF).abs() < 1e-4 && (got.x).abs() < 1e-5 && got.y < home.y, "back along the line: {got}");
        assert_eq!(standoff(home, home, home), home + Vec2::Y * STANDOFF, "on the home spot: a fixed side, never NaN");
        // A leaned body (to != home) close to the player steps straight back from the player, never jumping across it.
        let leaned = Vec2::new(0.3, -16.6);
        let p = Vec2::new(0.3, -16.2);
        let got = standoff(leaned, p, home);
        assert!((got.distance(p) - STANDOFF).abs() < 1e-4 && (got - p).normalize().dot((leaned - p).normalize()) > 0.9999);
        // A player who stands past the home spot keeps the body in front of them, on the side it already was.
        let past = Vec2::new(0.0, -17.5);
        assert!(standoff(Vec2::new(0.0, -17.1), past, home).y > past.y, "the body stays north of a player 0.5 m past home");
        for i in 0..40 {
            for j in 0..40 {
                let p = home + Vec2::new(i as f32 * 0.1 - 2.0, j as f32 * 0.1 - 2.0);
                let to = home + (p - home).normalize_or_zero() * 0.4;
                assert!(standoff(to, p, home).distance(p) >= STANDOFF - 1e-4, "{p}");
            }
        }
    }

    /// FFS1-B3 — the body turns its nose (+Z) to the player.
    #[test]
    fn ffs1_b3_the_prowler_faces_the_player() {
        let body = Vec2::new(1.0, 1.0);
        for to in [Vec2::new(1.0, 4.0), Vec2::new(-2.0, 1.0), Vec2::new(3.0, -1.0)] {
            let q = face_player(body, to).unwrap();
            let fwd = q * Vec3::Z;
            let want = (to - body).normalize();
            assert!(Vec2::new(fwd.x, fwd.z).distance(want) < 1e-4, "{to}: {fwd}");
        }
        assert_eq!(face_player(body, body), None);
    }

    fn hue(c: [f32; 3]) -> f32 {
        let (mx, mn) = (c[0].max(c[1]).max(c[2]), c[0].min(c[1]).min(c[2]));
        let d = (mx - mn).max(1e-6);
        let h = if mx == c[0] { ((c[1] - c[2]) / d).rem_euclid(6.0) } else if mx == c[1] { (c[2] - c[0]) / d + 2.0 } else { (c[0] - c[1]) / d + 4.0 };
        h * 60.0
    }
    fn hue_gap(a: f32, b: f32) -> f32 {
        let d = (a - b).abs() % 360.0;
        d.min(360.0 - d)
    }

    /// FFS1-RIG — the foe wears its own body and colour: no player or NPC rig builds the prowler mesh or takes the yard foe tint, and the
    /// tint is not a bark or leaf tone (no tree people) and not the banned warm brown family.
    #[test]
    fn ffs1_rig_no_rig_wears_the_foe_and_the_foe_wears_no_tree() {
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut mesh_calls = Vec::new();
        let mut tint_users = Vec::new();
        for e in std::fs::read_dir(&src).unwrap() {
            let path = e.unwrap().path();
            if path.extension().and_then(|x| x.to_str()) != Some("rs") { continue; }
            let name = path.file_name().unwrap().to_string_lossy().to_string();
            let text = std::fs::read_to_string(&path).unwrap();
            let prod = text.split("#[cfg(test)]").next().unwrap();
            if name != "foe_body.rs" && prod.contains("prowler_mesh(") { mesh_calls.push(name.clone()); }
            if prod.contains("SANCTUARY_PREDATOR_COLOR") { tint_users.push(name); }
        }
        mesh_calls.sort(); assert_eq!(mesh_calls, ["combat_core.rs", "endgame_arena.rs"], "only foe spawns build the prowler");
        assert_eq!(tint_users, ["combat_core.rs"], "only the foe (and its pillar) take the yard foe tint");
        let c = crate::combat_core::SANCTUARY_PREDATOR_COLOR.to_srgba();
        let c = [c.red, c.green, c.blue];
        for (what, tree) in [("trunk", crate::vegetation::TRUNK_SRGB), ("canopy", crate::vegetation::CANOPY_SRGB)] {
            assert!(hue_gap(hue(c), hue(tree)) >= 40.0, "the foe tint is {}° from the {what} hue", hue_gap(hue(c), hue(tree)));
        }
        assert!(!(c[0] >= c[1] && c[1] >= c[2]), "not a warm R >= G >= B (brown or beige) tone: {c:?}");
        assert!(c[2] - c[1] > 0.2, "a saturated, vivid hue: {c:?}");
    }
}
