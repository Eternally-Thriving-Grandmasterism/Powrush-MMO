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

use shared::economy_intent::{
    apply_intent, salvage_refusal_with_capacity, salvage_yield_for_gear, salvage_yield_for_plus, EconomyIntent, EconomyState,
    GearEntry, IntentEffect, IntentReject, InventoryOp, ItemId, MaterialBag, MaterialId,
};

use crate::forge::CraftedGear;
use crate::hunt_skin::{Materials, BANDAGE, SCRAP};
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
    /// Owned named find (SALVAGE-NAMED-1). High-quality under the default guard.
    /// temper drives the yield (base Temper plus any saved lift). shown_temper
    /// is the +N Inventory prints for this find (0 when the row shows no +N).
    NamedFind {
        name: String,
        temper: u8,
        shown_temper: u8,
        equipped: bool,
    },
}

impl SalvageTarget {
    /// Human-readable name shown in Step 1 and Step 2 confirmation prompts.
    pub fn display_name(&self) -> String {
        match self {
            Self::PlusDrop(tier) => drop_label(*tier),
            Self::Crafted { name, temper, .. } => gear_display_name(name, *temper),
            Self::NamedFind { name, shown_temper, .. } => gear_display_name(name, *shown_temper),
        }
    }

    /// True for valuable/high-quality items (+2 drops, crafted gear, or any tempered +N item).
    /// Ordinary +1 fodder drops are low-tier so heavy salvaging stays fast under default settings.
    pub fn is_high_quality(&self) -> bool {
        match self {
            Self::PlusDrop(tier) => *tier >= 2,
            Self::Crafted { .. } => true,
            Self::NamedFind { .. } => true,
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
    let (scrap, bandages) = match target {
        SalvageTarget::PlusDrop(1) => salvage_yield_for_plus(1),
        SalvageTarget::PlusDrop(_) => salvage_yield_for_plus(2),
        SalvageTarget::Crafted { temper, .. } | SalvageTarget::NamedFind { temper, .. } => {
            salvage_yield_for_gear(*temper)
        }
    };
    SalvageYield { scrap, bandages }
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
fn named_find_target(
    finds: &crate::loot_drops::FoundFinds,
    plus: Option<&LootPlusState>,
    name: &'static str,
    equipped: bool,
) -> SalvageTarget {
    let base = shared::temper::NAMED_FINDS
        .iter()
        .find(|f| f.name == name)
        .map_or(0, |f| f.temper);
    let temper = base
        .saturating_add(finds.lift_of(name))
        .min(shared::temper::TEMPER_MAX);
    let shown_temper = plus.map_or(0, |p| p.temper_of(name));
    SalvageTarget::NamedFind {
        name: name.to_string(),
        temper,
        shown_temper,
        equipped,
    }
}

pub fn next_salvage_target(
    crafted: Option<&CraftedGear>,
    plus: Option<&LootPlusState>,
    finds: Option<&crate::loot_drops::FoundFinds>,
) -> Option<SalvageTarget> {
    if let Some(p) = plus {
        if p.plus1_drops > 0 {
            return Some(SalvageTarget::PlusDrop(1));
        }
        if p.plus2_drops > 0 {
            return Some(SalvageTarget::PlusDrop(2));
        }
    }
    if let Some(crafted) = crafted {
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
    }
    // Unequipped named finds before any equipped piece, lowest table order first.
    if let Some(finds) = finds {
        for f in shared::temper::NAMED_FINDS {
            if finds.names.contains(&f.name) && finds.equipped != Some(f.name) {
                return Some(named_find_target(finds, plus, f.name, false));
            }
        }
    }
    if let Some(crafted) = crafted {
        if let Some(name) = crafted.equipped_name() {
            let temper = plus.map_or(0, |p| p.temper_of(name));
            return Some(SalvageTarget::Crafted {
                name: name.to_string(),
                temper,
                equipped: true,
            });
        }
    }
    if let Some(finds) = finds {
        if let Some(name) = finds.equipped {
            if finds.names.contains(&name) {
                return Some(named_find_target(finds, plus, name, true));
            }
        }
    }
    None
}

/// Zero-greyed-buttons gate for Inventory's Salvage action.
pub fn can_salvage(
    crafted: Option<&CraftedGear>,
    plus: Option<&LootPlusState>,
    finds: Option<&crate::loot_drops::FoundFinds>,
) -> bool {
    next_salvage_target(crafted, plus, finds).is_some()
}

/// Verifies a staged confirmation target is still carried by the player.
pub fn target_still_owned(
    target: &SalvageTarget,
    crafted: Option<&CraftedGear>,
    plus: Option<&LootPlusState>,
    finds: Option<&crate::loot_drops::FoundFinds>,
) -> bool {
    match target {
        SalvageTarget::PlusDrop(1) => plus.is_some_and(|p| p.plus1_drops > 0),
        SalvageTarget::PlusDrop(2) => plus.is_some_and(|p| p.plus2_drops > 0),
        SalvageTarget::PlusDrop(_) => false,
        SalvageTarget::Crafted { name, .. } => crafted.is_some_and(|c| c.count(name) > 0),
        SalvageTarget::NamedFind { name, .. } => {
            finds.is_some_and(|f| f.names.iter().any(|n| *n == name))
        }
    }
}

/// Result of executing a salvage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SalvageOutcome {
    Salvaged(SalvageYield),
    InventoryFull,
    NothingToSalvage,
}

/// Consumes `target` and awards its supplies into `materials` via shared::economy_intent.
/// If any yielded supply would exceed MATERIAL_CAP, returns InventoryFull without consuming the item.
pub fn execute_salvage(
    target: &SalvageTarget,
    crafted: Option<&mut CraftedGear>,
    plus: Option<&mut LootPlusState>,
    finds: Option<&mut crate::loot_drops::FoundFinds>,
    materials: &mut Materials,
) -> SalvageOutcome {
    let mut state = EconomyState {
        materials: MaterialBag {
            hide: materials.hide,
            scrap: materials.scrap,
            ore: materials.ore,
            bandages: materials.bandages,
            cells: materials.cells,
        },
        plus1_drops: plus.as_deref().map_or(0, |p| p.plus1_drops),
        plus2_drops: plus.as_deref().map_or(0, |p| p.plus2_drops),
        ..EconomyState::default()
    };

    let item_id = match target {
        SalvageTarget::PlusDrop(1) => ItemId::plus_drop(1),
        SalvageTarget::PlusDrop(2) => ItemId::plus_drop(2),
        SalvageTarget::PlusDrop(tier) => ItemId::from_gear_name(&format!("Plain Blade +{tier}")),
        SalvageTarget::Crafted { name, temper, .. } => {
            let id = ItemId::from_gear_name(name);
            if let Some(c) = crafted.as_deref() {
                let count = c.count(name) as u32;
                if count > 0 {
                    state.crafted_gear.insert(
                        id.clone(),
                        GearEntry {
                            id: id.clone(),
                            name: name.clone(),
                            count,
                        },
                    );
                }
                if let Some(eq) = c.equipped.as_deref() {
                    state.equipped_gear = Some(ItemId::from_gear_name(eq));
                }
            }
            if *temper > 0 {
                state.gear_temper.insert(id.clone(), *temper);
            }
            id
        }
        SalvageTarget::NamedFind { name, temper, .. } => {
            let id = ItemId::from_gear_name(name);
            if let Some(f) = finds.as_deref() {
                let count = f.names.iter().filter(|n| **n == name).count() as u32;
                if count > 0 {
                    state.named_finds.insert(
                        id.clone(),
                        GearEntry {
                            id: id.clone(),
                            name: name.clone(),
                            count,
                        },
                    );
                }
                if let Some(eq) = f.equipped {
                    state.equipped_gear = Some(ItemId::from_gear_name(eq));
                }
            }
            if *temper > 0 {
                state.gear_temper.insert(id.clone(), *temper);
            }
            id
        }
    };

    let intent = EconomyIntent::SalvageItem {
        item_id: item_id.clone(),
    };
    match apply_intent(&state, &intent) {
        Ok(applied) => {
            let y = match applied.effect {
                IntentEffect::Salvaged {
                    scrap_yield,
                    bandage_yield,
                    ..
                } => SalvageYield {
                    scrap: scrap_yield,
                    bandages: bandage_yield,
                },
                _ => salvage_yield(target),
            };
            match target {
                SalvageTarget::PlusDrop(1) => {
                    if let Some(p) = plus {
                        p.plus1_drops = applied.state.plus1_drops;
                    }
                }
                SalvageTarget::PlusDrop(2) => {
                    if let Some(p) = plus {
                        p.plus2_drops = applied.state.plus2_drops;
                    }
                }
                SalvageTarget::PlusDrop(_) => {}
                SalvageTarget::Crafted { name, .. } => {
                    if let Some(c) = crafted {
                        if let Some(pos) = c.items.iter().position(|i| i == name) {
                            c.items.remove(pos);
                        }
                        if applied.state.equipped_gear.is_none()
                            && c.equipped.as_deref() == Some(name.as_str())
                        {
                            c.equipped = None;
                        }
                        if !applied.state.owns_crafted(&item_id) {
                            if let Some(p) = plus {
                                p.gear_temper.remove(name);
                            }
                        }
                    }
                }
                SalvageTarget::NamedFind { name, .. } => {
                    if let Some(f) = finds {
                        if let Some(pos) = f.names.iter().position(|n| *n == name) {
                            f.names.remove(pos);
                        }
                        f.lift.retain(|k, _| *k != name.as_str());
                        if applied.state.equipped_gear.is_none()
                            && f.equipped == Some(name.as_str())
                        {
                            f.equipped = None;
                        }
                        if let Some(p) = plus {
                            p.gear_temper.remove(name);
                        }
                    }
                }
            }
            materials.scrap = applied.state.materials.scrap;
            materials.bandages = applied.state.materials.bandages;
            SalvageOutcome::Salvaged(y)
        }
        Err(reject) => {
            let y = salvage_yield(target);
            match salvage_refusal_with_capacity(&state.materials, (y.scrap, y.bandages), reject) {
                IntentReject::InventoryFull => SalvageOutcome::InventoryFull,
                _ => SalvageOutcome::NothingToSalvage,
            }
        }
    }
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
        crate::item_link::bracketed_item_link(&target.display_name()),
        salvage_yield(target).summary()
    )
}

/// Step 2 high-quality warning body line.
pub fn step2_prompt_line(target: &SalvageTarget) -> String {
    format!(
        "Destroy {} permanently for {}?",
        crate::item_link::bracketed_item_link(&target.display_name()),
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

/// Consumes 1 Bandage via shared::economy_intent and restores up to BANDAGE_HEAL HP (clamped to max HP).
pub fn use_bandage(
    materials: &mut Materials,
    combat: &mut crate::combat_core::CombatState,
) -> BandageOutcome {
    let state = EconomyState {
        materials: MaterialBag {
            hide: materials.hide,
            scrap: materials.scrap,
            ore: materials.ore,
            bandages: materials.bandages,
            cells: materials.cells,
        },
        ..EconomyState::default()
    };
    let intent = EconomyIntent::InventoryMove(InventoryOp::ConsumeMaterial {
        material: MaterialId::Bandage,
        amount: 1,
    });
    let applied = match apply_intent(&state, &intent) {
        Ok(applied) => applied,
        Err(IntentReject::InsufficientMaterial { .. }) | Err(_) => {
            return BandageOutcome::NoBandages;
        }
    };
    if combat.player_taken == 0 {
        return BandageOutcome::FullHealth;
    }
    let actual = BANDAGE_HEAL.min(combat.player_taken);
    combat.player_taken -= actual;
    materials.bandages = applied.state.materials.bandages;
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
    use crate::hunt_skin::{add_capped, MATERIAL_CAP};

    #[test]
    fn sv1_ordinary_plus1_salvages_in_one_click_and_awards_scrap() {
        let mut plus = LootPlusState { plus1_drops: 2, ..Default::default() };
        let mut mats = Materials::default();
        let mut confirm = SalvageConfirmState::default();

        let target = next_salvage_target(None, Some(&plus), None).expect("plus1 target");
        assert_eq!(target, SalvageTarget::PlusDrop(1));
        assert!(!target.is_high_quality());
        let ready = confirm.step_request(target, SalvageConfirmMode::HighQuality);
        assert_eq!(ready, Some(SalvageTarget::PlusDrop(1)), "low-tier +1 salvages in 1 click");
        assert!(!confirm.is_open());

        let out = execute_salvage(&ready.unwrap(), None, Some(&mut plus), None, &mut mats);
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

        let target = next_salvage_target(Some(&crafted), Some(&plus), None).expect("forged blade target");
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
        let out = execute_salvage(&exec, Some(&mut crafted), Some(&mut plus), None, &mut mats);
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
        let out = execute_salvage(&SalvageTarget::PlusDrop(1), None, Some(&mut plus), None, &mut mats);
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
        assert!(!can_salvage(None, None, None));
        let mut crafted = CraftedGear::default();
        crafted.add(FORGED_BLADE);
        crafted.equip(FORGED_BLADE);
        let mut plus = LootPlusState { plus1_drops: 1, plus2_drops: 1, ..Default::default() };
        assert!(can_salvage(Some(&crafted), Some(&plus), None));
        // Priority: +1 -> +2 -> crafted.
        assert_eq!(next_salvage_target(Some(&crafted), Some(&plus), None), Some(SalvageTarget::PlusDrop(1)));
        plus.plus1_drops = 0;
        assert_eq!(next_salvage_target(Some(&crafted), Some(&plus), None), Some(SalvageTarget::PlusDrop(2)));
        plus.plus2_drops = 0;
        assert_eq!(
            next_salvage_target(Some(&crafted), Some(&plus), None),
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
            execute_salvage(&target, Some(&mut crafted), None, None, &mut mats),
            SalvageOutcome::InventoryFull
        );
        assert_eq!(crafted.count(FORGED_BLADE), 1, "gear must not be destroyed on partial cap");
        assert_eq!(mats.bandages, 0, "no partial yield granted on InventoryFull");

        // Scrap == 49, Bandages == 0: salvaging Plain Blade +2 (yields 2 Scrap + 1 Bandage)
        // would overflow Scrap (49 + 2 = 51 > 50) -> InventoryFull.
        let mut plus = LootPlusState { plus2_drops: 1, ..Default::default() };
        mats.scrap = MATERIAL_CAP - 1;
        assert_eq!(
            execute_salvage(&SalvageTarget::PlusDrop(2), None, Some(&mut plus), None, &mut mats),
            SalvageOutcome::InventoryFull
        );
        assert_eq!(plus.plus2_drops, 1, "+2 drop must not be destroyed when scrap would overflow");
    }

    fn finds_with(names: &[&'static str], equipped: Option<&'static str>) -> crate::loot_drops::FoundFinds {
        crate::loot_drops::FoundFinds {
            names: names.to_vec(),
            pending: None,
            equipped,
            dry: 0,
            lift: Default::default(),
        }
    }

    #[test]
    fn sn1_named_find_is_salvageable_and_yields_scrap_and_bandage() {
        let pick = shared::temper::NAMED_FINDS[1].name;
        let mut finds = finds_with(&[pick], None);
        let mut mats = Materials::default();
        assert!(can_salvage(None, None, Some(&finds)));
        let target = next_salvage_target(None, None, Some(&finds)).expect("named find");
        assert_eq!(
            target,
            SalvageTarget::NamedFind {
                name: pick.to_string(),
                temper: shared::temper::NAMED_FINDS[1].temper,
                shown_temper: 0,
                equipped: false,
            }
        );
        assert!(target.is_high_quality());
        assert_eq!(target.display_name(), pick);
        let y = salvage_yield(&target);
        assert_eq!(y, SalvageYield { scrap: 2, bandages: 1 });
        let out = execute_salvage(&target, None, None, Some(&mut finds), &mut mats);
        assert_eq!(out, SalvageOutcome::Salvaged(y));
        assert!(finds.names.is_empty());
        assert_eq!((mats.scrap, mats.bandages), (2, 1));
        assert!(!can_salvage(None, None, Some(&finds)));
    }

    #[test]
    fn sn1_named_find_uses_two_step_guard_except_when_off() {
        let pick = shared::temper::NAMED_FINDS[1].name;
        let finds = finds_with(&[pick], None);
        let target = next_salvage_target(None, None, Some(&finds)).unwrap();

        for mode in [SalvageConfirmMode::HighQuality, SalvageConfirmMode::AllPlus] {
            let mut confirm = SalvageConfirmState::default();
            assert!(confirm.step_request(target.clone(), mode).is_none());
            assert_eq!(confirm.stage, SalvagePromptStage::Step1(target.clone()));
            assert!(confirm.step_request(target.clone(), mode).is_none());
            assert_eq!(
                confirm.stage,
                SalvagePromptStage::Step2HighQuality(target.clone())
            );
            assert_eq!(confirm.step_request(target.clone(), mode), Some(target.clone()));
            assert!(!confirm.is_open());
        }

        let mut off = SalvageConfirmState::default();
        assert_eq!(
            off.step_request(target.clone(), SalvageConfirmMode::Off),
            Some(target)
        );
        assert!(!off.is_open());
    }

    #[test]
    fn sn1_cancel_at_either_step_keeps_the_named_find() {
        let pick = shared::temper::NAMED_FINDS[1].name;
        let finds = finds_with(&[pick], Some(pick));
        let target = next_salvage_target(None, None, Some(&finds)).unwrap();
        assert!(matches!(
            target,
            SalvageTarget::NamedFind { equipped: true, .. }
        ));

        let mut confirm = SalvageConfirmState::default();
        assert!(confirm
            .step_request(target.clone(), SalvageConfirmMode::HighQuality)
            .is_none());
        confirm.cancel();
        assert!(!confirm.is_open());
        assert_eq!(finds.names, vec![pick]);
        assert_eq!(finds.equipped, Some(pick));

        assert!(confirm
            .step_request(target.clone(), SalvageConfirmMode::HighQuality)
            .is_none());
        assert!(confirm
            .step_request(target.clone(), SalvageConfirmMode::HighQuality)
            .is_none());
        assert_eq!(
            confirm.stage,
            SalvagePromptStage::Step2HighQuality(target.clone())
        );
        confirm.cancel();
        assert!(!confirm.is_open());
        assert_eq!(finds.names, vec![pick]);
        assert_eq!(finds.equipped, Some(pick));
    }

    #[test]
    fn sn1_equipped_named_find_unequips_when_salvaged_after_spare_gear() {
        let pick = shared::temper::NAMED_FINDS[4].name;
        let mut finds = finds_with(&[pick], Some(pick));
        let mut crafted = CraftedGear::default();
        crafted.add(FORGED_BLADE);
        crafted.equip(FORGED_BLADE);
        // Equipped crafted gear is preferred over the equipped named find? No:
        // unequipped finds come first, then equipped crafted, then equipped find.
        let first = next_salvage_target(Some(&crafted), None, Some(&finds)).unwrap();
        assert!(matches!(first, SalvageTarget::Crafted { equipped: true, .. }));

        let mut mats = Materials::default();
        assert_eq!(
            execute_salvage(&first, Some(&mut crafted), None, Some(&mut finds), &mut mats),
            SalvageOutcome::Salvaged(salvage_yield(&first))
        );
        let next = next_salvage_target(Some(&crafted), None, Some(&finds)).unwrap();
        assert!(matches!(
            next,
            SalvageTarget::NamedFind { equipped: true, .. }
        ));
        assert_eq!(
            execute_salvage(&next, Some(&mut crafted), None, Some(&mut finds), &mut mats),
            SalvageOutcome::Salvaged(salvage_yield(&next))
        );
        assert!(finds.names.is_empty());
        assert!(finds.equipped.is_none());
    }

    fn base_execute_salvage(
        target: &SalvageTarget,
        crafted: Option<&mut CraftedGear>,
        plus: Option<&mut LootPlusState>,
        finds: Option<&mut crate::loot_drops::FoundFinds>,
        materials: &mut Materials,
    ) -> SalvageOutcome {
        let y = salvage_yield(target);
        let scrap_overflows = y.scrap > 0 && materials.scrap.saturating_add(y.scrap) > MATERIAL_CAP;
        let bandage_overflows =
            y.bandages > 0 && materials.bandages.saturating_add(y.bandages) > MATERIAL_CAP;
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
                if c.count(name) == 0 {
                    if let Some(p) = plus {
                        p.gear_temper.remove(name);
                    }
                }
            }
            SalvageTarget::NamedFind { name, .. } => {
                let Some(f) = finds else {
                    return SalvageOutcome::NothingToSalvage;
                };
                let Some(pos) = f.names.iter().position(|n| *n == name) else {
                    return SalvageOutcome::NothingToSalvage;
                };
                f.names.remove(pos);
                f.lift.retain(|k, _| *k != name.as_str());
                if f.equipped == Some(name.as_str()) {
                    f.equipped = None;
                }
                if let Some(p) = plus {
                    p.gear_temper.remove(name);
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

    fn base_use_bandage(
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

    #[test]
    fn intent_seam_2_golden_execute_salvage_matches_base_and_refuses_power_cell() {
        // 1. PlusDrop(1): 1 Scrap, 0 Bandages.
        {
            let target = SalvageTarget::PlusDrop(1);
            let mut p_old = LootPlusState { plus1_drops: 2, ..Default::default() };
            let mut p_new = p_old.clone();
            let mut m_old = Materials { scrap: 3, bandages: 1, ..Default::default() };
            let mut m_new = m_old;
            let o_old = base_execute_salvage(&target, None, Some(&mut p_old), None, &mut m_old);
            let o_new = execute_salvage(&target, None, Some(&mut p_new), None, &mut m_new);
            assert_eq!(o_new, SalvageOutcome::Salvaged(SalvageYield { scrap: 1, bandages: 0 }));
            assert_eq!(o_new, o_old);
            assert_eq!(p_new, p_old);
            assert_eq!(m_new, m_old);
            assert_eq!((p_new.plus1_drops, m_new.scrap, m_new.bandages), (1, 4, 1));
        }

        // 2. PlusDrop(2): 2 Scrap, 1 Bandage.
        {
            let target = SalvageTarget::PlusDrop(2);
            let mut p_old = LootPlusState { plus2_drops: 1, ..Default::default() };
            let mut p_new = p_old.clone();
            let mut m_old = Materials { scrap: 0, bandages: 0, ..Default::default() };
            let mut m_new = m_old;
            let o_old = base_execute_salvage(&target, None, Some(&mut p_old), None, &mut m_old);
            let o_new = execute_salvage(&target, None, Some(&mut p_new), None, &mut m_new);
            assert_eq!(o_new, SalvageOutcome::Salvaged(SalvageYield { scrap: 2, bandages: 1 }));
            assert_eq!(o_new, o_old);
            assert_eq!(p_new, p_old);
            assert_eq!(m_new, m_old);
            assert_eq!((p_new.plus2_drops, m_new.scrap, m_new.bandages), (0, 2, 1));
        }

        // 3. Surplus Crafted +3 keeps equipped and temper; last Crafted +6 clears both.
        {
            let mut c_old = CraftedGear::default();
            c_old.add(FORGED_BLADE);
            c_old.add(FORGED_BLADE);
            c_old.equip(FORGED_BLADE);
            let mut p_old = LootPlusState::default();
            p_old.gear_temper.insert(FORGED_BLADE.into(), 3);
            let mut m_old = Materials::default();
            let (mut c_new, mut p_new, mut m_new) = (c_old.clone(), p_old.clone(), m_old);

            let t1 = SalvageTarget::Crafted { name: FORGED_BLADE.into(), temper: 3, equipped: false };
            let o_old = base_execute_salvage(&t1, Some(&mut c_old), Some(&mut p_old), None, &mut m_old);
            let o_new = execute_salvage(&t1, Some(&mut c_new), Some(&mut p_new), None, &mut m_new);
            assert_eq!(o_new, SalvageOutcome::Salvaged(SalvageYield { scrap: 2, bandages: 1 }));
            assert_eq!(o_new, o_old);
            assert_eq!((&c_new, &p_new, m_new), (&c_old, &p_old, m_old));
            assert_eq!(c_new.count(FORGED_BLADE), 1);
            assert_eq!(c_new.equipped_name(), Some(FORGED_BLADE));
            assert_eq!(p_new.temper_of(FORGED_BLADE), 3);

            p_old.gear_temper.insert(FORGED_BLADE.into(), 6);
            p_new.gear_temper.insert(FORGED_BLADE.into(), 6);
            let t2 = SalvageTarget::Crafted { name: FORGED_BLADE.into(), temper: 6, equipped: true };
            let o_old2 = base_execute_salvage(&t2, Some(&mut c_old), Some(&mut p_old), None, &mut m_old);
            let o_new2 = execute_salvage(&t2, Some(&mut c_new), Some(&mut p_new), None, &mut m_new);
            assert_eq!(o_new2, SalvageOutcome::Salvaged(SalvageYield { scrap: 3, bandages: 1 }));
            assert_eq!(o_new2, o_old2);
            assert_eq!((&c_new, &p_new, m_new), (&c_old, &p_old, m_old));
            assert_eq!(c_new.count(FORGED_BLADE), 0);
            assert_eq!(c_new.equipped_name(), None);
            assert_eq!(p_new.temper_of(FORGED_BLADE), 0);
            assert_eq!((m_new.scrap, m_new.bandages), (5, 2));
        }

        // 4. NamedFind with lift + equipped clears names, lift, equipped, and gear_temper.
        {
            let name = shared::temper::NAMED_FINDS[0].name;
            let mut f_old = finds_with(&[name], Some(name));
            f_old.lift.insert(name, 3);
            let mut p_old = LootPlusState::default();
            p_old.gear_temper.insert(name.into(), 2);
            let mut m_old = Materials::default();
            let (mut f_new, mut p_new, mut m_new) = (f_old.clone(), p_old.clone(), m_old);

            let t = SalvageTarget::NamedFind {
                name: name.into(),
                temper: 4,
                shown_temper: 2,
                equipped: true,
            };
            let o_old = base_execute_salvage(&t, None, Some(&mut p_old), Some(&mut f_old), &mut m_old);
            let o_new = execute_salvage(&t, None, Some(&mut p_new), Some(&mut f_new), &mut m_new);
            assert_eq!(o_new, SalvageOutcome::Salvaged(SalvageYield { scrap: 2, bandages: 1 }));
            assert_eq!(o_new, o_old);
            assert_eq!((&f_new, &p_new, m_new), (&f_old, &p_old, m_old));
            assert!(f_new.names.is_empty());
            assert!(f_new.lift.is_empty());
            assert_eq!(f_new.equipped, None);
            assert_eq!(p_new.temper_of(name), 0);
        }

        // 5. Refusals: InventoryFull (Scrap cap and Bandage cap), NothingToSalvage (missing item, invalid tier), Power Cell.
        {
            let mut p_old = LootPlusState { plus2_drops: 1, ..Default::default() };
            let mut p_new = p_old.clone();
            let mut m_old = Materials { scrap: MATERIAL_CAP - 1, bandages: 0, ..Default::default() };
            let mut m_new = m_old;
            let t = SalvageTarget::PlusDrop(2);
            let o_old = base_execute_salvage(&t, None, Some(&mut p_old), None, &mut m_old);
            let o_new = execute_salvage(&t, None, Some(&mut p_new), None, &mut m_new);
            assert_eq!(o_new, SalvageOutcome::InventoryFull);
            assert_eq!(o_new, o_old);
            assert_eq!((&p_new, m_new), (&p_old, m_old));
            assert_eq!(p_new.plus2_drops, 1);

            let mut m_band_old = Materials { scrap: 0, bandages: MATERIAL_CAP, ..Default::default() };
            let mut m_band_new = m_band_old;
            let o_old_b = base_execute_salvage(&t, None, Some(&mut p_old), None, &mut m_band_old);
            let o_new_b = execute_salvage(&t, None, Some(&mut p_new), None, &mut m_band_new);
            assert_eq!(o_new_b, SalvageOutcome::InventoryFull);
            assert_eq!(o_new_b, o_old_b);
            assert_eq!((&p_new, m_band_new), (&p_old, m_band_old));

            let mut empty_plus_old = LootPlusState::default();
            let mut empty_plus_new = empty_plus_old.clone();
            let mut m_zero_old = Materials::default();
            let mut m_zero_new = m_zero_old;
            let o_old_miss = base_execute_salvage(&SalvageTarget::PlusDrop(1), None, Some(&mut empty_plus_old), None, &mut m_zero_old);
            let o_new_miss = execute_salvage(&SalvageTarget::PlusDrop(1), None, Some(&mut empty_plus_new), None, &mut m_zero_new);
            assert_eq!(o_new_miss, SalvageOutcome::NothingToSalvage);
            assert_eq!(o_new_miss, o_old_miss);
            assert_eq!((&empty_plus_new, m_zero_new), (&empty_plus_old, m_zero_old));

            let o_old_bad = base_execute_salvage(&SalvageTarget::PlusDrop(3), None, Some(&mut p_old), None, &mut m_zero_old);
            let o_new_bad = execute_salvage(&SalvageTarget::PlusDrop(3), None, Some(&mut p_new), None, &mut m_zero_new);
            assert_eq!(o_new_bad, SalvageOutcome::NothingToSalvage);
            assert_eq!(o_new_bad, o_old_bad);
            assert_eq!((&p_new, m_zero_new), (&p_old, m_zero_old));

            // Power Cell stays unsalvageable even if passed as a Crafted target.
            let mut cell_gear = CraftedGear::default();
            cell_gear.add("Power Cell");
            let mut m_cell = Materials { cells: 2, scrap: 3, ..Default::default() };
            let m_before = m_cell;
            let g_before = cell_gear.clone();
            let out_cell = execute_salvage(
                &SalvageTarget::Crafted { name: "Power Cell".into(), temper: 0, equipped: false },
                Some(&mut cell_gear),
                None,
                None,
                &mut m_cell,
            );
            assert_eq!(out_cell, SalvageOutcome::NothingToSalvage);
            assert_eq!(cell_gear, g_before);
            assert_eq!(m_cell, m_before);
        }

        // 6. Remaining refusals, plus capacity taking precedence over every refusal.
        let find0 = shared::temper::NAMED_FINDS[0].name;
        let find1 = shared::temper::NAMED_FINDS[1].name;
        let crafted_target = |name: &str| SalvageTarget::Crafted {
            name: name.into(), temper: 0, equipped: false,
        };
        let find_target = |name: &str| SalvageTarget::NamedFind {
            name: name.into(), temper: 0, shown_temper: 0, equipped: false,
        };
        // (case name, target, has crafted, has plus, has finds)
        let refusals: Vec<(&str, SalvageTarget, bool, bool, bool)> = vec![
            ("crafted resource absent", crafted_target(FORGED_BLADE), false, true, true),
            ("crafted item not owned", crafted_target("Unbound Salvage Blade"), true, true, true),
            ("named finds resource absent", find_target(find0), true, true, false),
            ("named find not owned", find_target(find1), true, true, true),
            ("plus resource absent for +1", SalvageTarget::PlusDrop(1), true, false, true),
            ("plus resource absent for +2", SalvageTarget::PlusDrop(2), true, false, true),
            ("missing +2 drop", SalvageTarget::PlusDrop(2), true, true, true),
            ("invalid +3 drop", SalvageTarget::PlusDrop(3), true, true, true),
            ("invalid +0 drop", SalvageTarget::PlusDrop(0), true, true, true),
        ];
        for (case, target, has_c, has_p, has_f) in refusals {
            for material_case in 0..4 {
                let mut c = CraftedGear::default();
                c.add(FORGED_BLADE);
                c.add("Power Cell");
                c.equipped = Some(FORGED_BLADE.to_string());
                let mut p = LootPlusState { plus1_drops: 2, plus2_drops: 0, ..Default::default() };
                p.gear_temper.insert(FORGED_BLADE.to_string(), 3);
                let mut f = finds_with(&[find0], Some(find0));
                f.lift.insert(find0, 2);
                let m = match material_case {
                    0 => Materials { hide: 1, scrap: 7, ore: 2, bandages: 3, cells: 2 },
                    1 => Materials { hide: 1, scrap: MATERIAL_CAP, ore: 2, bandages: 3, cells: 2 },
                    // A bandage-only overflow refuses targets that yield a Bandage.
                    2 => Materials { hide: 1, scrap: 7, ore: 2, bandages: MATERIAL_CAP, cells: 2 },
                    _ => Materials {
                        hide: 1, scrap: MATERIAL_CAP, ore: 2, bandages: MATERIAL_CAP, cells: 2,
                    },
                };
                let initial = (c.clone(), p.clone(), f.clone(), m);
                let mut old = (
                    has_c.then(|| c.clone()),
                    has_p.then(|| p.clone()),
                    has_f.then(|| f.clone()),
                    m,
                );
                let mut new = old.clone();
                let before_old = format!("{:?}", old).into_bytes();
                let before_new = format!("{:?}", new).into_bytes();
                let o_old = base_execute_salvage(
                    &target, old.0.as_mut(), old.1.as_mut(), old.2.as_mut(), &mut old.3,
                );
                let o_new = execute_salvage(
                    &target, new.0.as_mut(), new.1.as_mut(), new.2.as_mut(), &mut new.3,
                );
                let plus1 = matches!(target, SalvageTarget::PlusDrop(1));
                let want = match material_case {
                    1 | 3 => SalvageOutcome::InventoryFull,
                    2 if !plus1 => SalvageOutcome::InventoryFull,
                    _ => SalvageOutcome::NothingToSalvage,
                };
                assert_eq!(o_old, want, "BASE {case}, materials {material_case}");
                assert_eq!(o_new, want, "new {case}, materials {material_case}");
                assert_eq!(o_new, o_old, "{case}, materials {material_case}");
                assert_eq!(format!("{:?}", old).into_bytes(), before_old, "BASE {case}");
                assert_eq!(format!("{:?}", new).into_bytes(), before_new, "new {case}");
                assert_eq!(new, old, "{case}, materials {material_case}");
                assert_eq!(new.0.as_ref(), has_c.then_some(&initial.0), "{case}");
                assert_eq!(new.1.as_ref(), has_p.then_some(&initial.1), "{case}");
                assert_eq!(new.2.as_ref(), has_f.then_some(&initial.2), "{case}");
                let want_materials = match material_case {
                    0 => (1, 7, 2, 3, 2),
                    1 => (1, 50, 2, 3, 2),
                    2 => (1, 7, 2, 50, 2),
                    _ => (1, 50, 2, 50, 2),
                };
                assert_eq!(
                    (new.3.hide, new.3.scrap, new.3.ore, new.3.bandages, new.3.cells),
                    want_materials,
                    "{case}, materials {material_case}"
                );
            }
        }
    }

    #[test]
    fn intent_seam_2_golden_use_bandage_matches_base() {
        // 1. Injured heal (+60 HP).
        {
            let mut m_old = Materials { bandages: 2, ..Default::default() };
            let mut m_new = m_old;
            let mut c_old = crate::combat_core::CombatState { player_taken: 85, ..Default::default() };
            let mut c_new = crate::combat_core::CombatState { player_taken: 85, ..Default::default() };
            let o_old = base_use_bandage(&mut m_old, &mut c_old);
            let o_new = use_bandage(&mut m_new, &mut c_new);
            assert_eq!(o_new, BandageOutcome::Healed { actual: 60, hp_after: 175 });
            assert_eq!(o_new, o_old);
            assert_eq!(m_new, m_old);
            assert_eq!(c_new.player_taken, c_old.player_taken);
            assert_eq!((m_new.bandages, c_new.player_taken), (1, 25));
        }

        // 2. Clamped heal (+25 HP -> 200 HP).
        {
            let mut m_old = Materials { bandages: 1, ..Default::default() };
            let mut m_new = m_old;
            let mut c_old = crate::combat_core::CombatState { player_taken: 25, ..Default::default() };
            let mut c_new = crate::combat_core::CombatState { player_taken: 25, ..Default::default() };
            let o_old = base_use_bandage(&mut m_old, &mut c_old);
            let o_new = use_bandage(&mut m_new, &mut c_new);
            assert_eq!(o_new, BandageOutcome::Healed { actual: 25, hp_after: 200 });
            assert_eq!(o_new, o_old);
            assert_eq!(m_new, m_old);
            assert_eq!((m_new.bandages, c_new.player_taken), (0, 0));
        }

        // 3. Refusals: FullHealth, NoBandages, and NoBandages+FullHealth precedence.
        {
            let mut m_old = Materials { bandages: 3, ..Default::default() };
            let mut m_new = m_old;
            let mut c_old = crate::combat_core::CombatState { player_taken: 0, ..Default::default() };
            let mut c_new = crate::combat_core::CombatState { player_taken: 0, ..Default::default() };
            let o_old = base_use_bandage(&mut m_old, &mut c_old);
            let o_new = use_bandage(&mut m_new, &mut c_new);
            assert_eq!(o_new, BandageOutcome::FullHealth);
            assert_eq!(o_new, o_old);
            assert_eq!((m_new.bandages, c_new.player_taken), (3, 0));

            let mut m0_old = Materials { bandages: 0, ..Default::default() };
            let mut m0_new = m0_old;
            let mut ci_old = crate::combat_core::CombatState { player_taken: 40, ..Default::default() };
            let mut ci_new = crate::combat_core::CombatState { player_taken: 40, ..Default::default() };
            let o0_old = base_use_bandage(&mut m0_old, &mut ci_old);
            let o0_new = use_bandage(&mut m0_new, &mut ci_new);
            assert_eq!(o0_new, BandageOutcome::NoBandages);
            assert_eq!(o0_new, o0_old);
            assert_eq!((m0_new.bandages, ci_new.player_taken), (0, 40));

            let mut cf_old = crate::combat_core::CombatState { player_taken: 0, ..Default::default() };
            let mut cf_new = crate::combat_core::CombatState { player_taken: 0, ..Default::default() };
            let of_old = base_use_bandage(&mut m0_old, &mut cf_old);
            let of_new = use_bandage(&mut m0_new, &mut cf_new);
            assert_eq!(of_new, BandageOutcome::NoBandages);
            assert_eq!(of_new, of_old);
            assert_eq!((m0_new.bandages, cf_new.player_taken), (0, 0));
        }
    }
}
