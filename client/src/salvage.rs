//! SALVAGE-1 — Salvage obsolete drops and crafted gear anywhere from unified Inventory (I).
//!
//! Sherif's Dec 18 rulings (6:52 PM ET & 7:29 PM ET t3280u) & LOOT-VALUE-1 §4:
//! - Salvage turns obsolete drops (Plain Blade +1 / +2) and surplus/obsolete crafted gear into
//!   useful supplies (Scrap and Bandages), yielding strictly less than crafting cost.
//! - High-quality items require a two-step double confirmation where Step 2 uses a visually
//!   distinct crimson/ruby warning style vs Step 1's standard regal purple/gold prompt.
//! - Optional persisted player setting (`salvage_double_confirm` in `powrush_settings.json`:
//!   HighQuality default / AllPlus / Off) tunes what triggers the second warning so heavy
//!   salvaging stays fast, satisfying, and never annoying.
//! - Zero greyed buttons: Salvage appears in Inventory only when a salvageable item is held.

use bevy::prelude::*;

use crate::forge::CraftedGear;
use crate::hunt_skin::{add_capped, Materials, BANDAGE, MATERIAL_CAP, SCRAP};
use crate::loot_plus::{drop_label, gear_display_name, LootPlusState};
use crate::ui_kit;

/// Player-configurable threshold for when salvage requires the two-step double confirmation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SalvageConfirmMode {
    /// Default: ordinary Plain Blade +1 salvages in 1 click; +2 drops and crafted/tempered gear
    /// require the visually distinct 2-step confirmation.
    #[default]
    HighQuality,
    /// Every salvageable item (including Plain Blade +1) requires 2-step confirmation.
    AllPlus,
    /// Fast 1-click salvage for all items (no second warning).
    Off,
}

impl SalvageConfirmMode {
    pub fn from_setting(raw: &str) -> Self {
        match shared::local_settings::canonical_salvage_double_confirm(raw).as_str() {
            "all_plus" => Self::AllPlus,
            "off" => Self::Off,
            _ => Self::HighQuality,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::HighQuality => "high_quality",
            Self::AllPlus => "all_plus",
            Self::Off => "off",
        }
    }

    pub const fn face(self) -> &'static str {
        match self {
            Self::HighQuality => "High quality",
            Self::AllPlus => "All +N",
            Self::Off => "Off",
        }
    }
}

/// Concrete item chosen for salvaging.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SalvageTarget {
    /// Carried Conquer Online-style +1 or +2 drop ("Plain Blade +1" / "Plain Blade +2").
    PlusDrop(u8),
    /// Owned crafted gear piece (e.g. "Forged Blade" or tempered "Forged Blade +3").
    Crafted {
        name: String,
        temper: u8,
        equipped: bool,
    },
}

impl SalvageTarget {
    /// Human-readable name shown in Step 1 and Step 2 confirmation prompts.
    pub fn display_name(&self) -> String {
        match self {
            Self::PlusDrop(tier) => drop_label(*tier),
            Self::Crafted { name, temper, .. } => gear_display_name(name, *temper),
        }
    }

    /// True for valuable/high-quality items (+2 drops, crafted gear, or any tempered +N item).
    /// Ordinary +1 fodder drops are low-tier so heavy salvaging stays fast under default settings.
    pub fn is_high_quality(&self) -> bool {
        match self {
            Self::PlusDrop(tier) => *tier >= 2,
            Self::Crafted { .. } => true,
        }
    }

    /// Whether this target requires two-step double confirmation under the player's setting.
    pub fn needs_double_confirm(&self, mode: SalvageConfirmMode) -> bool {
        match mode {
            SalvageConfirmMode::Off => false,
            SalvageConfirmMode::AllPlus => true,
            SalvageConfirmMode::HighQuality => self.is_high_quality(),
        }
    }
}

/// Useful supplies returned by salvaging one item (always strictly below crafting cost).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SalvageYield {
    pub scrap: u32,
    pub bandages: u32,
}

impl SalvageYield {
    /// Compact supply summary (e.g. "Scrap 1", "Scrap 2, Bandage 1").
    pub fn summary(self) -> String {
        match (self.scrap > 0, self.bandages > 0) {
            (true, true) => format!("{SCRAP} {}, {BANDAGE} {}", self.scrap, self.bandages),
            (true, false) => format!("{SCRAP} {}", self.scrap),
            (false, true) => format!("{BANDAGE} {}", self.bandages),
            (false, false) => String::new(),
        }
    }
}

/// Deterministic salvage yield table. Crafting Forged Blade costs 2 Ore + 1 Hide; salvage returns
/// Scrap and Bandages (never Ore/Hide) so no material-printing loop is possible.
pub fn salvage_yield(target: &SalvageTarget) -> SalvageYield {
    match target {
        SalvageTarget::PlusDrop(1) => SalvageYield { scrap: 1, bandages: 0 },
        SalvageTarget::PlusDrop(_) => SalvageYield { scrap: 2, bandages: 1 },
        SalvageTarget::Crafted { temper, .. } => SalvageYield {
            scrap: 1 + (u32::from(*temper) / 3).min(2),
            bandages: 1,
        },
    }
}

/// Crisp salvage toast ("Salvaged · Scrap 1" or "Salvaged · Scrap 2, Bandage 1", <=6 words, <=44 chars).
pub fn salvaged_line(y: SalvageYield) -> String {
    format!("Salvaged · {}", y.summary())
}

/// True for any SALVAGE-1 toast so clean/Minimal HUD keeps reward lines visible.
pub fn pulse_line_is_salvage(line: &str) -> bool {
    let Some(rest) = line.strip_prefix("Salvaged · ") else {
        return false;
    };
    !rest.is_empty() && (rest.contains(SCRAP) || rest.contains(BANDAGE))
}

/// Deterministic next salvage target, lowest-risk first:
/// 1. Plain Blade +1 (ordinary fodder)
/// 2. Plain Blade +2 (valuable +2 drop)
/// 3. Unequipped / surplus crafted gear
/// 4. Equipped crafted gear
pub fn next_salvage_target(
    crafted: Option<&CraftedGear>,
    plus: Option<&LootPlusState>,
) -> Option<SalvageTarget> {
    if let Some(p) = plus {
        if p.plus1_drops > 0 {
            return Some(SalvageTarget::PlusDrop(1));
        }
        if p.plus2_drops > 0 {
            return Some(SalvageTarget::PlusDrop(2));
        }
    }
    let crafted = crafted?;
    let equipped_name = crafted.equipped_name();
    // Prefer surplus/unequipped crafted gear before touching the currently equipped piece.
    for name in crafted.distinct_names() {
        let is_eq = equipped_name == Some(name);
        if !is_eq || crafted.count(name) > 1 {
            let temper = plus.map_or(0, |p| p.temper_of(name));
            return Some(SalvageTarget::Crafted {
                name: name.to_string(),
                temper,
                equipped: false,
            });
        }
    }
    if let Some(name) = equipped_name {
        let temper = plus.map_or(0, |p| p.temper_of(name));
        return Some(SalvageTarget::Crafted {
            name: name.to_string(),
            temper,
            equipped: true,
        });
    }
    None
}

/// Zero-greyed-buttons gate for Inventory's Salvage action.
pub fn can_salvage(crafted: Option<&CraftedGear>, plus: Option<&LootPlusState>) -> bool {
    next_salvage_target(crafted, plus).is_some()
}

/// Verifies a staged confirmation target is still carried by the player.
pub fn target_still_owned(
    target: &SalvageTarget,
    crafted: Option<&CraftedGear>,
    plus: Option<&LootPlusState>,
) -> bool {
    match target {
        SalvageTarget::PlusDrop(1) => plus.is_some_and(|p| p.plus1_drops > 0),
        SalvageTarget::PlusDrop(2) => plus.is_some_and(|p| p.plus2_drops > 0),
        SalvageTarget::PlusDrop(_) => false,
        SalvageTarget::Crafted { name, .. } => crafted.is_some_and(|c| c.count(name) > 0),
    }
}

/// Result of executing a salvage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SalvageOutcome {
    Salvaged(SalvageYield),
    InventoryFull,
    NothingToSalvage,
}

/// Consumes `target` and awards its supplies into `materials`.
/// If every yielded supply is already at MATERIAL_CAP, returns InventoryFull without consuming the item.
pub fn execute_salvage(
    target: &SalvageTarget,
    crafted: Option<&mut CraftedGear>,
    plus: Option<&mut LootPlusState>,
    materials: &mut Materials,
) -> SalvageOutcome {
    let y = salvage_yield(target);
    let scrap_overflows = y.scrap > 0 && materials.scrap.saturating_add(y.scrap) > MATERIAL_CAP;
    let bandage_overflows = y.bandages > 0 && materials.bandages.saturating_add(y.bandages) > MATERIAL_CAP;
    if scrap_overflows || bandage_overflows {
        return SalvageOutcome::InventoryFull;
    }

    match target {
        SalvageTarget::PlusDrop(1) => {
            let Some(p) = plus else { return SalvageOutcome::NothingToSalvage };
            if p.plus1_drops == 0 {
                return SalvageOutcome::NothingToSalvage;
            }
            p.plus1_drops -= 1;
        }
        SalvageTarget::PlusDrop(2) => {
            let Some(p) = plus else { return SalvageOutcome::NothingToSalvage };
            if p.plus2_drops == 0 {
                return SalvageOutcome::NothingToSalvage;
            }
            p.plus2_drops -= 1;
        }
        SalvageTarget::PlusDrop(_) => return SalvageOutcome::NothingToSalvage,
        SalvageTarget::Crafted { name, .. } => {
            let Some(c) = crafted else { return SalvageOutcome::NothingToSalvage };
            if !c.remove_one(name) {
                return SalvageOutcome::NothingToSalvage;
            }
            // If no copies of this crafted item remain, clear its Temper entry.
            if c.count(name) == 0 {
                if let Some(p) = plus {
                    p.gear_temper.remove(name);
                }
            }
        }
    }

    if y.scrap > 0 {
        let _ = add_capped(&mut materials.scrap, y.scrap);
    }
    if y.bandages > 0 {
        let _ = add_capped(&mut materials.bandages, y.bandages);
    }
    SalvageOutcome::Salvaged(y)
}

/// Two-step confirmation stage for salvaging high-quality items.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub enum SalvagePromptStage {
    #[default]
    Idle,
    /// Step 1: standard regal purple/gold prompt ("Salvage <item> → <yield>?").
    Step1(SalvageTarget),
    /// Step 2: visually distinct crimson/ruby high-quality warning ("HIGH-QUALITY SALVAGE WARNING").
    Step2HighQuality(SalvageTarget),
}

/// Active Inventory salvage confirmation state.
#[derive(Resource, Debug, Default, Clone, PartialEq, Eq)]
pub struct SalvageConfirmState {
    pub stage: SalvagePromptStage,
}

impl SalvageConfirmState {
    pub fn cancel(&mut self) {
        self.stage = SalvagePromptStage::Idle;
    }

    pub fn is_open(&self) -> bool {
        !matches!(self.stage, SalvagePromptStage::Idle)
    }

    /// Advances the salvage confirmation flow:
    /// - Idle + low-tier (or mode=Off) => returns Some(target) immediately (1-click fast salvage).
    /// - Idle + high-quality => enters Step1, returns None.
    /// - Step1 => enters Step2HighQuality (visually distinct warning), returns None.
    /// - Step2HighQuality => resets to Idle and returns Some(target) to execute.
    pub fn step_request(
        &mut self,
        target: SalvageTarget,
        mode: SalvageConfirmMode,
    ) -> Option<SalvageTarget> {
        match std::mem::take(&mut self.stage) {
            SalvagePromptStage::Idle => {
                if target.needs_double_confirm(mode) {
                    self.stage = SalvagePromptStage::Step1(target);
                    None
                } else {
                    Some(target)
                }
            }
            SalvagePromptStage::Step1(staged) => {
                self.stage = SalvagePromptStage::Step2HighQuality(staged);
                None
            }
            SalvagePromptStage::Step2HighQuality(staged) => Some(staged),
        }
    }
}

// --- Distinct visual styles for Step 1 (regal purple/gold) vs Step 2 (crimson/ruby warning) ---

/// Step 1 standard prompt background (matches unified Inventory's regal dark purple).
pub const STEP1_BG: Color = ui_kit::TITLE_BTN_BG;
/// Step 1 standard prompt border (regal gold hairline).
pub const STEP1_BORDER: Color = ui_kit::TITLE_BORDER;
pub const STEP1_BORDER_PX: f32 = ui_kit::BORDER_HAIRLINE;
pub const STEP1_CONFIRM_BG: Color = ui_kit::TITLE_BTN_BG;
pub const STEP1_CONFIRM_LABEL: &str = "Continue";

/// Step 2 high-quality warning background: deep crimson/ruby (visually distinct from Step 1).
pub const STEP2_BG: Color = Color::srgb(0.28, 0.05, 0.09);
/// Step 2 high-quality warning border: bright warning scarlet, thicker frame.
pub const STEP2_BORDER: Color = Color::srgb(0.95, 0.24, 0.28);
pub const STEP2_BORDER_PX: f32 = 2.5;
/// Step 2 header banner color: bright warning amber/gold.
pub const STEP2_HEADER_COLOR: Color = Color::srgb(1.0, 0.82, 0.28);
/// Step 2 final confirm button fill: bold crimson.
pub const STEP2_CONFIRM_BG: Color = Color::srgb(0.68, 0.12, 0.18);
pub const STEP2_HEADER: &str = "HIGH-QUALITY SALVAGE WARNING";
pub const STEP2_CONFIRM_LABEL: &str = "Confirm Salvage";
pub const CANCEL_LABEL: &str = "Cancel";

/// Step 1 prompt body line.
pub fn step1_prompt_line(target: &SalvageTarget) -> String {
    format!(
        "Salvage {} → {}?",
        target.display_name(),
        salvage_yield(target).summary()
    )
}

/// Step 2 high-quality warning body line.
pub fn step2_prompt_line(target: &SalvageTarget) -> String {
    format!(
        "Destroy {} permanently for {}?",
        target.display_name(),
        salvage_yield(target).summary()
    )
}

/// Compact Inventory guard toggle label ("Guard: High quality" / "Guard: All +N" / "Guard: Off").
pub fn guard_button_label(mode: SalvageConfirmMode) -> String {
    format!("Guard: {}", mode.face())
}

// --- BANDAGE-USE-1: active Bandage healing (closes combat -> loot -> salvage -> heal loop) ---

/// Health restored by consuming one Bandage (clamped to combat_core::HEALTH = 200).
pub const BANDAGE_HEAL: u32 = 60;

/// Result of attempting to consume one Bandage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BandageOutcome {
    Healed { actual: u32, hp_after: u32 },
    FullHealth,
    NoBandages,
}

/// Zero-greyed-buttons gate: Bandage can be used only when carrying >= 1 Bandage AND injured.
pub fn can_use_bandage(
    materials: Option<&Materials>,
    combat: Option<&crate::combat_core::CombatState>,
) -> bool {
    materials.is_some_and(|m| m.bandages > 0)
        && combat.is_some_and(|c| c.player_taken > 0)
}

/// Consumes 1 Bandage and restores up to BANDAGE_HEAL HP (clamped to max HP).
pub fn use_bandage(
    materials: &mut Materials,
    combat: &mut crate::combat_core::CombatState,
) -> BandageOutcome {
    if materials.bandages == 0 {
        return BandageOutcome::NoBandages;
    }
    if combat.player_taken == 0 {
        return BandageOutcome::FullHealth;
    }
    let actual = BANDAGE_HEAL.min(combat.player_taken);
    combat.player_taken -= actual;
    materials.bandages -= 1;
    let hp_after = crate::combat_core::HEALTH.saturating_sub(combat.player_taken);
    BandageOutcome::Healed { actual, hp_after }
}

/// Clean-HUD toast fired after using a Bandage ("Bandage used · +60 HP").
pub fn bandage_used_line(actual: u32) -> String {
    format!("Bandage used · +{actual} HP")
}

/// Allows Bandage heal toasts through hud_presets::pulse_passes_clean_hide.
pub fn pulse_line_is_bandage(line: &str) -> bool {
    line.strip_prefix("Bandage used · +")
        .and_then(|rest| rest.strip_suffix(" HP"))
        .and_then(|n| n.parse::<u32>().ok())
        .is_some_and(|n| n > 0 && n <= BANDAGE_HEAL)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::forge::FORGED_BLADE;

    #[test]
    fn sv1_ordinary_plus1_salvages_in_one_click_and_awards_scrap() {
        let mut plus = LootPlusState { plus1_drops: 2, ..Default::default() };
        let mut mats = Materials::default();
        let mut confirm = SalvageConfirmState::default();

        let target = next_salvage_target(None, Some(&plus)).expect("plus1 target");
        assert_eq!(target, SalvageTarget::PlusDrop(1));
        assert!(!target.is_high_quality());
        let ready = confirm.step_request(target, SalvageConfirmMode::HighQuality);
        assert_eq!(ready, Some(SalvageTarget::PlusDrop(1)), "low-tier +1 salvages in 1 click");
        assert!(!confirm.is_open());

        let out = execute_salvage(&ready.unwrap(), None, Some(&mut plus), &mut mats);
        assert_eq!(out, SalvageOutcome::Salvaged(SalvageYield { scrap: 1, bandages: 0 }));
        assert_eq!(plus.plus1_drops, 1);
        assert_eq!(mats.scrap, 1);
        assert_eq!(mats.bandages, 0);
        assert_eq!(salvaged_line(SalvageYield { scrap: 1, bandages: 0 }), "Salvaged · Scrap 1");
    }

    #[test]
    fn sv1_high_quality_requires_two_step_distinct_style_confirmation() {
        let mut crafted = CraftedGear::default();
        crafted.add(FORGED_BLADE);
        crafted.equip(FORGED_BLADE);
        let mut plus = LootPlusState::default();
        plus.gear_temper.insert(FORGED_BLADE.into(), 3);
        let mut mats = Materials::default();
        let mut confirm = SalvageConfirmState::default();

        let target = next_salvage_target(Some(&crafted), Some(&plus)).expect("forged blade target");
        assert!(target.is_high_quality());
        assert_eq!(target.display_name(), "Forged Blade +3");

        // Step 1: initial click opens standard regal prompt.
        assert!(confirm.step_request(target.clone(), SalvageConfirmMode::HighQuality).is_none());
        assert_eq!(confirm.stage, SalvagePromptStage::Step1(target.clone()));

        // Step 2: continuing opens visually distinct crimson warning.
        assert!(confirm.step_request(target.clone(), SalvageConfirmMode::HighQuality).is_none());
        assert_eq!(confirm.stage, SalvagePromptStage::Step2HighQuality(target.clone()));
        let s1 = (STEP1_BG, STEP1_BORDER, STEP1_BORDER_PX, STEP1_CONFIRM_BG);
        let s2 = (STEP2_BG, STEP2_BORDER, STEP2_BORDER_PX, STEP2_CONFIRM_BG);
        assert_ne!(s1.0, s2.0, "Step 2 background must visually differ from Step 1");
        assert_ne!(s1.1, s2.1, "Step 2 border color must visually differ from Step 1");
        assert!(s2.2 > s1.2, "Step 2 border must be bolder");
        assert_ne!(s1.3, s2.3, "Step 2 confirm button must differ");

        // Final confirm executes salvage and clears equipped + temper when last copy is gone.
        let exec = confirm.step_request(target, SalvageConfirmMode::HighQuality).expect("step 2 executes");
        assert!(!confirm.is_open());
        let out = execute_salvage(&exec, Some(&mut crafted), Some(&mut plus), &mut mats);
        assert_eq!(out, SalvageOutcome::Salvaged(SalvageYield { scrap: 2, bandages: 1 }));
        assert_eq!(crafted.count(FORGED_BLADE), 0);
        assert_eq!(crafted.equipped_name(), None);
        assert_eq!(plus.temper_of(FORGED_BLADE), 0);
        assert_eq!((mats.scrap, mats.bandages), (2, 1));
    }

    #[test]
    fn sv1_setting_modes_control_double_confirm_threshold() {
        let low = SalvageTarget::PlusDrop(1);
        let high_drop = SalvageTarget::PlusDrop(2);
        let forged = SalvageTarget::Crafted {
            name: FORGED_BLADE.into(),
            temper: 0,
            equipped: true,
        };

        // HighQuality (default): +1 fast, +2 & Forged double-confirm.
        assert!(!low.needs_double_confirm(SalvageConfirmMode::HighQuality));
        assert!(high_drop.needs_double_confirm(SalvageConfirmMode::HighQuality));
        assert!(forged.needs_double_confirm(SalvageConfirmMode::HighQuality));

        // AllPlus: everything double-confirms.
        assert!(low.needs_double_confirm(SalvageConfirmMode::AllPlus));
        assert!(high_drop.needs_double_confirm(SalvageConfirmMode::AllPlus));
        assert!(forged.needs_double_confirm(SalvageConfirmMode::AllPlus));

        // Off: fast 1-click for all items.
        assert!(!low.needs_double_confirm(SalvageConfirmMode::Off));
        assert!(!high_drop.needs_double_confirm(SalvageConfirmMode::Off));
        assert!(!forged.needs_double_confirm(SalvageConfirmMode::Off));

        // Cancel returns cleanly to Idle without consuming.
        let mut confirm = SalvageConfirmState::default();
        assert!(confirm.step_request(high_drop, SalvageConfirmMode::HighQuality).is_none());
        assert!(confirm.is_open());
        confirm.cancel();
        assert!(!confirm.is_open());
    }

    #[test]
    fn sv1_cap_full_does_not_consume_item_and_toasts_pass_clean_hud() {
        let mut plus = LootPlusState { plus1_drops: 1, ..Default::default() };
        let mut mats = Materials { scrap: MATERIAL_CAP, ..Default::default() };
        let out = execute_salvage(&SalvageTarget::PlusDrop(1), None, Some(&mut plus), &mut mats);
        assert_eq!(out, SalvageOutcome::InventoryFull);
        assert_eq!(plus.plus1_drops, 1, "item must not be destroyed when supplies are full");

        for line in [
            salvaged_line(SalvageYield { scrap: 1, bandages: 0 }),
            salvaged_line(SalvageYield { scrap: 2, bandages: 1 }),
        ] {
            assert!(line.chars().count() <= 44, "toast <=44 chars: {line}");
            assert!(line.split_whitespace().count() <= 6, "toast <=6 words: {line}");
            assert!(crate::hud_presets::pulse_passes_clean_hide(&line), "clean HUD keeps {line}");
        }
        assert!(!crate::hud_presets::pulse_passes_clean_hide("Salvaged · "));
    }

    #[test]
    fn sv1_zero_greyed_buttons_gate_and_priority_order() {
        assert!(!can_salvage(None, None));
        let mut crafted = CraftedGear::default();
        crafted.add(FORGED_BLADE);
        crafted.equip(FORGED_BLADE);
        let mut plus = LootPlusState { plus1_drops: 1, plus2_drops: 1, ..Default::default() };
        assert!(can_salvage(Some(&crafted), Some(&plus)));
        // Priority: +1 -> +2 -> crafted.
        assert_eq!(next_salvage_target(Some(&crafted), Some(&plus)), Some(SalvageTarget::PlusDrop(1)));
        plus.plus1_drops = 0;
        assert_eq!(next_salvage_target(Some(&crafted), Some(&plus)), Some(SalvageTarget::PlusDrop(2)));
        plus.plus2_drops = 0;
        assert_eq!(
            next_salvage_target(Some(&crafted), Some(&plus)),
            Some(SalvageTarget::Crafted { name: FORGED_BLADE.into(), temper: 0, equipped: true })
        );
    }

    #[test]
    fn bu1_bandage_heals_60_clamps_to_max_and_decrements() {
        let mut mats = Materials { bandages: 2, ..Default::default() };
        let mut combat = crate::combat_core::CombatState { player_taken: 85, ..Default::default() };

        assert!(can_use_bandage(Some(&mats), Some(&combat)));
        assert_eq!(
            use_bandage(&mut mats, &mut combat),
            BandageOutcome::Healed { actual: 60, hp_after: 175 }
        );
        assert_eq!(combat.player_taken, 25);
        assert_eq!(mats.bandages, 1);
        assert_eq!(bandage_used_line(60), "Bandage used · +60 HP");

        // Second bandage clamps to max HP (200) and heals only the remaining 25.
        assert_eq!(
            use_bandage(&mut mats, &mut combat),
            BandageOutcome::Healed { actual: 25, hp_after: 200 }
        );
        assert_eq!(combat.player_taken, 0);
        assert_eq!(mats.bandages, 0);
        assert_eq!(bandage_used_line(25), "Bandage used · +25 HP");
        assert!(!can_use_bandage(Some(&mats), Some(&combat)));
    }

    #[test]
    fn bu1_bandage_gate_requires_injured_and_carried() {
        let mut full_hp = crate::combat_core::CombatState::default();
        let mut injured = crate::combat_core::CombatState { player_taken: 15, ..Default::default() };
        let mut has_b = Materials { bandages: 1, ..Default::default() };
        let mut no_b = Materials::default();

        assert!(!can_use_bandage(Some(&has_b), Some(&full_hp)));
        assert!(!can_use_bandage(Some(&no_b), Some(&injured)));
        assert!(can_use_bandage(Some(&has_b), Some(&injured)));

        assert_eq!(use_bandage(&mut has_b, &mut full_hp), BandageOutcome::FullHealth);
        assert_eq!(has_b.bandages, 1, "full HP never consumes a bandage");
        assert_eq!(use_bandage(&mut no_b, &mut injured), BandageOutcome::NoBandages);
        assert_eq!(injured.player_taken, 15);
    }

    #[test]
    fn bu1_bandage_toast_passes_clean_hide_and_rejects_invalid() {
        assert!(pulse_line_is_bandage("Bandage used · +60 HP"));
        assert!(pulse_line_is_bandage("Bandage used · +15 HP"));
        assert!(crate::hud_presets::pulse_passes_clean_hide("Bandage used · +60 HP"));
        assert!(!pulse_line_is_bandage("Bandage used · +0 HP"));
        assert!(!pulse_line_is_bandage("Bandage used · +61 HP"));
        assert!(!pulse_line_is_bandage("Bandage used"));
    }

    #[test]
    fn bu1_partial_cap_salvage_returns_inventory_full_without_destroying_gear() {
        // Scrap == 50, Bandages == 0: salvaging Forged Blade (yields 1 Scrap + 1 Bandage)
        // must return InventoryFull instead of silently discarding Scrap.
        let mut crafted = CraftedGear::default();
        crafted.add(FORGED_BLADE);
        let mut mats = Materials { scrap: MATERIAL_CAP, bandages: 0, ..Default::default() };
        let target = SalvageTarget::Crafted { name: FORGED_BLADE.into(), temper: 0, equipped: false };
        assert_eq!(
            execute_salvage(&target, Some(&mut crafted), None, &mut mats),
            SalvageOutcome::InventoryFull
        );
        assert_eq!(crafted.count(FORGED_BLADE), 1, "gear must not be destroyed on partial cap");
        assert_eq!(mats.bandages, 0, "no partial yield granted on InventoryFull");

        // Scrap == 49, Bandages == 0: salvaging Plain Blade +2 (yields 2 Scrap + 1 Bandage)
        // would overflow Scrap (49 + 2 = 51 > 50) -> InventoryFull.
        let mut plus = LootPlusState { plus2_drops: 1, ..Default::default() };
        mats.scrap = MATERIAL_CAP - 1;
        assert_eq!(
            execute_salvage(&SalvageTarget::PlusDrop(2), None, Some(&mut plus), &mut mats),
            SalvageOutcome::InventoryFull
        );
        assert_eq!(plus.plus2_drops, 1, "+2 drop must not be destroyed when scrap would overflow");
    }
}
