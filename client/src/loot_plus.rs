//! LOOT-PLUS-1 — Conquer Online-style +1/+2 drops combined onto the existing Temper +N track (up to +9).
//!
//! Sherif's Dec 18 voice ruling & 4-seat LOOT-VALUE-1 consensus:
//! - Ordinary monster drops (+1 / +2) always carry real upgrade value (never 99% trash).
//! - Both crafted/common gear (Forged Blade) and named finds can be combined up to +9 on the existing Temper +N ladder.
//! - Combine lives in unified Inventory (I) with zero greyed buttons (shown only when equipped, < +9, and a drop is held).
//! - Per-item Temper +N and +1/+2 drop counts persist in powrush_local_session.json with #[serde(default)].

use std::collections::BTreeMap;

use bevy::prelude::*;

use crate::combat_core::{CombatState, HEALTH};
use crate::droid::DroidState;
use crate::first_harvest_epiphany::FirstHarvestEpiphany;
use crate::forge::CraftedGear;
use crate::hunt_skin::{ADDED_SECS, INVENTORY_FULL};
use crate::loot_drops::FoundFinds;

fn just_defeated(before: u32, after: u32) -> bool {
    before < HEALTH && after >= HEALTH
}

/// Plain name for ordinary plus-fodder drops (Sherif may veto; LOOT-VALUE-1 §4).
pub const PLUS_DROP_NAME: &str = "Plain Blade";
/// Shared cap per plus-drop tier in Inventory (matches MATERIAL_CAP = 99).
pub const PLUS_DROP_CAP: u32 = 99;
/// Existing Temper +N ceiling (shared/temper.rs:12 = 9).
pub const TEMPER_MAX: u8 = shared::temper::TEMPER_MAX;
/// Per-level strike bonus added by each +1 Temper step on equipped gear.
pub const TEMPER_STRIKE_PER_LEVEL: u32 = 1;

/// Owned +1/+2 gear drops and per-item Temper +N levels (crafted gear and named finds share one ladder).
#[derive(Resource, Debug, Default, Clone, PartialEq, Eq)]
pub struct LootPlusState {
    pub plus1_drops: u32,
    pub plus2_drops: u32,
    pub gear_temper: BTreeMap<String, u8>,
    pub drop_roll_count: u32,
}

impl LootPlusState {
    /// Current Temper +N level for `name` (0..=TEMPER_MAX).
    pub fn temper_of(&self, name: &str) -> u8 {
        self.gear_temper.get(name).copied().unwrap_or(0).min(TEMPER_MAX)
    }

    /// True when the player holds at least one +1 or +2 plus-drop.
    pub fn has_any_drops(&self) -> bool {
        self.plus1_drops > 0 || self.plus2_drops > 0
    }

    /// Adds one +1 or +2 drop up to PLUS_DROP_CAP. Returns false when at cap or invalid tier.
    pub fn add_drop(&mut self, tier: u8) -> bool {
        match tier {
            1 if self.plus1_drops < PLUS_DROP_CAP => {
                self.plus1_drops += 1;
                true
            }
            2 if self.plus2_drops < PLUS_DROP_CAP => {
                self.plus2_drops += 1;
                true
            }
            _ => false,
        }
    }

    /// Restores from powrush_local_session.json; older saves (None) load cleanly at 0 / empty.
    pub fn from_save(
        plus1: Option<u32>,
        plus2: Option<u32>,
        gear_temper: Option<BTreeMap<String, u8>>,
    ) -> Self {
        let mut clean = BTreeMap::new();
        if let Some(map) = gear_temper {
            for (k, v) in map {
                let clamped = v.min(TEMPER_MAX);
                if clamped > 0 && !k.is_empty() {
                    clean.insert(k, clamped);
                }
            }
        }
        Self {
            plus1_drops: plus1.unwrap_or(0).min(PLUS_DROP_CAP),
            plus2_drops: plus2.unwrap_or(0).min(PLUS_DROP_CAP),
            gear_temper: clean,
            drop_roll_count: 0,
        }
    }

    /// Returns a compact map for persistence, or None when no gear has been tempered.
    pub fn saved_temper(&self) -> Option<BTreeMap<String, u8>> {
        let clean: BTreeMap<String, u8> = self
            .gear_temper
            .iter()
            .filter_map(|(k, &v)| {
                let c = v.min(TEMPER_MAX);
                (c > 0 && !k.is_empty()).then(|| (k.clone(), c))
            })
            .collect();
        if clean.is_empty() { None } else { Some(clean) }
    }
}

/// Deterministic +1/+2 kill drop roll (no paid randomness; every kill yields usable upgrade fodder).
/// Prowler: +1 on rolls 0, 1 and +2 on every 3rd kill (roll 2, 5, ...).
/// Threshold Sentry: +2 on even rolls (0, 2, ...) and +1 on odd rolls.
pub fn roll_kill_plus_tier(is_sentry: bool, roll_index: u32) -> u8 {
    if is_sentry {
        if roll_index.is_multiple_of(2) { 2 } else { 1 }
    } else if roll_index % 3 == 2 {
        2
    } else {
        1
    }
}

/// Label for a plus-drop tier: "Plain Blade +1" or "Plain Blade +2".
pub fn drop_label(tier: u8) -> String {
    format!("{PLUS_DROP_NAME} +{tier}")
}

/// Crisp drop toast: "Plain Blade +1 added" / "Plain Blade +2 added" (<=6 words, <=44 chars).
pub fn drop_added_line(tier: u8) -> String {
    format!("{PLUS_DROP_NAME} +{tier} added")
}

/// Crisp combine toast: "<Gear> +N · combined" (matches LOOT-VALUE-1 §4, <=6 words, <=44 chars).
pub fn combined_line(name: &str, level: u8) -> String {
    format!("{name} +{level} · combined")
}

/// True for any LOOT-PLUS-1 toast so clean/Minimal HUD keeps reward lines visible.
pub fn pulse_line_is_loot_plus(line: &str) -> bool {
    if line == drop_added_line(1) || line == drop_added_line(2) {
        return true;
    }
    let Some(prefix) = line.strip_suffix(" · combined") else {
        return false;
    };
    let Some((_, num)) = prefix.rsplit_once(" +") else {
        return false;
    };
    num.parse::<u8>().is_ok_and(|n| (1..=TEMPER_MAX).contains(&n))
}

/// Strike bonus contributed by a gear piece's Temper +N level (bounded at TEMPER_MAX = 9).
pub fn temper_strike_bonus(level: u8) -> u32 {
    u32::from(level.min(TEMPER_MAX)) * TEMPER_STRIKE_PER_LEVEL
}

/// Display name for a gear piece with its Temper +N suffix when > 0 ("Forged Blade +1").
pub fn gear_display_name(name: &str, level: u8) -> String {
    let lvl = level.min(TEMPER_MAX);
    if lvl > 0 {
        format!("{name} +{lvl}")
    } else {
        name.to_string()
    }
}

/// Inventory GEAR rows for held +1/+2 drops (omits zero-count tiers).
pub fn drop_rows(plus: &LootPlusState) -> Vec<String> {
    let mut rows = Vec::new();
    if plus.plus1_drops > 0 {
        let label = drop_label(1);
        rows.push(if plus.plus1_drops > 1 {
            format!("{label} ×{}", plus.plus1_drops)
        } else {
            label
        });
    }
    if plus.plus2_drops > 0 {
        let label = drop_label(2);
        rows.push(if plus.plus2_drops > 1 {
            format!("{label} ×{}", plus.plus2_drops)
        } else {
            label
        });
    }
    rows
}

/// Currently equipped gear name from the single unified equip slot (named find OR crafted gear).
pub fn equipped_gear_name<'a>(
    finds: Option<&'a FoundFinds>,
    crafted: Option<&'a CraftedGear>,
) -> Option<&'a str> {
    finds
        .and_then(FoundFinds::equipped_find)
        .map(|f| f.name)
        .or_else(|| crafted.and_then(CraftedGear::equipped_name))
}

/// Zero-greyed-buttons gate for Inventory's Combine action:
/// true ONLY when gear is equipped, below +9 cap, and at least one +1/+2 drop is carried.
pub fn can_combine(
    finds: Option<&FoundFinds>,
    crafted: Option<&CraftedGear>,
    plus: Option<&LootPlusState>,
) -> bool {
    let (Some(name), Some(plus)) = (equipped_gear_name(finds, crafted), plus) else {
        return false;
    };
    plus.temper_of(name) < TEMPER_MAX && plus.has_any_drops()
}

/// Consumes one +1 drop (preferred so +2 isn't wasted near cap) or one +2 drop to raise the
/// equipped gear's Temper +N level (capped cleanly at TEMPER_MAX = 9). Returns (name, new_level).
pub fn combine_equipped(
    finds: Option<&FoundFinds>,
    crafted: Option<&CraftedGear>,
    plus: &mut LootPlusState,
) -> Option<(String, u8)> {
    let name = equipped_gear_name(finds, crafted)?.to_string();
    let cur = plus.temper_of(&name);
    if cur >= TEMPER_MAX {
        return None;
    }
    let step: u8 = if plus.plus1_drops > 0 {
        plus.plus1_drops -= 1;
        1
    } else if plus.plus2_drops > 0 {
        plus.plus2_drops -= 1;
        2
    } else {
        return None;
    };
    let next = cur.saturating_add(step).min(TEMPER_MAX);
    plus.gear_temper.insert(name.clone(), next);
    Some((name, next))
}

/// Awards a Conquer Online-style +1/+2 drop whenever a Prowler or Threshold Sentry goes down.
fn award_plus_drops_on_kill(
    time: Res<Time>,
    combat: Option<Res<CombatState>>,
    droid: Option<Res<DroidState>>,
    mut plus: ResMut<LootPlusState>,
    mut epi: Option<ResMut<FirstHarvestEpiphany>>,
    mut last: Local<(u32, u32)>,
) {
    let mut awarded: Option<Result<u8, ()>> = None;
    if let Some(c) = combat.as_ref() {
        let before = std::mem::replace(&mut last.0, c.predator_taken);
        if just_defeated(before, c.predator_taken) {
            let roll = plus.drop_roll_count;
            plus.drop_roll_count = plus.drop_roll_count.wrapping_add(1);
            let tier = roll_kill_plus_tier(false, roll);
            awarded = Some(if plus.add_drop(tier) { Ok(tier) } else { Err(()) });
        }
    }
    if let Some(d) = droid.as_ref() {
        let before = std::mem::replace(&mut last.1, d.taken);
        if just_defeated(before, d.taken) {
            let roll = plus.drop_roll_count;
            plus.drop_roll_count = plus.drop_roll_count.wrapping_add(1);
            let tier = roll_kill_plus_tier(true, roll);
            awarded = Some(if plus.add_drop(tier) { Ok(tier) } else { Err(()) });
        }
    }
    if let (Some(res), Some(epi)) = (awarded, epi.as_mut()) {
        let now = time.elapsed_secs_f64();
        let line = match res {
            Ok(tier) => drop_added_line(tier),
            Err(()) => INVENTORY_FULL.to_string(),
        };
        if !crate::combat_core::is_kill_line(&epi.pulse_line) || now >= epi.pulse_until {
            epi.pulse_line = line;
            epi.pulse_until = now + ADDED_SECS;
        }
    }
}

pub struct LootPlusPlugin;

impl Plugin for LootPlusPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LootPlusState>()
            .add_systems(Update, award_plus_drops_on_kill);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat_core::{land_hit_geared, CombatState, HEALTH, HIT};
    use crate::difficulty::DifficultyTier;
    use crate::forge::FORGED_BLADE;
    use crate::gear_power::{
        active_strike_bonus_with_plus, equipped_gear_line_with_plus, strike_power_with_plus,
        FORGED_BLADE_STRIKE_BONUS,
    };
    use crate::human_inventory::{valid_inventory_actions, InventoryAction};
    use crate::skill_xp::SkillXp;
    use shared::temper::NAMED_FINDS;

    fn equipped_forged() -> CraftedGear {
        let mut g = CraftedGear::default();
        g.add(FORGED_BLADE);
        assert!(g.equip(FORGED_BLADE));
        g
    }

    fn equipped_find() -> FoundFinds {
        let mut f = FoundFinds::default();
        let name = NAMED_FINDS[0].name;
        f.names.push(name);
        assert!(f.equip_named(name));
        f
    }

    #[test]
    fn lp1_drop_rolls_and_cap_award_plus1_and_plus2() {
        assert_eq!(roll_kill_plus_tier(false, 0), 1);
        assert_eq!(roll_kill_plus_tier(false, 1), 1);
        assert_eq!(roll_kill_plus_tier(false, 2), 2);
        assert_eq!(roll_kill_plus_tier(true, 0), 2);
        assert_eq!(roll_kill_plus_tier(true, 1), 1);

        let mut plus = LootPlusState::default();
        assert!(plus.add_drop(1));
        assert!(plus.add_drop(2));
        assert_eq!((plus.plus1_drops, plus.plus2_drops), (1, 1));
        assert_eq!(drop_rows(&plus), vec!["Plain Blade +1", "Plain Blade +2"]);

        plus.plus1_drops = PLUS_DROP_CAP;
        assert!(!plus.add_drop(1), "cap prevents overflow");
        assert_eq!(plus.plus1_drops, PLUS_DROP_CAP);
    }

    #[test]
    fn lp1_kill_system_awards_drops_on_prowler_and_sentry_defeat() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, LootPlusPlugin))
            .init_resource::<CombatState>()
            .init_resource::<DroidState>()
            .init_resource::<FirstHarvestEpiphany>();
        app.update();

        // Prowler defeat -> +1 drop
        app.world_mut().resource_mut::<CombatState>().predator_taken = HEALTH;
        app.update();
        let s = app.world().resource::<LootPlusState>();
        assert_eq!(s.plus1_drops, 1);
        assert_eq!(s.plus2_drops, 0);
        assert_eq!(app.world().resource::<FirstHarvestEpiphany>().pulse_line, "Plain Blade +1 added");

        // Sentry defeat -> roll 1 on sentry -> +1 drop, then reset and defeat again -> roll 2 -> +2 drop
        app.world_mut().resource_mut::<DroidState>().taken = HEALTH;
        app.update();
        app.world_mut().resource_mut::<DroidState>().taken = 0;
        app.update();
        app.world_mut().resource_mut::<DroidState>().taken = HEALTH;
        app.update();
        let s = app.world().resource::<LootPlusState>();
        assert_eq!(s.plus1_drops, 2);
        assert_eq!(s.plus2_drops, 1);
    }

    #[test]
    fn lp1_combine_upgrades_crafted_gear_and_named_finds_up_to_plus9_cap() {
        let crafted = equipped_forged();
        let mut plus = LootPlusState {
            plus1_drops: 1,
            plus2_drops: 1,
            ..Default::default()
        };

        // First combine consumes +1 -> Forged Blade +1
        let first = combine_equipped(None, Some(&crafted), &mut plus);
        assert_eq!(first, Some((FORGED_BLADE.to_string(), 1)));
        assert_eq!((plus.plus1_drops, plus.plus2_drops), (0, 1));
        assert_eq!(plus.temper_of(FORGED_BLADE), 1);
        assert_eq!(combined_line(FORGED_BLADE, 1), "Forged Blade +1 · combined");

        // Second combine consumes +2 -> Forged Blade +3
        let second = combine_equipped(None, Some(&crafted), &mut plus);
        assert_eq!(second, Some((FORGED_BLADE.to_string(), 3)));
        assert_eq!((plus.plus1_drops, plus.plus2_drops), (0, 0));

        // Named find is equally eligible on the same Temper +N ladder
        let finds = equipped_find();
        plus.plus2_drops = 1;
        let find_res = combine_equipped(Some(&finds), None, &mut plus);
        assert_eq!(find_res, Some((NAMED_FINDS[0].name.to_string(), 2)));
        assert_eq!(plus.temper_of(NAMED_FINDS[0].name), 2);

        // Cap at +9: +8 + (+2 drop) clamps cleanly to +9; at +9 combine returns None and spends nothing
        plus.gear_temper.insert(FORGED_BLADE.to_string(), 8);
        plus.plus2_drops = 2;
        let capped = combine_equipped(None, Some(&crafted), &mut plus);
        assert_eq!(capped, Some((FORGED_BLADE.to_string(), TEMPER_MAX)));
        assert_eq!(plus.plus2_drops, 1);
        assert!(!can_combine(None, Some(&crafted), Some(&plus)), "hidden at +9 cap");
        assert_eq!(combine_equipped(None, Some(&crafted), &mut plus), None);
        assert_eq!(plus.plus2_drops, 1, "no drop spent at +9 cap");
    }

    #[test]
    fn lp1_gear_power_and_combat_scale_with_temper_plus_n() {
        let crafted = equipped_forged();
        let mut plus = LootPlusState::default();
        assert_eq!(active_strike_bonus_with_plus(None, Some(&crafted), Some(&plus)), FORGED_BLADE_STRIKE_BONUS);
        assert_eq!(equipped_gear_line_with_plus(None, Some(&crafted), Some(&plus)), "Gear: Forged Blade (+4 strike)");

        plus.gear_temper.insert(FORGED_BLADE.to_string(), 2);
        assert_eq!(active_strike_bonus_with_plus(None, Some(&crafted), Some(&plus)), FORGED_BLADE_STRIKE_BONUS + 2);
        assert_eq!(strike_power_with_plus(None, Some(&crafted), Some(&plus)), HIT + FORGED_BLADE_STRIKE_BONUS + 2);
        assert_eq!(equipped_gear_line_with_plus(None, Some(&crafted), Some(&plus)), "Gear: Forged Blade +2 (+6 strike)");

        // Live combat hit deals HIT + 4 + 2 = 14 on Sworn (div 1)
        let (mut c, mut s) = (CombatState::default(), SkillXp::default());
        assert!(land_hit_geared(&mut c, &mut s, true, DifficultyTier::Sworn, None, (None, Some(&crafted), Some(&plus))).0);
        assert_eq!(c.predator_taken, HIT + FORGED_BLADE_STRIKE_BONUS + 2);

        // Named find also scales with Temper +N
        let finds = equipped_find();
        let base = crate::combat_core::equipped_strike_bonus(Some(&finds));
        plus.gear_temper.insert(NAMED_FINDS[0].name.to_string(), 3);
        assert_eq!(active_strike_bonus_with_plus(Some(&finds), None, Some(&plus)), base + 3);
        assert_eq!(
            equipped_gear_line_with_plus(Some(&finds), None, Some(&plus)),
            format!("Gear: {} +3 (+{} strike)", NAMED_FINDS[0].name, base + 3)
        );
    }

    #[test]
    fn lp1_zero_greyed_buttons_gating_and_clean_hud_toasts() {
        let mut crafted = CraftedGear::default();
        crafted.add(FORGED_BLADE);
        let mut plus = LootPlusState { plus1_drops: 1, ..Default::default() };

        // Owned but unequipped -> no Combine (Equip + Salvage/Guard valid)
        let unequipped = valid_inventory_actions(None, Some(&crafted), Some(&plus), None, None);
        assert!(unequipped.contains(&InventoryAction::Equip));
        assert!(!unequipped.contains(&InventoryAction::Combine));

        // Equipped + drop held -> Equip and Combine
        assert!(crafted.equip(FORGED_BLADE));
        let equipped = valid_inventory_actions(None, Some(&crafted), Some(&plus), None, None);
        assert!(equipped.contains(&InventoryAction::Equip));
        assert!(equipped.contains(&InventoryAction::Combine));

        // At +9 cap -> Combine hidden
        plus.gear_temper.insert(FORGED_BLADE.to_string(), TEMPER_MAX);
        let capped = valid_inventory_actions(None, Some(&crafted), Some(&plus), None, None);
        assert!(capped.contains(&InventoryAction::Equip));
        assert!(!capped.contains(&InventoryAction::Combine));

        // Clean HUD passes both drop and combine toasts
        assert!(crate::hud_presets::pulse_passes_clean_hide("Plain Blade +1 added"));
        assert!(crate::hud_presets::pulse_passes_clean_hide("Plain Blade +2 added"));
        assert!(crate::hud_presets::pulse_passes_clean_hide("Forged Blade +1 · combined"));
        assert!(!crate::hud_presets::pulse_passes_clean_hide("Forged Blade +10 · combined"));
    }

    #[test]
    fn lp1_save_load_from_save_clamps_and_handles_older_saves() {
        let empty = LootPlusState::from_save(None, None, None);
        assert_eq!(empty, LootPlusState::default());

        let mut map = BTreeMap::new();
        map.insert(FORGED_BLADE.to_string(), 14);
        map.insert("ZeroItem".to_string(), 0);
        let loaded = LootPlusState::from_save(Some(PLUS_DROP_CAP + 5), Some(3), Some(map));
        assert_eq!(loaded.plus1_drops, PLUS_DROP_CAP);
        assert_eq!(loaded.plus2_drops, 3);
        assert_eq!(loaded.temper_of(FORGED_BLADE), TEMPER_MAX);
        assert!(!loaded.gear_temper.contains_key("ZeroItem"));
        assert_eq!(loaded.saved_temper().unwrap().get(FORGED_BLADE), Some(&TEMPER_MAX));
    }
}
