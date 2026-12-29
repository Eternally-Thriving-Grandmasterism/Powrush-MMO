//! INTENT-SEAM-1: engine-free economy intents, pure validation and apply.
//!
//! Third authority-seam card from docs/NET_CANON.md section 3 and
//! docs/ECONOMY_CANON.md section 7. Pure Rust in `shared/` with no Bevy
//! dependency and no RNG usage.
//!
//! Player economy actions are represented as typed intents carrying stable
//! IDs. `apply_intent` validates an intent against `EconomyState` and returns
//! either a new `EconomyState` plus an `IntentEffect`, or a typed
//! `IntentReject`, leaving the input state unchanged.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

/// Maximum stack per material in the unified Inventory (matches client hunt_skin::MATERIAL_CAP).
pub const MATERIAL_CAP: u32 = 50;

/// Maximum held gear icon slots in unified Inventory (matches client item_link::ICON_SLOTS).
pub const GEAR_ICON_SLOTS: usize = 6;

/// Maximum Temper +N level (matches shared::temper::TEMPER_MAX).
pub const TEMPER_MAX: u8 = crate::temper::TEMPER_MAX;

/// Rustgate Deal 1 cost: 3 Scrap for 1 Ore.
pub const RUSTGATE_SCRAP_PER_ORE: u32 = 3;

/// Rustgate Deal 2 cost: 4 Scrap for +1 Temper up to +9.
pub const RUSTGATE_SCRAP_PER_TEMPER: u32 = 4;

/// Rustgate Deal 3 barter cost: 6 Scrap for 1 Power Cell (one-way).
pub const RUSTGATE_SCRAP_PER_POWER_CELL: u32 = 6;

/// Interim Threshold Sentry drop cadence in Heartwood: every 4th kill grants 1 Power Cell.
pub const THRESHOLD_SENTRY_KILLS_PER_POWER_CELL: u32 = 4;

/// Canonical display name of the Unbound Salvage quest reward blade.
pub const UNBOUND_REWARD_ITEM_NAME: &str = "Unbound Salvage Blade";

/// Canonical display name of the Bladehold honor duel unique blade.
pub const OATHBREAKER_ITEM_NAME: &str = "Korrath Oathbreaker Blade";

/// Smithing skill index (matches client skill_xp::SMITHING).
pub const UNBOUND_REWARD_SKILL_INDEX: usize = 7;

/// Smithing XP granted by Unbound Salvage (matches client quest_unbound.rs).
pub const UNBOUND_REWARD_SKILL_XP: u32 = 40;

/// Number of player skills (matches client skill_xp::SKILL_NAMES.len()).
pub const SKILL_COUNT: usize = 8;

/// Skill XP curve step (matches client skill_xp::XP_CURVE_STEP).
pub const XP_CURVE_STEP: u32 = 100;

/// Skill level cap (matches client skill_xp::LEVEL_CAP).
pub const LEVEL_CAP: u32 = 50;

/// Skill XP cap (matches client skill_xp::XP_CAP).
pub const XP_CAP: u32 = XP_CURVE_STEP * (LEVEL_CAP - 1) * LEVEL_CAP / 2;

/// Stable material identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum MaterialId {
    Hide,
    Scrap,
    Ore,
    Bandage,
    PowerCell,
}

impl MaterialId {
    /// Stable canonical string identifier for wire and ledger use.
    pub const fn as_id(self) -> &'static str {
        match self {
            Self::Hide => "mat:hide",
            Self::Scrap => "mat:scrap",
            Self::Ore => "mat:ore",
            Self::Bandage => "mat:bandage",
            Self::PowerCell => "mat:power-cell",
        }
    }
}

/// Stable canonical item identifier.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ItemId(pub String);

impl ItemId {
    /// Derives a deterministic ASCII canonical item id from a gear display name.
    pub fn from_gear_name(name: &str) -> Self {
        let mut slug = String::from("item:");
        let mut prev_dash = false;
        for ch in name.chars() {
            if ch.is_ascii_alphanumeric() {
                slug.push(ch.to_ascii_lowercase());
                prev_dash = false;
            } else if !prev_dash && slug.len() > 5 {
                slug.push('-');
                prev_dash = true;
            }
        }
        while slug.ends_with('-') {
            slug.pop();
        }
        Self(slug)
    }

    /// Stable id for the Unbound Salvage Blade.
    pub fn unbound_salvage_blade() -> Self {
        Self::from_gear_name(UNBOUND_REWARD_ITEM_NAME)
    }

    /// Stable id for the Korrath Oathbreaker Blade.
    pub fn korrath_oathbreaker_blade() -> Self {
        Self::from_gear_name(OATHBREAKER_ITEM_NAME)
    }

    /// Stable id for Power Cell (never salvageable).
    pub fn power_cell() -> Self {
        Self(MaterialId::PowerCell.as_id().to_string())
    }

    /// Stable id for a +1 or +2 kill-drop fodder blade.
    pub fn plus_drop(tier: u8) -> Self {
        if tier <= 1 {
            Self("item:plain-blade-plus-1".to_string())
        } else {
            Self("item:plain-blade-plus-2".to_string())
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Stable barter/service deal identifier.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct DealId(pub String);

impl DealId {
    /// Rustgate Salvage Broker Deal 1: 3 Scrap for 1 Ore.
    pub fn rustgate_scrap_for_ore() -> Self {
        Self("deal:rustgate:scrap-for-ore".to_string())
    }

    /// Rustgate Salvage Broker Deal 2: 4 Scrap for +1 Temper up to +9.
    pub fn rustgate_temper_equipped() -> Self {
        Self("deal:rustgate:temper-plus-1".to_string())
    }

    /// Rustgate Salvage Broker Deal 3: 6 Scrap bartered for 1 Power Cell, one-way.
    pub fn rustgate_scrap_for_power_cell() -> Self {
        Self("deal:rustgate:scrap-for-power-cell".to_string())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Stable quest identifier.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct QuestId(pub String);

impl QuestId {
    /// Unbound Salvage quest at the Unbound Camp in Abyssal Depths.
    pub fn unbound_salvage() -> Self {
        Self("quest:unbound-salvage".to_string())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Stable idempotent reward claim identifier.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct RewardId(pub String);

impl RewardId {
    /// Reward claim id for Unbound Salvage (+40 Smithing XP + Unbound Salvage Blade).
    pub fn unbound_salvage() -> Self {
        Self("reward:unbound-salvage".to_string())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Inventory material counts, each bounded by MATERIAL_CAP.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MaterialBag {
    #[serde(default)]
    pub hide: u32,
    #[serde(default)]
    pub scrap: u32,
    #[serde(default)]
    pub ore: u32,
    #[serde(default)]
    pub bandages: u32,
    #[serde(default)]
    pub cells: u32,
}

impl MaterialBag {
    pub const fn get(&self, id: MaterialId) -> u32 {
        match id {
            MaterialId::Hide => self.hide,
            MaterialId::Scrap => self.scrap,
            MaterialId::Ore => self.ore,
            MaterialId::Bandage => self.bandages,
            MaterialId::PowerCell => self.cells,
        }
    }

    pub fn set(&mut self, id: MaterialId, value: u32) {
        match id {
            MaterialId::Hide => self.hide = value,
            MaterialId::Scrap => self.scrap = value,
            MaterialId::Ore => self.ore = value,
            MaterialId::Bandage => self.bandages = value,
            MaterialId::PowerCell => self.cells = value,
        }
    }
}

/// Held gear entry keyed by stable ItemId while preserving display name and count.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GearEntry {
    pub id: ItemId,
    pub name: String,
    pub count: u32,
}

/// Engine-free player economy snapshot validated and transformed by `apply_intent`.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EconomyState {
    #[serde(default)]
    pub materials: MaterialBag,
    #[serde(default)]
    pub crafted_gear: BTreeMap<ItemId, GearEntry>,
    #[serde(default)]
    pub named_finds: BTreeMap<ItemId, GearEntry>,
    #[serde(default)]
    pub equipped_gear: Option<ItemId>,
    #[serde(default)]
    pub plus1_drops: u32,
    #[serde(default)]
    pub plus2_drops: u32,
    #[serde(default)]
    pub gear_temper: BTreeMap<ItemId, u8>,
    #[serde(default)]
    pub skill_xp: [u32; SKILL_COUNT],
    #[serde(default)]
    pub quest_ready: BTreeSet<QuestId>,
    #[serde(default)]
    pub claimed_rewards: BTreeSet<RewardId>,
    #[serde(default)]
    pub threshold_sentry_kills: u32,
}

impl EconomyState {
    /// Number of occupied Inventory gear icon slots (matches client item_link::held_link_items).
    pub fn gear_slot_count(&self) -> usize {
        let finds = self.named_finds.values().filter(|e| e.count > 0).count();
        let crafted = self.crafted_gear.values().filter(|e| e.count > 0).count();
        let p1 = usize::from(self.plus1_drops > 0);
        let p2 = usize::from(self.plus2_drops > 0);
        finds + crafted + p1 + p2
    }

    /// True when every Inventory gear icon slot is occupied.
    pub fn is_gear_inventory_full(&self) -> bool {
        self.gear_slot_count() >= GEAR_ICON_SLOTS
    }

    /// Current Temper +N level for `id`, clamped at TEMPER_MAX.
    pub fn temper_of(&self, id: &ItemId) -> u8 {
        self.gear_temper.get(id).copied().unwrap_or(0).min(TEMPER_MAX)
    }

    /// Returns the display name for a held crafted or named-find item.
    pub fn gear_name(&self, id: &ItemId) -> Option<&str> {
        self.named_finds
            .get(id)
            .filter(|e| e.count > 0)
            .or_else(|| self.crafted_gear.get(id).filter(|e| e.count > 0))
            .map(|e| e.name.as_str())
    }

    /// True when the player holds at least one copy of `id` in crafted gear.
    pub fn owns_crafted(&self, id: &ItemId) -> bool {
        self.crafted_gear.get(id).is_some_and(|e| e.count > 0)
    }

    /// True when the player holds at least one copy of `id` in named finds or crafted gear.
    pub fn owns_gear(&self, id: &ItemId) -> bool {
        self.gear_name(id).is_some()
    }
}

/// Inventory movement operations that economy intents rely on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum InventoryOp {
    AddMaterial { material: MaterialId, amount: u32 },
    ConsumeMaterial { material: MaterialId, amount: u32 },
    AddCraftedGear { item_id: ItemId, display_name: String },
    RemoveCraftedGear { item_id: ItemId },
    EquipGear { item_id: ItemId },
    UnequipGear,
}

/// Typed player economy intents applied by shared rules.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum EconomyIntent {
    /// Material-for-material barter deal (for example Rustgate 3 Scrap -> 1 Ore).
    BarterDeal { deal_id: DealId },
    /// Temper service on an item (for example Rustgate 4 Scrap -> +1 Temper up to +9).
    TemperItem { deal_id: DealId, item_id: Option<ItemId> },
    /// Salvage a held gear item or plus drop for deterministic Scrap + Bandages.
    SalvageItem { item_id: ItemId },
    /// Claim a quest reward idempotently by stable quest and reward IDs.
    ClaimQuestReward { quest_id: QuestId, reward_id: RewardId },
    /// Explicit inventory state move.
    InventoryMove(InventoryOp),
    /// Record one Heartwood Threshold Sentry kill; every 4th kill grants 1 Power Cell.
    RecordThresholdSentryKill,
}

/// Typed rejection returned by `apply_intent` without mutating state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum IntentReject {
    UnknownDeal(DealId),
    UnknownQuestReward { quest_id: QuestId, reward_id: RewardId },
    InsufficientMaterial { material: MaterialId, required: u32, available: u32 },
    InventoryFull,
    NoGearEquipped,
    AlreadyMaxTemper { item_id: ItemId, max: u8 },
    QuestNotReady(QuestId),
    RewardAlreadyClaimed(RewardId),
    ItemNotFound(ItemId),
    ItemNotSalvageable(ItemId),
}

/// Description of the state transition produced by a valid intent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum IntentEffect {
    Bartered {
        deal_id: DealId,
        given: (MaterialId, u32),
        received: (MaterialId, u32),
    },
    Tempered {
        item_id: ItemId,
        display_name: String,
        new_level: u8,
        cost: (MaterialId, u32),
    },
    Salvaged {
        item_id: ItemId,
        scrap_yield: u32,
        bandage_yield: u32,
    },
    QuestRewardClaimed {
        quest_id: QuestId,
        reward_id: RewardId,
        item_id: ItemId,
        item_added: bool,
        skill_index: usize,
        skill_xp: u32,
        leveled: Option<(usize, u32)>,
    },
    InventoryMoved(InventoryOp),
    ThresholdSentryKill {
        kills: u32,
        power_cell_granted: bool,
    },
}

/// Result of a validated and applied economy intent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IntentApplied {
    pub state: EconomyState,
    pub effect: IntentEffect,
}

/// Total XP required to stand at `level` (level 1 = 0). Saturating.
pub fn xp_for_level(level: u32) -> u32 {
    let n = level.clamp(1, LEVEL_CAP) - 1;
    XP_CURVE_STEP.saturating_mul(n.saturating_mul(n + 1) / 2)
}

/// Skill level for total `xp` (matches client skill_xp::level_for_xp).
pub fn level_for_xp(xp: u32) -> u32 {
    (2..=LEVEL_CAP).filter(|&l| xp >= xp_for_level(l)).count() as u32 + 1
}

/// Deterministic salvage yield for crafted or named gear at `temper` (matches client salvage.rs).
pub fn salvage_yield_for_gear(temper: u8) -> (u32, u32) {
    let clamped = temper.min(TEMPER_MAX);
    (1 + (u32::from(clamped) / 3).min(2), 1)
}

/// Deterministic salvage yield for +1/+2 kill-drop fodder (matches client salvage.rs).
pub fn salvage_yield_for_plus(tier: u8) -> (u32, u32) {
    if tier <= 1 { (1, 0) } else { (2, 1) }
}

/// Preserve the offline salvage refusal order: when a yielded material would
/// exceed MATERIAL_CAP, capacity refusal precedes a missing or unsalvageable item.
pub fn salvage_refusal_with_capacity(
    materials: &MaterialBag,
    (scrap, bandages): (u32, u32),
    reject: IntentReject,
) -> IntentReject {
    let scrap_overflows = scrap > 0 && materials.scrap.saturating_add(scrap) > MATERIAL_CAP;
    let bandage_overflows =
        bandages > 0 && materials.bandages.saturating_add(bandages) > MATERIAL_CAP;
    if scrap_overflows || bandage_overflows {
        IntentReject::InventoryFull
    } else {
        reject
    }
}

/// Pure, deterministic economy intent validator and applier.
///
/// Uses no wall clock, no RNG (`sim_rng` is never touched), and no hash-map order.
pub fn apply_intent(
    state: &EconomyState,
    intent: &EconomyIntent,
) -> Result<IntentApplied, IntentReject> {
    match intent {
        EconomyIntent::BarterDeal { deal_id } => apply_barter(state, deal_id),
        EconomyIntent::TemperItem { deal_id, item_id } => {
            apply_temper(state, deal_id, item_id.as_ref())
        }
        EconomyIntent::SalvageItem { item_id } => apply_salvage(state, item_id),
        EconomyIntent::ClaimQuestReward { quest_id, reward_id } => {
            apply_claim_quest_reward(state, quest_id, reward_id)
        }
        EconomyIntent::InventoryMove(op) => apply_inventory_move(state, op),
        EconomyIntent::RecordThresholdSentryKill => apply_threshold_sentry_kill(state),
    }
}

fn apply_threshold_sentry_kill(state: &EconomyState) -> Result<IntentApplied, IntentReject> {
    let next_kills = state.threshold_sentry_kills.saturating_add(1);
    let due = next_kills.is_multiple_of(THRESHOLD_SENTRY_KILLS_PER_POWER_CELL);
    if due && state.materials.cells.saturating_add(1) > MATERIAL_CAP {
        return Err(IntentReject::InventoryFull);
    }
    let mut next = state.clone();
    next.threshold_sentry_kills = next_kills;
    if due {
        next.materials.cells += 1;
    }
    Ok(IntentApplied {
        state: next,
        effect: IntentEffect::ThresholdSentryKill {
            kills: next_kills,
            power_cell_granted: due,
        },
    })
}

fn apply_barter(state: &EconomyState, deal_id: &DealId) -> Result<IntentApplied, IntentReject> {
    if *deal_id == DealId::rustgate_scrap_for_ore() {
        let available = state.materials.scrap;
        if available < RUSTGATE_SCRAP_PER_ORE {
            return Err(IntentReject::InsufficientMaterial {
                material: MaterialId::Scrap,
                required: RUSTGATE_SCRAP_PER_ORE,
                available,
            });
        }
        if state.materials.ore.saturating_add(1) > MATERIAL_CAP {
            return Err(IntentReject::InventoryFull);
        }
        let mut next = state.clone();
        next.materials.scrap -= RUSTGATE_SCRAP_PER_ORE;
        next.materials.ore += 1;
        return Ok(IntentApplied {
            state: next,
            effect: IntentEffect::Bartered {
                deal_id: deal_id.clone(),
                given: (MaterialId::Scrap, RUSTGATE_SCRAP_PER_ORE),
                received: (MaterialId::Ore, 1),
            },
        });
    }
    if *deal_id == DealId::rustgate_scrap_for_power_cell() {
        let available = state.materials.scrap;
        if available < RUSTGATE_SCRAP_PER_POWER_CELL {
            return Err(IntentReject::InsufficientMaterial {
                material: MaterialId::Scrap,
                required: RUSTGATE_SCRAP_PER_POWER_CELL,
                available,
            });
        }
        if state.materials.cells.saturating_add(1) > MATERIAL_CAP {
            return Err(IntentReject::InventoryFull);
        }
        let mut next = state.clone();
        next.materials.scrap -= RUSTGATE_SCRAP_PER_POWER_CELL;
        next.materials.cells += 1;
        return Ok(IntentApplied {
            state: next,
            effect: IntentEffect::Bartered {
                deal_id: deal_id.clone(),
                given: (MaterialId::Scrap, RUSTGATE_SCRAP_PER_POWER_CELL),
                received: (MaterialId::PowerCell, 1),
            },
        });
    }
    Err(IntentReject::UnknownDeal(deal_id.clone()))
}

fn apply_temper(
    state: &EconomyState,
    deal_id: &DealId,
    requested_item: Option<&ItemId>,
) -> Result<IntentApplied, IntentReject> {
    if *deal_id != DealId::rustgate_temper_equipped() {
        return Err(IntentReject::UnknownDeal(deal_id.clone()));
    }
    let Some(target_id) = requested_item.or(state.equipped_gear.as_ref()) else {
        return Err(IntentReject::NoGearEquipped);
    };
    let Some(display_name) = state.gear_name(target_id).map(str::to_string) else {
        return Err(IntentReject::NoGearEquipped);
    };
    let cur = state.temper_of(target_id);
    if cur >= TEMPER_MAX {
        return Err(IntentReject::AlreadyMaxTemper {
            item_id: target_id.clone(),
            max: TEMPER_MAX,
        });
    }
    let available = state.materials.scrap;
    if available < RUSTGATE_SCRAP_PER_TEMPER {
        return Err(IntentReject::InsufficientMaterial {
            material: MaterialId::Scrap,
            required: RUSTGATE_SCRAP_PER_TEMPER,
            available,
        });
    }
    let mut next = state.clone();
    next.materials.scrap -= RUSTGATE_SCRAP_PER_TEMPER;
    let new_level = cur + 1;
    next.gear_temper.insert(target_id.clone(), new_level);
    Ok(IntentApplied {
        state: next,
        effect: IntentEffect::Tempered {
            item_id: target_id.clone(),
            display_name,
            new_level,
            cost: (MaterialId::Scrap, RUSTGATE_SCRAP_PER_TEMPER),
        },
    })
}

fn apply_salvage(state: &EconomyState, item_id: &ItemId) -> Result<IntentApplied, IntentReject> {
    if *item_id == ItemId::power_cell() || *item_id == ItemId::from_gear_name("Power Cell") {
        return Err(IntentReject::ItemNotSalvageable(item_id.clone()));
    }
    let mut next = state.clone();
    let (scrap_yield, bandage_yield) = if *item_id == ItemId::plus_drop(1) {
        if next.plus1_drops == 0 {
            return Err(IntentReject::ItemNotFound(item_id.clone()));
        }
        next.plus1_drops -= 1;
        salvage_yield_for_plus(1)
    } else if *item_id == ItemId::plus_drop(2) {
        if next.plus2_drops == 0 {
            return Err(IntentReject::ItemNotFound(item_id.clone()));
        }
        next.plus2_drops -= 1;
        salvage_yield_for_plus(2)
    } else if let Some(entry) = next.crafted_gear.get_mut(item_id) {
        if entry.count == 0 {
            return Err(IntentReject::ItemNotFound(item_id.clone()));
        }
        let temper = state.temper_of(item_id);
        entry.count -= 1;
        let removed_all = entry.count == 0;
        if removed_all {
            next.crafted_gear.remove(item_id);
            next.gear_temper.remove(item_id);
            if next.equipped_gear.as_ref() == Some(item_id) {
                next.equipped_gear = None;
            }
        }
        salvage_yield_for_gear(temper)
    } else if let Some(entry) = next.named_finds.get_mut(item_id) {
        if entry.count == 0 {
            return Err(IntentReject::ItemNotFound(item_id.clone()));
        }
        let temper = state.temper_of(item_id);
        entry.count -= 1;
        if entry.count == 0 {
            next.named_finds.remove(item_id);
            next.gear_temper.remove(item_id);
            if next.equipped_gear.as_ref() == Some(item_id) {
                next.equipped_gear = None;
            }
        }
        salvage_yield_for_gear(temper)
    } else {
        return Err(IntentReject::ItemNotFound(item_id.clone()));
    };

    let can_add_scrap = scrap_yield == 0
        || state.materials.scrap.saturating_add(scrap_yield) <= MATERIAL_CAP;
    let can_add_bandage = bandage_yield == 0
        || state.materials.bandages.saturating_add(bandage_yield) <= MATERIAL_CAP;
    if !can_add_scrap || !can_add_bandage {
        return Err(IntentReject::InventoryFull);
    }
    next.materials.scrap += scrap_yield;
    next.materials.bandages += bandage_yield;

    Ok(IntentApplied {
        state: next,
        effect: IntentEffect::Salvaged {
            item_id: item_id.clone(),
            scrap_yield,
            bandage_yield,
        },
    })
}

fn apply_claim_quest_reward(
    state: &EconomyState,
    quest_id: &QuestId,
    reward_id: &RewardId,
) -> Result<IntentApplied, IntentReject> {
    if *quest_id != QuestId::unbound_salvage() || *reward_id != RewardId::unbound_salvage() {
        return Err(IntentReject::UnknownQuestReward {
            quest_id: quest_id.clone(),
            reward_id: reward_id.clone(),
        });
    }
    if state.claimed_rewards.contains(reward_id) {
        return Err(IntentReject::RewardAlreadyClaimed(reward_id.clone()));
    }
    if !state.quest_ready.contains(quest_id) {
        return Err(IntentReject::QuestNotReady(quest_id.clone()));
    }

    let item_id = ItemId::unbound_salvage_blade();
    let already_owned = state.owns_crafted(&item_id);
    if !already_owned && state.is_gear_inventory_full() {
        return Err(IntentReject::InventoryFull);
    }

    let mut next = state.clone();
    let item_added = !already_owned;
    if item_added {
        next.crafted_gear.insert(
            item_id.clone(),
            GearEntry {
                id: item_id.clone(),
                name: UNBOUND_REWARD_ITEM_NAME.to_string(),
                count: 1,
            },
        );
    }

    let before_lvl = level_for_xp(next.skill_xp[UNBOUND_REWARD_SKILL_INDEX]);
    next.skill_xp[UNBOUND_REWARD_SKILL_INDEX] = next.skill_xp[UNBOUND_REWARD_SKILL_INDEX]
        .saturating_add(UNBOUND_REWARD_SKILL_XP)
        .min(XP_CAP);
    let after_lvl = level_for_xp(next.skill_xp[UNBOUND_REWARD_SKILL_INDEX]);
    let leveled = (after_lvl > before_lvl).then_some((UNBOUND_REWARD_SKILL_INDEX, after_lvl));

    next.quest_ready.remove(quest_id);
    next.claimed_rewards.insert(reward_id.clone());

    Ok(IntentApplied {
        state: next,
        effect: IntentEffect::QuestRewardClaimed {
            quest_id: quest_id.clone(),
            reward_id: reward_id.clone(),
            item_id,
            item_added,
            skill_index: UNBOUND_REWARD_SKILL_INDEX,
            skill_xp: UNBOUND_REWARD_SKILL_XP,
            leveled,
        },
    })
}

fn apply_inventory_move(
    state: &EconomyState,
    op: &InventoryOp,
) -> Result<IntentApplied, IntentReject> {
    let mut next = state.clone();
    match op {
        InventoryOp::AddMaterial { material, amount } => {
            let cur = next.materials.get(*material);
            if cur.saturating_add(*amount) > MATERIAL_CAP {
                return Err(IntentReject::InventoryFull);
            }
            next.materials.set(*material, cur + *amount);
        }
        InventoryOp::ConsumeMaterial { material, amount } => {
            let cur = next.materials.get(*material);
            if cur < *amount {
                return Err(IntentReject::InsufficientMaterial {
                    material: *material,
                    required: *amount,
                    available: cur,
                });
            }
            next.materials.set(*material, cur - *amount);
        }
        InventoryOp::AddCraftedGear { item_id, display_name } => {
            let already_owned = next.owns_crafted(item_id);
            if !already_owned && next.is_gear_inventory_full() {
                return Err(IntentReject::InventoryFull);
            }
            let entry = next.crafted_gear.entry(item_id.clone()).or_insert_with(|| {
                GearEntry {
                    id: item_id.clone(),
                    name: display_name.clone(),
                    count: 0,
                }
            });
            entry.count = entry.count.saturating_add(1);
        }
        InventoryOp::RemoveCraftedGear { item_id } => {
            let Some(entry) = next.crafted_gear.get_mut(item_id) else {
                return Err(IntentReject::ItemNotFound(item_id.clone()));
            };
            if entry.count == 0 {
                return Err(IntentReject::ItemNotFound(item_id.clone()));
            }
            entry.count -= 1;
            if entry.count == 0 {
                next.crafted_gear.remove(item_id);
                if next.equipped_gear.as_ref() == Some(item_id) {
                    next.equipped_gear = None;
                }
            }
        }
        InventoryOp::EquipGear { item_id } => {
            if !next.owns_gear(item_id) {
                return Err(IntentReject::ItemNotFound(item_id.clone()));
            }
            next.equipped_gear = Some(item_id.clone());
        }
        InventoryOp::UnequipGear => {
            next.equipped_gear = None;
        }
    }
    Ok(IntentApplied {
        state: next,
        effect: IntentEffect::InventoryMoved(op.clone()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::save_schema::{load_envelope_from_bytes, SaveEnvelope};
    use crate::sim_tick::{SimClock, SimRngBank};

    fn state_with_blade(name: &str, scrap: u32, temper: u8) -> (EconomyState, ItemId) {
        let id = ItemId::from_gear_name(name);
        let mut st = EconomyState::default();
        st.materials.scrap = scrap;
        st.crafted_gear.insert(
            id.clone(),
            GearEntry {
                id: id.clone(),
                name: name.to_string(),
                count: 1,
            },
        );
        st.equipped_gear = Some(id.clone());
        if temper > 0 {
            st.gear_temper.insert(id.clone(), temper);
        }
        (st, id)
    }

    #[test]
    fn intent_apply_is_deterministic_with_no_rng() {
        let mut base = EconomyState::default();
        base.materials.scrap = 15;
        base.quest_ready.insert(QuestId::unbound_salvage());

        let seq = vec![
            EconomyIntent::ClaimQuestReward {
                quest_id: QuestId::unbound_salvage(),
                reward_id: RewardId::unbound_salvage(),
            },
            EconomyIntent::InventoryMove(InventoryOp::EquipGear {
                item_id: ItemId::unbound_salvage_blade(),
            }),
            EconomyIntent::BarterDeal {
                deal_id: DealId::rustgate_scrap_for_ore(),
            },
            EconomyIntent::TemperItem {
                deal_id: DealId::rustgate_temper_equipped(),
                item_id: None,
            },
        ];

        let run = |initial: &EconomyState| {
            let mut cur = initial.clone();
            let mut effects = Vec::new();
            for intent in &seq {
                let applied = apply_intent(&cur, intent).expect("valid sequence");
                cur = applied.state;
                effects.push(applied.effect);
            }
            (cur, effects)
        };

        let (s1, e1) = run(&base);
        let (s2, e2) = run(&base);
        assert_eq!(s1, s2, "identical inputs must yield identical state without RNG");
        assert_eq!(e1, e2, "identical inputs must yield identical effects without RNG");
        assert_eq!(s1.materials.scrap, 8);
        assert_eq!(s1.materials.ore, 1);
        assert_eq!(s1.temper_of(&ItemId::unbound_salvage_blade()), 1);
        assert_eq!(s1.skill_xp[UNBOUND_REWARD_SKILL_INDEX], 40);
    }

    #[test]
    fn claim_quest_reward_is_idempotent_and_persists_in_save_envelope() {
        let mut st = EconomyState::default();
        st.quest_ready.insert(QuestId::unbound_salvage());

        let intent = EconomyIntent::ClaimQuestReward {
            quest_id: QuestId::unbound_salvage(),
            reward_id: RewardId::unbound_salvage(),
        };

        let first = apply_intent(&st, &intent).expect("first claim succeeds");
        assert_eq!(first.state.skill_xp[UNBOUND_REWARD_SKILL_INDEX], 40);
        assert!(first.state.owns_crafted(&ItemId::unbound_salvage_blade()));
        assert!(first.state.claimed_rewards.contains(&RewardId::unbound_salvage()));

        // Direct replay fails cleanly without granting a second blade or XP.
        let second = apply_intent(&first.state, &intent);
        assert_eq!(
            second,
            Err(IntentReject::RewardAlreadyClaimed(RewardId::unbound_salvage()))
        );

        // Round-trip through SAVE-SCHEMA-1 SaveEnvelope.
        let env = SaveEnvelope::new(
            "economy_intent_test",
            SimClock::default(),
            SimRngBank::default(),
            first.state.clone(),
        );
        let json = serde_json::to_string(&env).expect("serialize envelope");
        let loaded = load_envelope_from_bytes::<EconomyState>(json.as_bytes(), "economy_intent_test").expect("load envelope");
        assert_eq!(loaded.envelope.payload, first.state);

        // Even if quest_ready is tampered back in after reload, claimed_rewards blocks replay.
        let mut tampered = loaded.envelope.payload;
        tampered.quest_ready.insert(QuestId::unbound_salvage());
        assert_eq!(
            apply_intent(&tampered, &intent),
            Err(IntentReject::RewardAlreadyClaimed(RewardId::unbound_salvage()))
        );
    }

    /// Strict Scrap-equivalent valuation proving no deal or salvage loop creates value.
    /// Value weights (in Scrap units):
    /// - 1 Scrap = 1
    /// - 1 Ore = 3 (matches Rustgate 3 Scrap -> 1 Ore; exact break-even, zero profit)
    /// - 1 Bandage = 1
    /// - 1 Gear item at temper t = 4 + 4*t (strictly above max salvage yield of 3 Scrap + 1 Bandage)
    fn scrap_equivalent_value(st: &EconomyState) -> u64 {
        let mut total = u64::from(st.materials.scrap)
            + u64::from(st.materials.ore) * 3
            + u64::from(st.materials.bandages)
            + u64::from(st.materials.cells) * u64::from(RUSTGATE_SCRAP_PER_POWER_CELL);
        for (id, entry) in &st.crafted_gear {
            let t = u64::from(st.temper_of(id));
            total += u64::from(entry.count) * (4 + 4 * t);
        }
        for (id, entry) in &st.named_finds {
            let t = u64::from(st.temper_of(id));
            total += u64::from(entry.count) * (4 + 4 * t);
        }
        total += u64::from(st.plus1_drops) * 2;
        total += u64::from(st.plus2_drops) * 4;
        total
    }

    #[test]
    fn no_arbitrage_across_all_migrated_deals_and_blade_salvage_pairs() {
        let blades = ["Forged Blade", UNBOUND_REWARD_ITEM_NAME, OATHBREAKER_ITEM_NAME];

        for blade in blades {
            for temper in 0..=TEMPER_MAX {
                let (st, id) = state_with_blade(blade, 40, temper);
                let start_val = scrap_equivalent_value(&st);

                let single_intents = [
                    EconomyIntent::BarterDeal {
                        deal_id: DealId::rustgate_scrap_for_ore(),
                    },
                    EconomyIntent::BarterDeal {
                        deal_id: DealId::rustgate_scrap_for_power_cell(),
                    },
                    EconomyIntent::TemperItem {
                        deal_id: DealId::rustgate_temper_equipped(),
                        item_id: Some(id.clone()),
                    },
                    EconomyIntent::SalvageItem {
                        item_id: id.clone(),
                    },
                    EconomyIntent::InventoryMove(InventoryOp::EquipGear {
                        item_id: id.clone(),
                    }),
                    EconomyIntent::InventoryMove(InventoryOp::UnequipGear),
                    EconomyIntent::InventoryMove(InventoryOp::RemoveCraftedGear {
                        item_id: id.clone(),
                    }),
                    EconomyIntent::InventoryMove(InventoryOp::ConsumeMaterial {
                        material: MaterialId::Bandage,
                        amount: 1,
                    }),
                ];

                // Every single deal and every 2-step deal pair must never exceed starting value.
                for i1 in &single_intents {
                    if let Ok(a1) = apply_intent(&st, i1) {
                        assert!(
                            scrap_equivalent_value(&a1.state) <= start_val,
                            "single intent {:?} on {} +{} created value",
                            i1,
                            blade,
                            temper
                        );
                        for i2 in &single_intents {
                            if let Ok(a2) = apply_intent(&a1.state, i2) {
                                assert!(
                                    scrap_equivalent_value(&a2.state) <= start_val,
                                    "pair {:?} -> {:?} on {} +{} created value",
                                    i1,
                                    i2,
                                    blade,
                                    temper
                                );
                            }
                        }
                    }
                }
            }
        }

        // Explicit Temper +0 -> +9 then Salvage on both unique blades:
        // spends 36 Scrap, salvages for 3 Scrap + 1 Bandage -> strict net loss of 33 Scrap.
        for blade in blades {
            let (mut cur, id) = state_with_blade(blade, 40, 0);
            for _ in 0..TEMPER_MAX {
                cur = apply_intent(
                    &cur,
                    &EconomyIntent::TemperItem {
                        deal_id: DealId::rustgate_temper_equipped(),
                        item_id: Some(id.clone()),
                    },
                )
                .expect("temper step")
                .state;
            }
            assert_eq!(cur.materials.scrap, 4);
            let salvaged = apply_intent(&cur, &EconomyIntent::SalvageItem { item_id: id })
                .expect("salvage +9 blade");
            assert_eq!(salvaged.state.materials.scrap, 7);
            assert_eq!(salvaged.state.materials.bandages, 1);
            assert!(salvaged.state.materials.scrap < 40);
        }

        // Explicit Claim -> Salvage -> re-Claim loop is blocked by idempotency.
        let mut qst = EconomyState::default();
        qst.quest_ready.insert(QuestId::unbound_salvage());
        let claim = EconomyIntent::ClaimQuestReward {
            quest_id: QuestId::unbound_salvage(),
            reward_id: RewardId::unbound_salvage(),
        };
        let claimed = apply_intent(&qst, &claim).expect("initial claim");
        let salvaged = apply_intent(
            &claimed.state,
            &EconomyIntent::SalvageItem {
                item_id: ItemId::unbound_salvage_blade(),
            },
        )
        .expect("salvage claimed blade");
        assert_eq!(salvaged.state.materials.scrap, 1);
        assert_eq!(
            apply_intent(&salvaged.state, &claim),
            Err(IntentReject::RewardAlreadyClaimed(RewardId::unbound_salvage()))
        );

        // Named find and +1/+2 drop salvage & equip/unequip pairs never create value.
        for temper in 0..=TEMPER_MAX {
            let find_name = "Neighbour's Mend Spindle";
            let find_id = ItemId::from_gear_name(find_name);
            let mut st = EconomyState::default();
            st.materials.scrap = 20;
            st.materials.bandages = 2;
            st.plus1_drops = 2;
            st.plus2_drops = 2;
            st.named_finds.insert(
                find_id.clone(),
                GearEntry {
                    id: find_id.clone(),
                    name: find_name.to_string(),
                    count: 1,
                },
            );
            if temper > 0 {
                st.gear_temper.insert(find_id.clone(), temper);
            }
            let start_val = scrap_equivalent_value(&st);
            let intents = [
                EconomyIntent::SalvageItem { item_id: find_id.clone() },
                EconomyIntent::SalvageItem { item_id: ItemId::plus_drop(1) },
                EconomyIntent::SalvageItem { item_id: ItemId::plus_drop(2) },
                EconomyIntent::InventoryMove(InventoryOp::EquipGear { item_id: find_id.clone() }),
                EconomyIntent::InventoryMove(InventoryOp::UnequipGear),
                EconomyIntent::InventoryMove(InventoryOp::ConsumeMaterial {
                    material: MaterialId::Bandage,
                    amount: 1,
                }),
                EconomyIntent::BarterDeal { deal_id: DealId::rustgate_scrap_for_ore() },
                EconomyIntent::BarterDeal { deal_id: DealId::rustgate_scrap_for_power_cell() },
            ];
            for i1 in &intents {
                if let Ok(a1) = apply_intent(&st, i1) {
                    assert!(scrap_equivalent_value(&a1.state) <= start_val);
                    for i2 in &intents {
                        if let Ok(a2) = apply_intent(&a1.state, i2) {
                            assert!(scrap_equivalent_value(&a2.state) <= start_val);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn barter_and_temper_rejections_leave_state_unchanged() {
        let mut st = EconomyState::default();
        st.materials.scrap = 2;
        assert_eq!(
            apply_intent(
                &st,
                &EconomyIntent::BarterDeal {
                    deal_id: DealId::rustgate_scrap_for_ore(),
                }
            ),
            Err(IntentReject::InsufficientMaterial {
                material: MaterialId::Scrap,
                required: 3,
                available: 2,
            })
        );

        st.materials.scrap = 10;
        st.materials.ore = MATERIAL_CAP;
        assert_eq!(
            apply_intent(
                &st,
                &EconomyIntent::BarterDeal {
                    deal_id: DealId::rustgate_scrap_for_ore(),
                }
            ),
            Err(IntentReject::InventoryFull)
        );

        assert_eq!(
            apply_intent(
                &st,
                &EconomyIntent::TemperItem {
                    deal_id: DealId::rustgate_temper_equipped(),
                    item_id: None,
                }
            ),
            Err(IntentReject::NoGearEquipped)
        );
    }

    #[test]
    fn power_cell_threshold_sentry_drop_golden_and_deterministic_replay() {
        let mut st = EconomyState::default();
        assert_eq!((st.threshold_sentry_kills, st.materials.cells), (0, 0));

        // Kills 1-3 give 0 cells; kill 4 gives 1; kills 5-7 stay 1; kill 8 gives 2.
        let expected = [
            (1, 0, false),
            (2, 0, false),
            (3, 0, false),
            (4, 1, true),
            (5, 1, false),
            (6, 1, false),
            (7, 1, false),
            (8, 2, true),
        ];
        for (want_kills, want_cells, want_granted) in expected {
            let applied = apply_intent(&st, &EconomyIntent::RecordThresholdSentryKill)
                .expect("sentry kill intent");
            assert_eq!(
                applied.effect,
                IntentEffect::ThresholdSentryKill {
                    kills: want_kills,
                    power_cell_granted: want_granted,
                }
            );
            assert_eq!(applied.state.threshold_sentry_kills, want_kills);
            assert_eq!(applied.state.materials.cells, want_cells);
            st = applied.state;
        }

        // Replaying the same 8-kill sequence from a fresh state produces identical state.
        let mut replay = EconomyState::default();
        for _ in 0..8 {
            replay = apply_intent(&replay, &EconomyIntent::RecordThresholdSentryKill)
                .expect("replay kill")
                .state;
        }
        assert_eq!(replay, st);

        // At MATERIAL_CAP = 50 on the 4th kill, drop refuses with InventoryFull and changes nothing.
        let mut full = EconomyState::default();
        full.threshold_sentry_kills = 3;
        full.materials.cells = MATERIAL_CAP;
        assert_eq!(
            apply_intent(&full, &EconomyIntent::RecordThresholdSentryKill),
            Err(IntentReject::InventoryFull)
        );
        assert_eq!((full.threshold_sentry_kills, full.materials.cells), (3, MATERIAL_CAP));
    }

    #[test]
    fn power_cell_barter_deal_goldens() {
        let deal = EconomyIntent::BarterDeal {
            deal_id: DealId::rustgate_scrap_for_power_cell(),
        };

        // Success: 6 Scrap -> 0 Scrap, 0 -> 1 Power Cell.
        let mut st = EconomyState::default();
        st.materials.scrap = 6;
        assert_eq!((st.materials.scrap, st.materials.cells), (6, 0));
        let applied = apply_intent(&st, &deal).expect("barter 6 Scrap for 1 Power Cell");
        assert_eq!((applied.state.materials.scrap, applied.state.materials.cells), (0, 1));
        assert_eq!(
            applied.effect,
            IntentEffect::Bartered {
                deal_id: DealId::rustgate_scrap_for_power_cell(),
                given: (MaterialId::Scrap, 6),
                received: (MaterialId::PowerCell, 1),
            }
        );

        // NotEnoughScrap at 5 Scrap: refused, nothing taken.
        let mut short = EconomyState::default();
        short.materials.scrap = 5;
        short.materials.cells = 2;
        assert_eq!(
            apply_intent(&short, &deal),
            Err(IntentReject::InsufficientMaterial {
                material: MaterialId::Scrap,
                required: 6,
                available: 5,
            })
        );
        assert_eq!((short.materials.scrap, short.materials.cells), (5, 2));

        // InventoryFull with cells at 50: refused, nothing taken.
        let mut full = EconomyState::default();
        full.materials.scrap = 12;
        full.materials.cells = MATERIAL_CAP;
        assert_eq!(apply_intent(&full, &deal), Err(IntentReject::InventoryFull));
        assert_eq!((full.materials.scrap, full.materials.cells), (12, MATERIAL_CAP));
    }

    #[test]
    fn power_cell_salvage_item_is_refused() {
        let mut st = EconomyState::default();
        st.materials.cells = 3;
        st.materials.scrap = 4;
        for id in [ItemId::power_cell(), ItemId::from_gear_name("Power Cell")] {
            assert_eq!(
                apply_intent(&st, &EconomyIntent::SalvageItem { item_id: id.clone() }),
                Err(IntentReject::ItemNotSalvageable(id))
            );
        }
        assert_eq!((st.materials.cells, st.materials.scrap), (3, 4));
    }

    #[test]
    fn intent_seam_2_unequip_and_salvage_refusals_are_atomic() {
        let (st, id) = state_with_blade("Forged Blade", 5, 3);
        let unequipped = apply_intent(&st, &EconomyIntent::InventoryMove(InventoryOp::UnequipGear))
            .expect("unequip succeeds");
        assert_eq!(unequipped.state.equipped_gear, None);
        assert_eq!(
            unequipped.effect,
            IntentEffect::InventoryMoved(InventoryOp::UnequipGear)
        );
        let again = apply_intent(
            &unequipped.state,
            &EconomyIntent::InventoryMove(InventoryOp::UnequipGear),
        )
        .expect("unequip is idempotent");
        assert_eq!(again.state, unequipped.state);

        // Equip unowned refuses without mutating state.
        let missing = ItemId::from_gear_name("Missing Blade");
        assert_eq!(
            apply_intent(
                &st,
                &EconomyIntent::InventoryMove(InventoryOp::EquipGear { item_id: missing.clone() })
            ),
            Err(IntentReject::ItemNotFound(missing.clone()))
        );

        // Salvage at scrap cap refuses without removing gear.
        let mut full = st.clone();
        full.materials.scrap = MATERIAL_CAP;
        assert_eq!(
            apply_intent(&full, &EconomyIntent::SalvageItem { item_id: id.clone() }),
            Err(IntentReject::InventoryFull)
        );
        assert!(full.owns_crafted(&id));
        assert_eq!(full.materials.scrap, MATERIAL_CAP);
    }
}
