//! WORLD-RULES-CHECK-1 - engine-free map validator core.
//!
//! Pure data in, sorted findings out. Coordinates arrive as integer
//! millimetres, grids use integer cell indices, and every collection that
//! reaches the output is a sorted vector or a `BTreeMap`/`BTreeSet`. No clock,
//! no RNG and no hash-order iteration, so the same input gives byte-identical
//! output on every run (`docs/design/WORLD_RULES.md` section 6.2).
//!
//! Nothing in runtime code calls this module. The client builds snapshots in
//! its test-only adapter (`client/src/world_rules_check.rs`); a later seeded
//! instance generator can reuse the same checks (SEEDED-INSTANCES).

use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// Walk step limit, millimetres (WORLD_RULES law 2: 0.45 m).
pub const WALK_STEP_MM: i32 = 450;
/// Margin under the jump apex for an optional jump, millimetres (0.15 m).
pub const JUMP_MARGIN_MM: i32 = 150;
/// Known drawn top-tread offset of the court ramps, millimetres (0.015 m).
pub const TOP_TREAD_OFFSET_MM: i32 = 15;
/// Today's jump apex, millimetres: 6.62^2 / (2 * 18.0) = 1.217 m.
pub const TODAY_APEX_MM: i32 = 1217;

/// Metres to integer millimetres, rounded half away from zero.
pub fn mm(metres: f32) -> i32 {
    (metres * 1000.0).round() as i32
}

/// Jump apex in millimetres from jump speed and gravity (both m/s units).
pub fn apex_mm(jump_speed: f32, gravity: f32) -> i32 {
    mm(jump_speed * jump_speed / (2.0 * gravity))
}

/// How a rise is climbed (WORLD_RULES law 2). Mantle is a classification
/// only: no mantle movement exists, so mantle never becomes a graph edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum StepClass {
    /// No rise, or a drop.
    Level,
    /// Rise at most 0.45 m: walked.
    Walk,
    /// Rise at most apex - 0.15 m: optional jump.
    OptionalJump,
    /// Rise at most the apex: mantle (classification only).
    Mantle,
    /// Rise above the apex: cannot be climbed.
    Blocked,
}

impl StepClass {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Level => "level",
            Self::Walk => "walk",
            Self::OptionalJump => "optional_jump",
            Self::Mantle => "mantle",
            Self::Blocked => "blocked",
        }
    }
}

/// Classify a signed rise (positive = up) against an apex.
/// `offset_mm` is a known drawn offset that is allowed on top of each limit.
pub fn classify_rise(rise_mm: i32, apex_mm: i32, offset_mm: i32) -> StepClass {
    if rise_mm <= 0 {
        StepClass::Level
    } else if rise_mm <= WALK_STEP_MM + offset_mm {
        StepClass::Walk
    } else if rise_mm <= apex_mm - JUMP_MARGIN_MM + offset_mm {
        StepClass::OptionalJump
    } else if rise_mm <= apex_mm + offset_mm {
        StepClass::Mantle
    } else {
        StepClass::Blocked
    }
}

/// Movement model for one reachability pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Mode {
    /// Walking only: rises up to the walk step.
    Walk,
    /// Walking plus the optional jump: rises up to apex - 0.15 m.
    WalkJump,
}

/// A sampled map on integer cells. `height_mm[c]` is the walk height of
/// cell `c`; `open[c]` is false where the body cannot stand (moat, solid,
/// outside the bound). Edges are directed and built by the adapter, which
/// knows the lips, ramp sides and bounds of its map.
#[derive(Clone, Debug, Default)]
pub struct Grid {
    pub height_mm: Vec<i32>,
    pub open: Vec<bool>,
    /// Directed neighbours per cell, in a fixed order.
    pub next: Vec<Vec<u32>>,
}

impl Grid {
    pub fn len(&self) -> usize {
        self.height_mm.len()
    }

    pub fn is_empty(&self) -> bool {
        self.height_mm.is_empty()
    }

    /// Signed rise from `a` to `b`, millimetres.
    pub fn rise(&self, a: usize, b: usize) -> i32 {
        self.height_mm[b] - self.height_mm[a]
    }

    /// True when a body may move from `a` to `b` under `mode`.
    /// Drops are always allowed (falls are free); climbs follow law 2.
    pub fn passable(&self, a: usize, b: usize, mode: Mode, apex_mm: i32) -> bool {
        if !self.open[a] || !self.open[b] {
            return false;
        }
        let class = classify_rise(self.rise(a, b), apex_mm, 0);
        match mode {
            Mode::Walk => matches!(class, StepClass::Level | StepClass::Walk),
            Mode::WalkJump => !matches!(class, StepClass::Mantle | StepClass::Blocked),
        }
    }
}

/// Cells reachable from any seed by moving forward along passable edges.
pub fn forward_reach(grid: &Grid, seeds: &[usize], mode: Mode, apex_mm: i32) -> Vec<bool> {
    let mut seen = vec![false; grid.len()];
    let mut queue = VecDeque::new();
    for &s in seeds {
        if s < grid.len() && grid.open[s] && !seen[s] {
            seen[s] = true;
            queue.push_back(s);
        }
    }
    while let Some(c) = queue.pop_front() {
        for &n in &grid.next[c] {
            let n = n as usize;
            if !seen[n] && grid.passable(c, n, mode, apex_mm) {
                seen[n] = true;
                queue.push_back(n);
            }
        }
    }
    seen
}

/// Cells that can reach any seed by moving forward along passable edges
/// (reverse breadth-first search over the reversed edges).
pub fn reverse_reach(grid: &Grid, seeds: &[usize], mode: Mode, apex_mm: i32) -> Vec<bool> {
    let mut prev: Vec<Vec<u32>> = vec![Vec::new(); grid.len()];
    for (c, ns) in grid.next.iter().enumerate() {
        for &n in ns {
            prev[n as usize].push(c as u32);
        }
    }
    let mut seen = vec![false; grid.len()];
    let mut queue = VecDeque::new();
    for &s in seeds {
        if s < grid.len() && grid.open[s] && !seen[s] {
            seen[s] = true;
            queue.push_back(s);
        }
    }
    while let Some(c) = queue.pop_front() {
        for &p in &prev[c] {
            let p = p as usize;
            if !seen[p] && grid.passable(p, c, mode, apex_mm) {
                seen[p] = true;
                queue.push_back(p);
            }
        }
    }
    seen
}

/// Exact identity of one finding (PATHS section 3):
/// `check|place|realm|preset|ring|angle|subject`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Identity {
    pub check: String,
    pub place: String,
    pub realm: String,
    pub preset: String,
    pub ring: String,
    pub angle: String,
    pub subject: String,
}

impl Identity {
    pub fn new(parts: [&str; 7]) -> Self {
        Self {
            check: parts[0].into(),
            place: parts[1].into(),
            realm: parts[2].into(),
            preset: parts[3].into(),
            ring: parts[4].into(),
            angle: parts[5].into(),
            subject: parts[6].into(),
        }
    }

    pub fn key(&self) -> String {
        [
            &self.check,
            &self.place,
            &self.realm,
            &self.preset,
            &self.ring,
            &self.angle,
            &self.subject,
        ]
        .iter()
        .map(|s| s.as_str())
        .collect::<Vec<_>>()
        .join("|")
    }
}

/// One automated finding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub id: Identity,
    /// Measured value in millimetres where relevant (rise, distance), else 0.
    pub value_mm: i32,
    /// Suspected findings stay suspected until a run or a still settles them.
    pub suspected: bool,
    /// Finding number in `docs/design/WORLD_RULES.md` section 5, if any.
    pub finding: Option<u8>,
    /// Rule reference, for example `law 1` or `checklist 2`.
    pub rule: String,
    /// Source geometry, `path:line`.
    pub source: String,
}

/// One allowlist row. `presets` and `angles` are explicit lists; they are
/// expanded into exact identities before comparison. No wildcards.
#[derive(Clone, Debug)]
pub struct KnownRow {
    pub check: &'static str,
    pub place: &'static str,
    pub realm: &'static str,
    pub presets: &'static [&'static str],
    pub ring: &'static str,
    /// Explicit angle indices as text, or `["-"]`.
    pub angles: &'static [&'static str],
    pub subject: &'static str,
    /// Pinned measured value; a larger actual value is "worsened".
    pub value_mm: i32,
    pub suspected: bool,
}

/// An expanded allowlist entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Known {
    pub id: Identity,
    pub value_mm: i32,
    pub suspected: bool,
}

/// Expand compact rows into exact identities, sorted.
pub fn expand_known(rows: &[KnownRow]) -> Vec<Known> {
    let mut out = Vec::new();
    for r in rows {
        for p in r.presets {
            for a in r.angles {
                out.push(Known {
                    id: Identity::new([r.check, r.place, r.realm, p, r.ring, a, r.subject]),
                    value_mm: r.value_mm,
                    suspected: r.suspected,
                });
            }
        }
    }
    out.sort_by(|a, b| a.id.cmp(&b.id));
    out
}

/// Result of comparing actual findings with the allowlist.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Comparison {
    /// Actual failures missing from the allowlist.
    pub new: Vec<String>,
    /// Allowlist entries that no longer occur.
    pub stale: Vec<String>,
    /// Entries whose measured value grew, or whose suspected flag changed.
    pub worsened: Vec<String>,
    /// Identities listed twice on either side.
    pub duplicated: Vec<String>,
    /// Count mismatches: total and per check.
    pub counts: Vec<String>,
}

impl Comparison {
    pub fn clean(&self) -> bool {
        self.new.is_empty()
            && self.stale.is_empty()
            && self.worsened.is_empty()
            && self.duplicated.is_empty()
            && self.counts.is_empty()
    }

    pub fn describe(&self) -> String {
        let mut s = String::new();
        for (label, list) in [
            ("new", &self.new),
            ("stale (fixed, remove it)", &self.stale),
            ("worsened", &self.worsened),
            ("duplicated", &self.duplicated),
            ("counts", &self.counts),
        ] {
            for item in list {
                s.push_str(label);
                s.push_str(": ");
                s.push_str(item);
                s.push('\n');
            }
        }
        s
    }
}

fn duplicates<'a>(ids: impl Iterator<Item = &'a Identity>) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let mut dup = BTreeSet::new();
    for id in ids {
        if !seen.insert(id.clone()) {
            dup.insert(id.key());
        }
    }
    dup.into_iter().collect()
}

/// Per-check counts of a set of identities.
pub fn per_check<'a>(ids: impl Iterator<Item = &'a Identity>) -> BTreeMap<String, usize> {
    let mut m = BTreeMap::new();
    for id in ids {
        *m.entry(id.check.clone()).or_insert(0) += 1;
    }
    m
}

/// Exact comparison of actual findings against the expanded allowlist.
/// `pinned_total` and `pinned_per_check` are the committed counts.
pub fn compare(
    actual: &[Finding],
    known: &[Known],
    pinned_total: usize,
    pinned_per_check: &[(&str, usize)],
) -> Comparison {
    let mut c = Comparison {
        duplicated: duplicates(actual.iter().map(|f| &f.id)),
        ..Comparison::default()
    };
    for d in duplicates(known.iter().map(|k| &k.id)) {
        c.duplicated.push(format!("allowlist {d}"));
    }
    let kmap: BTreeMap<&Identity, &Known> = known.iter().map(|k| (&k.id, k)).collect();
    let amap: BTreeMap<&Identity, &Finding> = actual.iter().map(|f| (&f.id, f)).collect();
    for f in actual {
        match kmap.get(&f.id) {
            None => c
                .new
                .push(format!("{} value {} mm", f.id.key(), f.value_mm)),
            Some(k) => {
                if f.value_mm > k.value_mm {
                    c.worsened.push(format!(
                        "{} value {} mm > pinned {} mm",
                        f.id.key(),
                        f.value_mm,
                        k.value_mm
                    ));
                }
                if f.suspected != k.suspected {
                    c.worsened.push(format!(
                        "{} suspected {} but pinned {}",
                        f.id.key(),
                        f.suspected,
                        k.suspected
                    ));
                }
            }
        }
    }
    for k in known {
        if !amap.contains_key(&k.id) {
            c.stale.push(k.id.key());
        }
    }
    if known.len() != pinned_total {
        c.counts.push(format!(
            "allowlist holds {} entries, pinned total {pinned_total}",
            known.len()
        ));
    }
    let kc = per_check(known.iter().map(|k| &k.id));
    let pinned: BTreeMap<&str, usize> = pinned_per_check.iter().copied().collect();
    let names: BTreeSet<&str> = kc
        .keys()
        .map(|s| s.as_str())
        .chain(pinned.keys().copied())
        .collect();
    for n in names {
        let a = kc.get(n).copied().unwrap_or(0);
        let p = pinned.get(n).copied().unwrap_or(0);
        if a != p {
            c.counts.push(format!("{n}: allowlist {a}, pinned {p}"));
        }
    }
    c.new.sort();
    c.stale.sort();
    c.worsened.sort();
    c
}

/// Circle overlap: distance between centres is less than the radius sum.
pub fn discs_overlap(a: (i32, i32), ra: i32, b: (i32, i32), rb: i32) -> bool {
    let (dx, dz) = ((a.0 - b.0) as i64, (a.1 - b.1) as i64);
    let rr = (ra + rb) as i64;
    dx * dx + dz * dz < rr * rr
}

/// Distance between two points, millimetres, rounded.
pub fn dist_mm(a: (i32, i32), b: (i32, i32)) -> i32 {
    let (dx, dz) = ((a.0 - b.0) as f64, (a.1 - b.1) as f64);
    (dx * dx + dz * dz).sqrt().round() as i32
}

/// Sorted findings rendered as a readable report, one row per identity.
pub fn render_report(findings: &[Finding]) -> String {
    let mut rows: Vec<&Finding> = findings.iter().collect();
    rows.sort_by(|a, b| a.id.cmp(&b.id).then(a.value_mm.cmp(&b.value_mm)));
    let mut s = String::from("identity | value_mm | status | finding | rule | source\n");
    for f in rows {
        s.push_str(&format!(
            "{} | {} | {} | {} | {} | {}\n",
            f.id.key(),
            f.value_mm,
            if f.suspected {
                "suspected"
            } else {
                "confirmed"
            },
            f.finding.map_or("-".to_string(), |n| format!("#{n}")),
            f.rule,
            f.source
        ));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line_grid(heights: &[i32]) -> Grid {
        let n = heights.len();
        let next = (0..n)
            .map(|i| {
                let mut v = Vec::new();
                if i > 0 {
                    v.push((i - 1) as u32);
                }
                if i + 1 < n {
                    v.push((i + 1) as u32);
                }
                v
            })
            .collect();
        Grid {
            height_mm: heights.to_vec(),
            open: vec![true; n],
            next,
        }
    }

    fn f(parts: [&str; 7], value_mm: i32) -> Finding {
        Finding {
            id: Identity::new(parts),
            value_mm,
            suspected: false,
            finding: None,
            rule: "law 1".into(),
            source: "x.rs:1".into(),
        }
    }

    #[test]
    fn wrc_classify_rise_follows_law_2() {
        let apex = apex_mm(6.62, 18.0);
        assert_eq!(apex, TODAY_APEX_MM);
        assert_eq!(classify_rise(0, apex, 0), StepClass::Level);
        assert_eq!(classify_rise(-1500, apex, 0), StepClass::Level);
        assert_eq!(classify_rise(345, apex, 0), StepClass::Walk);
        assert_eq!(classify_rise(450, apex, 0), StepClass::Walk);
        assert_eq!(classify_rise(451, apex, 0), StepClass::OptionalJump);
        assert_eq!(classify_rise(1067, apex, 0), StepClass::OptionalJump);
        assert_eq!(classify_rise(1200, apex, 0), StepClass::Mantle);
        assert_eq!(classify_rise(1500, apex, 0), StepClass::Blocked);
        assert_eq!(
            classify_rise(465, apex, TOP_TREAD_OFFSET_MM),
            StepClass::Walk
        );
    }

    #[test]
    fn wrc_forward_and_reverse_differ_on_a_one_way_drop() {
        // Cells 0,1 high; cell 2 low by 1.5 m; cell 3 low.
        let g = line_grid(&[0, 0, -1500, -1500]);
        let fwd = forward_reach(&g, &[0], Mode::Walk, TODAY_APEX_MM);
        assert_eq!(fwd, vec![true, true, true, true], "drops are free");
        let back = reverse_reach(&g, &[0], Mode::Walk, TODAY_APEX_MM);
        assert_eq!(
            back,
            vec![true, true, false, false],
            "no walking return up 1.5 m"
        );
        let jump = reverse_reach(&g, &[0], Mode::WalkJump, TODAY_APEX_MM);
        assert_eq!(
            jump,
            vec![true, true, false, false],
            "1.5 m is above the optional jump"
        );
    }

    #[test]
    fn wrc_walk_step_edges_are_two_way() {
        let g = line_grid(&[0, 345, 690]);
        assert_eq!(
            reverse_reach(&g, &[0], Mode::Walk, TODAY_APEX_MM),
            vec![true; 3]
        );
    }

    #[test]
    fn wrc_closed_cells_are_never_reached() {
        let mut g = line_grid(&[0, 0, 0]);
        g.open[1] = false;
        assert_eq!(
            forward_reach(&g, &[0], Mode::Walk, TODAY_APEX_MM),
            vec![true, false, false]
        );
    }

    const ALL5: &[&str] = &["mobile", "low", "medium", "high", "ultra"];

    fn known_fixture() -> Vec<Known> {
        expand_known(&[KnownRow {
            check: "no_walk_return",
            place: "sanctuary",
            realm: "none",
            presets: ALL5,
            ring: "70",
            angles: &["0", "1"],
            subject: "-",
            value_mm: 1500,
            suspected: false,
        }])
    }

    fn actual_fixture() -> Vec<Finding> {
        let mut v = Vec::new();
        for p in ALL5 {
            for a in ["0", "1"] {
                v.push(f(
                    ["no_walk_return", "sanctuary", "none", p, "70", a, "-"],
                    1500,
                ));
            }
        }
        v
    }

    const PINNED: &[(&str, usize)] = &[("no_walk_return", 10)];

    #[test]
    fn wrc_compare_exact_match_is_clean() {
        let c = compare(&actual_fixture(), &known_fixture(), 10, PINNED);
        assert!(c.clean(), "{}", c.describe());
    }

    #[test]
    fn wrc_compare_reports_a_new_failure() {
        let mut a = actual_fixture();
        a.push(f(
            [
                "no_walk_return",
                "sanctuary",
                "none",
                "low",
                "110",
                "5",
                "-",
            ],
            1600,
        ));
        let c = compare(&a, &known_fixture(), 10, PINNED);
        assert_eq!(c.new.len(), 1);
        assert!(c.stale.is_empty());
    }

    #[test]
    fn wrc_compare_reports_a_stale_entry() {
        let mut a = actual_fixture();
        a.pop();
        let c = compare(&a, &known_fixture(), 10, PINNED);
        assert_eq!(c.stale.len(), 1);
    }

    #[test]
    fn wrc_compare_reports_duplicates_on_either_side() {
        let mut a = actual_fixture();
        a.push(a[0].clone());
        let c = compare(&a, &known_fixture(), 10, PINNED);
        assert_eq!(c.duplicated.len(), 1);
        let mut k = known_fixture();
        k.push(k[0].clone());
        let c = compare(&actual_fixture(), &k, 10, PINNED);
        assert_eq!(c.duplicated.len(), 1);
    }

    #[test]
    fn wrc_compare_catches_a_swap_with_the_same_count() {
        let mut a = actual_fixture();
        a[0].id.angle = "9".into();
        let c = compare(&a, &known_fixture(), 10, PINNED);
        assert_eq!(a.len(), known_fixture().len());
        assert_eq!(c.new.len(), 1);
        assert_eq!(c.stale.len(), 1);
    }

    #[test]
    fn wrc_compare_reports_worsened_and_count_drift() {
        let mut a = actual_fixture();
        a[3].value_mm = 1600;
        let c = compare(&a, &known_fixture(), 10, PINNED);
        assert_eq!(c.worsened.len(), 1);
        let c = compare(&actual_fixture(), &known_fixture(), 11, PINNED);
        assert_eq!(c.counts.len(), 1);
        let c = compare(
            &actual_fixture(),
            &known_fixture(),
            10,
            &[("no_walk_return", 9)],
        );
        assert_eq!(c.counts.len(), 1);
    }

    #[test]
    fn wrc_report_is_sorted_and_byte_identical_across_runs() {
        let mut a = actual_fixture();
        a.reverse();
        let mut b = actual_fixture();
        b.rotate_left(3);
        let ra = render_report(&a);
        let rb = render_report(&b);
        assert_eq!(ra.as_bytes(), rb.as_bytes());
        let keys: Vec<&str> = ra.lines().skip(1).collect();
        let mut sorted = keys.clone();
        sorted.sort();
        assert_eq!(keys, sorted);
    }

    #[test]
    fn wrc_disc_overlap_and_distance() {
        assert!(discs_overlap((0, 0), 500, (900, 0), 500));
        assert!(!discs_overlap((0, 0), 500, (1000, 0), 500));
        assert_eq!(dist_mm((0, 0), (3000, 4000)), 5000);
        assert_eq!(mm(-1.4), -1400);
    }
}
