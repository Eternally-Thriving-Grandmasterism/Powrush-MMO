//! HOMELAND-PILOT-1 (co-direction plan card 3, Q12 c). The Human homeland, dressed into the Hour-1 yard: a Coalition muster
//! beacon (the landmark), a lamp-lit road east with a flag line, and a gate at the yard's edge, plus a short first chain of four
//! steps that uses what the game already has (Use at a spot, walking, the Heartwood Prowler fight, the J goals plate).
//! Shown only to a Human in the Sanctuary yard; the other four peoples keep today's yard until their own homeland cards.
//! The zone and hub names are PROPOSALS for Sherif's veto, each one constant. Colours are vivid cobalt, sunrise gold and white;
//! no brown, beige or mud. The dress is look-only and does not push the body (NoCollide; the road is walkable).
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use shared::{heartwood_lamp::dist_xz, hex_travel::PlaceId, local_settings::{LocalSettings, PeaceKey}};

use crate::{hex_travel::HexTravelState, human_presence::SoftPresence, living_practice_loop::SoftPlayerRealm, local_settings::LocalSettingsState};
use crate::player_lineage::{Lineage, PlayerLineage};
use crate::soft_play_bindings::peace_key_code;

/// PROPOSAL for Sherif's veto: the Human homeland's name.
pub const HOMELAND_NAME: &str = "Coalition Reach";
/// PROPOSAL for Sherif's veto: the shared hub every homeland's road leads to. Not shown to a player yet: no shipped line names it
/// until the hub exists (hp2 checks).
pub const HUB_NAME: &str = "Concord";
pub const SAVE_NAME: &str = "powrush_homeland.json";
/// Stamp this build writes as `"v"`. A newer stamp reads as a fresh chain and is never written over.
pub const HOMELAND_V: u16 = 1;

/// Sanctuary ground (x, z). The beacon stands east of the wells, clear of every glow node and yard tree; the road runs east
/// down the open lane to the gate near the yard's edge.
pub const BEACON_SPOT: [f32; 2] = [10.0, -3.4];
pub const GATE_SPOT: [f32; 2] = [23.0, 0.0];
pub const ROAD_START_X: f32 = 7.0;
pub const ROAD_HALF_WIDTH: f32 = 1.3;
/// How close (m, flat) counts as at the beacon or through the gate.
pub const SPOT_REACH: f32 = 2.6;
/// Gate pylons stand this far (m) north and south of the road's centre line; the opening between them stays walkable.
pub const PYLON_OFFSET: f32 = 2.1;
/// Solid footprints (m): the beacon base is the 1 m cylinder, a pylon is the 0.6 m square post (its corner reaches 0.42 m).
/// HUD-FIRST-RUN-POLISH-1: the disc covers the lower plinth step (radius 1.38 m, 0.34 m tall),
/// so a player can no longer clip into that step.
pub const BEACON_SOLID_R: f32 = 1.38;
/// Lower plinth step radius (m), the visible footprint the solid disc matches.
pub const BEACON_PLINTH_LOWER_R: f32 = 1.38;
pub const PYLON_SOLID_R: f32 = 0.45;
/// The meshes those footprints stand for: the pylon is a square post this wide, the beacon base a cylinder this radius.
pub const PYLON_SIDE: f32 = 0.6;
pub const BEACON_BASE_R: f32 = 1.0;
/// Beacon mast height and the banner's low and raised heights (centre of the banner, m).
pub const MAST_HEIGHT: f32 = 7.5;
pub const BANNER_LOW: f32 = 1.6;
pub const BANNER_HIGH: f32 = 6.2;
/// Seconds the banner takes to climb once raised.
pub const BANNER_RISE_SECS: f32 = 2.5;
/// Flag-line poles along the road, alternating sides.
pub const FLAG_POLES: usize = 6;
/// Toast lines last this long (s).
pub const LINE_SECS: f64 = 4.0;

// ---- colours (sRGB): cobalt, sunrise gold, white, a cool dawn stone for the road ----
pub const COBALT: [f32; 3] = [0.10, 0.32, 0.86];
pub const GOLD: [f32; 3] = [1.0, 0.78, 0.16];
pub const WHITE: [f32; 3] = [0.94, 0.96, 1.0];
pub const DAWN_STONE: [f32; 3] = [0.66, 0.74, 0.90];
pub const LIFT_CYAN: [f32; 3] = [0.30, 0.90, 1.0];
/// SANCTUARY-ART-PASS-2: regal indigo-obsidian slate & royal purple for the Coalition Reach beacon monument.
pub const OBSIDIAN_SLATE: [f32; 3] = [0.12, 0.15, 0.40];
pub const ROYAL_PURPLE: [f32; 3] = [0.46, 0.14, 0.80];
/// Every colour this dress paints, for the vivid check.
pub const PALETTE: [[f32; 3]; 7] = [COBALT, GOLD, WHITE, DAWN_STONE, LIFT_CYAN, OBSIDIAN_SLATE, ROYAL_PURPLE];

/// The four steps of the first chain, then done.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum ReachStep { #[default] Muster, Road, Prowler, Report, Done }

impl ReachStep {
    /// The goal for the J plate: (title, how, gives). None once the chain is done.
    pub fn goal(self, book_held: bool) -> Option<(&'static str, &'static str, &'static str)> {
        Some(match self {
            ReachStep::Muster => ("Answer the muster beacon", "Walk to the blue and gold beacon east of the wells and press E.",
                "The Coalition banner climbs the beacon and the road east lights up."),
            ReachStep::Road => ("Walk the Coalition road to the gate", "Follow the lit road east between the flags to the gate.",
                "The gate shows you the way out of the Reach."),
            ReachStep::Prowler if book_held => ("Defeat the Heartwood Prowler", "Press Esc, open Places, choose Heartwood, then strike with left click.",
                "A chance at a named find you can carry and equip. Your landed hits also train your combat skill."),
            ReachStep::Prowler => ("Finish the first hours to open the way out", "Follow the card in the corner until the book is yours; then Places opens.",
                "The Places door, and the Heartwood Prowler beyond it."),
            ReachStep::Report => ("Report at the muster beacon", "Walk back to the beacon and press E.",
                "Coalition Reach stands with you, and the road beyond the gate is yours."),
            ReachStep::Done => return None,
        })
    }
    pub fn banner_raised(self) -> bool { self >= ReachStep::Road }
}

/// The finished line on the J plate.
pub const DONE_LINE: &str = "Coalition Reach: the muster answered";
pub const LINE_RAISED: &str = "The Coalition banner climbs the beacon. The road east is lit.";
pub const LINE_GATE: &str = "The gate of Coalition Reach. The Places lie beyond: press Esc and choose Places.";
/// The gate line before the book is held: Places is still closed (places_eligible needs the book), so it never sends a player to a shut door.
pub const LINE_GATE_EARLY: &str = "The gate of Coalition Reach. The way out opens when the first hours are done.";
pub const LINE_PROWLER_DONE: &str = "The Heartwood Prowler is down. Report at the muster beacon.";
pub const LINE_REPORTED: &str = "Coalition Reach stands with you. The road beyond the gate is yours.";
pub const LINE_BEACON_LATER: &str = "The muster beacon. Your banner flies here.";

pub fn decode_step(raw: Option<&str>) -> ReachStep {
    let Some(raw) = raw else { return ReachStep::default() };
    let Ok(v) = serde_json::from_str::<serde_json::Value>(raw) else { return ReachStep::default() };
    if v.get("v").and_then(|x| x.as_u64()).is_some_and(|n| n > u64::from(HOMELAND_V)) { return ReachStep::default(); }
    v.get("step").and_then(|s| serde_json::from_value(s.clone()).ok()).unwrap_or_default()
}
pub fn encode_step(step: ReachStep) -> String { serde_json::json!({ "v": HOMELAND_V, "step": step }).to_string() }
fn stamp_is_newer(raw: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(raw).ok().and_then(|j| j.get("v")?.as_u64()).is_some_and(|v| v > u64::from(HOMELAND_V))
}
pub fn load_step() -> ReachStep { decode_step(shared::user_persist::read_named(SAVE_NAME).ok().as_deref()) }
pub fn save_step(step: ReachStep) {
    if shared::user_persist::read_named(SAVE_NAME).is_ok_and(|raw| stamp_is_newer(&raw)) { return; }
    let _ = shared::user_persist::write_named(SAVE_NAME, encode_step(step));
}

/// The chain's live state. `step` is saved; the rest is session only.
#[derive(Resource, Debug, Default)]
pub struct HomelandChain { pub step: ReachStep, pub raised_at: Option<f64>, pub shown: bool }

/// The solid discs (x/z centre, radius) the body is pushed out of: the beacon base and the two gate pylons. The road, the lift pad,
/// the flag poles and everything overhead stay walkable.
pub fn solid_discs() -> [(Vec2, f32); 3] {
    let [bx, bz] = BEACON_SPOT;
    let [gx, gz] = GATE_SPOT;
    [(Vec2::new(bx, bz), BEACON_SOLID_R), (Vec2::new(gx, gz - PYLON_OFFSET), PYLON_SOLID_R), (Vec2::new(gx, gz + PYLON_OFFSET), PYLON_SOLID_R)]
}

/// The discs the walk is pushed out of right now: filled only while the dress is shown (the same rule as its visibility), so no
/// one bumps into a beacon they cannot see.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct HomelandSolids(pub Vec<(Vec2, f32)>);

/// Where the waypoint pillar points for this step: the beacon to answer or report at, the gate for the road. None while the dress
/// is hidden, at the Prowler step (the fight is in Heartwood) and when the chain is done.
pub fn chain_target(step: ReachStep, shown: bool) -> Option<Vec3> {
    let spot = match step { ReachStep::Muster | ReachStep::Report => BEACON_SPOT, ReachStep::Road => GATE_SPOT, ReachStep::Prowler | ReachStep::Done => return None };
    shown.then(|| Vec3::new(spot[0], 0.0, spot[1]))
}

/// The homeland applies to this person here: a Human, in the Sanctuary yard (realm None or 0), through the yard door.
pub fn homeland_live(lineage: Lineage, place: PlaceId, realm: Option<u8>, in_yard: bool) -> bool {
    lineage == Lineage::Human && place == PlaceId::Sanctuary && matches!(realm, None | Some(0)) && in_yard
}

/// One Use press near a spot. Returns the line to show, if any. Pure.
pub fn press_at(step: ReachStep, at_beacon: bool) -> (ReachStep, Option<&'static str>) {
    if !at_beacon { return (step, None); }
    match step {
        ReachStep::Muster => (ReachStep::Road, Some(LINE_RAISED)),
        ReachStep::Report => (ReachStep::Done, Some(LINE_REPORTED)),
        _ => (step, Some(LINE_BEACON_LATER)),
    }
}

/// Walking and fighting move the chain: reaching the gate on the Road step, and any Heartwood Prowler clear on the Prowler step.
/// The gate line names Places only once the book is held, since Places opens only then.
pub fn advance(step: ReachStep, at_gate: bool, prowler_clears: u8, book_held: bool) -> (ReachStep, Option<&'static str>) {
    match step {
        ReachStep::Road if at_gate => (ReachStep::Prowler, Some(if book_held { LINE_GATE } else { LINE_GATE_EARLY })),
        ReachStep::Prowler if prowler_clears > 0 => (ReachStep::Report, Some(LINE_PROWLER_DONE)),
        _ => (step, None),
    }
}

/// Banner height for a chain step and the seconds since it was raised (None: raised before this session, or not raised).
pub fn banner_height(step: ReachStep, since_raise: Option<f32>) -> f32 {
    if !step.banner_raised() { return BANNER_LOW; }
    match since_raise {
        Some(t) => { let k = (t / BANNER_RISE_SECS).clamp(0.0, 1.0); let k = k * k * (3.0 - 2.0 * k); BANNER_LOW + (BANNER_HIGH - BANNER_LOW) * k }
        None => BANNER_HIGH,
    }
}

#[derive(Component)]
pub struct HomelandDress;
#[derive(Component)]
pub struct HomelandBanner;
#[derive(Component)]
pub struct HomelandBannerTrim;
#[derive(Component)]
pub struct HomelandLamp;

/// Flat-shaded triangle-soup builder for sculpted Coalition Reach beacon monument parts.
struct BeaconSoup {
    pos: Vec<[f32; 3]>,
    norm: Vec<[f32; 3]>,
    uv: Vec<[f32; 2]>,
}

impl BeaconSoup {
    fn new() -> Self {
        Self { pos: Vec::new(), norm: Vec::new(), uv: Vec::new() }
    }

    fn tri(&mut self, a: Vec3, b: Vec3, c: Vec3) {
        let n = (b - a).cross(c - a).normalize_or_zero();
        for p in [a, b, c] {
            self.pos.push(p.to_array());
            self.norm.push(n.to_array());
            self.uv.push([0.5, 0.5]);
        }
    }

    fn quad(&mut self, a: Vec3, b: Vec3, c: Vec3, d: Vec3) {
        self.tri(a, b, c);
        self.tri(a, c, d);
    }

    /// HUD-FIRST-RUN-POLISH-1: a box turned 45 degrees about X (the banner's normal),
    /// so the square crest on the banner face reads as a true diamond.
    fn diamond_at(&mut self, c: Vec3, h: Vec3) {
        let k = std::f32::consts::FRAC_1_SQRT_2;
        let p = |sx: f32, sy: f32, sz: f32| {
            let (y0, z0) = (sy * h.y, sz * h.z);
            c + Vec3::new(sx * h.x, (y0 - z0) * k, (y0 + z0) * k)
        };
        let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
        self.quad(
            p(1.0, -1.0, -1.0),
            p(1.0, 1.0, -1.0),
            p(1.0, 1.0, 1.0),
            p(1.0, -1.0, 1.0),
        );
        self.quad(
            p(-1.0, -1.0, 1.0),
            p(-1.0, 1.0, 1.0),
            p(-1.0, 1.0, -1.0),
            p(-1.0, -1.0, -1.0),
        );
        for i in 0..4 {
            let (ay, az) = corners[i];
            let (by, bz) = corners[(i + 1) % 4];
            self.quad(
                p(-1.0, ay, az),
                p(1.0, ay, az),
                p(1.0, by, bz),
                p(-1.0, by, bz),
            );
        }
    }

    /// Outward-facing tapered octagonal (or N-sided) frustum prism from y0..y1 with radii r0..r1.
    fn frustum(&mut self, y0: f32, y1: f32, r0: f32, r1: f32, sides: u32) {
        let tau = std::f32::consts::TAU;
        let top_c = Vec3::new(0.0, y1, 0.0);
        let bot_c = Vec3::new(0.0, y0, 0.0);
        for i in 0..sides {
            let a0 = i as f32 * tau / sides as f32 + tau / (sides as f32 * 2.0);
            let a1 = (i + 1) as f32 * tau / sides as f32 + tau / (sides as f32 * 2.0);
            let b0 = Vec3::new(a0.cos() * r0, y0, a0.sin() * r0);
            let b1 = Vec3::new(a1.cos() * r0, y0, a1.sin() * r0);
            let t0 = Vec3::new(a0.cos() * r1, y1, a0.sin() * r1);
            let t1 = Vec3::new(a1.cos() * r1, y1, a1.sin() * r1);
            self.quad(b0, t0, t1, b1);
            self.tri(top_c, t1, t0);
            self.tri(bot_c, b0, b1);
        }
    }

    /// Axis-aligned box centered at c with half-extents h.
    fn box_at(&mut self, c: Vec3, h: Vec3) {
        let x0 = c.x - h.x; let x1 = c.x + h.x;
        let y0 = c.y - h.y; let y1 = c.y + h.y;
        let z0 = c.z - h.z; let z1 = c.z + h.z;
        let p = |x, y, z| Vec3::new(x, y, z);
        self.quad(p(x0, y0, z1), p(x1, y0, z1), p(x1, y1, z1), p(x0, y1, z1)); // +Z
        self.quad(p(x1, y0, z0), p(x0, y0, z0), p(x0, y1, z0), p(x1, y1, z0)); // -Z
        self.quad(p(x1, y0, z1), p(x1, y0, z0), p(x1, y1, z0), p(x1, y1, z1)); // +X
        self.quad(p(x0, y0, z0), p(x0, y0, z1), p(x0, y1, z1), p(x0, y1, z0)); // -X
        self.quad(p(x0, y1, z1), p(x1, y1, z1), p(x1, y1, z0), p(x0, y1, z0)); // +Y
        self.quad(p(x0, y0, z0), p(x1, y0, z0), p(x1, y0, z1), p(x0, y0, z1)); // -Y
    }

    fn into_mesh(self) -> Mesh {
        let mut mesh = Mesh::new(bevy::mesh::PrimitiveTopology::TriangleList, bevy::asset::RenderAssetUsages::default());
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.pos);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, self.norm);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, self.uv);
        mesh
    }
}

fn beacon_buttresses_mesh() -> Mesh {
    let mut s = BeaconSoup::new();
    let tau = std::f32::consts::TAU;
    for k in 0..4u32 {
        let a = k as f32 * tau / 4.0 + std::f32::consts::FRAC_PI_4;
        let dir = Vec3::new(a.cos(), 0.0, a.sin());
        let side = Vec3::new(-dir.z, 0.0, dir.x) * 0.09;
        let b_in = dir * 0.20 + Vec3::Y * 0.30;
        let b_out = dir * 1.04 + Vec3::Y * 0.30;
        let m_out = dir * 0.56 + Vec3::Y * 1.48;
        let top = dir * 0.20 + Vec3::Y * 2.75;
        let t_out = dir * 0.30 + Vec3::Y * 2.55;
        for sign in [-1.0_f32, 1.0] {
            let off = side * sign;
            let (p0, p1, p2, p3, p4) = (b_in + off, b_out + off, m_out + off, t_out + off, top + off);
            if sign > 0.0 {
                s.quad(p0, p1, p2, p4);
                s.tri(p2, p3, p4);
            } else {
                s.quad(p4, p2, p1, p0);
                s.tri(p4, p3, p2);
            }
        }
        // Outer sloped spine faces
        s.quad(b_out - side, b_out + side, m_out + side, m_out - side);
        s.quad(m_out - side, m_out + side, t_out + side, t_out - side);
        s.quad(t_out - side, t_out + side, top + side, top - side);
    }
    s.into_mesh()
}

fn beacon_mid_collars_mesh() -> Mesh {
    let mut s = BeaconSoup::new();
    s.frustum(2.68, 2.90, 0.34, 0.26, 8);
    s.frustum(5.05, 5.26, 0.28, 0.24, 8);
    s.frustum(6.78, 6.96, 0.30, 0.42, 8);
    s.into_mesh()
}

fn beacon_lantern_crown_mesh() -> Mesh {
    let mut s = BeaconSoup::new();
    // Base gallery floor & upper cornice ring
    s.frustum(-0.56, -0.40, 0.38, 0.62, 8);
    s.frustum(0.36, 0.52, 0.62, 0.42, 8);
    // 4 sculpted corner ribs framing the glowing beacon crystal
    let tau = std::f32::consts::TAU;
    for k in 0..4u32 {
        let a = k as f32 * tau / 4.0 + std::f32::consts::FRAC_PI_4;
        let p = Vec3::new(a.cos() * 0.48, -0.02, a.sin() * 0.48);
        s.box_at(p, Vec3::new(0.06, 0.42, 0.06));
    }
    s.into_mesh()
}

fn beacon_lantern_core_mesh() -> Mesh {
    let mut s = BeaconSoup::new();
    // Faceted octahedral Coalition beacon crystal inside the gilded lantern gallery
    s.frustum(-0.34, 0.0, 0.06, 0.34, 8);
    s.frustum(0.0, 0.34, 0.34, 0.06, 8);
    s.into_mesh()
}

fn beacon_finial_ring_mesh() -> Mesh {
    let mut s = BeaconSoup::new();
    // Vertical gilded solar halo ring above the lantern spire (12 faceted segments)
    let segs = 12u32;
    let r_in = 0.28_f32;
    let r_out = 0.39_f32;
    let half_t = 0.045_f32;
    let tau = std::f32::consts::TAU;
    for i in 0..segs {
        let a0 = i as f32 * tau / segs as f32;
        let a1 = (i + 1) as f32 * tau / segs as f32;
        let p = |r: f32, a: f32, x: f32| Vec3::new(x, r * a.sin(), r * a.cos());
        let (i0f, i1f, o0f, o1f) = (p(r_in, a0, half_t), p(r_in, a1, half_t), p(r_out, a0, half_t), p(r_out, a1, half_t));
        let (i0b, i1b, o0b, o1b) = (p(r_in, a0, -half_t), p(r_in, a1, -half_t), p(r_out, a0, -half_t), p(r_out, a1, -half_t));
        s.quad(i0f, o0f, o1f, i1f);
        s.quad(i1b, o1b, o0b, i0b);
        s.quad(o0f, o0b, o1b, o1f);
        s.quad(i0b, i0f, i1f, i1b);
    }
    s.into_mesh()
}

fn swallowtail_banner_mesh(half_w: f32, height: f32, thickness: f32) -> Mesh {
    let mut s = BeaconSoup::new();
    let hx = thickness * 0.5;
    let y_top = height * 0.5;
    let y_mid = -height * 0.22;
    let y_bot = -height * 0.5;
    // Left and right swallowtail tongues with a central V-notch
    for sign in [-1.0_f32, 1.0] {
        let x = hx * sign;
        let tl = Vec3::new(x, y_top, -half_w);
        let tr = Vec3::new(x, y_top, half_w);
        let ml = Vec3::new(x, y_mid, -half_w);
        let mr = Vec3::new(x, y_mid, half_w);
        let mc = Vec3::new(x, y_mid + 0.08, 0.0);
        let bl = Vec3::new(x, y_bot, -half_w * 0.85);
        let br = Vec3::new(x, y_bot, half_w * 0.85);
        if sign > 0.0 {
            s.quad(tl, tr, mr, ml);
            s.tri(ml, mc, bl);
            s.tri(mc, mr, br);
        } else {
            s.quad(ml, mr, tr, tl);
            s.tri(bl, mc, ml);
            s.tri(br, mr, mc);
        }
    }
    s.into_mesh()
}

fn banner_trim_mesh(half_w: f32, height: f32) -> Mesh {
    let mut s = BeaconSoup::new();
    let y_top = height * 0.5;
    // Burnished-gold top bar, side trim rails, and central Coalition diamond crest
    s.box_at(Vec3::new(0.0, y_top - 0.04, 0.0), Vec3::new(0.045, 0.055, half_w + 0.08));
    s.box_at(Vec3::new(0.0, 0.14, -half_w + 0.03), Vec3::new(0.040, height * 0.36, 0.035));
    s.box_at(Vec3::new(0.0, 0.14, half_w - 0.03), Vec3::new(0.040, height * 0.36, 0.035));
    s.diamond_at(Vec3::new(0.0, 0.22, 0.0), Vec3::new(0.045, 0.17, 0.17));
    s.into_mesh()
}

fn srgb(c: [f32; 3]) -> Color { Color::srgb(c[0], c[1], c[2]) }

/// Every piece of the dress: (name, mesh, colour, emissive, transform). One list, so a test can read it whole.
pub fn dress_parts() -> Vec<(&'static str, Mesh, [f32; 3], bool, Transform)> {
    let [bx, bz] = BEACON_SPOT;
    let [gx, gz] = GATE_SPOT;
    let mut v: Vec<(&'static str, Mesh, [f32; 3], bool, Transform)> = vec![
        ("HomelandBeaconBase", Cylinder::new(BEACON_BASE_R, 0.5).mesh().resolution(8).build(), OBSIDIAN_SLATE, false, Transform::from_xyz(bx, 0.25, bz)),
        ("HomelandBeaconPlinthLower", { let mut s = BeaconSoup::new(); s.frustum(0.0, 0.34, BEACON_PLINTH_LOWER_R, 1.16, 8); s.into_mesh() }, OBSIDIAN_SLATE, false, Transform::from_xyz(bx, 0.0, bz)),
        ("HomelandBeaconPlinthUpper", { let mut s = BeaconSoup::new(); s.frustum(0.50, 1.26, 0.92, 0.68, 8); s.into_mesh() }, OBSIDIAN_SLATE, false, Transform::from_xyz(bx, 0.0, bz)),
        ("HomelandBeaconPlinthCollar", { let mut s = BeaconSoup::new(); s.frustum(1.26, 1.48, 0.78, 0.56, 8); s.into_mesh() }, GOLD, false, Transform::from_xyz(bx, 0.0, bz)),
        ("HomelandBeaconButtresses", beacon_buttresses_mesh(), OBSIDIAN_SLATE, false, Transform::from_xyz(bx, 0.0, bz)),
        ("HomelandBeaconRim", Torus::new(0.9, 1.08).mesh().build(), GOLD, false, Transform::from_xyz(bx, 0.52, bz)),
        ("HomelandBeaconMast", Cylinder::new(0.16, MAST_HEIGHT).mesh().build(), OBSIDIAN_SLATE, false, Transform::from_xyz(bx, MAST_HEIGHT * 0.5, bz)),
        ("HomelandBeaconMidCollars", beacon_mid_collars_mesh(), GOLD, false, Transform::from_xyz(bx, 0.0, bz)),
        ("HomelandBeaconLanternCrown", beacon_lantern_crown_mesh(), GOLD, false, Transform::from_xyz(bx, MAST_HEIGHT - 0.05, bz)),
        ("HomelandBeaconLanternCore", beacon_lantern_core_mesh(), GOLD, true, Transform::from_xyz(bx, MAST_HEIGHT - 0.05, bz)),
        ("HomelandBeaconCap", Cone { radius: 0.42, height: 0.75 }.mesh().build(), GOLD, true, Transform::from_xyz(bx, MAST_HEIGHT + 0.80, bz)),
        ("HomelandBeaconFinialRing", beacon_finial_ring_mesh(), GOLD, true, Transform::from_xyz(bx, MAST_HEIGHT + 1.42, bz)),
        ("HomelandBeaconYard", Cuboid::new(0.09, 0.09, 1.7).mesh().build(), GOLD, false, Transform::from_xyz(bx, MAST_HEIGHT - 0.70, bz + 0.85)),
        ("HomelandBeaconPennant", swallowtail_banner_mesh(0.62, 1.35, 0.05), ROYAL_PURPLE, false, Transform::from_xyz(bx, MAST_HEIGHT - 1.42, bz + 0.92)),
        ("HomelandBeaconPennantTrim", banner_trim_mesh(0.62, 1.35), GOLD, false, Transform::from_xyz(bx, MAST_HEIGHT - 1.42, bz + 0.92)),
        ("HomelandBanner", swallowtail_banner_mesh(0.65, 2.1, 0.06), ROYAL_PURPLE, false, Transform::from_xyz(bx, BANNER_LOW, bz + 0.88)),
        ("HomelandBannerTrim", banner_trim_mesh(0.65, 2.1), GOLD, false, Transform::from_xyz(bx, BANNER_LOW, bz + 0.88)),
        ("HomelandRoad", Cuboid::new(gx - ROAD_START_X, 0.06, ROAD_HALF_WIDTH * 2.0).mesh().build(), DAWN_STONE, false,
            Transform::from_xyz((gx + ROAD_START_X) * 0.5, 0.03, gz)),
        ("HomelandRoadEdgeN", Cuboid::new(gx - ROAD_START_X, 0.08, 0.14).mesh().build(), COBALT, false,
            Transform::from_xyz((gx + ROAD_START_X) * 0.5, 0.05, gz - ROAD_HALF_WIDTH)),
        ("HomelandRoadEdgeS", Cuboid::new(gx - ROAD_START_X, 0.08, 0.14).mesh().build(), COBALT, false,
            Transform::from_xyz((gx + ROAD_START_X) * 0.5, 0.05, gz + ROAD_HALF_WIDTH)),
        ("HomelandGatePylonN", Cuboid::new(PYLON_SIDE, 4.2, PYLON_SIDE).mesh().build(), COBALT, false, Transform::from_xyz(gx, 2.1, gz - PYLON_OFFSET)),
        ("HomelandGatePylonS", Cuboid::new(PYLON_SIDE, 4.2, PYLON_SIDE).mesh().build(), COBALT, false, Transform::from_xyz(gx, 2.1, gz + PYLON_OFFSET)),
        ("HomelandGateCapN", Cuboid::new(0.8, 0.3, 0.8).mesh().build(), GOLD, true, Transform::from_xyz(gx, 4.35, gz - PYLON_OFFSET)),
        ("HomelandGateCapS", Cuboid::new(0.8, 0.3, 0.8).mesh().build(), GOLD, true, Transform::from_xyz(gx, 4.35, gz + PYLON_OFFSET)),
        ("HomelandGateLintel", Cuboid::new(0.5, 0.45, 4.8).mesh().build(), WHITE, false, Transform::from_xyz(gx, 4.2, gz)),
        ("HomelandGateBand", Cuboid::new(0.54, 0.14, 4.84).mesh().build(), GOLD, false, Transform::from_xyz(gx, 4.0, gz)),
        ("HomelandLiftPad", Torus::new(1.1, 1.35).mesh().build(), LIFT_CYAN, true, Transform::from_xyz(gx + 1.6, 0.08, gz)),
    ];
    let span = gx - ROAD_START_X - 2.0;
    for i in 0..FLAG_POLES {
        let x = ROAD_START_X + 1.5 + span * (i as f32) / ((FLAG_POLES - 1) as f32);
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let z = gz + side * (ROAD_HALF_WIDTH + 0.6);
        let colour = if i % 2 == 0 { COBALT } else { GOLD };
        v.push(("HomelandFlagPole", Cylinder::new(0.05, 2.6).mesh().build(), GOLD, false, Transform::from_xyz(x, 1.3, z)));
        v.push(("HomelandFlag", Cuboid::new(0.7, 0.45, 0.03).mesh().build(), colour, false, Transform::from_xyz(x + 0.37, 2.3, z)));
        v.push(("HomelandLamp", Sphere::new(0.13).mesh().build(), GOLD, true, Transform::from_xyz(x, 2.72, z)));
    }
    v
}

fn spawn_dress(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let root = commands.spawn((Name::new("HomelandDress"), HomelandDress, Transform::default(), Visibility::Hidden)).id();
    for (name, mesh, colour, glow, tf) in dress_parts() {
        let base = srgb(colour);
        let material = materials.add(StandardMaterial {
            base_color: base,
            emissive: if glow { base.to_linear() * 0.6 } else { LinearRgba::BLACK },
            perceptual_roughness: if colour == GOLD { 0.35 } else { 0.6 },
            metallic: if colour == GOLD { 0.6 } else { 0.0 },
            ..default()
        });
        let mut e = commands.spawn((Name::new(name), Mesh3d(meshes.add(mesh)), MeshMaterial3d(material), tf, Visibility::Inherited, ChildOf(root)));
        match name { "HomelandBanner" => { e.insert(HomelandBanner); } "HomelandBannerTrim" => { e.insert(HomelandBannerTrim); } "HomelandLamp" => { e.insert(HomelandLamp); } _ => {} }
    }
}

fn load_chain(mut chain: ResMut<HomelandChain>) { chain.step = load_step(); }

#[allow(clippy::type_complexity)]
fn homeland_live_now(lineage: &Option<Res<PlayerLineage>>, travel: &Option<Res<HexTravelState>>, realm: &Option<Res<SoftPlayerRealm>>, door: &Option<Res<crate::title_screen::LaunchDoor>>) -> bool {
    homeland_live(lineage.as_ref().map(|l| l.current).unwrap_or(Lineage::Human), travel.as_ref().map(|t| t.current).unwrap_or(PlaceId::Sanctuary),
        realm.as_ref().and_then(|r| r.current), door.as_ref().is_none_or(|d| **d == crate::title_screen::LaunchDoor::InYard))
}

/// The six toast lines, word for word. The clean-yard HUD lets exactly these through the Pulse (the satchel pickup flash is hidden in the
/// yard), as it does for the sapling and vein lines. No prefix, no pattern.
pub fn pulse_line_is_homeland(line: &str) -> bool {
    line == LINE_RAISED || line == LINE_GATE || line == LINE_GATE_EARLY || line == LINE_PROWLER_DONE || line == LINE_REPORTED || line == LINE_BEACON_LATER
}

fn show_line(epi: &mut Option<ResMut<crate::first_harvest_epiphany::FirstHarvestEpiphany>>, now: f64, line: &str) {
    if let Some(epi) = epi.as_mut() { epi.pulse_until = now + LINE_SECS; epi.pulse_line = line.to_string(); }
}

fn use_key(cfg: Option<&LocalSettingsState>) -> PeaceKey { cfg.map(|s| s.inner.key_use).unwrap_or_else(|| LocalSettings::default().key_use) }

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn homeland_tick(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    input: Option<Res<crate::input::PlayerInput>>,
    settings: Option<Res<LocalSettingsState>>,
    presence: Res<SoftPresence>,
    (lineage, travel, realm, door): (Option<Res<PlayerLineage>>, Option<Res<HexTravelState>>, Option<Res<SoftPlayerRealm>>, Option<Res<crate::title_screen::LaunchDoor>>),
    (label, licences, places, edit): (Option<Res<crate::title_screen::HouseLabel>>, Option<Res<crate::licences_screen::LicencesScreen>>, Option<Res<crate::hex_travel::PlacesPlate>>, Option<Res<crate::hud_edit_mode::HudEditMode>>),
    (diff, hour): (Option<Res<crate::difficulty::AreaDifficulty>>, Option<Res<crate::hour_sacred::HourSacred>>),
    mut chain: ResMut<HomelandChain>,
    mut epi: Option<ResMut<crate::first_harvest_epiphany::FirstHarvestEpiphany>>,
) {
    let live = homeland_live_now(&lineage, &travel, &realm, &door);
    chain.shown = live;
    let now = time.elapsed_secs_f64();
    let clears = diff.as_ref().map(|d| d.clears[crate::difficulty::slot(PlaceId::Heartwood)]).unwrap_or(0);
    // The Prowler step can finish anywhere (the fight is in Heartwood); everything else needs the yard.
    let (x, z) = (presence.position.x, presence.position.z);
    let at_gate = live && dist_xz(x, z, GATE_SPOT[0], GATE_SPOT[1]) <= SPOT_REACH;
    // The book is held as the goals plate reads it (abundance_journey_echo): hour two and hour three both complete.
    let book_held = hour.as_deref().is_some_and(|h| h.complete && h.hour_three_complete);
    let (next, line) = advance(chain.step, at_gate, clears, book_held);
    if next != chain.step { chain.step = next; save_step(next); if let Some(l) = line { show_line(&mut epi, now, l); } }
    if !live { return; }
    let free = !label.is_some_and(|l| l.settings_open) && !licences.is_some_and(|l| l.open) && !places.is_some_and(|p| p.open) && !edit.is_some_and(|e| e.active);
    let pressed = keys.just_pressed(peace_key_code(use_key(settings.as_deref()))) || input.as_ref().is_some_and(|i| i.interact);
    if !(free && pressed) { return; }
    let at_beacon = dist_xz(x, z, BEACON_SPOT[0], BEACON_SPOT[1]) <= SPOT_REACH;
    let (next, line) = press_at(chain.step, at_beacon);
    if next != chain.step {
        if next == ReachStep::Road { chain.raised_at = Some(now); }
        chain.step = next; save_step(next);
    }
    if let Some(l) = line { show_line(&mut epi, now, l); }
}

type BannerPartFilter = Or<(With<HomelandBanner>, With<HomelandBannerTrim>)>;

fn homeland_look(
    time: Res<Time>,
    chain: Res<HomelandChain>,
    mut root: Query<&mut Visibility, With<HomelandDress>>,
    mut banner: Query<&mut Transform, BannerPartFilter>,
    lamps: Query<&MeshMaterial3d<StandardMaterial>, With<HomelandLamp>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut solids: ResMut<HomelandSolids>,
) {
    let discs: Vec<(Vec2, f32)> = if chain.shown { solid_discs().to_vec() } else { Vec::new() };
    if solids.0 != discs { solids.0 = discs; }
    let want = if chain.shown { Visibility::Visible } else { Visibility::Hidden };
    for mut v in &mut root { if *v != want { *v = want; } }
    if !chain.shown { return; }
    let since = chain.raised_at.map(|t| (time.elapsed_secs_f64() - t) as f32);
    let h = banner_height(chain.step, since);
    for mut tf in &mut banner { if (tf.translation.y - h).abs() > 1e-4 { tf.translation.y = h; } }
    let glow = if chain.step.banner_raised() { 2.2 } else { 0.35 };
    for m in &lamps {
        let Some(want) = materials.get(&m.0).filter(|mat| mat.emissive != mat.base_color.to_linear() * glow).map(|mat| mat.base_color.to_linear() * glow) else { continue };
        if let Some(mut mat) = materials.get_mut(&m.0) { mat.emissive = want; }
    }
}

pub struct HomelandPlugin;
impl Plugin for HomelandPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HomelandChain>().init_resource::<HomelandSolids>().add_systems(Startup, (load_chain, spawn_dress))
            .add_systems(Update, (homeland_tick.after(crate::input::InputMapSet).before(crate::feel_move::raise_buffered_use), homeland_look).chain());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ReachStep::*;

    struct UserDirOverride(Option<String>, std::path::PathBuf);
    impl UserDirOverride { fn set(dir: &std::path::Path) -> Self { let prev = std::env::var(shared::user_persist::USER_DIR_OVERRIDE_ENV).ok(); std::env::set_var(shared::user_persist::USER_DIR_OVERRIDE_ENV, dir); Self(prev, dir.to_path_buf()) } }
    impl Drop for UserDirOverride { fn drop(&mut self) { match self.0.take() { Some(v) => std::env::set_var(shared::user_persist::USER_DIR_OVERRIDE_ENV, v), None => std::env::remove_var(shared::user_persist::USER_DIR_OVERRIDE_ENV) } let _ = std::fs::remove_dir_all(&self.1); } }

    /// HP1 — the chain walks muster, road, Prowler, report in order; nothing skips a step and nothing goes back.
    #[test]
    fn hp1_the_chain_walks_its_four_steps_in_order_and_never_skips() {
        assert_eq!(advance(Muster, true, 5, true), (Muster, None), "the gate and a Prowler clear do nothing before the beacon is answered");
        assert_eq!(press_at(Muster, false), (Muster, None), "a press away from the beacon does nothing");
        let (s, l) = press_at(Muster, true);
        assert_eq!((s, l), (Road, Some(LINE_RAISED)));
        assert_eq!(press_at(Road, true), (Road, Some(LINE_BEACON_LATER)), "the beacon cannot skip the road");
        assert_eq!(advance(Road, false, 3, true), (Road, None), "a clear does not walk the road for you");
        assert_eq!(advance(Road, true, 0, true), (Prowler, Some(LINE_GATE)));
        assert_eq!(advance(Road, true, 0, false), (Prowler, Some(LINE_GATE_EARLY)), "the gate walks the road either way; only the line differs");
        assert_eq!(press_at(Prowler, true), (Prowler, Some(LINE_BEACON_LATER)));
        assert_eq!(advance(Prowler, true, 0, true), (Prowler, None));
        assert_eq!(advance(Prowler, false, 1, false), (Report, Some(LINE_PROWLER_DONE)), "an earlier clear on this save counts");
        assert_eq!(advance(Report, true, 9, true), (Report, None));
        assert_eq!(press_at(Report, true), (Done, Some(LINE_REPORTED)));
        assert_eq!(press_at(Done, true), (Done, Some(LINE_BEACON_LATER)));
        assert_eq!(advance(Done, true, 9, true), (Done, None));
        for s in [Muster, Road, Prowler, Report, Done] {
            for at in [false, true] { for c in [0u8, 1] { for book in [false, true] {
                assert!(advance(s, at, c, book).0 >= s && press_at(s, at).0 >= s, "{s:?} never goes back");
            } } }
        }
    }

    /// HP2 — every step has a goal in plain words: no numbers, no counter, no tracker word; done has none.
    #[test]
    fn hp2_every_step_has_a_plain_goal_with_no_counter_or_tracker_word() {
        for s in [Muster, Road, Prowler, Report] {
            for book in [false, true] {
                let (t, h, g) = s.goal(book).expect("a goal");
                for line in [t, h, g] {
                    assert!(!line.is_empty() && !line.chars().any(|c| c.is_ascii_digit()), "{s:?}: {line}");
                    for banned in ["cooldown", "unlock", "quest", "tracker", "%", "/", "xp"] { assert!(!line.to_lowercase().contains(banned), "{s:?}: {line} has {banned}"); }
                }
            }
        }
        assert_eq!(Done.goal(true), None);
        assert!(Prowler.goal(false).unwrap().0.contains("first hours"), "before the book the step says how to open the way");
        assert_eq!(Prowler.goal(true).unwrap().0, "Defeat the Heartwood Prowler");
        assert!(!Muster.banner_raised() && Road.banner_raised() && Done.banner_raised());
        assert_eq!((HOMELAND_NAME, HUB_NAME), ("Coalition Reach", "Concord"));
        // The hub is not built, so no shipped line names it.
        let mut shown: Vec<&str> = vec![LINE_RAISED, LINE_GATE, LINE_GATE_EARLY, LINE_PROWLER_DONE, LINE_REPORTED, LINE_BEACON_LATER, DONE_LINE];
        for s in [Muster, Road, Prowler, Report] { for b in [false, true] { let (t, h, g) = s.goal(b).unwrap(); shown.extend([t, h, g]); } }
        for l in shown { assert!(!l.contains(HUB_NAME), "{l} names a place that does not exist yet"); }
    }

    /// HP3 — one homeland per people: only a Human, in the Sanctuary yard, through the yard door, sees Coalition Reach.
    #[test]
    fn hp3_only_a_human_in_the_sanctuary_yard_sees_the_homeland() {
        assert!(homeland_live(Lineage::Human, PlaceId::Sanctuary, None, true));
        assert!(homeland_live(Lineage::Human, PlaceId::Sanctuary, Some(0), true));
        for l in [Lineage::Cydruid, Lineage::Quellorian, Lineage::Draek, Lineage::Ambrosian] { assert!(!homeland_live(l, PlaceId::Sanctuary, None, true), "{l:?}"); }
        for p in [PlaceId::Heartwood, PlaceId::Depths] { assert!(!homeland_live(Lineage::Human, p, None, true), "{p:?}"); }
        for r in [1u8, 2, 4] { assert!(!homeland_live(Lineage::Human, PlaceId::Sanctuary, Some(r), true), "realm {r}"); }
        assert!(!homeland_live(Lineage::Human, PlaceId::Sanctuary, None, false), "not on the title door");
    }

    /// HP4 — the step is saved and loads back; a save from before this card (no file, or junk) starts the chain; a newer stamp is not written over.
    #[test]
    fn hp4_the_chain_saves_and_loads_and_old_and_newer_saves_are_safe() {
        assert_eq!(decode_step(None), Muster, "a save from before this card has no file: the chain starts");
        assert_eq!(decode_step(Some("not json")), Muster);
        assert_eq!(decode_step(Some("{\"v\":1,\"step\":\"Sideways\"}")), Muster);
        assert_eq!(decode_step(Some("{\"v\":9,\"step\":\"Done\"}")), Muster, "a newer build's save reads as a fresh chain");
        for s in [Muster, Road, Prowler, Report, Done] { assert_eq!(decode_step(Some(&encode_step(s))), s); }
        let dir = std::env::temp_dir().join(format!("powrush-homeland-{}", std::process::id()));
        let _guard = crate::test_env::lock();
        let _user = UserDirOverride::set(&dir);
        assert_eq!(load_step(), Muster);
        save_step(Report);
        assert_eq!(load_step(), Report);
        let newer = "{\"v\":9,\"step\":\"Done\"}";
        shared::user_persist::write_named(SAVE_NAME, newer).unwrap();
        save_step(Road);
        assert_eq!(shared::user_persist::read_named(SAVE_NAME).unwrap(), newer, "a newer stamp is kept");
    }

    /// HP5 — the banner waits low, climbs smoothly over its rise time once answered, and stays up after a reload.
    #[test]
    fn hp5_the_banner_climbs_once_and_stays_up() {
        assert_eq!(banner_height(Muster, None), BANNER_LOW);
        assert_eq!(banner_height(Muster, Some(9.0)), BANNER_LOW);
        assert_eq!(banner_height(Road, Some(0.0)), BANNER_LOW);
        let mid = banner_height(Road, Some(BANNER_RISE_SECS * 0.5));
        assert!(mid > BANNER_LOW && mid < BANNER_HIGH);
        assert!((banner_height(Road, Some(BANNER_RISE_SECS)) - BANNER_HIGH).abs() < 1e-5);
        assert_eq!(banner_height(Done, None), BANNER_HIGH, "raised on an earlier day: already up");
        let mut last = BANNER_LOW;
        for i in 0..=50 { let h = banner_height(Road, Some(i as f32 * 0.06)); assert!(h >= last - 1e-6); last = h; }
        const { assert!(BANNER_HIGH + 1.0 <= MAST_HEIGHT + 0.01, "the banner stays on the mast") };
    }

    /// HP6 — the beacon and gate stand clear of every glow node, yard tree and Wellsworn spot, so E there never tends or chops by accident.
    #[test]
    fn hp6_the_beacon_and_gate_are_clear_of_nodes_trees_and_oath_spots() {
        use crate::mercy_harvest_nodes::HARVEST_REACH;
        let d = |a: [f32; 2], x: f32, z: f32| dist_xz(a[0], a[1], x, z);
        for (x, _, z) in shared::skirmish_well::WELL_ANCHORS {
            assert!(d(BEACON_SPOT, x, z) > SPOT_REACH + HARVEST_REACH + 0.5 && d(GATE_SPOT, x, z) > SPOT_REACH + HARVEST_REACH + 0.5);
        }
        for t in crate::living_ecology::YARD_TREE_SPOTS { assert!(d(BEACON_SPOT, t.x, t.z) > SPOT_REACH + 1.0, "tree {t}"); assert!((t.z - GATE_SPOT[1]).abs() > ROAD_HALF_WIDTH || t.x < ROAD_START_X, "the road misses tree {t}"); }
        for s in [crate::wellsworn::PLAQUE_SPOT, crate::wellsworn::BOOK_SPOT, crate::wellsworn::STAVEHOLD_GATE_SPOT] { assert!(d(BEACON_SPOT, s[0], s[1]) > 2.0 * SPOT_REACH); }
        assert!(GATE_SPOT[0] + 2.0 < crate::terrain::PLAY_HALF && GATE_SPOT[1].abs() < crate::vegetation::LANE_HALF, "the gate sits on the open east lane inside the yard");
        assert!(d(BEACON_SPOT, 0.0, 0.0) > SPOT_REACH + 2.0, "not at the spawn");
    }

    pub(crate) fn dress_app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default())).init_asset::<Mesh>().init_asset::<StandardMaterial>()
            .init_resource::<ButtonInput<KeyCode>>().init_resource::<SoftPresence>().init_resource::<PlayerLineage>()
            .init_resource::<crate::first_harvest_epiphany::FirstHarvestEpiphany>()
            .insert_resource(HexTravelState { current: PlaceId::Sanctuary })
            .add_plugins(HomelandPlugin);
        app
    }

    /// HP7 — wiring: in a real app, E at the beacon answers it, saves, shows the line and lifts the banner; the dress shows only to a Human.
    #[test]
    fn hp7_pressing_use_at_the_beacon_in_a_real_app_raises_the_banner_and_saves() {
        let dir = std::env::temp_dir().join(format!("powrush-homeland-app-{}", std::process::id()));
        let _guard = crate::test_env::lock();
        let _user = UserDirOverride::set(&dir);
        let mut app = dress_app();
        app.update();
        let root = { let mut q = app.world_mut().query_filtered::<Entity, With<HomelandDress>>(); q.single(app.world()).unwrap() };
        assert_eq!(app.world().get::<Visibility>(root), Some(&Visibility::Visible), "a Human sees the Reach");
        app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(BEACON_SPOT[0] + 1.0, 0.9, BEACON_SPOT[1]);
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(peace_key_code(LocalSettings::default().key_use));
        app.update();
        assert_eq!(app.world().resource::<HomelandChain>().step, Road);
        assert_eq!(app.world().resource::<crate::first_harvest_epiphany::FirstHarvestEpiphany>().pulse_line, LINE_RAISED);
        assert!(pulse_line_is_homeland(LINE_RAISED) && crate::hud_presets::pulse_passes_clean_hide(LINE_RAISED), "the clean yard HUD shows it");
        assert_eq!(load_step(), Road, "saved");
        std::thread::sleep(std::time::Duration::from_millis(400));
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().clear();
        app.update();
        let y = { let mut q = app.world_mut().query_filtered::<&Transform, With<HomelandBanner>>(); q.single(app.world()).unwrap().translation.y };
        assert!(y > BANNER_LOW, "the banner has started to climb: {y}");
        app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(GATE_SPOT[0], 0.9, GATE_SPOT[1]);
        app.update();
        assert_eq!(app.world().resource::<HomelandChain>().step, Prowler, "walking through the gate finishes the road");
        assert_eq!(app.world().resource::<crate::first_harvest_epiphany::FirstHarvestEpiphany>().pulse_line, LINE_GATE_EARLY, "no book yet, so the gate does not send the player to Places");
        app.world_mut().resource_mut::<PlayerLineage>().current = Lineage::Draek;
        app.update();
        assert_eq!(app.world().get::<Visibility>(root), Some(&Visibility::Hidden), "another people does not see the Human homeland");
    }

    /// HP11 — the collision discs sit exactly under the meshes they stand for: the beacon base and the two gate pylons, nothing else; the opening
    /// between the pylons stays wide enough to walk, and the road and the lift pad are clear of every disc.
    #[test]
    fn hp11_the_solid_discs_match_the_beacon_base_and_the_gate_pylons() {
        let parts = dress_parts();
        let at = |name: &str| parts.iter().find(|p| p.0 == name).map(|p| p.4.translation.xz()).unwrap();
        let discs = solid_discs();
        assert_eq!(discs.len(), 3);
        assert_eq!(discs[0], (at("HomelandBeaconBase"), BEACON_SOLID_R));
        assert_eq!(discs[1], (at("HomelandGatePylonN"), PYLON_SOLID_R));
        assert_eq!(discs[2], (at("HomelandGatePylonS"), PYLON_SOLID_R));
        assert_eq!(BEACON_SOLID_R, BEACON_PLINTH_LOWER_R, "the beacon disc is the lower plinth step's radius");
        const { assert!(BEACON_SOLID_R >= BEACON_BASE_R) };
        const { assert!(PYLON_SOLID_R >= PYLON_SIDE * std::f32::consts::FRAC_1_SQRT_2 && PYLON_SOLID_R <= PYLON_SIDE, "the pylon disc covers the post's corner and no more") };
        let walk = "trees.4.iter().flat_map(|h| h.0.iter().copied())";
        let prod = |s: &'static str| s.split("
#[cfg(test)]
mod tests {").next().unwrap().matches(walk).count();
        assert_eq!([prod(include_str!("human_presence.rs")), prod(include_str!("collide.rs"))], [1, 1], "the walk and the contact rumble both read the solids");
        const { assert!(BEACON_SOLID_R + 0.3 < SPOT_REACH, "E still reaches the beacon from its edge") };
        let gap = discs[2].0.distance(discs[1].0) - 2.0 * PYLON_SOLID_R;
        assert!(gap >= 2.0, "a person walks through the gate: {gap}");
        let pad = at("HomelandLiftPad");
        for (c, r) in discs { assert!(pad.distance(c) > r + 0.3 + 1.35, "the lift pad is walkable: {c}"); }
        for (c, r) in discs { assert!(c.y.abs() > r + 0.3 + 0.1 || c.x > GATE_SPOT[0] - 0.1 || c.x < ROAD_START_X, "the road centre is open: {c}"); }
    }

    /// HP12 — the discs follow the dress: filled while a Human sees the Reach and empty the moment another people does; the pillar targets follow the step.
    #[test]
    fn hp12_the_solids_are_there_only_while_the_dress_is_shown_and_the_pillar_has_a_target() {
        let dir = std::env::temp_dir().join(format!("powrush-homeland-solids-{}", std::process::id()));
        let _guard = crate::test_env::lock();
        let _user = UserDirOverride::set(&dir);
        let mut app = dress_app();
        app.update(); app.update();
        assert_eq!(app.world().resource::<HomelandSolids>().0, solid_discs().to_vec());
        app.world_mut().resource_mut::<PlayerLineage>().current = Lineage::Draek;
        app.update(); app.update();
        assert!(app.world().resource::<HomelandSolids>().0.is_empty(), "no one bumps into a beacon they cannot see");
        app.world_mut().resource_mut::<PlayerLineage>().current = Lineage::Human;
        app.update(); app.update();
        assert_eq!(app.world().resource::<HomelandSolids>().0.len(), 3);
        assert_eq!(chain_target(Muster, true), Some(Vec3::new(BEACON_SPOT[0], 0.0, BEACON_SPOT[1])));
        assert_eq!(chain_target(Road, true), Some(Vec3::new(GATE_SPOT[0], 0.0, GATE_SPOT[1])));
        assert_eq!(chain_target(Report, true), chain_target(Muster, true));
        assert_eq!((chain_target(Prowler, true), chain_target(Done, true), chain_target(Muster, false)), (None, None, None));
    }

    /// HP14 — the six toast lines pass the clean-yard HUD, nothing near them does, and the hide list calls the check once.
    #[test]
    fn hp14_exactly_the_six_homeland_lines_pass_the_clean_yard_hud() {
        for l in [LINE_RAISED, LINE_GATE, LINE_GATE_EARLY, LINE_PROWLER_DONE, LINE_REPORTED, LINE_BEACON_LATER] { assert!(pulse_line_is_homeland(l) && crate::hud_presets::pulse_passes_clean_hide(l), "{l}"); }
        for l in ["", "The Coalition banner climbs the beacon.", "the muster beacon. Your banner flies here.", "The muster beacon. Your banner flies here", DONE_LINE, "Coalition Reach"] {
            assert!(!pulse_line_is_homeland(l) && !crate::hud_presets::pulse_passes_clean_hide(l), "{l:?}");
        }
        let hud = include_str!("hud_presets.rs");
        let prod = &hud[..hud.find("#[cfg(test)]").expect("test mod")];
        assert_eq!(prod.matches("crate::homeland::pulse_line_is_homeland(pulse_line)").count(), 1, "one call, in the clean-hide list");
        let me = include_str!("homeland.rs");
        let me_prod = &me[..me.find("#[cfg(test)]").expect("test mod")];
        assert_eq!(me_prod.matches("line == ").count(), 6, "six exact comparisons, no pattern");
    }

    /// HP8 — rig test: every dress piece is spawned under the one dress root (no player, Mira, Ko or Ren rig wears it), and every
    /// colour is vivid: no brown, beige or mud, no leaf or green-skin green.
    #[test]
    fn hp8_every_dress_colour_is_vivid_and_no_rig_wears_it() {
        fn is_brown_beige(c: [f32; 3]) -> bool { let [r, g, b] = c; r >= g && g >= b && (r - b) >= 0.03 && (r - b) < 0.45 && r < 0.95 }
        fn is_green(c: [f32; 3]) -> bool { c[1] > c[0] + 0.08 && c[1] > c[2] + 0.08 }
        fn vivid_or_cool_white(c: [f32; 3]) -> bool { let mx = c[0].max(c[1]).max(c[2]); let mn = c[0].min(c[1]).min(c[2]); mx - mn >= 0.24 || (mn >= 0.6 && c[2] >= c[0]) }
        for c in PALETTE { assert!(!is_brown_beige(c) && !is_green(c) && vivid_or_cool_white(c), "{c:?}"); }
        assert!(is_brown_beige([0.55, 0.42, 0.30]) && !vivid_or_cool_white([0.45, 0.42, 0.40]) && is_green([0.3, 0.7, 0.3]), "the checks catch mud, grey-beige and leaf green");
        let mut app = dress_app();
        app.update();
        let world = app.world_mut();
        let root = { let mut q = world.query_filtered::<Entity, With<HomelandDress>>(); q.single(world).unwrap() };
        let mut q = world.query::<(Entity, &Name, &MeshMaterial3d<StandardMaterial>, &ChildOf)>();
        let parts: Vec<(Entity, String, Handle<StandardMaterial>, Entity)> = q.iter(world).map(|(e, n, m, c)| (e, n.as_str().to_string(), m.0.clone(), c.parent())).collect();
        assert_eq!(parts.len(), dress_parts().len());
        let mats = world.resource::<Assets<StandardMaterial>>();
        for (_, name, m, parent) in &parts {
            assert_eq!(*parent, root, "{name} hangs only from the dress root");
            assert!(name.starts_with("Homeland"), "{name}");
            let s = mats.get(m).unwrap().base_color.to_srgba();
            let c = [s.red, s.green, s.blue];
            assert!(PALETTE.iter().any(|p| p.iter().zip(&c).all(|(a, b)| (a - b).abs() < 1e-3)), "{name} paints a palette colour: {c:?}");
        }
        assert!(world.get::<ChildOf>(root).is_none(), "the root is parented to nothing");
        let landmarks = ["HomelandBeaconMast", "HomelandBanner", "HomelandGatePylonN", "HomelandGateLintel", "HomelandRoad"];
        for l in landmarks { assert!(parts.iter().any(|p| p.1 == l), "{l} is in the dress at every preset (nothing here reads the preset)"); }
    }

    /// HP15 — AMEND 7673782586: the gate line follows the book. Without the book (no HourSacred, hour two only, or hour three only) it says
    /// the way out opens after the first hours; with the book it names Places. Pure and in a real app, reading HourSacred as the goals plate does.
    #[test]
    fn hp15_the_gate_names_places_only_once_the_book_is_held() {
        assert_eq!(advance(Road, true, 0, false), (Prowler, Some(LINE_GATE_EARLY)));
        assert_eq!(advance(Road, true, 0, true), (Prowler, Some(LINE_GATE)));
        assert!(!LINE_GATE_EARLY.contains("Places") && LINE_GATE.contains("choose Places"));
        assert_eq!(advance(Road, false, 0, true), (Road, None), "the book alone does not walk the road");
        let dir = std::env::temp_dir().join(format!("powrush-homeland-gate-{}", std::process::id()));
        let _guard = crate::test_env::lock();
        let _user = UserDirOverride::set(&dir);
        type H = crate::hour_sacred::HourSacred;
        let cases: [(Option<H>, &str); 4] = [
            (None, LINE_GATE_EARLY),
            (Some(H { complete: true, hour_three_complete: false, ..Default::default() }), LINE_GATE_EARLY),
            (Some(H { complete: false, hour_three_complete: true, ..Default::default() }), LINE_GATE_EARLY),
            (Some(H { complete: true, hour_three_complete: true, ..Default::default() }), LINE_GATE),
        ];
        for (hour, want) in cases {
            let mut app = dress_app();
            let label = hour.as_ref().map(|h| (h.complete, h.hour_three_complete));
            if let Some(h) = hour { app.insert_resource(h); }
            app.update();
            app.world_mut().resource_mut::<HomelandChain>().step = Road;
            app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(GATE_SPOT[0], 0.9, GATE_SPOT[1]);
            app.update();
            assert_eq!(app.world().resource::<HomelandChain>().step, Prowler, "{label:?}");
            assert_eq!(app.world().resource::<crate::first_harvest_epiphany::FirstHarvestEpiphany>().pulse_line, want, "{label:?}");
        }
    }

    /// SANCTUARY-ART-PASS-2: HomelandBeaconMast is an architectural Coalition Reach monument with
    /// a stepped obsidian-slate & burnished-gold plinth, gilded lantern crown & finial ring, and
    /// royal-purple + gold Coalition banner & pennant.
    #[test]
    fn sap2_beacon_monument_has_plinth_lantern_crown_and_regal_banner() {
        let parts = dress_parts();
        let names: Vec<&str> = parts.iter().map(|p| p.0).collect();
        for required in [
            "HomelandBeaconBase",
            "HomelandBeaconPlinthLower",
            "HomelandBeaconPlinthUpper",
            "HomelandBeaconPlinthCollar",
            "HomelandBeaconButtresses",
            "HomelandBeaconMast",
            "HomelandBeaconMidCollars",
            "HomelandBeaconLanternCrown",
            "HomelandBeaconLanternCore",
            "HomelandBeaconFinialRing",
            "HomelandBeaconPennant",
            "HomelandBeaconPennantTrim",
            "HomelandBanner",
            "HomelandBannerTrim",
        ] {
            assert!(names.contains(&required), "missing monument part {required}");
        }
        let banner = parts.iter().find(|p| p.0 == "HomelandBanner").unwrap();
        assert_eq!(banner.2, ROYAL_PURPLE, "Coalition banner wears royal purple");
        let core = parts.iter().find(|p| p.0 == "HomelandBeaconLanternCore").unwrap();
        assert!(core.3 && core.2 == GOLD, "lantern core glows burnished gold");
        let finial = parts.iter().find(|p| p.0 == "HomelandBeaconFinialRing").unwrap();
        assert!(finial.4.translation.y > MAST_HEIGHT, "finial ring crowns the mast");
    }

    /// HUD-FIRST-RUN-POLISH-1: the beacon plinth solid disc covers the 1.38 m lower step,
    /// and the banner crest is a true diamond (turned 45 degrees about the banner normal).
    #[test]
    fn hfr1_beacon_plinth_disc_covers_lower_step_and_crest_is_diamond() {
        const {
            assert!(
                BEACON_SOLID_R >= 1.38,
                "plinth disc must cover the lower step"
            )
        };
        let lower = dress_parts()
            .into_iter()
            .find(|p| p.0 == "HomelandBeaconPlinthLower")
            .unwrap();
        let max_r = match lower.1.attribute(Mesh::ATTRIBUTE_POSITION) {
            Some(bevy::mesh::VertexAttributeValues::Float32x3(v)) => v
                .iter()
                .map(|p| (p[0] * p[0] + p[2] * p[2]).sqrt())
                .fold(0.0_f32, f32::max),
            _ => panic!("plinth positions"),
        };
        assert!(
            BEACON_SOLID_R >= max_r - 1e-3,
            "disc {BEACON_SOLID_R} < plinth {max_r}"
        );

        // Crest vertices sit around the crest centre (0, 0.22, 0) in the banner plane.
        let trim = banner_trim_mesh(0.65, 2.1);
        let pts: Vec<[f32; 3]> = match trim.attribute(Mesh::ATTRIBUTE_POSITION) {
            Some(bevy::mesh::VertexAttributeValues::Float32x3(v)) => v.clone(),
            _ => panic!("trim positions"),
        };
        let crest: Vec<(f32, f32)> = pts
            .iter()
            .filter(|p| (p[1] - 0.22).abs() < 0.3 && p[2].abs() < 0.3)
            .map(|p| (p[1] - 0.22, p[2]))
            .collect();
        assert!(!crest.is_empty(), "crest vertices found");
        let on_axis = crest
            .iter()
            .any(|(y, z)| (y.abs() < 1e-3 && z.abs() > 0.2) || (z.abs() < 1e-3 && y.abs() > 0.2));
        let corner = crest
            .iter()
            .any(|(y, z)| (y.abs() - 0.17).abs() < 1e-3 && (z.abs() - 0.17).abs() < 1e-3);
        assert!(
            on_axis,
            "diamond points lie on the vertical and horizontal axes"
        );
        assert!(!corner, "no upright-square corner remains");
    }
}
