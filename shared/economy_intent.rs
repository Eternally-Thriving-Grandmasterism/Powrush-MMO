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

/// Distinct domain salt for POWER-CELL-2 counter-hash rolls (ASCII "PCELL2!#").
pub const POWER_CELL_ROLL_SALT: u64 = 0x5043_454C_4C32_2123;

/// Base Power Cell drop chance in basis points (2500 / 10000 = 25%). Tunable.
pub const POWER_CELL_DROP_BPS: u32 = 2_500;

/// Basis-point denominator for Power Cell drop rolls (10000 = 100%).
pub const POWER_CELL_ROLL_BPS: u32 = 10_000;

/// Hidden saved pity threshold (LOOT-PITY-1 pattern): after 8 dry eligible kills,
/// the next eligible kill guarantees a drop. Never shown to players. Tunable.
pub const POWER_CELL_PITY_AFTER: u32 = 8;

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
    /// POWER-CELL-1 (retired): legacy counter kept readable for old-save migration.
    #[serde(default)]
    pub threshold_sentry_kills: u32,
    /// POWER-CELL-2: ever-rising eligible-kill ordinal for counter-hash Power Cell rolls.
    #[serde(default)]
    pub power_cell_roll_ordinal: u64,
    /// POWER-CELL-2: hidden dry eligible-kill count since last drop (pity at POWER_CELL_PITY_AFTER).
    #[serde(default)]
    pub power_cell_dry_kills: u32,
    /// CELL-RACK-1: Power Cell Rack state used only by DrainCellRack.
    #[serde(default, skip_serializing_if = "CellRackInventory::is_default")]
    pub cell_rack: CellRackInventory,
}

/// CELL-RACK-1: the rack contents carried into an economy snapshot.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CellRackInventory {
    #[serde(default)]
    pub unlocked: bool,
    #[serde(default)]
    pub cells: u32,
}

impl CellRackInventory {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

/// POWER-CELL-2: explicit allowlist of foes eligible to roll a Power Cell drop on kill.
/// Excluded: beasts, players, Unbound, Salvage Compact, The Quiet Hand, Korrath, enslaved species.
/// No open-world hostile humanoid exists yet; new ones join by name when built.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PowerCellSource {
    /// Open-world Heartwood Threshold Sentry (hostile machine).
    ThresholdSentry,
    /// Arena expedition Threshold Sentry variants (ThresholdSentryVault).
    ArenaThresholdSentry,
    /// Arena Stronghold rival defenders (Rival Gate/Relay/Citadel Wardens/Guards).
    ArenaRivalDefender,
}

impl PowerCellSource {
    /// Stable numeric foe id mixed into the counter hash.
    pub const fn foe_id(self) -> u32 {
        match self {
            PowerCellSource::ThresholdSentry => 1,
            PowerCellSource::ArenaThresholdSentry => 2,
            PowerCellSource::ArenaRivalDefender => 3,
        }
    }
}

/// Outcome of one POWER-CELL-2 eligible-kill roll.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PowerCellRollOutcome {
    /// Roll hit (naturally or via hidden pity) and 1 Power Cell was added to Materials.
    Dropped,
    /// Roll missed; hidden dry-kill counter incremented.
    Missed,
    /// Roll hit, but Materials.cells was already at MATERIAL_CAP (50); ordinal still advanced.
    CapRefused,
}

/// Pure counter-based hash for POWER-CELL-2 drops (no sim_rng, no raw loot_hash).
/// Mixes the ever-rising eligible-kill ordinal, foe id, world seed and distinct salt.
/// Uses wrapping arithmetic so large u64 ordinals never saturate or overflow.
pub const fn power_cell_roll_hash(ordinal: u64, foe_id: u32, world_seed: u64) -> u64 {
    let mut z = ordinal
        .wrapping_add(POWER_CELL_ROLL_SALT)
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ world_seed.wrapping_mul(0xBF58_476D_1CE4_E5B9)
        ^ (foe_id as u64).wrapping_mul(0x94D0_49BB_1331_11EB);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Pure drop decision for one eligible kill. Returns (dropped, pity_triggered).
pub const fn power_cell_roll_hits(
    ordinal: u64,
    dry_kills: u32,
    foe_id: u32,
    world_seed: u64,
) -> (bool, bool) {
    if dry_kills >= POWER_CELL_PITY_AFTER {
        return (true, true);
    }
    let roll = (power_cell_roll_hash(ordinal, foe_id, world_seed)
        % POWER_CELL_ROLL_BPS as u64) as u32;
    (roll < POWER_CELL_DROP_BPS, false)
}

/// Migrates a legacy POWER-CELL-1 save (threshold_sentry_kills only) into POWER-CELL-2 roll state.
/// When saved_ordinal / saved_dry_kills are present (Some), they are used verbatim.
pub const fn migrate_legacy_power_cell_state(
    legacy_sentry_kills: u32,
    saved_ordinal: Option<u64>,
    saved_dry_kills: Option<u32>,
) -> (u64, u32) {
    let ordinal = match saved_ordinal {
        Some(v) => v,
        None => legacy_sentry_kills as u64,
    };
    let dry_kills = match saved_dry_kills {
        Some(v) => v,
        None => legacy_sentry_kills % 4,
    };
    (ordinal, dry_kills)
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
    /// POWER-CELL-2: roll a counter-hash Power Cell drop for one allowlisted foe kill.
    RollPowerCellDrop {
        source: PowerCellSource,
        world_seed: u64,
    },
    /// CELL-RACK-1: one completed Hold E moves exactly one Power Cell from the rack to Inventory.
    DrainCellRack,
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
    /// CELL-RACK-1: the rack is locked or holds no cells.
    CellRackUnavailable,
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
    PowerCellRolled {
        source: PowerCellSource,
        ordinal: u64,
        dry_kills: u32,
        outcome: PowerCellRollOutcome,
        pity_triggered: bool,
    },
    CellRackDrained {
        rack_cells: u32,
        held_cells: u32,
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
        EconomyIntent::RollPowerCellDrop { source, world_seed } => {
            apply_power_cell_roll(state, *source, *world_seed)
        }
        EconomyIntent::DrainCellRack => apply_drain_cell_rack(state),
    }
}

/// CELL-RACK-1: move exactly one cell atomically. Locked or empty racks take precedence over a full
/// Inventory, as in the r1 client. At MATERIAL_CAP the cell stays in the rack. Fixed counts: no aid scaling.
fn apply_drain_cell_rack(state: &EconomyState) -> Result<IntentApplied, IntentReject> {
    if !state.cell_rack.unlocked || state.cell_rack.cells == 0 {
        return Err(IntentReject::CellRackUnavailable);
    }
    if state.materials.cells >= MATERIAL_CAP {
        return Err(IntentReject::InventoryFull);
    }
    let mut next = state.clone();
    next.cell_rack.cells -= 1;
    next.materials.cells += 1;
    let effect = IntentEffect::CellRackDrained {
        rack_cells: next.cell_rack.cells,
        held_cells: next.materials.cells,
    };
    Ok(IntentApplied { state: next, effect })
}

fn apply_power_cell_roll(
    state: &EconomyState,
    source: PowerCellSource,
    world_seed: u64,
) -> Result<IntentApplied, IntentReject> {
    let (dropped, pity_triggered) = power_cell_roll_hits(
        state.power_cell_roll_ordinal,
        state.power_cell_dry_kills,
        source.foe_id(),
        world_seed,
    );
    let next_ordinal = state.power_cell_roll_ordinal.wrapping_add(1);
    let mut next = state.clone();
    next.power_cell_roll_ordinal = next_ordinal;

    let outcome = if dropped {
        if state.materials.cells < MATERIAL_CAP {
            next.materials.cells += 1;
            next.power_cell_dry_kills = 0;
            PowerCellRollOutcome::Dropped
        } else {
            PowerCellRollOutcome::CapRefused
        }
    } else {
        next.power_cell_dry_kills = state.power_cell_dry_kills.saturating_add(1);
        PowerCellRollOutcome::Missed
    };

    Ok(IntentApplied {
        state: next.clone(),
        effect: IntentEffect::PowerCellRolled {
            source,
            ordinal: next_ordinal,
            dry_kills: next.power_cell_dry_kills,
            outcome,
            pity_triggered,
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
        let seed = crate::sim_tick::DEFAULT_WORLD_SEED;
        let intent = EconomyIntent::RollPowerCellDrop {
            source: PowerCellSource::ThresholdSentry,
            world_seed: seed,
        };
        let mut st = EconomyState::default();
        assert_eq!((st.power_cell_roll_ordinal, st.power_cell_dry_kills, st.materials.cells), (0, 0, 0));

        // DEFAULT_WORLD_SEED over 20 eligible kills: drops at kill index 7 (ord 8) and 15 (ord 16).
        let mut seq = String::new();
        for step in 1..=20u64 {
            let applied = apply_intent(&st, &intent).expect("roll intent");
            let IntentEffect::PowerCellRolled {
                source,
                ordinal,
                outcome,
                pity_triggered,
                ..
            } = applied.effect else {
                panic!("expected PowerCellRolled");
            };
            assert_eq!(source, PowerCellSource::ThresholdSentry);
            assert_eq!(ordinal, step);
            assert!(!pity_triggered);
            seq.push(match outcome {
                PowerCellRollOutcome::Dropped => 'D',
                PowerCellRollOutcome::Missed => '.',
                PowerCellRollOutcome::CapRefused => 'C',
            });
            st = applied.state;
        }
        assert_eq!(seq, ".......D.......D....");
        assert_eq!((st.power_cell_roll_ordinal, st.power_cell_dry_kills, st.materials.cells), (20, 4, 2));

        // Replaying the same 20-kill sequence from a fresh state produces identical state.
        let mut replay = EconomyState::default();
        for _ in 0..20 {
            replay = apply_intent(&replay, &intent).expect("replay roll").state;
        }
        assert_eq!(replay, st);

        // At MATERIAL_CAP = 50 on a hitting roll (ord 7), refusal adds nothing but ordinal advances.
        let mut full = EconomyState::default();
        full.power_cell_roll_ordinal = 7;
        full.power_cell_dry_kills = 7;
        full.materials.cells = MATERIAL_CAP;
        let refused = apply_intent(&full, &intent).expect("cap refusal persists ordinal");
        assert_eq!(
            refused.effect,
            IntentEffect::PowerCellRolled {
                source: PowerCellSource::ThresholdSentry,
                ordinal: 8,
                dry_kills: 7,
                outcome: PowerCellRollOutcome::CapRefused,
                pity_triggered: false,
            }
        );
        assert_eq!(refused.state.materials.cells, MATERIAL_CAP);
        assert_eq!(refused.state.power_cell_roll_ordinal, 8);
    }

    #[test]
    fn power_cell_2_fixed_seed_24_kill_golden_with_pity_trigger() {
        const FIXED_SEED: u64 = 0x2026_1229_0000_0002;
        let intent = EconomyIntent::RollPowerCellDrop {
            source: PowerCellSource::ThresholdSentry,
            world_seed: FIXED_SEED,
        };
        let mut st = EconomyState::default();
        let mut seq = String::new();
        let mut pity_ordinals = Vec::new();

        for step in 1..=24u64 {
            let applied = apply_intent(&st, &intent).expect("roll intent");
            let IntentEffect::PowerCellRolled {
                ordinal,
                outcome,
                pity_triggered,
                ..
            } = applied.effect else {
                panic!("expected PowerCellRolled");
            };
            assert_eq!(ordinal, step);
            if pity_triggered {
                pity_ordinals.push(step);
            }
            seq.push(match (outcome, pity_triggered) {
                (PowerCellRollOutcome::Dropped, true) => 'P',
                (PowerCellRollOutcome::Dropped, false) => 'D',
                (PowerCellRollOutcome::Missed, _) => '.',
                (PowerCellRollOutcome::CapRefused, _) => 'C',
            });
            st = applied.state;
        }

        // Exact 24-kill golden: 8 misses -> pity drop on 9th kill -> 6 natural drops.
        assert_eq!(seq, "........PD..D...D...D.DD");
        assert_eq!(pity_ordinals, vec![9]);
        assert_eq!((st.power_cell_roll_ordinal, st.power_cell_dry_kills, st.materials.cells), (24, 0, 7));

        // Mid-stream save/reload at kill 5 and kill 9 neither replays nor skips any roll.
        let mut split = EconomyState::default();
        let mut split_seq = String::new();
        for step in 1..=24u64 {
            let applied = apply_intent(&split, &intent).expect("split roll");
            let IntentEffect::PowerCellRolled { outcome, pity_triggered, .. } = applied.effect else {
                panic!("expected PowerCellRolled");
            };
            split_seq.push(match (outcome, pity_triggered) {
                (PowerCellRollOutcome::Dropped, true) => 'P',
                (PowerCellRollOutcome::Dropped, false) => 'D',
                (PowerCellRollOutcome::Missed, _) => '.',
                (PowerCellRollOutcome::CapRefused, _) => 'C',
            });
            split = applied.state;
            if step == 5 || step == 9 {
                let json = serde_json::to_string(&split).expect("serialize mid-stream");
                split = serde_json::from_str(&json).expect("reload mid-stream");
            }
        }
        assert_eq!(split_seq, seq);
        assert_eq!(split, st);
    }

    #[test]
    fn power_cell_2_large_ordinal_no_saturation_or_overflow() {
        let seed = crate::sim_tick::DEFAULT_WORLD_SEED;
        let intent = EconomyIntent::RollPowerCellDrop {
            source: PowerCellSource::ArenaRivalDefender,
            world_seed: seed,
        };

        // Past u32::MAX advances without saturation.
        let mut near_u32 = EconomyState::default();
        near_u32.power_cell_roll_ordinal = u64::from(u32::MAX);
        let a1 = apply_intent(&near_u32, &intent).expect("u32::MAX roll");
        assert_eq!(a1.state.power_cell_roll_ordinal, u64::from(u32::MAX) + 1);

        // Across u64::MAX wraps cleanly to 0 with no panic and distinct hashes.
        let mut near_u64 = EconomyState::default();
        near_u64.power_cell_roll_ordinal = u64::MAX - 1;
        let b1 = apply_intent(&near_u64, &intent).expect("u64::MAX - 1 roll");
        assert_eq!(b1.state.power_cell_roll_ordinal, u64::MAX);
        let b2 = apply_intent(&b1.state, &intent).expect("u64::MAX roll");
        assert_eq!(b2.state.power_cell_roll_ordinal, 0);
        let b3 = apply_intent(&b2.state, &intent).expect("wrapped 0 roll");
        assert_eq!(b3.state.power_cell_roll_ordinal, 1);

        let h_max = power_cell_roll_hash(u64::MAX, PowerCellSource::ArenaRivalDefender.foe_id(), seed);
        let h_zero = power_cell_roll_hash(0, PowerCellSource::ArenaRivalDefender.foe_id(), seed);
        assert_ne!(h_max, h_zero);
    }

    #[test]
    fn power_cell_2_legacy_migration_golden() {
        assert_eq!(migrate_legacy_power_cell_state(0, None, None), (0, 0));
        assert_eq!(migrate_legacy_power_cell_state(3, None, None), (3, 3));
        assert_eq!(migrate_legacy_power_cell_state(4, None, None), (4, 0));
        assert_eq!(migrate_legacy_power_cell_state(7, None, None), (7, 3));
        assert_eq!(migrate_legacy_power_cell_state(3, Some(10), Some(2)), (10, 2));
        assert_eq!(migrate_legacy_power_cell_state(3, Some(0), Some(0)), (0, 0));
    }

    /// Verbatim BASE copies for POWER-CELL-2 pre/post goldens (main 5de325ec).
    /// Only change: apply_threshold_sentry_kill renamed base_apply_threshold_sentry_kill.
    mod base_pc1 {
        use super::{EconomyState, IntentReject, MATERIAL_CAP};

        /// BASE IntentApplied.
        #[derive(Debug, Clone, PartialEq, Eq)]
        pub struct IntentApplied {
            pub state: EconomyState,
            pub effect: IntentEffect,
        }

        /// BASE IntentEffect::ThresholdSentryKill.
        #[derive(Debug, Clone, PartialEq, Eq)]
        pub enum IntentEffect {
            ThresholdSentryKill {
                kills: u32,
                power_cell_granted: bool,
            },
        }

        /// Interim Threshold Sentry drop cadence in Heartwood: every 4th kill grants 1 Power Cell.
        pub const THRESHOLD_SENTRY_KILLS_PER_POWER_CELL: u32 = 4;

        fn base_apply_threshold_sentry_kill(state: &EconomyState) -> Result<IntentApplied, IntentReject> {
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

        #[test]
        fn power_cell_2_pre_post_golden_vs_verbatim_base_every_4th() {
            use super::{apply_intent, EconomyIntent, IntentEffect as PostEffect, PowerCellRollOutcome, PowerCellSource};

            // BASE pre-side, kills 1..=8 from a fresh state: exact (kills, cells, granted).
            let mut base_st = EconomyState::default();
            let mut base_rows = Vec::new();
            for _ in 1..=8u32 {
                let IntentApplied { state, effect } =
                    base_apply_threshold_sentry_kill(&base_st).expect("base kill");
                let IntentEffect::ThresholdSentryKill { kills, power_cell_granted } = effect;
                base_rows.push((kills, state.materials.cells, power_cell_granted));
                base_st = state;
            }
            assert_eq!(
                base_rows,
                vec![
                    (1, 0, false),
                    (2, 0, false),
                    (3, 0, false),
                    (4, 1, true),
                    (5, 1, false),
                    (6, 1, false),
                    (7, 1, false),
                    (8, 2, true),
                ]
            );
            // BASE cap at 50 on the 4th kill: Err(InventoryFull), state unchanged at (3, 50).
            let mut base_full = EconomyState::default();
            base_full.threshold_sentry_kills = 3;
            base_full.materials.cells = MATERIAL_CAP;
            assert_eq!(
                base_apply_threshold_sentry_kill(&base_full),
                Err(IntentReject::InventoryFull)
            );
            assert_eq!((base_full.threshold_sentry_kills, base_full.materials.cells), (3, MATERIAL_CAP));

            // POST: Threshold Sentry rolls on DEFAULT_WORLD_SEED, kills 1..=8: exact
            // (ordinal, dry_kills, cells, outcome). Every-4th is retired: kill 4 misses, kill 8 drops.
            let intent = EconomyIntent::RollPowerCellDrop {
                source: PowerCellSource::ThresholdSentry,
                world_seed: crate::sim_tick::DEFAULT_WORLD_SEED,
            };
            let mut post_st = EconomyState::default();
            let mut post_rows = Vec::new();
            for _ in 1..=8u64 {
                let applied = apply_intent(&post_st, &intent).expect("post roll");
                let PostEffect::PowerCellRolled { ordinal, dry_kills, outcome, .. } = applied.effect
                else {
                    unreachable!("expected PowerCellRolled");
                };
                post_rows.push((ordinal, dry_kills, applied.state.materials.cells, outcome));
                post_st = applied.state;
            }
            use PowerCellRollOutcome::{Dropped, Missed};
            assert_eq!(
                post_rows,
                vec![
                    (1, 1, 0, Missed),
                    (2, 2, 0, Missed),
                    (3, 3, 0, Missed),
                    (4, 4, 0, Missed),
                    (5, 5, 0, Missed),
                    (6, 6, 0, Missed),
                    (7, 7, 0, Missed),
                    (8, 0, 1, Dropped),
                ]
            );

            // POST cap at 50 on the hitting roll at ordinal 7: CapRefused, cells stay 50,
            // ordinal advances to 8 (BASE refused and froze its counter at 3).
            let mut post_full = EconomyState::default();
            post_full.power_cell_roll_ordinal = 7;
            post_full.power_cell_dry_kills = 7;
            post_full.materials.cells = MATERIAL_CAP;
            let refused = apply_intent(&post_full, &intent).expect("post cap refusal");
            assert_eq!(
                refused.effect,
                PostEffect::PowerCellRolled {
                    source: PowerCellSource::ThresholdSentry,
                    ordinal: 8,
                    dry_kills: 7,
                    outcome: PowerCellRollOutcome::CapRefused,
                    pity_triggered: false,
                }
            );
            assert_eq!((refused.state.power_cell_roll_ordinal, refused.state.materials.cells), (8, MATERIAL_CAP));
        }

    }

    #[test]
    fn power_cell_2_no_arbitrage_covers_dropped_cells() {
        // A dropped Power Cell has no salvage or reverse-barter path back to Scrap.
        let mut st = EconomyState::default();
        st.power_cell_roll_ordinal = 7; // guaranteed natural hit on DEFAULT_WORLD_SEED
        let dropped = apply_intent(
            &st,
            &EconomyIntent::RollPowerCellDrop {
                source: PowerCellSource::ThresholdSentry,
                world_seed: crate::sim_tick::DEFAULT_WORLD_SEED,
            },
        )
        .expect("drop cell");
        assert_eq!(dropped.state.materials.cells, 1);
        assert_eq!(dropped.state.materials.scrap, 0);

        // Salvage is refused atomically.
        assert_eq!(
            apply_intent(
                &dropped.state,
                &EconomyIntent::SalvageItem {
                    item_id: ItemId::power_cell(),
                },
            ),
            Err(IntentReject::ItemNotSalvageable(ItemId::power_cell()))
        );
        // Rustgate barter is strictly one-way (6 Scrap -> 1 Cell) and cannot spend Cells.
        assert_eq!(
            apply_intent(
                &dropped.state,
                &EconomyIntent::BarterDeal {
                    deal_id: DealId::rustgate_scrap_for_power_cell(),
                },
            ),
            Err(IntentReject::InsufficientMaterial {
                material: MaterialId::Scrap,
                required: RUSTGATE_SCRAP_PER_POWER_CELL,
                available: 0,
            })
        );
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

#[cfg(test)]
mod cell_rack_intent_tests {
    use super::*;

    #[test]
    fn cr1_drain_cell_rack_intent_moves_one_or_rejects_without_change() {
        for (unlocked, rack, held, want) in [
            (true, 10, 0, Ok((9, 1))),
            (true, 1, 49, Ok((0, 50))),
            (true, 6, 50, Err(IntentReject::InventoryFull)),
            (true, 0, 10, Err(IntentReject::CellRackUnavailable)),
            (true, 0, 50, Err(IntentReject::CellRackUnavailable)),
            (false, 10, 0, Err(IntentReject::CellRackUnavailable)),
            (false, 10, 50, Err(IntentReject::CellRackUnavailable)),
        ] {
            let mut st = EconomyState {
                cell_rack: CellRackInventory { unlocked, cells: rack },
                ..EconomyState::default()
            };
            st.materials.cells = held;
            st.materials.scrap = 6;
            let before = st.clone();
            let got = apply_intent(&st, &EconomyIntent::DrainCellRack);
            assert_eq!(st, before, "input state is never mutated");
            match want {
                Ok((r, h)) => {
                    let applied = got.expect("drain applies");
                    let mut expected = before.clone();
                    expected.cell_rack.cells = r;
                    expected.materials.cells = h;
                    assert_eq!(applied.state, expected);
                    assert_eq!(applied.effect, IntentEffect::CellRackDrained { rack_cells: r, held_cells: h });
                }
                Err(e) => assert_eq!(got, Err(e)),
            }
        }
    }
}
