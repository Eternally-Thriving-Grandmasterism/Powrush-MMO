//! GEAR-FELT-1 — felt combat power from equipped crafted gear and named finds inside the class kit.
//!
//! Sherif's Dec 16 1a ruling (t3251u): smithed weapons and armour add fight power inside the class kit so players
//! can craft, hunt, or go beyond for loot. This module is the single source of truth for active strike power and
//! the unified Inventory GEAR readout, structured so LOOT-PLUS-1 can layer +1..+9 Temper scaling directly on top.

use crate::combat_core::{equipped_strike_bonus, HIT};
use crate::forge::{CraftedGear, FORGED_BLADE};
use crate::loot_drops::FoundFinds;
use crate::loot_plus::{equipped_gear_name, gear_display_name, temper_strike_bonus, LootPlusState};

/// Base strike bonus for a Forged Blade (+4 on top of base HIT 8 = 12 per strike, +50% strike power).
/// Leaves clean headroom for LOOT-PLUS-1 (+1..+9 Temper scaling). Playtest-tunable; Sherif may veto.
pub const FORGED_BLADE_STRIKE_BONUS: u32 = 4;

/// Base strike bonus for a crafted gear piece by name (0 for unknown names).
/// Modular hook for LOOT-PLUS-1 to layer +1..+9 Temper scaling on top of crafted base power.
pub fn crafted_base_bonus(name: &str) -> u32 {
    match name {
        FORGED_BLADE => FORGED_BLADE_STRIKE_BONUS,
        _ => 0,
    }
}

/// Active strike bonus from the currently equipped owned crafted gear piece (0 when none equipped or unowned).
pub fn crafted_strike_bonus(crafted: Option<&CraftedGear>) -> u32 {
    crafted
        .and_then(CraftedGear::equipped_name)
        .map(crafted_base_bonus)
        .unwrap_or(0)
}

/// Unified active strike bonus from the single equipped slot (named find OR crafted gear, mutually exclusive).
/// Returns 0 when nothing is equipped so base class-kit strike damage stays untouched.
pub fn active_strike_bonus(finds: Option<&FoundFinds>, crafted: Option<&CraftedGear>) -> u32 {
    active_strike_bonus_with_plus(finds, crafted, None)
}

/// LOOT-PLUS-1 — unified active strike bonus including the equipped piece's Temper +N level (0..=9).
pub fn active_strike_bonus_with_plus(
    finds: Option<&FoundFinds>,
    crafted: Option<&CraftedGear>,
    plus: Option<&LootPlusState>,
) -> u32 {
    let base = if finds.and_then(FoundFinds::equipped_find).is_some() {
        equipped_strike_bonus(finds)
    } else {
        crafted_strike_bonus(crafted)
    };
    let temper = equipped_gear_name(finds, crafted)
        .map(|name| temper_strike_bonus(plus.map_or(0, |p| p.temper_of(name))))
        .unwrap_or(0);
    base + temper
}

/// Total per-hit strike power (base HIT + active equipped gear bonus).
pub fn strike_power(finds: Option<&FoundFinds>, crafted: Option<&CraftedGear>) -> u32 {
    HIT + active_strike_bonus(finds, crafted)
}

/// Total per-hit strike power including Temper +N.
pub fn strike_power_with_plus(
    finds: Option<&FoundFinds>,
    crafted: Option<&CraftedGear>,
    plus: Option<&LootPlusState>,
) -> u32 {
    HIT + active_strike_bonus_with_plus(finds, crafted, plus)
}

/// Legible GEAR header line for unified Inventory (I).
/// Examples: "Gear: none equipped", "Gear: Forged Blade (+4 strike)", "Gear: Steady Climate Pick (+1 strike)".
pub fn equipped_gear_line(finds: Option<&FoundFinds>, crafted: Option<&CraftedGear>) -> String {
    equipped_gear_line_with_plus(finds, crafted, None)
}

/// LOOT-PLUS-1 — GEAR header line showing Temper +N on the equipped gear name and total strike bonus.
/// Examples: "Gear: Forged Blade +1 (+5 strike)", "Gear: Steady Climate Pick +2 (+3 strike)".
pub fn equipped_gear_line_with_plus(
    finds: Option<&FoundFinds>,
    crafted: Option<&CraftedGear>,
    plus: Option<&LootPlusState>,
) -> String {
    let Some(name) = equipped_gear_name(finds, crafted) else {
        return "Gear: none equipped".into();
    };
    let shown = gear_display_name(name, plus.map_or(0, |p| p.temper_of(name)));
    let bonus = active_strike_bonus_with_plus(finds, crafted, plus);
    if bonus > 0 {
        format!("Gear: {shown} (+{bonus} strike)")
    } else {
        format!("Gear: {shown}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat_core::{land_hit_geared, pool_div_for, CombatState, HEALTH};
    use crate::difficulty::DifficultyTier;
    use crate::droid::{geared_strike_step, DroidState, DROID_NAME};
    use crate::human_inventory::cycle_all_equipped;
    use crate::skill_xp::SkillXp;
    use shared::temper::NAMED_FINDS;

    fn forged_equipped() -> CraftedGear {
        let mut g = CraftedGear::default();
        g.add(FORGED_BLADE);
        assert!(g.equip(FORGED_BLADE));
        g
    }

    #[test]
    fn gf1_b1_unequipped_adds_zero_and_keeps_base_strike() {
        assert_eq!(active_strike_bonus(None, None), 0);
        assert_eq!(strike_power(None, None), HIT);
        assert_eq!(equipped_gear_line(None, None), "Gear: none equipped");

        let (mut c, mut s) = (CombatState::default(), SkillXp::default());
        assert!(land_hit_geared(&mut c, &mut s, true, DifficultyTier::Sheltered, None, (None, None, None)).0);
        assert_eq!(c.predator_taken, HIT);

        let (mut d, mut last) = (DroidState::default(), 0);
        let line = geared_strike_step(&mut d, &mut last, 1, (true, true), active_strike_bonus(None, None));
        assert_eq!(d.taken, HIT);
        assert_eq!(line.as_deref(), Some("Threshold Sentry 192 / 200"));
    }

    #[test]
    fn gf1_b2_forged_blade_adds_strike_bonus_and_downs_foes_faster() {
        let gear = forged_equipped();
        assert_eq!(active_strike_bonus(None, Some(&gear)), FORGED_BLADE_STRIKE_BONUS);
        assert_eq!(strike_power(None, Some(&gear)), HIT + FORGED_BLADE_STRIKE_BONUS);
        assert_eq!(
            equipped_gear_line(None, Some(&gear)),
            format!("Gear: {FORGED_BLADE} (+{FORGED_BLADE_STRIKE_BONUS} strike)")
        );

        // Full 200-HP Prowler: 12/hit -> 17 hits vs 25 unequipped.
        let (mut c, mut s, mut hits) = (CombatState::default(), SkillXp::default(), 0u32);
        while c.predator_taken < HEALTH {
            assert!(land_hit_geared(&mut c, &mut s, true, DifficultyTier::Sworn, None, (None, Some(&gear), None)).0);
            hits += 1;
        }
        assert_eq!(hits, HEALTH.div_ceil(HIT + FORGED_BLADE_STRIKE_BONUS));

        // Sheltered Sanctuary Prowler (shown pool 100): 12/hit -> 88 / 100 after 1 hit, 9 hits to down vs 13 unequipped.
        let mut sc = CombatState { pool_div: pool_div_for(DifficultyTier::Sheltered), ..Default::default() };
        let mut ss = SkillXp::default();
        assert!(land_hit_geared(&mut sc, &mut ss, true, DifficultyTier::Sheltered, None, (None, Some(&gear), None)).0);
        assert_eq!(sc.shown_pool(), (88, 100));

        // Heartwood Threshold Sentry: 12/hit -> 188 / 200 after 1 hit, 17 hits to down vs 25 unequipped.
        let (mut d, mut last) = (DroidState::default(), 0);
        let bonus = active_strike_bonus(None, Some(&gear));
        let first = geared_strike_step(&mut d, &mut last, 1, (true, true), bonus);
        assert_eq!(d.taken, HIT + FORGED_BLADE_STRIKE_BONUS);
        assert_eq!(first.as_deref(), Some(&format!("{DROID_NAME} 188 / {HEALTH}")[..]));
        let mut strikes = 1u32;
        while d.taken < HEALTH {
            strikes += 1;
            geared_strike_step(&mut d, &mut last, strikes, (true, true), bonus);
        }
        assert_eq!(strikes, HEALTH.div_ceil(HIT + FORGED_BLADE_STRIKE_BONUS));
    }

    #[test]
    fn gf1_b3_named_find_adds_standing_bonus_through_active_strike_bonus() {
        let all = FoundFinds { names: NAMED_FINDS.iter().map(|f| f.name).collect(), ..Default::default() };
        for (idx, want_bonus) in [(0usize, 1u32), (2, 2), (4, 3)] {
            let f = FoundFinds { equipped: Some(all.names[idx]), ..all.clone() };
            assert_eq!(active_strike_bonus(Some(&f), None), want_bonus, "{}", all.names[idx]);
            assert_eq!(
                equipped_gear_line(Some(&f), None),
                format!("Gear: {} (+{want_bonus} strike)", all.names[idx])
            );
            assert!(equipped_gear_line(Some(&f), None).len() <= 44);
            let (mut c, mut s) = (CombatState::default(), SkillXp::default());
            assert!(land_hit_geared(&mut c, &mut s, true, DifficultyTier::Sheltered, None, (Some(&f), None, None)).0);
            assert_eq!(c.predator_taken, HIT + want_bonus);
        }
    }

    #[test]
    fn gf1_b4_switching_equipped_gear_updates_active_bonus_immediately() {
        let mut finds = FoundFinds { names: vec![NAMED_FINDS[1].name], ..Default::default() };
        let mut gear = CraftedGear::default();
        gear.add(FORGED_BLADE);

        assert_eq!(active_strike_bonus(Some(&finds), Some(&gear)), 0);
        assert!(cycle_all_equipped(Some(&mut finds), Some(&mut gear)));
        assert_eq!(active_strike_bonus(Some(&finds), Some(&gear)), 1);
        assert_eq!(
            equipped_gear_line(Some(&finds), Some(&gear)),
            format!("Gear: {} (+1 strike)", NAMED_FINDS[1].name)
        );

        assert!(cycle_all_equipped(Some(&mut finds), Some(&mut gear)));
        assert_eq!(active_strike_bonus(Some(&finds), Some(&gear)), FORGED_BLADE_STRIKE_BONUS);
        assert_eq!(
            equipped_gear_line(Some(&finds), Some(&gear)),
            format!("Gear: {FORGED_BLADE} (+{FORGED_BLADE_STRIKE_BONUS} strike)")
        );

        assert!(cycle_all_equipped(Some(&mut finds), Some(&mut gear)));
        assert_eq!(active_strike_bonus(Some(&finds), Some(&gear)), 0);
        assert_eq!(equipped_gear_line(Some(&finds), Some(&gear)), "Gear: none equipped");
    }

    #[test]
    fn gf1_b5_unowned_or_unknown_crafted_gear_adds_zero() {
        let unowned = CraftedGear { items: vec![], equipped: Some(FORGED_BLADE.into()) };
        assert_eq!(active_strike_bonus(None, Some(&unowned)), 0);
        assert_eq!(equipped_gear_line(None, Some(&unowned)), "Gear: none equipped");

        let unknown = CraftedGear { items: vec!["Mystery Spoon".into()], equipped: Some("Mystery Spoon".into()) };
        assert_eq!(active_strike_bonus(None, Some(&unknown)), 0);
        assert_eq!(equipped_gear_line(None, Some(&unknown)), "Gear: Mystery Spoon");
    }

    #[test]
    fn gf1_b6_persistence_round_trip_preserves_forged_blade_bonus_and_old_saves_stay_base() {
        let loaded = CraftedGear::from_save(Some(vec![FORGED_BLADE.into()]), Some(FORGED_BLADE.into()));
        assert_eq!(active_strike_bonus(None, Some(&loaded)), FORGED_BLADE_STRIKE_BONUS);

        let older_save = CraftedGear::from_save(None, None);
        assert_eq!(active_strike_bonus(None, Some(&older_save)), 0);
    }
}
