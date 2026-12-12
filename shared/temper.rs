//! Temper / Lumen / Ward types — MERCY_TEMPER_PROGRESSION T0 §4 / CARD H-2026-09-11-T1
//!
//! Slice T1: shared types + unit tests only. No client verb, no fabricator bind,
//! no satchel chrome. Fail temper → resting; never delete. Online grey.
//! Contact: info@Rathor.ai

use serde::{Deserialize, Serialize};

/// Feature gate for later slices (T2+). Hour 1–3 unchanged while false.
pub const TEMPER_LOOP_ENABLED: bool = true;

pub const TEMPER_MAX: u8 = 9;
pub const MERCY_VALENCE_FLOOR: f64 = 0.999;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ToolTier {
    Hands = 0,
    TendHook = 1,
    LaneCrateMk1 = 2,
    ClimatePick = 3,
    MendSpindle = 4,
    HarmonyLoom = 5,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WardKind {
    /// Turtle: reduce stress inflicted on wells (not PvP).
    Shell,
    /// Flow allocation feels cleaner (shorter recover).
    Current,
    /// Reserve mends a neighbour faster.
    Reserve,
    /// First-take contest stays fair (Mira path).
    Dawn,
    /// Embassy blueprint page chance (no mall).
    Book,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Lumen {
    pub index: u8,
    pub ward: Option<WardKind>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Lineage {
    /// Who tended / crafted. Not a market identity. Not a soul token.
    pub steward_label: String,
    pub restored_hex_at_craft: u32,
    pub proof_pack: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TemperedItem {
    pub id: u64,
    pub tier: ToolTier,
    /// 0..=TEMPER_MAX
    pub temper: u8,
    /// len == lumen_slots(temper) after successful apply
    pub lumens: Vec<Lumen>,
    /// true after failed temper; blocks next temper
    pub resting: bool,
    pub lineage: Lineage,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TemperError {
    ToolResting,
    AlreadyNine,
    NoEmptyLumen,
    /// Cannot extract harder from a stressed well.
    WellStressed,
}

pub fn lumen_slots(temper: u8) -> u8 {
    match temper {
        0..=2 => 0,
        3..=5 => 1,
        6..=8 => 2,
        9 => 3,
        _ => 0,
    }
}

pub fn can_temper(item: &TemperedItem) -> Result<(), TemperError> {
    if item.resting {
        return Err(TemperError::ToolResting);
    }
    if item.temper >= TEMPER_MAX {
        return Err(TemperError::AlreadyNine);
    }
    Ok(())
}

/// Failure never deletes the item — only sets `resting`.
pub fn apply_temper(item: &mut TemperedItem, success: bool) {
    if success {
        item.temper = (item.temper + 1).min(TEMPER_MAX);
        let want = lumen_slots(item.temper) as usize;
        while item.lumens.len() < want {
            item.lumens.push(Lumen {
                index: item.lumens.len() as u8,
                ward: None,
            });
        }
        item.resting = false;
    } else {
        item.resting = true;
    }
}

pub fn seat_ward(item: &mut TemperedItem, ward: WardKind) -> Result<(), TemperError> {
    let slot = item
        .lumens
        .iter_mut()
        .find(|l| l.ward.is_none())
        .ok_or(TemperError::NoEmptyLumen)?;
    slot.ward = Some(ward);
    Ok(())
}

pub fn unseat_ward(item: &mut TemperedItem, index: u8) -> Option<WardKind> {
    item.lumens
        .iter_mut()
        .find(|l| l.index == index)
        .and_then(|l| l.ward.take())
}

/// Temper copy refuses mall / P2W / gold / Market / cash-shop potency language.
pub fn temper_copy_is_honest(s: &str) -> bool {
    let low = s.to_lowercase();
    !low.contains("gold")
        && !low.contains("mall")
        && !low.contains("p2w")
        && !low.contains("pay to win")
        && !low.contains("cash shop")
        && !low.contains("cash-shop")
        && !low.contains("market")
        && !low.contains("nft")
        && !low.contains("price")
        && !low.contains("sell")
}

impl TemperedItem {
    /// Hands-tier blank tool: temper 0, no lumens. Hour 1 path unchanged.
    pub fn hands(id: u64, steward_label: impl Into<String>) -> Self {
        Self {
            id,
            tier: ToolTier::Hands,
            temper: 0,
            lumens: Vec::new(),
            resting: false,
            lineage: Lineage {
                steward_label: steward_label.into(),
                restored_hex_at_craft: 0,
                proof_pack: false,
            },
        }
    }

    /// Short satchel-facing label used by honesty tests (display is T3).
    pub fn temper_line(&self) -> String {
        let slots = lumen_slots(self.temper);
        let seated = self.lumens.iter().filter(|l| l.ward.is_some()).count();
        if self.resting {
            format!("+{} · resting", self.temper)
        } else {
            format!("+{} · Lumen {}/{}", self.temper, seated, slots)
        }
    }
}

// --- CARD LOOT-LEGIBLE-1 — shown standing, named finds, vendor law ---------

/// Shown standing of a tool, read from Temper `+N` and Lumen `a/b` only (F2).
/// Ward kind is a label, never a number. No roll.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Standing {
    Worn,
    Kept,
    Proven,
    Storied,
}

/// Pure standing fn. Out-of-range `+N` reads as 0, mirroring `lumen_slots`.
pub fn shown_standing(temper: u8, seated: u8, slots: u8) -> Standing {
    let n = if temper > TEMPER_MAX { 0 } else { temper };
    match n + seated.min(slots) {
        0..=2 => Standing::Worn,
        3..=5 => Standing::Kept,
        6..=8 => Standing::Proven,
        _ => Standing::Storied,
    }
}

/// One colour-blind-legible face per standing: word, shape, plain sRGB (F6).
/// PROPOSAL for COURT; Sherif may veto. In-game only.
pub struct StandingFace {
    pub standing: Standing,
    pub word: &'static str,
    pub shape: &'static str,
    pub rgb: [f32; 3],
}

pub const STANDING_FACES: [StandingFace; 4] = [
    StandingFace { standing: Standing::Worn, word: "Worn", shape: "dot", rgb: [0.42, 0.40, 0.38] },
    StandingFace { standing: Standing::Kept, word: "Kept", shape: "triangle", rgb: [0.36, 0.62, 0.86] },
    StandingFace { standing: Standing::Proven, word: "Proven", shape: "diamond", rgb: [0.92, 0.70, 0.30] },
    StandingFace { standing: Standing::Storied, word: "Storied", shape: "star", rgb: [1.0, 0.97, 0.86] },
];

/// WCAG relative luminance (piecewise sRGB at 0.04045, Rec.709 weights). Approximate;
/// no colour-vision simulation is claimed.
pub fn standing_luminance(rgb: [f32; 3]) -> f32 {
    let lin = |c: f32| if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) };
    0.2126 * lin(rgb[0]) + 0.7152 * lin(rgb[1]) + 0.0722 * lin(rgb[2])
}

/// One named find (F5): one card, not a table. No weights, no odds.
pub struct NamedFind {
    pub name: &'static str,
    pub sentence: &'static str,
    pub role: &'static str,
    pub temper: u8,
    pub seated: u8,
    pub ward: Option<WardKind>,
}

impl NamedFind {
    pub fn standing(&self) -> Standing {
        self.standing_at(0)
    }
    /// LOOT-FIND-TEMPER-1 — the standing once `lift` Temper has been added to this find, `+N` capped at `TEMPER_MAX`; seats stay as
    /// they are. Never lower than `standing()`; `standing_at(0)` is `standing()`.
    pub fn standing_at(&self, lift: u8) -> Standing {
        let t = self.temper.saturating_add(lift).min(TEMPER_MAX);
        shown_standing(t, self.seated, lumen_slots(t))
    }
}

/// Named finds, PROPOSAL for COURT. Drop weighting belongs to LOOT-DROPS-1.
pub const NAMED_FINDS: [NamedFind; 6] = [
    NamedFind { name: "Yard-Worn Tend Hook", sentence: "It tended the first well this yard restored.", role: "tend", temper: 3, seated: 1, ward: Some(WardKind::Shell) },
    NamedFind { name: "Steady Climate Pick", sentence: "It holds the weather line while a well recovers.", role: "climate", temper: 4, seated: 0, ward: None },
    NamedFind { name: "Dawn-Fair Lane Crate", sentence: "It carries the first take and keeps the contest fair.", role: "carry", temper: 5, seated: 1, ward: Some(WardKind::Dawn) },
    NamedFind { name: "Neighbour's Mend Spindle", sentence: "It mends the well next door before its own.", role: "mend", temper: 6, seated: 1, ward: Some(WardKind::Reserve) },
    NamedFind { name: "Quiet Harmony Loom", sentence: "It weaves the week's tending into one calm pattern.", role: "weave", temper: 8, seated: 2, ward: Some(WardKind::Current) },
    NamedFind { name: "Bookkeeper's Hook", sentence: "It keeps an embassy page in its Lumen.", role: "record", temper: 9, seated: 3, ward: Some(WardKind::Book) },
];

/// Vendor law: anything a vendor ever offers stands strictly below every named
/// find. There is no conversion between finds, tools or any currency.
pub const VENDOR_STANDING_CEILING: Standing = Standing::Worn;

// --- CARD UPGRADE-STAKES-1 — inactive Bold/Careful upgrade meter ----------
// Rules from the PATSAGi councils' 1:25 AM ET ruling under Sherif's design
// delegation (not Sherif's own words); Sherif may veto. Earned materials only,
// a fail never loses the item or a Lumen, and a full meter guarantees the
// upgrade. Nothing outside tests reads these. The existing resting lock is
// banked as TEMPER-RESTING-FIX-1; binding cost to a real material is banked as
// UPGRADE-COST-WIRE-1.

/// Basis points in one whole: odds and rolls live in 0..10000.
pub const UPGRADE_BPS: u16 = 10_000;
/// Meter units for a guaranteed upgrade. Proposed word: "Progress".
pub const UPGRADE_METER_FULL: u16 = 6;
pub const UPGRADE_PROGRESS_WORD: &str = "Progress";

/// Player-picked stance per attempt. Proposed words: "Bold", "Careful".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpgradeStance {
    Bold,
    Careful,
}

impl UpgradeStance {
    pub const ALL: [UpgradeStance; 2] = [UpgradeStance::Bold, UpgradeStance::Careful];
    pub const fn word(self) -> &'static str {
        ["Bold", "Careful"][self as usize]
    }
    /// Odds per attempt in basis points.
    pub const fn odds_bps(self) -> u16 {
        [5_000, 2_500][self as usize]
    }
    /// Shown odds as a plain whole percent; equals the odds used.
    pub const fn odds_pct(self) -> u16 {
        self.odds_bps() / 100
    }
    /// Abstract earned-material units per attempt; spent from no stock here.
    pub const fn cost(self) -> u16 {
        [37, 30][self as usize]
    }
    /// Meter units a failed attempt adds.
    pub const fn fill(self) -> u16 {
        [2, 3][self as usize]
    }
    /// Most attempts to an upgrade: fails until the meter is full, then one sure attempt.
    pub const fn worst_case_attempts(self) -> u16 {
        UPGRADE_METER_FULL.div_ceil(self.fill()) + 1
    }
}

/// Upgrade meter, kept apart from `TemperedItem` so its saved shape is unchanged.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct UpgradeMeter {
    pub progress: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpgradeOutcome {
    /// Already at `TEMPER_MAX`; nothing spent.
    AtMax,
    /// Upgrade lands; the caller hands off as `apply_temper(item, true)`.
    Upgraded { cost: u16 },
    /// Materials spent, meter filled; the item is untouched.
    MeterFilled { cost: u16, progress: u16 },
}

/// One attempt with an injected roll in 0..10000. Never calls `can_temper` or
/// `apply_temper`, so a fail never sets `resting`.
pub fn attempt_upgrade(meter: &mut UpgradeMeter, item: &TemperedItem, stance: UpgradeStance, roll: u16) -> UpgradeOutcome {
    if item.temper >= TEMPER_MAX {
        return UpgradeOutcome::AtMax;
    }
    let cost = stance.cost();
    if meter.progress >= UPGRADE_METER_FULL || roll < stance.odds_bps() {
        meter.progress = 0;
        return UpgradeOutcome::Upgraded { cost };
    }
    meter.progress = (meter.progress + stance.fill()).min(UPGRADE_METER_FULL);
    UpgradeOutcome::MeterFilled { cost, progress: meter.progress }
}

/// Exact expected cost to an upgrade from an empty meter, as (numerator,
/// denominator): cost x sum over k < worst case of (1 - p)^k, scaled by 10000.
pub const fn upgrade_expected_cost(stance: UpgradeStance) -> (u128, u128) {
    let (w, q, b) = (stance.worst_case_attempts() as u32, (UPGRADE_BPS - stance.odds_bps()) as u128, UPGRADE_BPS as u128);
    let (mut k, mut num) = (0, 0u128);
    while k < w {
        num += q.pow(k) * b.pow(w - 1 - k);
        k += 1;
    }
    (stance.cost() as u128 * num, b.pow(w - 1))
}

const _: () = {
    let ((bn, bd), (cn, cd)) = (upgrade_expected_cost(UpgradeStance::Bold), upgrade_expected_cost(UpgradeStance::Careful));
    assert!(bn * cd == cn * bd);
    assert!(UpgradeStance::Bold.odds_bps() > UpgradeStance::Careful.odds_bps());
    assert!(UpgradeStance::Bold.cost() > UpgradeStance::Careful.cost());
    assert!(UpgradeStance::Bold.fill() < UpgradeStance::Careful.fill());
};

// --- CARD LOOT-LABEL-1 — label strictness filter (inactive) ----------------
// Cut-offs are the councils' design targets; Sherif may veto, and the words are
// proposals. The filter hides only a label, never an item, and nothing outside
// tests reads it. Banked: LOOT-LABEL-SAVE-1 (persist the choice),
// LOOT-LABEL-SHOW-1 (draw the label), READABILITY-2 (a production floor const).

/// How strict the label filter is. Default `All` hides no label.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LabelStrictness {
    #[default]
    All,
    Useful,
    Notable,
}

impl LabelStrictness {
    pub const ALL: [LabelStrictness; 3] = [
        LabelStrictness::All,
        LabelStrictness::Useful,
        LabelStrictness::Notable,
    ];
    pub const fn word(self) -> &'static str {
        match self {
            LabelStrictness::All => "All",
            LabelStrictness::Useful => "Useful",
            LabelStrictness::Notable => "Notable",
        }
    }
}

/// Whether a label of this standing shows. All: Worn and up. Useful: Kept and up.
/// Notable: Proven and up. Storied shows at every level. Explicit pairs, no Ord.
pub fn label_shown(s: Standing, l: LabelStrictness) -> bool {
    use LabelStrictness as L;
    use Standing as S;
    match (l, s) {
        (L::All, S::Worn | S::Kept | S::Proven | S::Storied) => true,
        (L::Useful, S::Kept | S::Proven | S::Storied) => true,
        (L::Useful, S::Worn) => false,
        (L::Notable, S::Proven | S::Storied) => true,
        (L::Notable, S::Worn | S::Kept) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hook(temper: u8) -> TemperedItem {
        let mut item = TemperedItem::hands(1, "stranger");
        item.tier = ToolTier::TendHook;
        item.temper = temper;
        let want = lumen_slots(temper) as usize;
        item.lumens = (0..want)
            .map(|i| Lumen {
                index: i as u8,
                ward: None,
            })
            .collect();
        item
    }

    #[test]
    fn lumen_slots_at_thresholds() {
        assert_eq!(lumen_slots(0), 0);
        assert_eq!(lumen_slots(2), 0);
        assert_eq!(lumen_slots(3), 1);
        assert_eq!(lumen_slots(5), 1);
        assert_eq!(lumen_slots(6), 2);
        assert_eq!(lumen_slots(8), 2);
        assert_eq!(lumen_slots(9), 3);
    }

    #[test]
    fn fail_temper_sets_resting_does_not_change_temper_or_drop() {
        let mut item = hook(2);
        let before = item.temper;
        apply_temper(&mut item, false);
        assert!(item.resting);
        assert_eq!(item.temper, before);
        assert_eq!(item.tier, ToolTier::TendHook);
        assert!(can_temper(&item).is_err());
        assert_eq!(can_temper(&item), Err(TemperError::ToolResting));
    }

    #[test]
    fn success_temper_opens_slots_and_never_exceeds_nine() {
        let mut item = hook(2);
        apply_temper(&mut item, true);
        assert_eq!(item.temper, 3);
        assert_eq!(item.lumens.len(), 1);
        assert!(!item.resting);

        item.temper = 8;
        item.lumens = (0..lumen_slots(8) as usize)
            .map(|i| Lumen {
                index: i as u8,
                ward: None,
            })
            .collect();
        apply_temper(&mut item, true);
        assert_eq!(item.temper, 9);
        assert_eq!(item.lumens.len(), 3);

        assert_eq!(can_temper(&item), Err(TemperError::AlreadyNine));
        apply_temper(&mut item, true);
        assert_eq!(item.temper, TEMPER_MAX);
        assert_eq!(item.lumens.len(), 3);
    }

    #[test]
    fn seat_ward_fails_when_full_unseat_returns_ward() {
        let mut item = hook(3);
        assert_eq!(item.lumens.len(), 1);
        seat_ward(&mut item, WardKind::Shell).expect("empty lumen");
        assert_eq!(item.lumens[0].ward, Some(WardKind::Shell));
        assert_eq!(
            seat_ward(&mut item, WardKind::Current),
            Err(TemperError::NoEmptyLumen)
        );
        assert_eq!(unseat_ward(&mut item, 0), Some(WardKind::Shell));
        assert_eq!(item.lumens[0].ward, None);
        assert_eq!(unseat_ward(&mut item, 0), None);
        assert_eq!(unseat_ward(&mut item, 9), None);
    }

    #[test]
    fn hands_tier_exists_temper_zero_no_lumens() {
        let item = TemperedItem::hands(42, "stranger");
        assert_eq!(item.tier, ToolTier::Hands);
        assert_eq!(item.temper, 0);
        assert!(item.lumens.is_empty());
        assert!(!item.resting);
        assert_eq!(lumen_slots(item.temper), 0);
        assert!(can_temper(&item).is_ok());
    }

    #[test]
    fn serde_round_trip_satchel_loadable() {
        let mut item = hook(6);
        seat_ward(&mut item, WardKind::Dawn).unwrap();
        let json = serde_json::to_string(&item).expect("serialize");
        let back: TemperedItem = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(back, item);
        assert_eq!(back.lumens.len(), 2);
        assert_eq!(back.lumens[0].ward, Some(WardKind::Dawn));
    }

    #[test]
    fn temper_loop_flag_enabled() {
        assert!(TEMPER_LOOP_ENABLED);
    }

    #[test]
    fn refuse_mall_p2w_gold_copy() {
        let hands_line = TemperedItem::hands(1, "stranger").temper_line();
        let honest = [
            "Tend Hook +3 · Lumen 1/1 · Ward: Shell",
            "Temper +1",
            "resting",
            "Shell Ward",
            hands_line.as_str(),
        ];
        for sample in &honest {
            assert!(temper_copy_is_honest(sample), "got {sample}");
        }
        let refuse = [
            "buy temper stone at the mall",
            "gold for +9",
            "P2W gem pack",
            "pay to win ward",
            "cash shop turtle",
            "list on Market",
            "NFT lineage soul",
        ];
        for sample in &refuse {
            assert!(!temper_copy_is_honest(sample), "should refuse {sample}");
        }
    }

    // --- CARD LOOT-LEGIBLE-1 -------------------------------------------------

    const WARDS: [Option<WardKind>; 6] = [None, Some(WardKind::Shell), Some(WardKind::Current), Some(WardKind::Reserve), Some(WardKind::Dawn), Some(WardKind::Book)];

    #[test]
    fn loot_legible_standing_reads_only_temper_and_lumen() {
        let mut last = Standing::Worn;
        for n in 0..=TEMPER_MAX {
            let s = shown_standing(n, 0, lumen_slots(n));
            assert!(s >= last, "monotonic in +N at {n}");
            last = s;
            for w in WARDS {
                let mut item = TemperedItem::hands(1, "t");
                item.temper = n;
                item.lumens = (0..lumen_slots(n)).map(|i| Lumen { index: i, ward: w }).collect();
                let seated = item.lumens.iter().filter(|l| l.ward.is_some()).count() as u8;
                let expect = if w.is_some() { lumen_slots(n) } else { 0 };
                assert_eq!(seated, expect);
                assert_eq!(shown_standing(n, seated, lumen_slots(n)), shown_standing(n, expect, lumen_slots(n)));
            }
        }
        assert_eq!(shown_standing(0, 0, 0), Standing::Worn);
        assert_eq!(shown_standing(TEMPER_MAX, 3, 3), Standing::Storied);
        assert_eq!(shown_standing(10, 0, 0), Standing::Worn, "out of range reads as 0");
        assert_eq!(shown_standing(255, 9, 0), Standing::Worn, "seated never exceeds slots");
    }

    #[test]
    fn loot_find_temper_standing_at_zero_is_standing_and_never_falls() {
        for f in NAMED_FINDS.iter() {
            assert_eq!(f.standing_at(0), shown_standing(f.temper, f.seated, lumen_slots(f.temper)), "{}", f.name);
            assert_eq!(f.standing_at(0), f.standing(), "{}", f.name);
            let ladder: Vec<Standing> = (0..=TEMPER_MAX).map(|l| f.standing_at(l)).collect();
            assert!(ladder.windows(2).all(|w| w[0] <= w[1]), "{} never falls: {ladder:?}", f.name);
            assert_eq!(f.standing_at(TEMPER_MAX), Standing::Storied, "{} tops out at Storied", f.name);
            assert_eq!(f.standing_at(255), Standing::Storied, "{} +255 is capped, not wrapped", f.name);
            assert_eq!(f.standing_at(TEMPER_MAX - f.temper), Standing::Storied, "{} reaches Storied at TEMPER_MAX", f.name);
        }
        let edge = NamedFind { name: "edge", sentence: "", role: "", temper: 2, seated: 0, ward: None };
        assert_eq!((edge.standing(), edge.standing_at(0), edge.standing_at(1)), (Standing::Worn, Standing::Worn, Standing::Kept), "+1 crosses a line");
        let pick = &NAMED_FINDS[1];
        assert_eq!((pick.temper, pick.seated, pick.standing()), (4, 0, Standing::Kept));
        assert_eq!((pick.standing_at(1), pick.standing_at(2), pick.standing_at(5)), (Standing::Kept, Standing::Proven, Standing::Storied));
    }

    #[test]
    fn loot_legible_named_finds_are_valid_unique_one_sentence() {
        assert!(NAMED_FINDS.len() <= 6);
        for (i, f) in NAMED_FINDS.iter().enumerate() {
            assert!(f.temper <= TEMPER_MAX && f.seated <= lumen_slots(f.temper), "{}", f.name);
            assert!(NAMED_FINDS[..i].iter().all(|g| g.name != f.name), "dup {}", f.name);
            let marks = f.sentence.chars().filter(|c| matches!(c, '.' | '!' | '?')).count();
            assert!(marks == 1 && f.sentence.ends_with('.'), "{}", f.sentence);
            assert!(!f.role.is_empty() && !f.role.contains(' '));
        }
    }

    #[test]
    fn loot_legible_vendor_ceiling_below_every_find() {
        let min = NAMED_FINDS.iter().map(NamedFind::standing).min().expect("finds");
        assert!(VENDOR_STANDING_CEILING < min, "{VENDOR_STANDING_CEILING:?} < {min:?}");
        assert_eq!(min, Standing::Kept);
        let src = include_str!("temper.rs").split("#[cfg(test)]").next().expect("prefix");
        for banned in ["fn convert", "fn exchange", "fn trade", "fn buy", "fn sell_"] {
            assert!(!src.contains(banned), "no conversion fn: {banned}");
        }
    }

    #[test]
    fn loot_legible_faces_distinct_word_shape_luminance() {
        for (i, a) in STANDING_FACES.iter().enumerate() {
            assert_eq!(a.standing as usize, i);
            for b in &STANDING_FACES[i + 1..] {
                assert_ne!(a.word, b.word);
                assert_ne!(a.shape, b.shape);
                let gap = (standing_luminance(a.rgb) - standing_luminance(b.rgb)).abs();
                assert!(gap >= 0.15, "{} vs {} luminance gap {gap}", a.word, b.word);
            }
        }
        assert!(standing_luminance([1.0, 1.0, 1.0]) > 0.999 && standing_luminance([0.0; 3]) == 0.0);
    }

    #[test]
    fn loot_legible_player_copy_is_honest_and_never_says_loot() {
        let mut copy: Vec<&str> = STANDING_FACES.iter().flat_map(|f| [f.word, f.shape]).collect();
        for f in &NAMED_FINDS {
            copy.extend([f.name, f.sentence, f.role]);
        }
        for s in copy {
            assert!(temper_copy_is_honest(s), "{s}");
            let low = s.to_lowercase();
            for w in ["loot", "gold", "market", "price", "vendor"] {
                assert!(!low.contains(w), "{s} says {w}");
            }
        }
    }

    #[test]
    fn upgrade_stakes_equal_expected_cost_exact() {
        let (bn, bd) = upgrade_expected_cost(UpgradeStance::Bold);
        let (cn, cd) = upgrade_expected_cost(UpgradeStance::Careful);
        // Bold: 37 x (1 + 1/2 + 1/4 + 1/8) = 69.375; Careful: 30 x (1 + 3/4 + 9/16) = 69.375.
        assert_eq!(bn * cd, cn * bd, "tolerance zero");
        assert_eq!((bn * 1000 / bd, cn * 1000 / cd), (69_375, 69_375));
        assert_eq!(UpgradeStance::ALL.map(|s| s.worst_case_attempts()), [4, 3]);
    }

    #[test]
    fn upgrade_stakes_fail_streak_never_rests_and_meter_guarantees() {
        for s in UpgradeStance::ALL {
            let (mut item, mut meter) = (hook(3), UpgradeMeter::default());
            let before = item.clone();
            for n in 1..s.worst_case_attempts() {
                let out = attempt_upgrade(&mut meter, &item, s, UPGRADE_BPS - 1);
                assert_eq!(out, UpgradeOutcome::MeterFilled { cost: s.cost(), progress: (n * s.fill()).min(UPGRADE_METER_FULL) });
                assert_eq!(item, before, "fail leaves item, Lumens and resting alone");
            }
            assert_eq!(meter.progress, UPGRADE_METER_FULL);
            assert_eq!(attempt_upgrade(&mut meter, &item, s, UPGRADE_BPS - 1), UpgradeOutcome::Upgraded { cost: s.cost() });
            apply_temper(&mut item, true);
            assert!(!item.resting && item.temper == 4 && meter.progress == 0);
        }
    }

    #[test]
    fn upgrade_stakes_roll_is_injected_and_max_is_refused() {
        for s in UpgradeStance::ALL {
            let mut meter = UpgradeMeter::default();
            assert_eq!(attempt_upgrade(&mut meter, &hook(0), s, s.odds_bps() - 1), UpgradeOutcome::Upgraded { cost: s.cost() });
            assert!(matches!(attempt_upgrade(&mut meter, &hook(0), s, s.odds_bps()), UpgradeOutcome::MeterFilled { .. }));
            let mut full = UpgradeMeter { progress: UPGRADE_METER_FULL };
            assert_eq!(attempt_upgrade(&mut full, &hook(TEMPER_MAX), s, 0), UpgradeOutcome::AtMax);
            assert_eq!(full.progress, UPGRADE_METER_FULL, "refusal spends nothing");
        }
    }

    #[test]
    fn upgrade_stakes_shown_odds_and_words_are_honest() {
        assert_eq!(UpgradeStance::ALL.map(|s| (s.word(), s.odds_pct())), [("Bold", 50), ("Careful", 25)]);
        assert!(UpgradeStance::ALL.iter().all(|s| s.odds_pct() * 100 == s.odds_bps()));
        for w in [UpgradeStance::Bold.word(), UpgradeStance::Careful.word(), UPGRADE_PROGRESS_WORD] {
            assert!(temper_copy_is_honest(w), "{w}");
        }
    }

    #[test]
    fn label_strictness_truth_table_is_pinned() {
        let st = [Standing::Worn, Standing::Kept, Standing::Proven, Standing::Storied];
        let table = LabelStrictness::ALL.map(|l| st.map(|s| label_shown(s, l)));
        assert_eq!(table, [[true, true, true, true], [false, true, true, true], [false, false, true, true]]);
    }

    #[test]
    fn label_strictness_stricter_is_subset_and_storied_always_shows() {
        let st = [Standing::Worn, Standing::Kept, Standing::Proven, Standing::Storied];
        for pair in LabelStrictness::ALL.windows(2) {
            assert!(st.iter().all(|&s| !label_shown(s, pair[1]) || label_shown(s, pair[0])), "{pair:?}");
        }
        assert!(LabelStrictness::ALL.iter().all(|&l| label_shown(Standing::Storied, l)));
        assert_eq!(LabelStrictness::default(), LabelStrictness::All);
        assert!(st.iter().all(|&s| label_shown(s, LabelStrictness::default())));
    }

    #[test]
    fn label_strictness_words_are_honest() {
        assert_eq!(LabelStrictness::ALL.map(|l| l.word()), ["All", "Useful", "Notable"]);
        for l in LabelStrictness::ALL {
            assert!(temper_copy_is_honest(l.word()) && !l.word().to_lowercase().contains("loot"), "{l:?}");
        }
    }

    // TEMPER-EDGE-TESTS-1
    const SLOT_TABLE: [u8; 13] = [0, 0, 0, 1, 1, 1, 2, 2, 2, 3, 0, 0, 0];

    /// TM1: slot counts for every temper, including out of range, and what the loop does with them.
    #[test]
    fn tm1_slots_table_and_temper_steps() {
        for (t, want) in SLOT_TABLE.iter().enumerate() {
            assert_eq!(lumen_slots(t as u8), *want, "temper {t}");
        }
        assert_eq!(
            lumen_slots(255),
            0,
            "out of range has no slots (a design gap: +10 would read as none)"
        );
        assert_eq!((TEMPER_MAX, TEMPER_LOOP_ENABLED), (9, true));
        assert_eq!(MERCY_VALENCE_FLOOR, 0.999);
        // can_temper: resting wins over a full item; 8 is open; 9 and above are full.
        let mut item = hook(9);
        assert_eq!(can_temper(&item), Err(TemperError::AlreadyNine));
        item.resting = true;
        assert_eq!(
            can_temper(&item),
            Err(TemperError::ToolResting),
            "resting is checked first"
        );
        for t in 0..TEMPER_MAX {
            assert_eq!(can_temper(&hook(t)), Ok(()), "temper {t}");
        }
        for t in [10u8, 200, 255] {
            let mut over = hook(0);
            over.temper = t;
            assert_eq!(
                can_temper(&over),
                Err(TemperError::AlreadyNine),
                "temper {t}"
            );
        }
        assert_ne!(TemperError::WellStressed, TemperError::ToolResting);
    }

    /// TM2: a success or failure changes only what it says it does.
    #[test]
    fn tm2_apply_temper_keeps_wards_and_never_shrinks() {
        // Success from +5 with a seated ward: slot 2 opens with index 1, the first ward stays.
        let mut item = hook(5);
        seat_ward(&mut item, WardKind::Reserve).unwrap();
        apply_temper(&mut item, true);
        assert_eq!(item.temper, 6);
        assert_eq!(
            item.lumens,
            vec![
                Lumen {
                    index: 0,
                    ward: Some(WardKind::Reserve)
                },
                Lumen {
                    index: 1,
                    ward: None
                }
            ]
        );
        // A success that crosses no line adds nothing.
        apply_temper(&mut item, true);
        assert_eq!((item.temper, item.lumens.len()), (7, 2));
        // A failure rests the tool and adds nothing; a second failure changes nothing more.
        let before = item.clone();
        apply_temper(&mut item, false);
        apply_temper(&mut item, false);
        assert_eq!(
            item,
            TemperedItem {
                resting: true,
                ..before.clone()
            }
        );
        // A success wakes it again.
        apply_temper(&mut item, true);
        assert_eq!((item.resting, item.temper), (false, 8));
        // The lumen list is never trimmed, even when it holds more than the slots call for.
        let mut extra = hook(3);
        extra.lumens = (0..3)
            .map(|i| Lumen {
                index: i,
                ward: None,
            })
            .collect();
        apply_temper(&mut extra, true);
        assert_eq!((extra.temper, extra.lumens.len()), (4, 3));
        // From nine a success stays at nine and keeps three lumens.
        let mut nine = hook(9);
        apply_temper(&mut nine, true);
        assert_eq!((nine.temper, nine.lumens.len()), (9, 3));
        // From a high out-of-range value the cap still holds.
        let mut high = hook(0);
        high.temper = 100;
        apply_temper(&mut high, true);
        assert_eq!(high.temper, TEMPER_MAX);
        assert_eq!(
            high.lumens.len(),
            3,
            "grows to the slots of the capped temper"
        );
        // A list that already holds the slots the new temper wants is left as it is.
        let mut odd = hook(0);
        odd.temper = 2;
        odd.lumens = vec![Lumen {
            index: 0,
            ward: None,
        }];
        apply_temper(&mut odd, true);
        assert_eq!(
            odd.lumens.len(),
            1,
            "already holds the one slot temper 3 wants"
        );
    }

    /// TM3: seating fills the first empty lumen in list order; unseating goes by the lumen's own index.
    #[test]
    fn tm3_seat_and_unseat_by_index() {
        let mut item = hook(9);
        for w in [WardKind::Shell, WardKind::Current, WardKind::Reserve] {
            seat_ward(&mut item, w).unwrap();
        }
        assert_eq!(
            item.lumens.iter().map(|l| l.ward).collect::<Vec<_>>(),
            [
                Some(WardKind::Shell),
                Some(WardKind::Current),
                Some(WardKind::Reserve)
            ]
        );
        assert_eq!(
            seat_ward(&mut item, WardKind::Dawn),
            Err(TemperError::NoEmptyLumen)
        );
        // Unseat the middle one: the others stay, and the next seat fills the hole.
        assert_eq!(unseat_ward(&mut item, 1), Some(WardKind::Current));
        assert_eq!(item.lumens[0].ward, Some(WardKind::Shell));
        assert_eq!(item.lumens[2].ward, Some(WardKind::Reserve));
        assert_eq!(unseat_ward(&mut item, 1), None, "already empty");
        seat_ward(&mut item, WardKind::Book).unwrap();
        assert_eq!(item.lumens[1].ward, Some(WardKind::Book));
        // No lumens, no seat.
        assert_eq!(
            seat_ward(&mut hook(2), WardKind::Shell),
            Err(TemperError::NoEmptyLumen)
        );
        // The index is the lumen's own field, not its position in the list.
        let mut odd = hook(0);
        odd.lumens = vec![
            Lumen {
                index: 5,
                ward: Some(WardKind::Dawn),
            },
            Lumen {
                index: 7,
                ward: Some(WardKind::Book),
            },
        ];
        assert_eq!(unseat_ward(&mut odd, 1), None, "position 1 is not index 1");
        assert_eq!(unseat_ward(&mut odd, 7), Some(WardKind::Book));
        assert_eq!(odd.lumens[0].ward, Some(WardKind::Dawn));
        assert_eq!(unseat_ward(&mut odd, 5), Some(WardKind::Dawn));
    }

    /// TM4: the temper line, the hands item and the wire names.
    #[test]
    fn tm4_temper_line_hands_and_wire_names() {
        assert_eq!(TemperedItem::hands(1, "x").temper_line(), "+0 · Lumen 0/0");
        assert_eq!(hook(3).temper_line(), "+3 · Lumen 0/1");
        let mut one = hook(3);
        seat_ward(&mut one, WardKind::Shell).unwrap();
        assert_eq!(one.temper_line(), "+3 · Lumen 1/1");
        let mut nine = hook(9);
        seat_ward(&mut nine, WardKind::Shell).unwrap();
        seat_ward(&mut nine, WardKind::Dawn).unwrap();
        assert_eq!(nine.temper_line(), "+9 · Lumen 2/3");
        // Resting hides the lumen count, seated or not.
        nine.resting = true;
        assert_eq!(nine.temper_line(), "+9 · resting");
        assert_eq!(
            TemperedItem {
                resting: true,
                ..hook(4)
            }
            .temper_line(),
            "+4 · resting"
        );
        // The count of seated wards is not clamped to the slots (a design gap, pinned).
        let mut crowded = hook(3);
        crowded.lumens = (0..3)
            .map(|i| Lumen {
                index: i,
                ward: Some(WardKind::Shell),
            })
            .collect();
        assert_eq!(crowded.temper_line(), "+3 · Lumen 3/1");
        // The hands item.
        let h = TemperedItem::hands(42, String::from("Ada"));
        assert_eq!(
            (h.id, h.tier, h.temper, h.resting),
            (42, ToolTier::Hands, 0, false)
        );
        assert_eq!(
            h.lineage,
            Lineage {
                steward_label: "Ada".into(),
                restored_hex_at_craft: 0,
                proof_pack: false
            }
        );
        // Tier ids and wire names.
        let tiers = [
            ToolTier::Hands,
            ToolTier::TendHook,
            ToolTier::LaneCrateMk1,
            ToolTier::ClimatePick,
            ToolTier::MendSpindle,
            ToolTier::HarmonyLoom,
        ];
        for (i, t) in tiers.iter().enumerate() {
            assert_eq!(*t as usize, i);
        }
        assert_eq!(
            serde_json::to_string(&ToolTier::LaneCrateMk1).unwrap(),
            "\"LaneCrateMk1\""
        );
        assert_eq!(serde_json::to_string(&WardKind::Book).unwrap(), "\"Book\"");
        assert_eq!(
            serde_json::to_string(&Lumen {
                index: 2,
                ward: None
            })
            .unwrap(),
            r#"{"index":2,"ward":null}"#
        );
    }

    /// TM5: the copy guard, one banned word at a time, in any case and inside longer words.
    #[test]
    fn tm5_copy_guard_per_word() {
        for (s, honest) in [
            ("", true),
            ("Temper +1", true),
            ("gold", false),
            ("GOLD", false),
            ("mall", false),
            ("p2w", false),
            ("P2W", false),
            ("pay to win", false),
            ("Pay To Win", false),
            ("pay-to-win", true),
            ("cash shop", false),
            ("cash-shop", false),
            ("Cash-Shop", false),
            ("cashshop", true),
            ("market", false),
            ("Marketing", false),
            ("nft", false),
            ("price", false),
            ("Priceless", false),
            ("sell", false),
            ("Seller", false),
            // Substring matches catch ordinary words (a design gap, pinned).
            ("small", false),
            ("golden", false),
            ("shelf", true),
        ] {
            assert_eq!(temper_copy_is_honest(s), honest, "{s:?}");
        }
    }

    /// TM6: standing boundaries, the capped temper and the seated clamp.
    #[test]
    fn tm6_standing_boundaries() {
        for (t, seated, slots, want) in [
            (0, 0, 0, Standing::Worn),
            (1, 1, 0, Standing::Worn),
            (2, 0, 0, Standing::Worn),
            (2, 1, 1, Standing::Kept),
            (3, 0, 1, Standing::Kept),
            (5, 0, 1, Standing::Kept),
            (4, 1, 1, Standing::Kept),
            (5, 1, 1, Standing::Proven),
            (6, 0, 2, Standing::Proven),
            (8, 0, 2, Standing::Proven),
            (7, 1, 2, Standing::Proven),
            (7, 2, 2, Standing::Storied),
            (8, 1, 2, Standing::Storied),
            (9, 0, 3, Standing::Storied),
            (9, 3, 3, Standing::Storied),
            (10, 3, 3, Standing::Kept),
            (255, 0, 0, Standing::Worn),
        ] {
            assert_eq!(
                shown_standing(t, seated, slots),
                want,
                "temper {t} seated {seated} slots {slots}"
            );
        }
        // Seated wards past the slots do not count.
        assert_eq!(shown_standing(2, 200, 0), Standing::Worn);
        assert_eq!(shown_standing(2, 200, 1), Standing::Kept);
        // NamedFind standing and lift: the named finds' own standings, and a lift capped at nine.
        assert_eq!(
            NAMED_FINDS.map(|f| f.standing()),
            [
                Standing::Kept,
                Standing::Kept,
                Standing::Proven,
                Standing::Proven,
                Standing::Storied,
                Standing::Storied
            ]
        );
        assert_eq!(
            NAMED_FINDS.map(|f| (f.temper, f.seated)),
            [(3, 1), (4, 0), (5, 1), (6, 1), (8, 2), (9, 3)]
        );
        assert_eq!(
            NAMED_FINDS.map(|f| f.name),
            [
                "Yard-Worn Tend Hook",
                "Steady Climate Pick",
                "Dawn-Fair Lane Crate",
                "Neighbour's Mend Spindle",
                "Quiet Harmony Loom",
                "Bookkeeper's Hook"
            ]
        );
        assert_eq!(
            NAMED_FINDS.map(|f| f.ward),
            [
                Some(WardKind::Shell),
                None,
                Some(WardKind::Dawn),
                Some(WardKind::Reserve),
                Some(WardKind::Current),
                Some(WardKind::Book)
            ]
        );
        // A lift reads the lifted temper's own slots: +1 on the pick opens its first Lumen, which stays empty.
        let pick = &NAMED_FINDS[1];
        assert_eq!(pick.standing_at(0), Standing::Kept);
        assert_eq!(pick.standing_at(1), Standing::Kept);
        assert_eq!(pick.standing_at(2), Standing::Proven);
        assert_eq!(pick.standing_at(255), Standing::Storied, "a huge lift is capped at nine");
        // The vendor ceiling and the faces.
        assert_eq!(VENDOR_STANDING_CEILING, Standing::Worn);
        assert_eq!(
            STANDING_FACES.map(|f| (f.word, f.shape)),
            [
                ("Worn", "dot"),
                ("Kept", "triangle"),
                ("Proven", "diamond"),
                ("Storied", "star")
            ]
        );
        assert_eq!(STANDING_FACES[0].rgb, [0.42, 0.40, 0.38]);
        assert_eq!(STANDING_FACES[3].rgb, [1.0, 0.97, 0.86]);
        // Luminance: black, white, each channel's weight, and both sides of the curve's knee.
        let near = |a: f32, b: f32| (a - b).abs() < 1e-4;
        assert_eq!(standing_luminance([0.0; 3]), 0.0);
        assert!(near(standing_luminance([1.0; 3]), 1.0));
        assert!(near(standing_luminance([1.0, 0.0, 0.0]), 0.2126));
        assert!(near(standing_luminance([0.0, 1.0, 0.0]), 0.7152));
        assert!(near(standing_luminance([0.0, 0.0, 1.0]), 0.0722));
        assert!(
            near(standing_luminance([0.04, 0.04, 0.04]), 0.04 / 12.92),
            "below the knee is linear"
        );
        assert!(
            near(standing_luminance([0.5; 3]), 0.2140),
            "above the knee is the 2.4 curve"
        );
        assert!(standing_luminance([0.05; 3]) > standing_luminance([0.04; 3]));
    }

    /// TM7: the upgrade meter at its edges, and the exact stakes numbers.
    #[test]
    fn tm7_upgrade_edges_and_stakes() {
        assert_eq!(
            (UPGRADE_BPS, UPGRADE_METER_FULL, UPGRADE_PROGRESS_WORD),
            (10_000, 6, "Progress")
        );
        assert_eq!(
            UpgradeStance::ALL,
            [UpgradeStance::Bold, UpgradeStance::Careful]
        );
        assert_eq!(
            UpgradeStance::ALL.map(|s| (s.word(), s.odds_bps(), s.cost(), s.fill())),
            [("Bold", 5_000, 37, 2), ("Careful", 2_500, 30, 3)]
        );
        assert_eq!(UpgradeStance::ALL.map(|s| s.worst_case_attempts()), [4, 3]);
        assert_eq!(
            upgrade_expected_cost(UpgradeStance::Bold),
            (37 * 1_875_000_000_000, 1_000_000_000_000)
        );
        assert_eq!(
            upgrade_expected_cost(UpgradeStance::Careful),
            (6_937_500_000, 100_000_000)
        );
        // A fail on a Bold run fills 2 a time, 2, 4, 6, and the next try wins whatever the roll.
        let item = hook(3);
        let mut m = UpgradeMeter::default();
        for want in [2u16, 4, 6] {
            assert_eq!(
                attempt_upgrade(&mut m, &item, UpgradeStance::Bold, 9_999),
                UpgradeOutcome::MeterFilled {
                    cost: 37,
                    progress: want
                }
            );
            assert_eq!(m.progress, want);
        }
        assert_eq!(
            attempt_upgrade(&mut m, &item, UpgradeStance::Bold, 9_999),
            UpgradeOutcome::Upgraded { cost: 37 }
        );
        assert_eq!(m, UpgradeMeter { progress: 0 });
        // A lucky roll also empties a part-filled meter.
        m.progress = 4;
        assert_eq!(
            attempt_upgrade(&mut m, &item, UpgradeStance::Bold, 0),
            UpgradeOutcome::Upgraded { cost: 37 }
        );
        assert_eq!(m.progress, 0);
        // The meter never passes full: 5 + 3 reads 6, and 6 pays out on a roll that would fail.
        let mut c = UpgradeMeter { progress: 5 };
        assert_eq!(
            attempt_upgrade(&mut c, &item, UpgradeStance::Careful, 9_999),
            UpgradeOutcome::MeterFilled {
                cost: 30,
                progress: 6
            }
        );
        assert_eq!(
            attempt_upgrade(&mut c, &item, UpgradeStance::Careful, 9_999),
            UpgradeOutcome::Upgraded { cost: 30 }
        );
        // The roll just under the odds wins and the odds themselves lose, for each stance.
        for s in UpgradeStance::ALL {
            let mut a = UpgradeMeter::default();
            assert_eq!(
                attempt_upgrade(&mut a, &item, s, s.odds_bps() - 1),
                UpgradeOutcome::Upgraded { cost: s.cost() }
            );
            assert_eq!(
                attempt_upgrade(&mut a, &item, s, s.odds_bps()),
                UpgradeOutcome::MeterFilled {
                    cost: s.cost(),
                    progress: s.fill()
                }
            );
        }
        // At the cap, and past it, nothing is spent or moved, even with a full meter and a winning roll.
        for t in [9u8, 10, 255] {
            let mut capped = hook(0);
            capped.temper = t;
            let mut full = UpgradeMeter { progress: 3 };
            assert_eq!(
                attempt_upgrade(&mut full, &capped, UpgradeStance::Bold, 0),
                UpgradeOutcome::AtMax,
                "temper {t}"
            );
            assert_eq!(full.progress, 3);
        }
        // Eight is still upgradable.
        assert_eq!(
            attempt_upgrade(
                &mut UpgradeMeter::default(),
                &hook(8),
                UpgradeStance::Bold,
                0
            ),
            UpgradeOutcome::Upgraded { cost: 37 }
        );
    }
}
