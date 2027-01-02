#![cfg(test)]
//! WORLD-RULES-CHECK-1 - test-only client adapter.
//!
//! Reads the current client maps and builds integer-millimetre snapshots for
//! the engine-free core in `shared::world_rules_check`. Nothing here runs
//! outside `cargo test`, and no map, movement or save code is changed.

mod known;

use std::collections::BTreeMap;
use std::sync::OnceLock;

use bevy::prelude::*;
use shared::hex_travel::PlaceId;
use shared::local_settings::GraphicsPreset;
use shared::world_rules_check as core;
use shared::world_rules_check::{Finding, Grid, Identity, Mode};

use crate::collide::PLAYER_TRUNK_RADIUS;
use crate::terrain::{self, TerrainPlan};

/// One checked map row: a place with the dress realm it is shown in.
#[derive(Clone, Copy, Debug)]
pub(crate) struct MapRow {
    pub place: PlaceId,
    pub realm: Option<u8>,
}

/// All seven places, plus Sanctuary with realm `None` (PATHS section 1).
pub(crate) const MAPS: [MapRow; 8] = [
    MapRow {
        place: PlaceId::Sanctuary,
        realm: None,
    },
    MapRow {
        place: PlaceId::Sanctuary,
        realm: Some(0),
    },
    MapRow {
        place: PlaceId::Heartwood,
        realm: Some(2),
    },
    MapRow {
        place: PlaceId::Depths,
        realm: Some(3),
    },
    MapRow {
        place: PlaceId::TheWell,
        realm: Some(5),
    },
    MapRow {
        place: PlaceId::Taun,
        realm: Some(6),
    },
    MapRow {
        place: PlaceId::BroodSpire,
        realm: Some(7),
    },
    MapRow {
        place: PlaceId::StalactiteCity,
        realm: Some(8),
    },
];

pub(crate) fn place_name(p: PlaceId) -> &'static str {
    match p {
        PlaceId::Sanctuary => "sanctuary",
        PlaceId::Heartwood => "heartwood",
        PlaceId::Depths => "depths",
        PlaceId::TheWell => "the_well",
        PlaceId::Taun => "taun",
        PlaceId::BroodSpire => "brood_spire",
        PlaceId::StalactiteCity => "stalactite_city",
    }
}

pub(crate) fn realm_name(r: Option<u8>) -> String {
    r.map_or("none".to_string(), |v| v.to_string())
}

pub(crate) fn preset_name(p: GraphicsPreset) -> &'static str {
    match p {
        GraphicsPreset::Mobile => "mobile",
        GraphicsPreset::Low => "low",
        GraphicsPreset::Medium => "medium",
        GraphicsPreset::High => "high",
        GraphicsPreset::Ultra => "ultra",
    }
}

fn apex() -> i32 {
    core::apex_mm(shared::sim_step::JUMP_SPEED, shared::sim_step::GRAVITY)
}

fn finding(
    id: [&str; 7],
    value_mm: i32,
    suspected: bool,
    sec5: Option<u8>,
    rule: &str,
    source: &str,
) -> Finding {
    Finding {
        id: Identity::new(id),
        value_mm,
        suspected,
        finding: sec5,
        rule: rule.into(),
        source: source.into(),
    }
}

// ---------------------------------------------------------------------------
// Sanctuary polar grid
// ---------------------------------------------------------------------------

/// Angular samples of the Sanctuary polar grid (council choice, PATHS section 2).
const ANGLES: usize = 240;
/// Sweep angles for identities, as in the LEDGE-ESCAPE-1 64-angle sweep.
const SWEEP: usize = 64;

/// Nominal riser radii that can be climbed inward, with their shelf index.
const RISERS: [(usize, &str); 5] = [
    (42, "42"),
    (70, "70"),
    (110, "110"),
    (165, "165"),
    (250, "250"),
];

struct Polar {
    radii: Vec<f32>,
    grid: Grid,
    /// Cell index of (ring, angle); ring 0 is the centre cell.
    index: Vec<Vec<usize>>,
}

fn angle_of(k: usize) -> f32 {
    std::f32::consts::TAU * k as f32 / ANGLES as f32
}

fn sanctuary_radii(plan: TerrainPlan) -> Vec<f32> {
    let mut rs: Vec<f32> = Vec::new();
    let mut r = 1.0;
    while r < 41.0 {
        rs.push(r);
        r += 2.0;
    }
    // Court rim band, shelf-1 inner band, moat edges, shelf-1 outer band.
    rs.extend([
        41.0, 41.6, 42.4, 43.0, 44.5, 46.0, 47.4, 47.7, 66.3, 66.6, 68.0, 69.4,
    ]);
    let mut r = 70.6;
    while r < 859.0 {
        rs.push(r);
        r += if r < 260.0 { 2.0 } else { 10.0 };
    }
    rs.push(859.0);
    rs.push(859.7);
    // Split rings that straddle a drawn rim on this preset.
    let _ = plan;
    rs.sort_by(f32::total_cmp);
    rs.dedup_by(|a, b| (*a - *b).abs() < 0.05);
    rs
}

fn build_polar(realm: Option<u8>, preset: GraphicsPreset) -> Polar {
    let plan = terrain::terrain_plan(preset);
    let radii = sanctuary_radii(plan);
    let nr = radii.len();
    let mut height_mm = Vec::new();
    let mut open = Vec::new();
    let mut index = vec![Vec::new(); nr + 1];
    // Centre cell.
    height_mm.push(core::mm(terrain::walk_ground_offset(0.0, 0.0, plan, realm)));
    open.push(true);
    index[0].push(0);
    let moat = crate::water::water_shown(realm);
    let (moat_in, moat_out) = (
        crate::water::BATH_INNER - PLAYER_TRUNK_RADIUS,
        crate::water::BATH_OUTER + PLAYER_TRUNK_RADIUS,
    );
    let bound = terrain::SHELF_OUTER[terrain::SHELF_COUNT - 1] - PLAYER_TRUNK_RADIUS;
    for (ri, &r) in radii.iter().enumerate() {
        for k in 0..ANGLES {
            let a = angle_of(k);
            let (x, z) = (r * a.cos(), r * a.sin());
            height_mm.push(core::mm(terrain::walk_ground_offset(x, z, plan, realm)));
            let in_moat = moat && r > moat_in + 1e-3 && r < moat_out - 1e-3;
            open.push(!in_moat && r <= bound + 1e-3);
            index[ri + 1].push(height_mm.len() - 1);
        }
    }
    let n = height_mm.len();
    let mut next = vec![Vec::new(); n];
    let pos = |cell: usize| -> (f32, f32) {
        if cell == 0 {
            return (0.0, 0.0);
        }
        let i = cell - 1;
        let (ri, k) = (i / ANGLES, i % ANGLES);
        let a = angle_of(k);
        (radii[ri] * a.cos(), radii[ri] * a.sin())
    };
    // Centre to first ring and back.
    for k in 0..ANGLES {
        next[0].push(index[1][k] as u32);
        next[index[1][k]].push(0);
    }
    for ri in 1..=nr {
        for k in 0..ANGLES {
            let c = index[ri][k];
            let mut ns = Vec::new();
            if ri < nr {
                ns.push(index[ri + 1][k]);
            }
            if ri > 1 {
                ns.push(index[ri - 1][k]);
            }
            ns.push(index[ri][(k + 1) % ANGLES]);
            ns.push(index[ri][(k + ANGLES - 1) % ANGLES]);
            for m in ns {
                if edge_open(pos(c), pos(m), plan, realm) && !crosses_moat(pos(c), pos(m), realm) {
                    next[c].push(m as u32);
                }
            }
        }
    }
    Polar {
        radii,
        grid: Grid {
            height_mm,
            open,
            next,
        },
        index,
    }
}

/// Movement rules between two sampled points, from the locomotion push-outs:
/// riser lips block inward moves from below the upper tread, except the court
/// lip inside a ramp mouth; ramp sides block side entry onto a high tread.
fn edge_open(from: (f32, f32), to: (f32, f32), plan: TerrainPlan, realm: Option<u8>) -> bool {
    if !terrain::terrace_shown(realm) {
        return true;
    }
    let rf = (from.0 * from.0 + from.1 * from.1).sqrt();
    let rt = (to.0 * to.0 + to.1 * to.1).sqrt();
    let hf = terrain::walk_ground_offset(from.0, from.1, plan, realm);
    // Inward across a lip.
    if rt < rf {
        for lip in 1..terrain::SHELF_COUNT {
            let lip_r = terrain::rim_radius(from.0, from.1, lip - 1, plan);
            let reach = lip_r + PLAYER_TRUNK_RADIUS;
            let crosses = rf >= lip_r - 1e-3 && rt < reach - 1e-3;
            if !crosses {
                continue;
            }
            let upper = terrain::SHELF_Y[lip - 1] - terrain::PLAY_FLOOR_Y;
            if hf + 1e-4 >= upper {
                continue;
            }
            if lip == 1 && terrain::in_court_ramp_mouth(to.0, to.1) {
                continue;
            }
            return false;
        }
    }
    // Ramp side entry onto a tread more than one side step above shelf 1.
    if let Some(i) = terrain::court_ramp_at(to.0, to.1) {
        if let Some(k) = terrain::court_ramp_step(i, to.0, to.1) {
            let rise = terrain::court_riser_height() / terrain::COURT_RAMP_STEPS as f32;
            if rise * (k + 1) as f32 > terrain::COURT_RAMP_SIDE_STEP {
                let (_, prev_across) = terrain::court_ramp_frame(i, from.0, from.1);
                if terrain::court_ramp_at(from.0, from.1) != Some(i)
                    && prev_across.abs() > terrain::COURT_RAMP_HALF_WIDTH
                {
                    return false;
                }
            }
        }
    }
    true
}

/// Ring index (1-based into `index`) whose radius is nearest `r`.
/// True when the segment from one sample to the next passes through the moat
/// band the body is kept out of (47.7-66.3 m), so no step may cross it.
fn crosses_moat(from: (f32, f32), to: (f32, f32), realm: Option<u8>) -> bool {
    if !crate::water::water_shown(realm) {
        return false;
    }
    let (a, b) = (Vec2::from(from), Vec2::from(to));
    let (inner, outer) = (
        crate::water::BATH_INNER - PLAYER_TRUNK_RADIUS,
        crate::water::BATH_OUTER + PLAYER_TRUNK_RADIUS,
    );
    let (ra, rb) = (a.length(), b.length());
    if ra <= inner + 1e-3 && rb <= inner + 1e-3 {
        return false;
    }
    if ra >= outer - 1e-3 && rb >= outer - 1e-3 {
        return false;
    }
    let d = b - a;
    let t = if d.length_squared() > 0.0 {
        (-a.dot(d) / d.length_squared()).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let closest = (a + d * t).length();
    closest < outer - 1e-3 && ra.max(rb) > inner + 1e-3
}

fn ring_near(p: &Polar, r: f32) -> usize {
    let mut best = 0;
    for (i, &x) in p.radii.iter().enumerate() {
        if (x - r).abs() < (p.radii[best] - r).abs() {
            best = i;
        }
    }
    best + 1
}

/// Grid angle index nearest sweep angle `k`.
fn grid_angle_for_sweep(k: usize) -> usize {
    ((k * ANGLES + SWEEP / 2) / SWEEP) % ANGLES
}

// ---------------------------------------------------------------------------
// Square grid for the other places
// ---------------------------------------------------------------------------

const SQ_STEP: f32 = 0.5;

struct Square {
    n: usize,
    half: f32,
    grid: Grid,
    xs: Vec<(f32, f32)>,
}

fn place_solids(place: PlaceId, realm: Option<u8>, preset: GraphicsPreset) -> Vec<(Vec2, f32)> {
    use crate::living_ecology::{
        yard_rocks_shown, yard_trees_shown, YARD_ROCK_SPOTS, YARD_TREE_SPOTS, YARD_TRUNK_R,
    };
    let mut out: Vec<(Vec2, f32)> = Vec::new();
    if yard_trees_shown(realm) {
        out.extend(YARD_TREE_SPOTS.iter().map(|s| (s.xz(), YARD_TRUNK_R)));
    }
    if yard_rocks_shown(realm) {
        out.extend(
            YARD_ROCK_SPOTS
                .iter()
                .map(|s| (s.xz(), crate::living_ecology::YARD_ROCK_R)),
        );
    }
    if crate::vegetation::vegetation_shown(realm) {
        if let Some(plants) = crate::vegetation::cleared_plants(preset, None) {
            out.extend(
                plants
                    .iter()
                    .filter(|p| p.kind == crate::vegetation::VegKind::Tree)
                    .map(|p| {
                        (
                            Vec2::new(p.x, p.z),
                            crate::vegetation::TRUNK_RADIUS * p.scale,
                        )
                    }),
            );
        }
    }
    out.extend(crate::collide::prop_solids(Some(place), realm));
    if place == PlaceId::Sanctuary {
        out.extend(crate::homeland::solid_discs());
    }
    out
}

fn spawn_xz(place: PlaceId) -> (f32, f32) {
    match place {
        PlaceId::Sanctuary => (0.0, 0.0),
        PlaceId::Heartwood | PlaceId::Depths => (0.0, 0.0),
        PlaceId::TheWell => {
            let p = crate::the_well_hub::WELL_SPAWN_POS;
            (p.x, p.z)
        }
        PlaceId::Taun => {
            let p = crate::taun_hub::TAUN_SPAWN_POS;
            (p.x, p.z)
        }
        PlaceId::BroodSpire => {
            let p = crate::brood_spire_hub::TBS_SPAWN_POS;
            (p.x, p.z)
        }
        PlaceId::StalactiteCity => {
            let p = crate::stalactite_city_hub::STALACTITE_SPAWN_POS;
            (p.x, p.z)
        }
    }
}

fn build_square(place: PlaceId, realm: Option<u8>, preset: GraphicsPreset) -> Square {
    let plan = terrain::terrain_plan(preset);
    let half = terrain::PLAY_HALF - PLAYER_TRUNK_RADIUS;
    let n = (2.0 * half / SQ_STEP).round() as usize + 1;
    let mut height_mm = Vec::with_capacity(n * n);
    let mut open = Vec::with_capacity(n * n);
    let mut xs = Vec::with_capacity(n * n);
    let solids = place_solids(place, realm, preset);
    for iz in 0..n {
        for ix in 0..n {
            let x = ix as f32 * SQ_STEP - half;
            let z = iz as f32 * SQ_STEP - half;
            xs.push((x, z));
            height_mm.push(core::mm(terrain::walk_ground_offset(x, z, plan, realm)));
            let blocked = solids
                .iter()
                .any(|&(c, r)| Vec2::new(x, z).distance(c) < r + PLAYER_TRUNK_RADIUS);
            open.push(!blocked);
        }
    }
    let mut next = vec![Vec::new(); n * n];
    for iz in 0..n {
        for ix in 0..n {
            let c = iz * n + ix;
            if ix + 1 < n {
                next[c].push((c + 1) as u32);
            }
            if ix > 0 {
                next[c].push((c - 1) as u32);
            }
            if iz + 1 < n {
                next[c].push((c + n) as u32);
            }
            if iz > 0 {
                next[c].push((c - n) as u32);
            }
        }
    }
    Square {
        n,
        half,
        grid: Grid {
            height_mm,
            open,
            next,
        },
        xs,
    }
}

fn square_cell(s: &Square, x: f32, z: f32) -> usize {
    let ix = ((x + s.half) / SQ_STEP)
        .round()
        .clamp(0.0, (s.n - 1) as f32) as usize;
    let iz = ((z + s.half) / SQ_STEP)
        .round()
        .clamp(0.0, (s.n - 1) as f32) as usize;
    iz * s.n + ix
}

// ---------------------------------------------------------------------------
// Checks
// ---------------------------------------------------------------------------

#[derive(Default)]
struct Run {
    findings: Vec<Finding>,
    partial: Vec<String>,
    notes: Vec<String>,
}

fn sanctuary_checks(run: &mut Run, row: MapRow, preset: GraphicsPreset) {
    let p = build_polar(row.realm, preset);
    let plan = terrain::terrain_plan(preset);
    let (pl, re, pr) = (
        place_name(row.place),
        realm_name(row.realm),
        preset_name(preset),
    );
    let court = 0usize;
    let fwd_walk = core::forward_reach(&p.grid, &[court], Mode::Walk, apex());
    let back_walk = core::reverse_reach(&p.grid, &[court], Mode::Walk, apex());
    let back_jump = core::reverse_reach(&p.grid, &[court], Mode::WalkJump, apex());
    let fwd_jump = core::forward_reach(&p.grid, &[court], Mode::WalkJump, apex());

    // 64-angle drop-and-return sweep on every riser, walking only.
    for (ri, (nominal, ring)) in RISERS.iter().enumerate() {
        let mut outside = Vec::new();
        for k in 0..SWEEP {
            let gk = grid_angle_for_sweep(k);
            let a = angle_of(gk);
            let rim = terrain::rim_radius(a.cos(), a.sin(), ri, plan);
            let ro = ring_near(&p, rim + PLAYER_TRUNK_RADIUS + 0.3);
            outside.push(p.index[ro][gk]);
        }
        for (k, &c) in outside.iter().enumerate() {
            if !p.grid.open[c] {
                continue;
            }
            let gk = grid_angle_for_sweep(k);
            let a = angle_of(gk);
            let rim = terrain::rim_radius(a.cos(), a.sin(), ri, plan);
            let inner = ring_near(&p, (rim - 1.0).max(0.5));
            let ci = p.index[inner][gk];
            let _ = ci;
            let (sx, sz) = (a.cos(), a.sin());
            let rise = core::mm(
                terrain::walk_ground_offset(sx * (rim - 0.6), sz * (rim - 0.6), plan, row.realm)
                    - terrain::walk_ground_offset(
                        sx * (rim + PLAYER_TRUNK_RADIUS + 0.3),
                        sz * (rim + PLAYER_TRUNK_RADIUS + 0.3),
                        plan,
                        row.realm,
                    ),
            );
            let ks = k.to_string();
            if !back_walk[c] {
                run.findings.push(finding(
                    ["no_walk_return", pl, &re, pr, ring, &ks, "-"],
                    rise,
                    false,
                    Some(if *nominal == 42 { 2 } else { 1 }),
                    "law 1; law 2; checklist 2",
                    "client/src/human_presence.rs:1593",
                ));
            } else if ri == 0 {
                // Court lip: a walking return exists only through a ramp.
            }
            if !back_jump[c]
                && !back_walk[c]
                && core::classify_rise(rise, apex(), 0) != core::StepClass::Blocked
            {
                // Reachable by an optional jump but still no route back: recorded by no_walk_return.
            }
        }
        // Forward reach of the shelf outside this riser from the court.
        let reached = outside.iter().filter(|&&c| fwd_walk[c]).count();
        let reached_jump = outside.iter().filter(|&&c| fwd_jump[c]).count();
        run.notes.push(format!(
            "forward|{pl}|{re}|{pr}|{ring}: walk {reached}/64, walk+jump {reached_jump}/64"
        ));
    }

    // Court lip: angles whose inward step is opened by a ramp.
    let mut ramp_angles = Vec::new();
    for k in 0..SWEEP {
        let gk = grid_angle_for_sweep(k);
        let a = angle_of(gk);
        let rim = terrain::rim_radius(a.cos(), a.sin(), 0, plan);
        let ro = ring_near(&p, rim + PLAYER_TRUNK_RADIUS + 0.3);
        if p.grid.open[p.index[ro][gk]] && back_walk[p.index[ro][gk]] {
            ramp_angles.push(k);
        }
    }
    run.notes.push(format!(
        "court_lip_return_angles|{pl}|{re}|{pr}: {ramp_angles:?}"
    ));

    // Ramps open only the court lip: the court lip has walking returns at the
    // ramp angles, and no outer riser has any walking return.
    {
        let mut court_returns = 0;
        let mut outer_returns = 0;
        for (ri, _) in RISERS.iter().enumerate() {
            for k in 0..SWEEP {
                let gk = grid_angle_for_sweep(k);
                let a = angle_of(gk);
                let rim = terrain::rim_radius(a.cos(), a.sin(), ri, plan);
                let ro = ring_near(&p, rim + PLAYER_TRUNK_RADIUS + 0.3);
                let c = p.index[ro][gk];
                if p.grid.open[c] && back_walk[c] {
                    if ri == 0 {
                        court_returns += 1;
                    } else {
                        outer_returns += 1;
                    }
                }
            }
        }
        if court_returns > 0 && outer_returns == 0 {
            run.findings.push(finding(
                ["ramp_court_lip_only", pl, &re, pr, "42", "-", "-"],
                court_returns,
                false,
                Some(2),
                "law 2; checklist 2",
                "client/src/human_presence.rs:1612",
            ));
        }
    }

    // Moat split: shelf-1 outer band (66-70 m) cannot walk to shelf-1 inner band.
    if crate::water::water_shown(row.realm) {
        let inner_band = ring_near(&p, 46.0);
        let outer_band = ring_near(&p, 68.0);
        let seeds: Vec<usize> = (0..ANGLES)
            .map(|k| p.index[inner_band][k])
            .filter(|&c| p.grid.open[c])
            .collect();
        let from_inner = core::forward_reach(&p.grid, &seeds, Mode::WalkJump, apex());
        let split = (0..ANGLES)
            .filter(|&k| {
                let c = p.index[outer_band][k];
                p.grid.open[c] && !from_inner[c]
            })
            .count();
        if split > 0 {
            run.findings.push(finding(
                ["moat_split", pl, &re, pr, "48-66", "-", "shelf1"],
                split as i32,
                false,
                Some(4),
                "law 8; checklist 1",
                "client/src/human_presence.rs:1566",
            ));
        }
    }

    // Rescue covers shelf 1 only: outer shelves with no walking return and no rescue.
    for (ri, (_, ring)) in RISERS.iter().enumerate().skip(1) {
        let gk = grid_angle_for_sweep(8);
        let a = angle_of(gk);
        let rim = terrain::rim_radius(a.cos(), a.sin(), ri, plan);
        let ro = ring_near(&p, rim + PLAYER_TRUNK_RADIUS + 0.3);
        let c = p.index[ro][gk];
        if p.grid.open[c] && !back_walk[c] {
            run.findings.push(finding(
                ["rescue_shelf1_only", pl, &re, pr, ring, "-", "-"],
                0,
                false,
                Some(3),
                "law 1; checklist 2",
                "client/src/human_presence.rs:1701",
            ));
        }
    }

    // Outer arena on foot from the Sanctuary spawn.
    let arena = crate::endgame_arena::ARENA_CENTER;
    let ar = (arena[0] * arena[0] + arena[1] * arena[1]).sqrt();
    let ak = {
        let ang = arena[1].atan2(arena[0]).rem_euclid(std::f32::consts::TAU);
        ((ang / std::f32::consts::TAU * ANGLES as f32).round() as usize) % ANGLES
    };
    let ac = p.index[ring_near(&p, ar)][ak];
    if !fwd_walk[ac] {
        run.findings.push(finding(
            ["arena_unreachable", pl, &re, pr, "-", "-", "endgame_arena"],
            core::mm(ar),
            false,
            None,
            "checklist 1",
            "client/src/endgame_arena.rs:47",
        ));
    } else {
        run.notes
            .push(format!("arena|{pl}|{re}|{pr}: reachable on foot"));
    }

    // Step classification of each riser on the drawn rim.
    for (ri, (nominal, ring)) in RISERS.iter().enumerate() {
        let mut worst = 0;
        for k in 0..SWEEP {
            let gk = grid_angle_for_sweep(k);
            let a = angle_of(gk);
            let rim = terrain::rim_radius(a.cos(), a.sin(), ri, plan);
            let (cx, cz) = (a.cos(), a.sin());
            let hi =
                terrain::walk_ground_offset(cx * (rim - 0.6), cz * (rim - 0.6), plan, row.realm);
            let lo =
                terrain::walk_ground_offset(cx * (rim + 0.6), cz * (rim + 0.6), plan, row.realm);
            worst = worst.max(core::mm(hi - lo));
        }
        let class = core::classify_rise(worst, apex(), core::TOP_TREAD_OFFSET_MM);
        run.notes.push(format!(
            "riser|{pl}|{re}|{pr}|{ring}: inward rise {worst} mm, class {} (nominal {nominal})",
            class.label()
        ));
    }

    // Bounds: the 860 m circular bound. Count shown meshes that stand on the
    // bound (centre within 3 m of the 859.7 m clamp) in the booted place.
    // Zero markers keeps the section 5 #12 entry, still suspected, because a
    // mesh count cannot settle visibility in play; a still would.
    let bound = terrain::SHELF_OUTER[terrain::SHELF_COUNT - 1] - PLAYER_TRUNK_RADIUS;
    let markers = bound_markers(row, preset, bound);
    run.notes.push(format!(
        "bound_markers|{pl}|{re}|{pr}|860: {markers} shown meshes within 3 m of the bound"
    ));
    if markers == 0 {
        run.findings.push(finding(
            ["bound_unmarked", pl, &re, pr, "860", "-", "outer_bound"],
            0,
            true,
            Some(12),
            "law 7; checklist 4",
            "client/src/climate_plane.rs:1745",
        ));
    }

    // Circular court (structural, one entry per realm).
    if preset == GraphicsPreset::Medium {
        run.findings.push(finding(
            ["circular_court", pl, &re, "all", "42", "-", "-"],
            0,
            false,
            Some(7),
            "law 9",
            "client/src/terrain.rs:40",
        ));
    }
    let _ = court;
}

fn bound_markers(row: MapRow, preset: GraphicsPreset, bound: f32) -> usize {
    type MarkerCache = BTreeMap<(u8, u8, u8), usize>;
    static CACHE: OnceLock<std::sync::Mutex<MarkerCache>> = OnceLock::new();
    let key = (row.place as u8, row.realm.unwrap_or(255), preset as u8);
    let cache = CACHE.get_or_init(Default::default);
    if let Some(&n) = cache.lock().unwrap().get(&key) {
        return n;
    }
    let meshes = crate::entity_policy::world_rules_shown_meshes(row.place, row.realm, preset);
    let n = meshes
        .iter()
        .filter(|(_, x, z)| ((x * x + z * z).sqrt() - bound).abs() <= 3.0)
        .count();
    cache.lock().unwrap().insert(key, n);
    n
}

fn square_checks(run: &mut Run, row: MapRow, preset: GraphicsPreset) {
    let s = build_square(row.place, row.realm, preset);
    let (pl, re, pr) = (
        place_name(row.place),
        realm_name(row.realm),
        preset_name(preset),
    );
    let (sx, sz) = spawn_xz(row.place);
    let mut start = square_cell(&s, sx, sz);
    if !s.grid.open[start] {
        // Nearest open cell to the spawn.
        let mut best = None;
        for c in 0..s.grid.len() {
            if s.grid.open[c] {
                let d = (s.xs[c].0 - sx).hypot(s.xs[c].1 - sz);
                if best.is_none_or(|(_, bd)| d < bd) {
                    best = Some((c, d));
                }
            }
        }
        if let Some((c, _)) = best {
            start = c;
        }
    }
    let fwd = core::forward_reach(&s.grid, &[start], Mode::Walk, apex());
    let back = core::reverse_reach(&s.grid, &[start], Mode::Walk, apex());
    let fwd_jump = core::forward_reach(&s.grid, &[start], Mode::WalkJump, apex());
    let back_jump = core::reverse_reach(&s.grid, &[start], Mode::WalkJump, apex());
    let open = s.grid.open.iter().filter(|&&o| o).count();
    let reached = fwd.iter().filter(|&&b| b).count();
    let returns = back.iter().filter(|&&b| b).count();
    let reached_jump = fwd_jump.iter().filter(|&&b| b).count();
    let returns_jump = back_jump.iter().filter(|&&b| b).count();
    run.notes.push(format!(
        "square|{pl}|{re}|{pr}: open {open}, forward {reached}, walking return {returns}, walk+jump forward {reached_jump}, walk+jump return {returns_jump}"
    ));
    // Pockets: open cells not reached from the spawn, grouped later as one row per place.
    if reached < open {
        run.findings.push(finding(
            ["unreachable_area", pl, &re, pr, "-", "-", "pockets"],
            (open - reached) as i32,
            false,
            None,
            "checklist 1",
            "client/src/collide.rs:70",
        ));
    }
    if preset == GraphicsPreset::Medium {
        run.findings.push(finding(
            ["flat_base", pl, &re, "all", "-", "-", "-"],
            0,
            false,
            Some(5),
            "checklist 3",
            "client/src/terrain.rs:242",
        ));
    }
}

/// Hard-surface test for one plant footprint against raw surface coordinates:
/// the stone plate plus rim, the arena pad, the court ramps, the lantern
/// plinths (1.15 m, as in sfc1), the forge and vein pads, and the homeland road.
fn hard_surface_hit(x: f32, z: f32, fp: f32) -> Option<&'static str> {
    let xz = Vec2::new(x, z);
    let outer = terrain::PLAY_HALF + crate::climate_plane::PLATE_EDGE_T;
    if (xz.abs() - Vec2::splat(outer)).max(Vec2::ZERO).length() <= fp {
        return Some("plate");
    }
    let arena = Vec2::from_array(crate::endgame_arena::ARENA_CENTER);
    if xz.distance(arena) <= crate::endgame_arena::ARENA_FLOOR_RADIUS + fp {
        return Some("arena");
    }
    if terrain::court_ramp_near(x, z, fp) {
        return Some("ramp");
    }
    for [lx, lz] in crate::hero_armour::SANCTUARY_LANTERN_SPOTS {
        if xz.distance(Vec2::new(lx, lz)) <= 1.15 + fp {
            return Some("lantern");
        }
    }
    for (c, pad) in crate::vegetation::sanctuary_prop_keepouts() {
        if xz.distance(c) < pad + fp {
            return Some("prop_pad");
        }
    }
    let road_x0 = crate::homeland::ROAD_START_X;
    let road_x1 = crate::homeland::GATE_SPOT[0];
    let cx = x.clamp(road_x0, road_x1);
    if Vec2::new(x - cx, z).length() <= crate::homeland::ROAD_HALF_WIDTH + fp {
        return Some("road");
    }
    None
}

/// Log half length used by sfc1 (stone_foliage_clear.rs:274).
const LOG_HALF_LEN: f32 = 1.15;

/// Hard-surface test for lantern plinth "skip", ignoring that lantern itself.
fn hard_surface_hit_except_lantern(x: f32, z: f32, fp: f32, skip: usize) -> Option<&'static str> {
    let xz = Vec2::new(x, z);
    for (i, [ox, oz]) in crate::hero_armour::SANCTUARY_LANTERN_SPOTS
        .iter()
        .enumerate()
    {
        if i != skip && xz.distance(Vec2::new(*ox, *oz)) <= 1.15 + fp {
            return Some("lantern");
        }
    }
    match hard_surface_hit(x, z, fp) {
        Some("lantern") => None,
        other => other,
    }
}

fn foliage_finding(run: &mut Run, pr: &str, subject: &str, fp: f32, source: &str) {
    run.findings.push(finding(
        [
            "foliage_hard_surface",
            "sanctuary",
            "none",
            pr,
            "-",
            "-",
            subject,
        ],
        core::mm(fp),
        false,
        None,
        "checklist 5",
        source,
    ));
}

/// Hard-surface foliage. The scattered field's raw coordinates, before the
/// placement filter (vegetation.rs:798, :802), are produced by private code
/// (scatter, Rng) and are not reachable from this test module, so the
/// scattered tufts, shrubs and trees are labelled partial. The authored raw
/// coordinates that are reachable are checked with their full footprint:
/// FIELD_TREES, YARD_TREE_SPOTS and the fallen logs.
fn foliage_checks(run: &mut Run, preset: GraphicsPreset) {
    let pr = preset_name(preset);
    let planters = crate::stone_foliage_clear::courtyard_tree_planters();
    let in_planter = |xz: Vec2| {
        planters
            .iter()
            .any(|q| xz.distance(Vec2::new(q.x, q.z)) <= q.soil_r + 0.05)
    };
    for (x, z, scale, _) in crate::vegetation::FIELD_TREES {
        let fp = crate::vegetation::footprint(crate::vegetation::VegKind::Tree, scale);
        if hard_surface_hit(x, z, fp).is_some() && !in_planter(Vec2::new(x, z)) {
            let subject = format!("field_tree@{},{}", core::mm(x), core::mm(z));
            foliage_finding(run, pr, &subject, fp, "client/src/vegetation.rs:40");
        }
    }
    for pos in crate::living_ecology::YARD_TREE_SPOTS {
        let fp = crate::vegetation::footprint(
            crate::vegetation::VegKind::Tree,
            crate::living_ecology::YARD_TREE_SCALE,
        );
        if hard_surface_hit(pos.x, pos.z, fp).is_some() && !in_planter(pos.xz()) {
            let subject = format!("yard_tree@{},{}", core::mm(pos.x), core::mm(pos.z));
            foliage_finding(run, pr, &subject, fp, "client/src/living_ecology.rs:214");
        }
    }
    use crate::living_ecology::{GROVE_EDGE_DECOR, GROVE_EDGE_ROCKS};
    for &(x, z, _) in &GROVE_EDGE_DECOR[GROVE_EDGE_ROCKS..] {
        if hard_surface_hit(x, z, LOG_HALF_LEN).is_some() {
            let subject = format!("log@{},{}", core::mm(x), core::mm(z));
            foliage_finding(
                run,
                pr,
                &subject,
                LOG_HALF_LEN,
                "client/src/living_ecology.rs:272",
            );
        }
    }
    // Lantern spots: each plinth (1.15 m) against the other hard surfaces.
    // A lantern stands on the plaza stone by design, so a plinth on the plate
    // is noted, not listed; a plinth overlapping the arena, a ramp, a prop
    // pad, the road or another plinth is listed.
    for (i, [lx, lz]) in crate::hero_armour::SANCTUARY_LANTERN_SPOTS
        .iter()
        .enumerate()
    {
        if let Some(what) = hard_surface_hit_except_lantern(*lx, *lz, 1.15, i) {
            if what == "plate" {
                run.notes.push(format!(
                    "lantern|sanctuary|none|{pr}|lantern{i}: plinth on the plaza plate (by design)"
                ));
            } else {
                let subject = format!("lantern{i}_on_{what}");
                foliage_finding(run, pr, &subject, 1.15, "client/src/hero_armour.rs:52");
            }
        }
    }
    if preset == GraphicsPreset::Mobile {
        run.partial.push(
            "partial|foliage_scattered|sanctuary: raw scattered plant coordinates before the placement filter are not reachable test-only; authored FIELD_TREES, yard trees and logs are checked with full footprints against plate, arena, ramps, lanterns, prop pads and road"
                .into(),
        );
    }
}

/// Clamp behaviour through the real clamp, shared::sim_step::clamp_plate_edge,
/// with the bounds locomotion uses (human_presence.rs:1538-1551): circular
/// 859.7 m in Sanctuary, square +/-27.7 m elsewhere. Samples inside must stay
/// put, samples outside must land on the bound, on 64 directions.
fn clamp_checks(run: &mut Run, row: MapRow, preset: GraphicsPreset) {
    let circular = terrain::terrace_shown(row.realm);
    let bound = if circular {
        terrain::SHELF_OUTER[terrain::SHELF_COUNT - 1] - PLAYER_TRUNK_RADIUS
    } else {
        terrain::PLAY_HALF - PLAYER_TRUNK_RADIUS
    };
    let mut bad = 0;
    for k in 0..64 {
        let a = std::f32::consts::TAU * k as f32 / 64.0;
        let (c, sn) = (a.cos(), a.sin());
        let inside = [c * bound * 0.5, sn * bound * 0.5];
        let (at, _) = shared::sim_step::clamp_plate_edge(inside, bound, circular);
        if (at[0] - inside[0]).abs() > 1e-3 || (at[1] - inside[1]).abs() > 1e-3 {
            bad += 1;
        }
        let outside = [c * (bound + 5.0) * 1.5, sn * (bound + 5.0) * 1.5];
        let (at, _) = shared::sim_step::clamp_plate_edge(outside, bound, circular);
        let on_bound = if circular {
            ((at[0] * at[0] + at[1] * at[1]).sqrt() - bound).abs() <= 1e-2
        } else {
            (at[0].abs().max(at[1].abs()) - bound).abs() <= 1e-2
                && at[0].abs() <= bound + 1e-3
                && at[1].abs() <= bound + 1e-3
        };
        if !on_bound {
            bad += 1;
        }
    }
    let (pl, re, pr) = (
        place_name(row.place),
        realm_name(row.realm),
        preset_name(preset),
    );
    run.notes.push(format!(
        "clamp|{pl}|{re}|{pr}: {} bound {} mm, 64 directions in and out, violations {bad}",
        if circular { "circular" } else { "square" },
        core::mm(bound)
    ));
    if bad > 0 {
        run.findings.push(finding(
            ["clamp_behaviour", pl, &re, pr, "-", "-", "-"],
            bad,
            false,
            None,
            "law 7",
            "shared/sim_step.rs:130",
        ));
    }
}

fn palette_checks(run: &mut Run) {
    let colours = [
        ("heartwood_log", crate::heartwood_lip::HEARTWOOD_LOG),
        ("heartwood_rib", crate::heartwood_lip::HEARTWOOD_RIB),
    ];
    for (name, c) in colours {
        if crate::climate_plane::is_brown_beige_family(c) {
            run.findings.push(finding(
                ["palette_brown", "heartwood", "2", "all", "-", "-", name],
                0,
                false,
                None,
                "checklist 5",
                "client/src/climate_plane.rs:2351",
            ));
        }
    }
}

fn collision_checks(run: &mut Run) {
    for (key, card) in crate::entity_policy::world_rules_known_gaps() {
        if card == "PROP-COLLIDE-1" {
            run.findings.push(finding(
                ["collision_gap", "heartwood", "2", "all", "-", "-", key],
                0,
                false,
                Some(15),
                "checklist 7",
                "client/src/entity_policy.rs:42",
            ));
        }
    }
}

fn landmark_checks(run: &mut Run) {
    // Partial: distance from the Sanctuary spawn and 64 court-rim samples to the
    // nearest physical landmark (ramps, forge, veins, homeland beacon).
    let mut marks: Vec<Vec2> = Vec::new();
    for a in terrain::COURT_RAMP_ANGLES {
        marks.push(Vec2::new(a.cos(), a.sin()) * terrain::COURT_RADIUS);
    }
    let f = crate::forge::SANCTUARY_FORGE_SPOT;
    marks.push(Vec2::new(f[0], f[1]));
    for v in crate::ore_vein::SANCTUARY_VEINS {
        marks.push(Vec2::new(v[0], v[1]));
    }
    let b = crate::homeland::BEACON_SPOT;
    marks.push(Vec2::new(b[0], b[1]));
    let mut worst = 0;
    for k in 0..SWEEP {
        let a = std::f32::consts::TAU * k as f32 / SWEEP as f32;
        let p = Vec2::new(a.cos(), a.sin()) * 70.0;
        let d = marks.iter().map(|m| m.distance(p)).fold(f32::MAX, f32::min);
        worst = worst.max(core::mm(d));
    }
    run.partial.push(format!(
        "partial|landmark_distance|sanctuary|none|all|70: farthest 64-angle sample to nearest listed landmark {worst} mm (sightlines not checked)"
    ));
    run.partial.push("partial|sanctuary_solids|sanctuary: tree trunks and props are not obstacles in the polar grid; clearance is sampled".into());
    run.partial
        .push("partial|resources|all: habitat tags missing (shared/biome_resources.rs:8)".into());
    run.partial.push(
        "partial|per_body_reach|all: one physics profile today; per-body waits for LOW-GRAV-JUMP-1"
            .into(),
    );
    run.partial.push("partial|clearance|sanctuary outer: coarse rings; pinch check (section 5 #13) stays suspected".into());
    run.partial
        .push("manual|stills: section 5 #8, #9, #10, #11 need stills; not checked here".into());
}

fn compute() -> Run {
    let mut run = Run::default();
    for preset in GraphicsPreset::ALL {
        for row in MAPS {
            if terrain::terrace_shown(row.realm) && row.place == PlaceId::Sanctuary {
                sanctuary_checks(&mut run, row, preset);
            } else {
                square_checks(&mut run, row, preset);
            }
        }
        foliage_checks(&mut run, preset);
        for row in MAPS {
            clamp_checks(&mut run, row, preset);
        }
    }
    palette_checks(&mut run);
    collision_checks(&mut run);
    landmark_checks(&mut run);
    // Realm reskins: five realms share one plate (structural, one entry).
    run.findings.push(finding(
        [
            "realm_reskin",
            "sanctuary",
            "all",
            "all",
            "-",
            "-",
            "five_realms",
        ],
        0,
        false,
        Some(6),
        "law 9",
        "client/src/terrain.rs:245",
    ));
    run.findings.sort_by(|a, b| a.id.cmp(&b.id));
    run.partial.sort();
    run.notes.sort();
    run
}

fn run() -> &'static Run {
    static RUN: OnceLock<Run> = OnceLock::new();
    RUN.get_or_init(compute)
}

pub(crate) fn report_text() -> String {
    render_full(run())
}

#[test]
fn wrc_report_matches_allowlist() {
    let r = run();
    let known = core::expand_known(known::KNOWN);
    let c = core::compare(
        &r.findings,
        &known,
        known::PINNED_TOTAL,
        known::PINNED_PER_CHECK,
    );
    if std::env::var_os("WRC_REPORT").is_some() {
        println!("{}", report_text());
        let counts = core::per_check(r.findings.iter().map(|f| &f.id));
        println!("counts: {counts:?} total {}", r.findings.len());
    }
    assert!(
        c.clean(),
        "WORLD-RULES-CHECK-1 allowlist mismatch:\n{}\n{}",
        c.describe(),
        report_text()
    );
}

fn render_full(r: &Run) -> String {
    let mut s = core::render_report(&r.findings);
    s.push_str("\n# partial and manual (never counted as a pass)\n");
    for p in &r.partial {
        s.push_str(p);
        s.push('\n');
    }
    s.push_str("\n# notes\n");
    for n in &r.notes {
        s.push_str(n);
        s.push('\n');
    }
    s
}

#[test]
fn wrc_report_is_byte_identical_across_two_runs() {
    let a = render_full(&compute());
    let b = render_full(&compute());
    assert!(!a.is_empty() && a.contains("# partial and manual"));
    assert_eq!(a.as_bytes(), b.as_bytes());
    assert_eq!(a, report_text());
}

#[test]
fn wrc_every_map_and_preset_is_checked() {
    let r = run();
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    for n in &r.notes {
        let parts: Vec<&str> = n.split('|').collect();
        if parts.len() > 3 {
            *seen
                .entry(format!(
                    "{}|{}|{}",
                    parts[1],
                    parts[2],
                    parts[3].split(':').next().unwrap_or("")
                ))
                .or_default() += 1;
        }
    }
    assert_eq!(MAPS.len() * GraphicsPreset::ALL.len(), 40);
    assert!(
        seen.len() >= 40,
        "checked {} map/preset rows: {seen:?}",
        seen.len()
    );
}

#[test]
fn wrc_expected_entries_are_present_or_explained() {
    let r = run();
    let has = |check: &str, ring: &str| {
        r.findings
            .iter()
            .any(|f| f.id.check == check && (ring == "*" || f.id.ring == ring))
    };
    for ring in ["70", "110", "165", "250"] {
        assert!(
            has("no_walk_return", ring),
            "expected one-way riser at {ring} m"
        );
    }
    assert!(has("moat_split", "48-66"), "expected moat split");
    assert!(
        has("rescue_shelf1_only", "*"),
        "expected rescue shelf-1 only"
    );
    assert!(has("collision_gap", "*"), "expected PROP-COLLIDE-1 gaps");
    assert!(
        r.findings
            .iter()
            .filter(|f| f.id.check == "bound_unmarked")
            .all(|f| f.suspected),
        "the 860 m bound stays suspected"
    );
}
