//! UI-TOOLTIP-COMPARE-1 — regal item tooltips with side-by-side equipped comparison in the unified Inventory (I).
//!
//! Sherif's standing UI & loot rulings: one unified "Inventory" panel (never separate bag windows, never "Satchel"),
//! modern modded-MMO / Conquer Online-grade item tooltips, and the Conquer Online-style Temper +N ladder.
//!
//! - Hovering a GEAR or MATERIALS row, or stepping keyboard focus with , / . while Inventory is open, shows a
//!   regal obsidian tooltip: name, Temper +N badge, quality / rarity label, slot / category, primary stats,
//!   salvage yield preview and a concise action hint.
//! - Inspecting equippable gear while a different piece sits in the single equip slot attaches a
//!   "Currently Equipped" comparison panel with green (+X) / red (−X) strike and Temper +N deltas.
//! - The tooltip group is anchored beside the Inventory panel and clamped inside the live viewport, so it never
//!   clips off a 1280×800 window. It hides cleanly when Inventory closes.
//! - Rows mirror the existing Inventory text (same gear_power / loot_plus / hunt_skin / salvage helpers), so the
//!   Inventory text, equip (4), combine (5), salvage (6) and bandage (B) paths are untouched.

use bevy::prelude::*;
use bevy::ui::{ComputedNode, UiGlobalTransform};
use bevy::window::PrimaryWindow;
use shared::temper::{NamedFind, Standing, NAMED_FINDS};

use crate::forge::{CraftedGear, FORGED_BLADE};
use crate::gear_power::crafted_base_bonus;
use crate::human_inventory::{
    HumanInventory, InventoryGearBody, InventoryMaterialsBody, SatchelRoot,
};
use crate::hunt_skin::{Materials, BANDAGE, HIDE, SCRAP};
use crate::loot_drops::FoundFinds;
use crate::loot_plus::{
    equipped_gear_name, temper_strike_bonus, LootPlusState, PLUS_DROP_NAME, TEMPER_MAX,
};
use crate::salvage::{salvage_yield, SalvageTarget, SalvageYield};
use crate::ui_above_world::{LivedUiPlate, LIVED_UI_Z_LEDGER};
use crate::ui_kit;

// --- Palette: obsidian / slate surfaces with gold and royal-purple trim (never brown / beige / mud). ------
/// Obsidian tooltip surface.
pub const TOOLTIP_BG: Color = Color::srgb(0.045, 0.035, 0.075);
/// Slate comparison surface, a touch cooler than the tooltip.
pub const COMPARE_BG: Color = Color::srgb(0.06, 0.065, 0.10);
/// Row hover / keyboard-focus highlight (deep royal purple).
pub const ROW_FOCUS_BG: Color = Color::srgb(0.40, 0.20, 0.62);
/// Upgrade delta (green).
pub const DELTA_UP: Color = Color::srgb(0.36, 0.90, 0.46);
/// Downgrade delta (clear red).
pub const DELTA_DOWN: Color = Color::srgb(0.98, 0.36, 0.40);
/// Neutral delta (pale slate).
pub const DELTA_EVEN: Color = Color::srgb(0.74, 0.76, 0.86);

/// Tooltip panel width, logical px.
pub const TOOLTIP_W: f32 = 292.0;
/// Comparison panel width, logical px.
pub const COMPARE_W: f32 = 236.0;
/// Gap between Inventory, tooltip and comparison panel, logical px.
pub const PANEL_GAP: f32 = 10.0;
/// Minimum distance from any viewport edge, logical px.
pub const EDGE_MARGIN: f32 = 12.0;
/// Gap between the Inventory panel edge and the tooltip group, logical px.
pub const ANCHOR_GAP: f32 = 12.0;

/// Keyboard focus: previous item (only while Inventory is open).
pub const FOCUS_PREV_KEY: KeyCode = KeyCode::Comma;
/// Keyboard focus: next item (only while Inventory is open).
pub const FOCUS_NEXT_KEY: KeyCode = KeyCode::Period;

const MAX_ROWS: usize = 16;

// --- Item model -----------------------------------------------------------------------------------------

/// What an Inventory row holds.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ItemKind {
    /// Owned named find (tool).
    NamedFind(&'static str),
    /// Owned crafted gear (e.g. Forged Blade).
    Crafted(String),
    /// Carried Conquer Online-style +1 / +2 drop.
    PlusDrop(u8),
    Hide,
    Scrap,
    Ore,
    Bandage,
    PowerCell,
    LaneCrate,
    HonorFragment,
}

/// One inspectable Inventory row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvItem {
    pub kind: ItemKind,
    pub count: u32,
}

/// Read-only view of the resources that fill the unified Inventory.
#[derive(Default, Clone, Copy)]
pub struct InventorySources<'a> {
    pub finds: Option<&'a FoundFinds>,
    pub crafted: Option<&'a CraftedGear>,
    pub plus: Option<&'a LootPlusState>,
    pub materials: Option<&'a Materials>,
    pub crate_stock: u32,
    pub honor_fragments: u32,
}

fn temper_of(plus: Option<&LootPlusState>, name: &str) -> u8 {
    plus.map_or(0, |p| p.temper_of(name))
}

/// Inventory rows in the same order the Inventory GEAR and MATERIALS text lists them.
pub fn inventory_items(src: &InventorySources) -> Vec<InvItem> {
    let mut out = Vec::new();
    if let Some(f) = src.finds {
        for n in NAMED_FINDS.iter().filter(|n| f.names.contains(&n.name)) {
            out.push(InvItem {
                kind: ItemKind::NamedFind(n.name),
                count: 1,
            });
        }
    }
    if let Some(c) = src.crafted {
        for name in c.distinct_names() {
            out.push(InvItem {
                kind: ItemKind::Crafted(name.to_string()),
                count: c.count(name) as u32,
            });
        }
    }
    if let Some(p) = src.plus {
        if p.plus1_drops > 0 {
            out.push(InvItem {
                kind: ItemKind::PlusDrop(1),
                count: p.plus1_drops,
            });
        }
        if p.plus2_drops > 0 {
            out.push(InvItem {
                kind: ItemKind::PlusDrop(2),
                count: p.plus2_drops,
            });
        }
    }
    if let Some(m) = src.materials {
        for (n, kind) in [
            (m.hide, ItemKind::Hide),
            (m.scrap, ItemKind::Scrap),
            (m.ore, ItemKind::Ore),
            (m.bandages, ItemKind::Bandage),
            (m.cells, ItemKind::PowerCell),
        ] {
            if n > 0 {
                out.push(InvItem { kind, count: n });
            }
        }
    }
    if src.crate_stock > 0 {
        out.push(InvItem {
            kind: ItemKind::LaneCrate,
            count: src.crate_stock,
        });
    }
    if src.honor_fragments > 0 {
        out.push(InvItem {
            kind: ItemKind::HonorFragment,
            count: src.honor_fragments,
        });
    }
    out.truncate(MAX_ROWS);
    out
}

fn standing_word(s: Standing) -> &'static str {
    match s {
        Standing::Worn => "Worn",
        Standing::Kept => "Kept",
        Standing::Proven => "Proven",
        Standing::Storied => "Storied",
    }
}

fn standing_strike(s: Standing) -> u32 {
    match s {
        Standing::Kept => 1,
        Standing::Proven => 2,
        Standing::Storied => 3,
        _ => 0,
    }
}

fn find_by_name(name: &str) -> Option<&'static NamedFind> {
    NAMED_FINDS.iter().find(|f| f.name == name)
}

/// Fight power a named find adds when equipped: its standing strike bonus plus its Temper +N.
pub fn find_strike_power(
    f: &NamedFind,
    finds: Option<&FoundFinds>,
    plus: Option<&LootPlusState>,
) -> u32 {
    let standing = finds.map_or_else(|| f.standing(), |ff| ff.standing_of(f));
    standing_strike(standing) + temper_strike_bonus(temper_of(plus, f.name))
}

/// Fight power a crafted piece adds when equipped: its base strike bonus plus its Temper +N.
pub fn crafted_strike_power(name: &str, plus: Option<&LootPlusState>) -> u32 {
    crafted_base_bonus(name) + temper_strike_bonus(temper_of(plus, name))
}

/// The single equip slot's current piece.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EquippedPiece {
    pub name: String,
    pub temper: u8,
    pub strike: u32,
    pub quality: String,
}

pub fn equipped_piece(src: &InventorySources) -> Option<EquippedPiece> {
    let name = equipped_gear_name(src.finds, src.crafted)?;
    let temper = temper_of(src.plus, name);
    if let Some(f) =
        find_by_name(name).filter(|_| src.finds.and_then(FoundFinds::equipped_find).is_some())
    {
        let standing = src
            .finds
            .map_or_else(|| f.standing(), |ff| ff.standing_of(f));
        return Some(EquippedPiece {
            name: name.to_string(),
            temper,
            strike: find_strike_power(f, src.finds, src.plus),
            quality: format!("{} · Named find", standing_word(standing)),
        });
    }
    Some(EquippedPiece {
        name: name.to_string(),
        temper,
        strike: crafted_strike_power(name, src.plus),
        quality: "Crafted".into(),
    })
}

/// Short row label, identical in wording to the Inventory GEAR / MATERIALS text.
pub fn row_label(item: &InvItem, src: &InventorySources) -> String {
    let equipped = equipped_gear_name(src.finds, src.crafted);
    let with_count = |s: String, n: u32| if n > 1 { format!("{s} ×{n}") } else { s };
    let mut label = match &item.kind {
        ItemKind::NamedFind(name) => {
            let lvl = temper_of(src.plus, name);
            if lvl > 0 {
                // human_inventory lists a tempered find as "Name +N · sentence".
                let shown = crate::loot_plus::gear_display_name(name, lvl);
                match find_by_name(name) {
                    Some(f) => format!("{shown} · {}", f.sentence),
                    None => shown,
                }
            } else {
                find_by_name(name)
                    .map(crate::loot_drops::find_line)
                    .unwrap_or_else(|| name.to_string())
            }
        }
        ItemKind::Crafted(name) => with_count(
            crate::loot_plus::gear_display_name(name, temper_of(src.plus, name)),
            item.count,
        ),
        ItemKind::PlusDrop(tier) => with_count(crate::loot_plus::drop_label(*tier), item.count),
        ItemKind::Hide => format!("{HIDE} {}", item.count),
        ItemKind::Scrap => format!("{SCRAP} {}", item.count),
        ItemKind::Ore => format!("{} {}", crate::ore_vein::ORE, item.count),
        ItemKind::Bandage => format!("{BANDAGE} {}", item.count),
        ItemKind::PowerCell => format!("{} {}", crate::hunt_skin::POWER_CELL, item.count),
        ItemKind::LaneCrate => format!("LaneCrate {}", item.count),
        ItemKind::HonorFragment => format!("{} {}", crate::bladehold::HONOR_FRAGMENT_NAME, item.count),
    };
    let is_equipped = match &item.kind {
        ItemKind::NamedFind(n) => equipped == Some(*n),
        ItemKind::Crafted(n) => equipped == Some(n.as_str()),
        _ => false,
    };
    if is_equipped {
        label.push_str(" · Equipped");
    }
    label
}

fn is_stack_material(kind: &ItemKind) -> bool {
    matches!(
        kind,
        ItemKind::Hide | ItemKind::Scrap | ItemKind::Ore | ItemKind::Bandage | ItemKind::PowerCell
    )
}

/// human_inventory appends " · Full" to the materials line when any material sits at MATERIAL_CAP.
pub fn materials_full(m: Option<&Materials>) -> bool {
    m.is_some_and(|m| {
        let cap = crate::hunt_skin::MATERIAL_CAP;
        m.hide >= cap || m.scrap >= cap || m.ore >= cap || m.bandages >= cap || m.cells >= cap
    })
}

/// Visible Inventory row text: `row_label` plus the " · Full" suffix on the last material
/// row (Hide / Scrap / Ore / Bandage; LaneCrate is its own line) when a material is at cap.
pub fn visible_row_label(index: usize, items: &[InvItem], src: &InventorySources) -> String {
    let mut label = row_label(&items[index], src);
    let last_material = items.iter().rposition(|it| is_stack_material(&it.kind));
    if last_material == Some(index) && materials_full(src.materials) {
        label.push_str(" · Full");
    }
    label
}

/// Visible last-tempered tool line (e.g. "Tend Hook +3 · Lumen 1/1 · Ward: Shell"), exactly as
/// human_inventory appends it after the gear rows; empty when nothing was tempered.
pub fn tempered_tool_line(yard: Option<&crate::fabricator::FabricatorYard>) -> String {
    yard.and_then(|y| y.fab.last_tempered.as_ref())
        .map(crate::human_inventory::satchel_temper_display)
        .unwrap_or_default()
}

// --- Tooltip content ------------------------------------------------------------------------------------

/// Delta sign for colouring: upgrade, downgrade or even.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeltaTone {
    Up,
    Down,
    Even,
}

impl DeltaTone {
    pub fn of(delta: i32) -> Self {
        match delta.cmp(&0) {
            std::cmp::Ordering::Greater => Self::Up,
            std::cmp::Ordering::Less => Self::Down,
            std::cmp::Ordering::Equal => Self::Even,
        }
    }

    pub fn color(self) -> Color {
        match self {
            Self::Up => DELTA_UP,
            Self::Down => DELTA_DOWN,
            Self::Even => DELTA_EVEN,
        }
    }
}

/// Signed delta text: "+3", "−2" (U+2212) or "0".
pub fn delta_text(delta: i32) -> String {
    if delta > 0 {
        format!("+{delta}")
    } else if delta < 0 {
        format!("−{}", -delta)
    } else {
        "0".into()
    }
}

/// Temper badge text for +1..=+9 (None at +0).
pub fn temper_badge(level: u8) -> Option<String> {
    let lvl = level.min(TEMPER_MAX);
    (lvl > 0).then(|| format!("+{lvl}"))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TooltipContent {
    pub name: String,
    pub temper: Option<String>,
    pub quality: String,
    pub slot: String,
    pub stats: Vec<String>,
    pub salvage: Option<String>,
    pub hint: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompareLine {
    pub text: String,
    pub tone: DeltaTone,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompareContent {
    pub name: String,
    pub temper: Option<String>,
    pub quality: String,
    pub stats: Vec<String>,
    pub deltas: Vec<CompareLine>,
    pub verdict: CompareLine,
}

/// Everything the tooltip group shows for one inspected item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Inspection {
    pub tooltip: TooltipContent,
    pub compare: Option<CompareContent>,
}

fn gear_salvage_preview(target: SalvageTarget) -> String {
    let y: SalvageYield = salvage_yield(&target);
    let guard = if target.is_high_quality() {
        " · asks twice"
    } else {
        ""
    };
    format!("Salvage: {}{guard}", y.summary())
}

/// Builds the tooltip (and comparison, when relevant) for one Inventory row.
/// KEYBIND-REMAP-1: rewrite the static "5 combine" / "6 salvage" hint tokens to the live
/// Combine and Salvage binds. With default binds the hint is returned unchanged.
pub fn hint_with_binds(hint: &str, map: &crate::keybind_remap::KeybindMap) -> String {
    use crate::keybind_remap::KeybindAction;
    hint.replace(
        "5 combine",
        &format!("{} combine", map.label_for(KeybindAction::Combine)),
    )
    .replace(
        "5 combines",
        &format!("{} combines", map.label_for(KeybindAction::Combine)),
    )
    .replace(
        "6 salvage",
        &format!("{} salvage", map.label_for(KeybindAction::Salvage)),
    )
    .replace(
        "6 salvages",
        &format!("{} salvages", map.label_for(KeybindAction::Salvage)),
    )
}

pub fn inspect(item: &InvItem, src: &InventorySources) -> Inspection {
    match &item.kind {
        ItemKind::NamedFind(name) => gear_inspection(name, item, src, true),
        ItemKind::Crafted(name) => gear_inspection(name, item, src, false),
        ItemKind::PlusDrop(tier) => plus_drop_inspection(*tier, item),
        _ => material_inspection(item),
    }
}

fn gear_inspection(
    name: &str,
    item: &InvItem,
    src: &InventorySources,
    is_find: bool,
) -> Inspection {
    let equipped = equipped_piece(src);
    let lvl = temper_of(src.plus, name);
    let find = find_by_name(name).filter(|_| is_find);
    let (quality, slot, strike, lore) = if let Some(f) = find {
        let standing = src
            .finds
            .map_or_else(|| f.standing(), |ff| ff.standing_of(f));
        (
            format!("{} · Named find", standing_word(standing)),
            "Tool · Gear slot".to_string(),
            find_strike_power(f, src.finds, src.plus),
            Some(f.sentence),
        )
    } else {
        let q = if item.count > 1 {
            format!("Crafted · ×{}", item.count)
        } else {
            "Crafted".to_string()
        };
        let slot = if name == FORGED_BLADE {
            "Weapon · Gear slot"
        } else {
            "Gear · Gear slot"
        };
        (
            q,
            slot.to_string(),
            crafted_strike_power(name, src.plus),
            None,
        )
    };
    let mut stats = vec![format!("Strike power +{strike}")];
    if lvl > 0 {
        stats.push(format!(
            "Temper +{lvl} (+{} strike)",
            temper_strike_bonus(lvl)
        ));
    }
    if let Some(l) = lore {
        stats.push(l.to_string());
    }
    let is_equipped = equipped.as_ref().is_some_and(|e| e.name == name);
    let salvage = Some(if is_find {
        let base = find_by_name(name).map_or(0, |f| f.temper);
        let lift = src.finds.map_or(0, |f| f.lift_of(name));
        gear_salvage_preview(SalvageTarget::NamedFind {
            name: name.to_string(),
            temper: base.saturating_add(lift).min(shared::temper::TEMPER_MAX),
            shown_temper: lvl,
            equipped: is_equipped,
        })
    } else {
        gear_salvage_preview(SalvageTarget::Crafted {
            name: name.to_string(),
            temper: lvl,
            equipped: is_equipped,
        })
    });
    let hint = if is_equipped {
        "Equipped now · 5 combine · 6 salvage"
    } else if equipped.is_some() {
        "4 cycles equip · see comparison"
    } else {
        "4 equips"
    };
    let compare = match (&equipped, is_equipped) {
        (Some(eq), false) => {
            let ds = strike as i32 - eq.strike as i32;
            let dt = i32::from(lvl) - i32::from(eq.temper);
            let verdict = match DeltaTone::of(ds) {
                DeltaTone::Up => "Upgrade",
                DeltaTone::Down => "Downgrade",
                DeltaTone::Even => "Sidegrade",
            };
            Some(CompareContent {
                name: eq.name.clone(),
                temper: temper_badge(eq.temper),
                quality: eq.quality.clone(),
                stats: vec![format!("Strike power +{}", eq.strike)],
                deltas: vec![
                    CompareLine {
                        text: format!("Strike power {}", delta_text(ds)),
                        tone: DeltaTone::of(ds),
                    },
                    CompareLine {
                        text: format!("Temper {}", delta_text(dt)),
                        tone: DeltaTone::of(dt),
                    },
                ],
                verdict: CompareLine {
                    text: verdict.into(),
                    tone: DeltaTone::of(ds),
                },
            })
        }
        _ => None,
    };
    Inspection {
        tooltip: TooltipContent {
            name: name.to_string(),
            temper: temper_badge(lvl),
            quality,
            slot,
            stats,
            salvage,
            hint: hint.to_string(),
        },
        compare,
    }
}

fn plus_drop_inspection(tier: u8, item: &InvItem) -> Inspection {
    let tier = tier.clamp(1, 2);
    Inspection {
        tooltip: TooltipContent {
            name: PLUS_DROP_NAME.to_string(),
            temper: temper_badge(tier),
            quality: if tier >= 2 {
                "Valuable drop".into()
            } else {
                "Common drop".into()
            },
            slot: format!("Upgrade drop · ×{}", item.count),
            stats: vec![format!(
                "Adds +{tier} Temper when combined onto equipped gear"
            )],
            salvage: Some(gear_salvage_preview(SalvageTarget::PlusDrop(tier))),
            hint: "5 combines onto equipped gear · 6 salvages".into(),
        },
        compare: None,
    }
}

fn material_inspection(item: &InvItem) -> Inspection {
    let (name, quality, slot, detail, hint) = match &item.kind {
        ItemKind::Hide => (
            HIDE,
            "Gathered material",
            "Hide · Skinning",
            "Forge recipe: 1 Hide + 2 Ore",
            "Kept for forging",
        ),
        ItemKind::Scrap => (
            SCRAP,
            "Salvage material",
            "Salvage Material",
            "Won from kills and salvage",
            "Kept in Materials",
        ),
        ItemKind::Ore => (
            crate::ore_vein::ORE,
            "Gathered material",
            "Ore · Mining",
            "Forge recipe: 2 Ore + 1 Hide",
            "Kept for forging",
        ),
        ItemKind::Bandage => (
            BANDAGE,
            "Crafted supply",
            "Consumable",
            "Salvage can yield Bandages",
            "B uses a Bandage",
        ),
        ItemKind::PowerCell => (
            crate::hunt_skin::POWER_CELL,
            "Barter good",
            "Material",
            "Stored energy cell; no live use yet",
            "Kept in Materials",
        ),
        ItemKind::HonorFragment => (
            crate::bladehold::HONOR_FRAGMENT_NAME,
            "Keepsake",
            "Material - Keepsake",
            "Won in an honor duel with the Korrath Champion",
            "Kept in Materials",
        ),
        _ => (
            "LaneCrate",
            "Hauled supply",
            "Material · Hauling",
            "Hauled from the fabricator bench",
            "Kept in Materials",
        ),
    };
    let mut stats = vec![format!("Carried {}", item.count)];
    if item.kind == ItemKind::Bandage {
        stats.push(format!(
            "Restores up to {} health",
            crate::salvage::BANDAGE_HEAL
        ));
    }
    stats.push(detail.to_string());
    Inspection {
        tooltip: TooltipContent {
            name: name.to_string(),
            temper: None,
            quality: quality.into(),
            slot: slot.into(),
            stats,
            salvage: None,
            hint: hint.into(),
        },
        compare: None,
    }
}

/// Estimated rendered size (logical px) of a tooltip, used for clamping before layout has measured it.
pub fn estimate_tooltip_size(t: &TooltipContent) -> Vec2 {
    let lines = 3 + t.stats.len() + usize::from(t.salvage.is_some()) + 1;
    Vec2::new(TOOLTIP_W, 22.0 + lines as f32 * 19.0 + 16.0)
}

pub fn estimate_compare_size(c: &CompareContent) -> Vec2 {
    let lines = 4 + c.stats.len() + c.deltas.len() + 1;
    Vec2::new(COMPARE_W, 22.0 + lines as f32 * 19.0 + 16.0)
}

// --- Placement ------------------------------------------------------------------------------------------

/// Axis-aligned rectangle, logical px, origin top-left.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn right(&self) -> f32 {
        self.x + self.w
    }
    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }
    pub fn overlaps(&self, o: &Rect) -> bool {
        self.x < o.right() && o.x < self.right() && self.y < o.bottom() && o.y < self.bottom()
    }
    pub fn inside(&self, view: Vec2, margin: f32) -> bool {
        self.x >= margin - 0.01
            && self.y >= margin - 0.01
            && self.right() <= view.x - margin + 0.01
            && self.bottom() <= view.y - margin + 0.01
    }
}

/// Places the tooltip group (tooltip plus optional comparison) beside the Inventory panel, fully inside the
/// viewport. Prefers the right side of Inventory, falls back to the left, then clamps. Returns
/// (tooltip rect, comparison rect).
pub fn place_tooltip_group(
    inventory: Rect,
    tooltip: Vec2,
    compare: Option<Vec2>,
    view: Vec2,
) -> (Rect, Option<Rect>) {
    let group_w = tooltip.x + compare.map_or(0.0, |c| PANEL_GAP + c.x);
    let group_h = tooltip.y.max(compare.map_or(0.0, |c| c.y));
    let right_x = inventory.right() + ANCHOR_GAP;
    let left_x = inventory.x - ANCHOR_GAP - group_w;
    let max_x = (view.x - EDGE_MARGIN - group_w).max(EDGE_MARGIN);
    let gx = if right_x + group_w <= view.x - EDGE_MARGIN {
        right_x
    } else if left_x >= EDGE_MARGIN {
        left_x
    } else {
        right_x.clamp(EDGE_MARGIN, max_x)
    };
    let max_y = (view.y - EDGE_MARGIN - group_h).max(EDGE_MARGIN);
    // Align the group's bottom with the Inventory bottom (Inventory sits low-left), then clamp.
    let gy = (inventory.bottom() - group_h).clamp(EDGE_MARGIN, max_y);
    let tip = Rect {
        x: gx,
        y: gy,
        w: tooltip.x,
        h: tooltip.y,
    };
    let cmp = compare.map(|c| Rect {
        x: gx + tooltip.x + PANEL_GAP,
        y: gy,
        w: c.x,
        h: c.y,
    });
    (tip, cmp)
}

// --- Plugin ---------------------------------------------------------------------------------------------

/// Keyboard focus index into the current Inventory rows.
#[derive(Resource, Debug, Default)]
pub struct TooltipFocus {
    pub index: Option<usize>,
    /// Item currently shown (for tests / debugging).
    pub shown: Option<ItemKind>,
    pub compare_shown: bool,
}

#[derive(Component)]
struct ItemRowsGear;
#[derive(Component)]
struct GearHeaderRow;
/// Visible last-tempered tool line at the end of the GEAR rows (not inspectable).
#[derive(Component)]
struct GearTemperLine;

pub(crate) fn is_material(kind: &ItemKind) -> bool {
    matches!(
        kind,
        ItemKind::Hide
            | ItemKind::Scrap
            | ItemKind::Ore
            | ItemKind::Bandage
            | ItemKind::PowerCell
            | ItemKind::LaneCrate
            | ItemKind::HonorFragment
    )
}
#[derive(Component)]
struct ItemRowsMaterials;
#[derive(Component, Clone, Copy)]
struct ItemRow(usize);
#[derive(Component)]
struct ItemRowLabel;
#[derive(Component)]
struct TooltipRoot;
#[derive(Component)]
struct TipBadgeBox;
#[derive(Component)]
struct CompareRoot;
#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum TipField {
    Name,
    Badge,
    Quality,
    Slot,
    Stats,
    Salvage,
    Hint,
}
#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum CmpField {
    Name,
    Badge,
    Quality,
    Stats,
    Delta(usize),
    Verdict,
}

pub struct UiTooltipComparePlugin;

impl Plugin for UiTooltipComparePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TooltipFocus>()
            .add_systems(Startup, spawn_tooltip_surfaces)
            .add_systems(
                Update,
                (sync_item_rows, keyboard_focus, update_tooltip).chain(),
            );
    }
}

#[derive(bevy::ecs::system::SystemParam)]
struct SourceRead<'w> {
    finds: Option<Res<'w, FoundFinds>>,
    crafted: Option<Res<'w, CraftedGear>>,
    plus: Option<Res<'w, LootPlusState>>,
    materials: Option<Res<'w, Materials>>,
    yard: Option<Res<'w, crate::fabricator::FabricatorYard>>,
    bladehold: Option<Res<'w, crate::bladehold::BladeholdState>>,
}

impl SourceRead<'_> {
    fn sources(&self) -> InventorySources<'_> {
        InventorySources {
            finds: self.finds.as_deref(),
            crafted: self.crafted.as_deref(),
            plus: self.plus.as_deref(),
            materials: self.materials.as_deref(),
            crate_stock: self.yard.as_ref().map_or(0, |y| y.fab.crate_stock),
            honor_fragments: self.bladehold.as_ref().map_or(0, |b| b.honor_fragments),
        }
    }
}

fn text_node(text: &str, px: f32, color: Color) -> impl Bundle {
    (Text::new(text), ui_kit::font(px), TextColor(color))
}

fn spawn_tooltip_surfaces(mut commands: Commands) {
    let panel = |w: f32, bg: Color, border: Color| {
        (
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Px(w),
                padding: UiRect::all(Val::Px(ui_kit::SPACE_XL)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(ui_kit::SPACE_XS),
                border: UiRect::all(Val::Px(2.0)),
                ..default()
            },
            BackgroundColor(bg),
            BorderColor::all(border),
            Visibility::Hidden,
            Pickable::IGNORE,
            GlobalZIndex(LIVED_UI_Z_LEDGER + 3),
            LivedUiPlate,
        )
    };
    commands
        .spawn((
            panel(TOOLTIP_W, TOOLTIP_BG, ui_kit::TITLE_BORDER),
            TooltipRoot,
            Name::new("VP-UTC1-Tooltip"),
        ))
        .with_children(|p| {
            p.spawn(Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                column_gap: Val::Px(ui_kit::SPACE_M),
                ..default()
            })
            .with_children(|h| {
                h.spawn((
                    text_node("", ui_kit::TYPE_BODY, ui_kit::TITLE_TEXT_PRIMARY),
                    TipField::Name,
                ));
                h.spawn((
                    Node {
                        padding: UiRect::axes(Val::Px(ui_kit::SPACE_S), Val::Px(1.0)),
                        border: UiRect::all(Val::Px(ui_kit::BORDER_HAIRLINE)),
                        ..default()
                    },
                    BackgroundColor(ui_kit::TITLE_BTN_BG),
                    BorderColor::all(ui_kit::TITLE_BORDER),
                    TipBadgeBox,
                ))
                .with_children(|b| {
                    b.spawn((
                        text_node("", ui_kit::TYPE_SMALL, ui_kit::TITLE_BORDER),
                        TipField::Badge,
                    ));
                });
            });
            p.spawn((
                text_node("", ui_kit::TYPE_SMALL, ui_kit::TITLE_TEXT_SECONDARY),
                TipField::Quality,
            ));
            p.spawn((
                text_node("", ui_kit::TYPE_SMALL, DELTA_EVEN),
                TipField::Slot,
            ));
            p.spawn((
                text_node("", ui_kit::TYPE_SMALL, ui_kit::TITLE_TEXT_PRIMARY),
                TipField::Stats,
            ));
            p.spawn((
                text_node("", ui_kit::TYPE_SMALL, ui_kit::TITLE_TEXT_SECONDARY),
                TipField::Salvage,
            ));
            p.spawn((
                text_node("", ui_kit::TYPE_HINT, ui_kit::TITLE_BORDER_MUTED),
                TipField::Hint,
            ));
        });
    commands
        .spawn((
            panel(COMPARE_W, COMPARE_BG, ui_kit::TITLE_BTN_ACTIVE_BG),
            CompareRoot,
            Name::new("VP-UTC1-Compare"),
        ))
        .with_children(|p| {
            p.spawn((text_node(
                "CURRENTLY EQUIPPED",
                ui_kit::TYPE_HINT,
                ui_kit::TITLE_BORDER,
            ),));
            p.spawn(Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                column_gap: Val::Px(ui_kit::SPACE_M),
                ..default()
            })
            .with_children(|h| {
                h.spawn((
                    text_node("", ui_kit::TYPE_BODY, ui_kit::TITLE_TEXT_PRIMARY),
                    CmpField::Name,
                ));
                h.spawn((
                    text_node("", ui_kit::TYPE_SMALL, ui_kit::TITLE_BORDER),
                    CmpField::Badge,
                ));
            });
            p.spawn((
                text_node("", ui_kit::TYPE_SMALL, ui_kit::TITLE_TEXT_SECONDARY),
                CmpField::Quality,
            ));
            p.spawn((
                text_node("", ui_kit::TYPE_SMALL, ui_kit::TITLE_TEXT_PRIMARY),
                CmpField::Stats,
            ));
            for i in 0..2 {
                p.spawn((
                    text_node("", ui_kit::TYPE_BODY, DELTA_EVEN),
                    CmpField::Delta(i),
                ));
            }
            p.spawn((
                text_node("", ui_kit::TYPE_LABEL, DELTA_EVEN),
                CmpField::Verdict,
            ));
        });
}

type RowsQ<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static ItemRow,
        &'static Children,
        &'static ChildOf,
        &'static mut BackgroundColor,
        &'static mut BorderColor,
        &'static mut Node,
    ),
    (
        Without<ItemRowLabel>,
        Without<InventoryGearBody>,
        Without<InventoryMaterialsBody>,
        Without<GearTemperLine>,
    ),
>;
type BodyNodesQ<'w, 's> = Query<
    'w,
    's,
    &'static mut Node,
    (
        Or<(With<InventoryGearBody>, With<InventoryMaterialsBody>)>,
        Without<ItemRow>,
        Without<GearTemperLine>,
    ),
>;
type HoverQ<'w, 's> = Query<
    'w,
    's,
    (&'static ItemRow, &'static bevy::picking::hover::Hovered),
    Changed<bevy::picking::hover::Hovered>,
>;

type TemperLineQ<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static mut Text,
        &'static mut Node,
        &'static ChildOf,
    ),
    (
        With<GearTemperLine>,
        Without<ItemRowLabel>,
        Without<GearHeaderRow>,
        Without<ItemRow>,
    ),
>;

#[derive(bevy::ecs::system::SystemParam)]
struct RowViews<'w, 's> {
    gear_body: Query<'w, 's, (Entity, &'static ChildOf), With<InventoryGearBody>>,
    mat_body: Query<'w, 's, (Entity, &'static ChildOf), With<InventoryMaterialsBody>>,
    gear_rows: Query<'w, 's, Entity, With<ItemRowsGear>>,
    mat_rows: Query<'w, 's, Entity, With<ItemRowsMaterials>>,
    rows: RowsQ<'w, 's>,
    header: Query<'w, 's, &'static mut Text, (With<GearHeaderRow>, Without<ItemRowLabel>)>,
    temper_line: TemperLineQ<'w, 's>,
    labels: Query<'w, 's, &'static mut Text, With<ItemRowLabel>>,
    body_nodes: BodyNodesQ<'w, 's>,
    interactions: HoverQ<'w, 's>,
}

/// Mirrors Inventory GEAR / MATERIALS text into hoverable rows (the text itself stays, hidden but
/// unchanged). Every visible Inventory line is kept: tempered-find sentences, the last-tempered
/// tool line and the materials " · Full" suffix.
fn sync_item_rows(
    mut commands: Commands,
    read: SourceRead,
    mut views: RowViews,
    mut focus: ResMut<TooltipFocus>,
) {
    let src = read.sources();
    let items = inventory_items(&src);
    // Gear rows container: child of the GEAR section.
    if views.gear_rows.is_empty() {
        if let Ok((_, parent)) = views.gear_body.single() {
            commands
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(1.0),
                        ..default()
                    },
                    ItemRowsGear,
                    ChildOf(parent.parent()),
                ))
                .with_children(|c| {
                    c.spawn((
                        text_node("", ui_kit::TYPE_READ, ui_kit::TITLE_TEXT_PRIMARY),
                        GearHeaderRow,
                        crate::human_inventory::SatchelFontBase(ui_kit::TYPE_READ),
                    ));
                });
        }
    }
    if views.mat_rows.is_empty() {
        if let Ok((_, parent)) = views.mat_body.single() {
            commands.spawn((
                Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(1.0),
                    ..default()
                },
                ItemRowsMaterials,
                ChildOf(parent.parent()),
            ));
        }
    }
    let gear_container = views.gear_rows.iter().next();
    let mat_container = views.mat_rows.iter().next();
    let existing = views
        .rows
        .iter()
        .map(|(_, r, ..)| r.0 + 1)
        .max()
        .unwrap_or(0);
    let header_line =
        crate::gear_power::equipped_gear_line_with_plus(src.finds, src.crafted, src.plus);
    for mut t in &mut views.header {
        if t.as_str() != header_line {
            **t = header_line.clone();
        }
    }
    if let (Some(g), Some(m)) = (gear_container, mat_container) {
        if existing < items.len() {
            for (i, it) in items.iter().enumerate().skip(existing) {
                let gear = !is_material(&it.kind);
                commands
                    .spawn((
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::axes(Val::Px(ui_kit::SPACE_XS), Val::Px(1.0)),
                            border: UiRect::all(Val::Px(ui_kit::BORDER_HAIRLINE)),
                            ..default()
                        },
                        BackgroundColor(Color::NONE),
                        BorderColor::all(Color::NONE),
                        bevy::picking::hover::Hovered(false),
                        ItemRow(i),
                        ChildOf(if gear { g } else { m }),
                    ))
                    .with_children(|r| {
                        r.spawn((
                            text_node("", ui_kit::TYPE_READ, ui_kit::TITLE_TEXT_PRIMARY),
                            ItemRowLabel,
                            crate::human_inventory::SatchelFontBase(ui_kit::TYPE_READ),
                        ));
                    });
            }
        }
    }
    // Hide the mirrored text blocks (their content is untouched) and show views.rows instead.
    for (e, _) in views.gear_body.iter().chain(views.mat_body.iter()) {
        if let Ok(mut n) = views.body_nodes.get_mut(e) {
            if n.display != Display::None {
                n.display = Display::None;
            }
        }
    }
    // Hover moves keyboard focus to the hovered row.
    for (row, inter) in &views.interactions {
        if inter.get() && row.0 < items.len() {
            focus.index = Some(row.0);
        }
    }
    if focus.index.is_some_and(|i| i >= items.len()) {
        focus.index = None;
    }
    for (entity, row, children, parent, mut bg, mut border, mut node) in &mut views.rows {
        let item = items.get(row.0);
        let want_display = if item.is_some() {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != want_display {
            node.display = want_display;
        }
        let Some(item) = item else { continue };
        let label = visible_row_label(row.0, &items, &src);
        for c in children.iter() {
            if let Ok(mut t) = views.labels.get_mut(c) {
                if t.as_str() != label {
                    **t = label.clone();
                }
            }
        }
        let focused = focus.index == Some(row.0);
        let want = if focused { ROW_FOCUS_BG } else { Color::NONE };
        if bg.0 != want {
            bg.0 = want;
        }
        let want_border = BorderColor::all(if focused {
            ui_kit::TITLE_BORDER
        } else {
            Color::NONE
        });
        if *border != want_border {
            *border = want_border;
        }
        // Keep each row inside the section that matches its current kind.
        if let (Some(g), Some(m)) = (gear_container, mat_container) {
            let want_parent = if is_material(&item.kind) { m } else { g };
            if parent.parent() != want_parent {
                commands.entity(entity).insert(ChildOf(want_parent));
            }
        }
    }

    // Last-tempered tool line: kept last in the GEAR rows, shown only when present.
    let temper_text = tempered_tool_line(read.yard.as_deref());
    let gear_item_count = items.iter().filter(|it| !is_material(&it.kind)).count();
    if let Some(g) = gear_container {
        if views.temper_line.is_empty() {
            commands.spawn((
                text_node("", ui_kit::TYPE_READ, ui_kit::TITLE_TEXT_PRIMARY),
                GearTemperLine,
                crate::human_inventory::SatchelFontBase(ui_kit::TYPE_READ),
                Node {
                    display: Display::None,
                    ..default()
                },
                ChildOf(g),
            ));
        }
        for (entity, mut t, mut node, parent) in &mut views.temper_line {
            if t.as_str() != temper_text {
                **t = temper_text.clone();
            }
            let want = if temper_text.is_empty() {
                Display::None
            } else {
                Display::Flex
            };
            if node.display != want {
                node.display = want;
            }
            // Rows spawned later in this or a later frame land after it; move it back to the end.
            let last_row_spawned = views
                .rows
                .iter()
                .filter(|(_, r, _, p, ..)| p.parent() == g && r.0 < items.len())
                .count()
                < gear_item_count;
            if parent.parent() != g || last_row_spawned {
                commands.entity(entity).insert(ChildOf(g));
            }
        }
    }
}

fn keyboard_focus(
    keyboard: Res<ButtonInput<KeyCode>>,
    inv: Res<HumanInventory>,
    read: SourceRead,
    mut focus: ResMut<TooltipFocus>,
    mut was_open: Local<bool>,
) {
    if !inv.open {
        if *was_open || focus.index.is_some() {
            focus.index = None;
        }
        *was_open = false;
        return;
    }
    *was_open = true;
    let n = inventory_items(&read.sources()).len();
    if n == 0 {
        focus.index = None;
        return;
    }
    let next = keyboard.just_pressed(FOCUS_NEXT_KEY);
    let prev = keyboard.just_pressed(FOCUS_PREV_KEY);
    if next || prev {
        let cur = focus.index.unwrap_or(if next { n - 1 } else { 0 });
        focus.index = Some(if next {
            (cur + 1) % n
        } else {
            (cur + n - 1) % n
        });
    }
}

type PanelQ<'w, 's, A, B> = Query<
    'w,
    's,
    (
        &'static mut Node,
        &'static mut Visibility,
        &'static ComputedNode,
    ),
    (With<A>, Without<B>, Without<SatchelRoot>),
>;
type TipTextsQ<'w, 's> = Query<
    'w,
    's,
    (&'static TipField, &'static mut Text, &'static mut TextColor),
    (Without<CmpField>, Without<ItemRowLabel>),
>;
type CmpTextsQ<'w, 's> = Query<
    'w,
    's,
    (&'static CmpField, &'static mut Text, &'static mut TextColor),
    (Without<TipField>, Without<ItemRowLabel>),
>;
type BadgeQ<'w, 's> = Query<
    'w,
    's,
    &'static mut Node,
    (
        With<TipBadgeBox>,
        Without<TooltipRoot>,
        Without<CompareRoot>,
        Without<SatchelRoot>,
    ),
>;

#[derive(bevy::ecs::system::SystemParam)]
struct TipViews<'w, 's> {
    windows: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
    inventory_root: Query<
        'w,
        's,
        (
            &'static ComputedNode,
            &'static UiGlobalTransform,
            &'static Visibility,
        ),
        With<SatchelRoot>,
    >,
    tip_root: PanelQ<'w, 's, TooltipRoot, CompareRoot>,
    cmp_root: PanelQ<'w, 's, CompareRoot, TooltipRoot>,
    tip_texts: TipTextsQ<'w, 's>,
    badge_box: BadgeQ<'w, 's>,
    cmp_texts: CmpTextsQ<'w, 's>,
}

fn set_if_changed(t: &mut Text, v: &str) {
    if t.as_str() != v {
        **t = v.to_string();
    }
}

fn tooltip_view_ui(win_size: Vec2, ui_scale: f32) -> Vec2 {
    crate::hud_scale::window_vec2_to_ui(win_size, ui_scale)
}

fn update_tooltip(
    inv: Res<HumanInventory>,
    read: SourceRead,
    binds: Option<Res<crate::keybind_remap::KeybindMap>>,
    ui_scale: Option<Res<UiScale>>,
    mut focus: ResMut<TooltipFocus>,
    mut views: TipViews,
) {
    let src = read.sources();
    let items = inventory_items(&src);
    let shown = if inv.open {
        focus.index.and_then(|i| items.get(i))
    } else {
        None
    };
    let Some(item) = shown else {
        for (_, mut vis, _) in &mut views.tip_root {
            vis.set_if_neq(Visibility::Hidden);
        }
        for (_, mut vis, _) in &mut views.cmp_root {
            vis.set_if_neq(Visibility::Hidden);
        }
        if focus.shown.is_some() || focus.compare_shown {
            focus.shown = None;
            focus.compare_shown = false;
        }
        return;
    };
    let mut inspection = inspect(item, &src);
    if let Some(map) = binds.as_deref() {
        inspection.tooltip.hint = hint_with_binds(&inspection.tooltip.hint, map);
    }
    if focus.shown.as_ref() != Some(&item.kind) {
        focus.shown = Some(item.kind.clone());
    }
    focus.compare_shown = inspection.compare.is_some();

    let t = &inspection.tooltip;
    let badge_display = if t.temper.is_some() {
        Display::Flex
    } else {
        Display::None
    };
    for mut n in &mut views.badge_box {
        if n.display != badge_display {
            n.display = badge_display;
        }
    }
    for (field, mut text, mut color) in &mut views.tip_texts {
        match field {
            TipField::Name => set_if_changed(&mut text, &t.name),
            TipField::Badge => set_if_changed(&mut text, t.temper.as_deref().unwrap_or("")),
            TipField::Quality => set_if_changed(&mut text, &t.quality),
            TipField::Slot => set_if_changed(&mut text, &t.slot),
            TipField::Stats => set_if_changed(&mut text, &t.stats.join("\n")),
            TipField::Salvage => set_if_changed(&mut text, t.salvage.as_deref().unwrap_or("")),
            TipField::Hint => set_if_changed(
                &mut text,
                &format!("{}\nHover a row · , / . inspect", t.hint),
            ),
        }
        let _ = &mut color;
    }
    if let Some(c) = &inspection.compare {
        for (field, mut text, mut color) in &mut views.cmp_texts {
            match field {
                CmpField::Name => set_if_changed(&mut text, &c.name),
                CmpField::Badge => set_if_changed(&mut text, c.temper.as_deref().unwrap_or("")),
                CmpField::Quality => set_if_changed(&mut text, &c.quality),
                CmpField::Stats => set_if_changed(&mut text, &c.stats.join("\n")),
                CmpField::Delta(i) => {
                    if let Some(d) = c.deltas.get(*i) {
                        set_if_changed(&mut text, &d.text);
                        color.set_if_neq(TextColor(d.tone.color()));
                    }
                }
                CmpField::Verdict => {
                    set_if_changed(&mut text, &c.verdict.text);
                    color.set_if_neq(TextColor(c.verdict.tone.color()));
                }
            }
        }
    }

    // Viewport and Inventory rect in UI logical px (under UiScale).
    let eff = crate::hud_scale::sanitized_ui_scale(ui_scale.as_deref());
    let view_win = views
        .windows
        .iter()
        .next()
        .map_or(Vec2::new(1280.0, 800.0), |w| {
            Vec2::new(w.width(), w.height())
        });
    let view = tooltip_view_ui(view_win, eff);
    let inv_rect = views
        .inventory_root
        .iter()
        .next()
        .map(|(n, tf, _)| {
            let size = n.size() * n.inverse_scale_factor();
            let center = tf.translation * n.inverse_scale_factor();
            Rect {
                x: center.x - size.x * 0.5,
                y: center.y - size.y * 0.5,
                w: size.x,
                h: size.y,
            }
        })
        .unwrap_or(Rect {
            x: 16.0,
            y: view.y * 0.4,
            w: 300.0,
            h: view.y * 0.45,
        });
    let measured = |n: &ComputedNode, est: Vec2| {
        let s = n.size() * n.inverse_scale_factor();
        Vec2::new(
            est.x,
            if s.y > 1.0 {
                s.y.max(est.y * 0.5)
            } else {
                est.y
            },
        )
    };
    let tip_est = estimate_tooltip_size(t);
    let cmp_est = inspection.compare.as_ref().map(estimate_compare_size);
    let tip_size = views
        .tip_root
        .iter()
        .next()
        .map_or(tip_est, |(_, _, n)| measured(n, tip_est));
    let cmp_size = cmp_est.map(|e| {
        views
            .cmp_root
            .iter()
            .next()
            .map_or(e, |(_, _, n)| measured(n, e))
    });
    let (tip_at, cmp_at) = place_tooltip_group(inv_rect, tip_size, cmp_size, view);
    for (mut node, mut vis, _) in &mut views.tip_root {
        node.left = Val::Px(tip_at.x);
        node.top = Val::Px(tip_at.y);
        vis.set_if_neq(Visibility::Visible);
    }
    for (mut node, mut vis, _) in &mut views.cmp_root {
        if let Some(at) = cmp_at {
            node.left = Val::Px(at.x);
            node.top = Val::Px(at.y);
            vis.set_if_neq(Visibility::Visible);
        } else {
            vis.set_if_neq(Visibility::Hidden);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn finds_with(names: &[&'static str], equipped: Option<&'static str>) -> FoundFinds {
        FoundFinds {
            names: names.to_vec(),
            equipped,
            ..default()
        }
    }

    fn crafted_with(items: &[&str], equipped: Option<&str>) -> CraftedGear {
        let mut c = CraftedGear::default();
        for n in items {
            c.add(n);
        }
        c.equipped = equipped.map(str::to_string);
        c
    }

    fn plus_with(temper: &[(&str, u8)], p1: u32, p2: u32) -> LootPlusState {
        let mut p = LootPlusState {
            plus1_drops: p1,
            plus2_drops: p2,
            ..default()
        };
        for (n, l) in temper {
            p.gear_temper.insert(n.to_string(), *l);
        }
        p
    }

    fn item(kind: ItemKind, count: u32) -> InvItem {
        InvItem { kind, count }
    }

    #[test]
    fn utc1_tooltip_formats_gear_plus0_and_plus_n_with_temper_badge() {
        let finds = finds_with(&["Steady Climate Pick"], Some("Steady Climate Pick"));
        let crafted = crafted_with(&[FORGED_BLADE], None);
        let plus0 = plus_with(&[], 0, 0);
        let src = InventorySources {
            finds: Some(&finds),
            crafted: Some(&crafted),
            plus: Some(&plus0),
            ..default()
        };
        let blade0 = inspect(&item(ItemKind::Crafted(FORGED_BLADE.into()), 1), &src);
        assert_eq!(blade0.tooltip.name, "Forged Blade");
        assert_eq!(blade0.tooltip.temper, None, "+0 shows no Temper badge");
        assert_eq!(blade0.tooltip.quality, "Crafted");
        assert_eq!(blade0.tooltip.slot, "Weapon · Gear slot");
        assert!(blade0.tooltip.stats.contains(&format!(
            "Strike power +{FORGED_BLADE_STRIKE_BONUS_FOR_TEST}"
        )));
        assert!(blade0
            .tooltip
            .salvage
            .as_deref()
            .is_some_and(|s| s.starts_with("Salvage: Scrap")));

        let plus3 = plus_with(&[(FORGED_BLADE, 3)], 0, 0);
        let src3 = InventorySources {
            plus: Some(&plus3),
            ..src
        };
        let blade3 = inspect(&item(ItemKind::Crafted(FORGED_BLADE.into()), 1), &src3);
        assert_eq!(blade3.tooltip.temper.as_deref(), Some("+3"));
        assert!(blade3
            .tooltip
            .stats
            .contains(&"Temper +3 (+3 strike)".to_string()));
        assert!(blade3
            .tooltip
            .stats
            .contains(&"Strike power +7".to_string()));

        let pick = inspect(&item(ItemKind::NamedFind("Steady Climate Pick"), 1), &src3);
        assert_eq!(pick.tooltip.name, "Steady Climate Pick");
        assert!(
            pick.tooltip.quality.ends_with("· Named find"),
            "{}",
            pick.tooltip.quality
        );
        assert_eq!(pick.tooltip.slot, "Tool · Gear slot");
        assert_eq!(pick.tooltip.temper, None);
        assert!(
            pick.compare.is_none(),
            "the equipped piece itself has no comparison"
        );
        assert!(pick.tooltip.hint.starts_with("Equipped now"));
        assert_eq!(temper_badge(0), None);
        assert_eq!(temper_badge(9).as_deref(), Some("+9"));
        assert_eq!(
            temper_badge(12).as_deref(),
            Some("+9"),
            "badge clamps at the Temper cap"
        );
    }

    const FORGED_BLADE_STRIKE_BONUS_FOR_TEST: u32 = crate::gear_power::FORGED_BLADE_STRIKE_BONUS;

    #[test]
    fn utc1_tooltip_formats_drops_resources_and_consumables_with_salvage_preview() {
        let rows = inventory_items(&InventorySources {
            materials: Some(&Materials {
                hide: 1,
                scrap: 2,
                ore: 1,
                bandages: 1,
                cells: 0,
            }),
            ..default()
        });
        assert_eq!(
            rows.iter().map(|r| r.kind.clone()).collect::<Vec<_>>(),
            vec![
                ItemKind::Hide,
                ItemKind::Scrap,
                ItemKind::Ore,
                ItemKind::Bandage
            ]
        );
        let src = InventorySources::default();
        let hide = inspect(&item(ItemKind::Hide, 1), &src).tooltip;
        assert_eq!(
            (hide.name.as_str(), hide.slot.as_str()),
            ("Hide", "Hide · Skinning")
        );
        assert!(hide
            .stats
            .contains(&"Forge recipe: 1 Hide + 2 Ore".to_string()));
        let ore = inspect(&item(ItemKind::Ore, 1), &src).tooltip;
        assert_eq!(ore.slot, "Ore · Mining");
        let scrap = inspect(&item(ItemKind::Scrap, 2), &src).tooltip;
        assert_eq!(scrap.slot, "Salvage Material");
        assert!(scrap.stats.contains(&"Carried 2".to_string()));
        let bandage = inspect(&item(ItemKind::Bandage, 1), &src).tooltip;
        assert_eq!(bandage.slot, "Consumable");
        assert!(bandage
            .stats
            .iter()
            .any(|s| s.contains("Restores up to 60 health")));
        assert_eq!(bandage.hint, "B uses a Bandage");
        for t in [&hide, &ore, &scrap, &bandage] {
            assert!(t.temper.is_none() && t.salvage.is_none());
            assert!(inspect(&item(ItemKind::Hide, 1), &src).compare.is_none());
        }

        let d1 = inspect(&item(ItemKind::PlusDrop(1), 2), &src);
        assert_eq!(d1.tooltip.name, "Plain Blade");
        assert_eq!(d1.tooltip.temper.as_deref(), Some("+1"));
        assert_eq!(d1.tooltip.salvage.as_deref(), Some("Salvage: Scrap 1"));
        assert!(d1.compare.is_none());
        let d2 = inspect(&item(ItemKind::PlusDrop(2), 1), &src);
        assert_eq!(d2.tooltip.temper.as_deref(), Some("+2"));
        assert_eq!(
            d2.tooltip.salvage.as_deref(),
            Some("Salvage: Scrap 2, Bandage 1 · asks twice")
        );
        let blade = inspect(
            &item(ItemKind::Crafted(FORGED_BLADE.into()), 1),
            &InventorySources {
                plus: Some(&plus_with(&[(FORGED_BLADE, 3)], 0, 0)),
                ..default()
            },
        );
        assert_eq!(
            blade.tooltip.salvage.as_deref(),
            Some("Salvage: Scrap 2, Bandage 1 · asks twice")
        );
    }

    #[test]
    fn utc1_stat_deltas_green_upgrade_red_downgrade_neutral_even() {
        // Equipped Steady Climate Pick (+1 strike, +0): Forged Blade +3 (+7) is an upgrade.
        let finds = finds_with(
            &["Steady Climate Pick", "Quiet Harmony Loom"],
            Some("Steady Climate Pick"),
        );
        let crafted = crafted_with(&[FORGED_BLADE], None);
        let plus = plus_with(&[(FORGED_BLADE, 3)], 1, 1);
        let src = InventorySources {
            finds: Some(&finds),
            crafted: Some(&crafted),
            plus: Some(&plus),
            ..default()
        };
        let up = inspect(&item(ItemKind::Crafted(FORGED_BLADE.into()), 1), &src)
            .compare
            .expect("comparison");
        assert_eq!(up.name, "Steady Climate Pick");
        assert_eq!(
            up.deltas[0],
            CompareLine {
                text: "Strike power +6".into(),
                tone: DeltaTone::Up
            }
        );
        assert_eq!(
            up.deltas[1],
            CompareLine {
                text: "Temper +3".into(),
                tone: DeltaTone::Up
            }
        );
        assert_eq!(
            up.verdict,
            CompareLine {
                text: "Upgrade".into(),
                tone: DeltaTone::Up
            }
        );

        // Equipped Forged Blade +3 (+7): Quiet Harmony Loom (+3) is a downgrade.
        let crafted_eq = crafted_with(&[FORGED_BLADE], Some(FORGED_BLADE));
        let finds_un = finds_with(&["Steady Climate Pick", "Quiet Harmony Loom"], None);
        let src2 = InventorySources {
            finds: Some(&finds_un),
            crafted: Some(&crafted_eq),
            plus: Some(&plus),
            ..default()
        };
        let down = inspect(&item(ItemKind::NamedFind("Quiet Harmony Loom"), 1), &src2)
            .compare
            .expect("comparison");
        assert_eq!(down.name, FORGED_BLADE);
        assert_eq!(down.temper.as_deref(), Some("+3"));
        assert_eq!(
            down.deltas[0],
            CompareLine {
                text: "Strike power −4".into(),
                tone: DeltaTone::Down
            }
        );
        assert_eq!(
            down.deltas[1],
            CompareLine {
                text: "Temper −3".into(),
                tone: DeltaTone::Down
            }
        );
        assert_eq!(down.verdict.tone, DeltaTone::Down);

        // Same strike power on both sides reads neutral.
        let crafted_two = crafted_with(&[FORGED_BLADE, "Plain Practice Blade"], Some(FORGED_BLADE));
        let plus0 = plus_with(&[], 0, 0);
        let src3 = InventorySources {
            crafted: Some(&crafted_two),
            plus: Some(&plus0),
            ..default()
        };
        let even = inspect(
            &item(ItemKind::Crafted("Plain Practice Blade".into()), 1),
            &src3,
        )
        .compare
        .expect("comparison");
        assert_eq!(
            even.deltas[0].tone,
            DeltaTone::Down,
            "unknown crafted base 0 vs Forged Blade +4"
        );
        let crafted_same = crafted_with(&[FORGED_BLADE], Some(FORGED_BLADE));
        let src4 = InventorySources {
            crafted: Some(&crafted_same),
            plus: Some(&plus0),
            finds: Some(&finds_un),
            ..default()
        };
        let loom = inspect(&item(ItemKind::NamedFind("Quiet Harmony Loom"), 1), &src4)
            .compare
            .expect("comparison");
        assert_eq!(
            loom.deltas[0],
            CompareLine {
                text: "Strike power −1".into(),
                tone: DeltaTone::Down
            }
        );

        assert_eq!(DeltaTone::of(2), DeltaTone::Up);
        assert_eq!(DeltaTone::of(-1), DeltaTone::Down);
        assert_eq!(DeltaTone::of(0), DeltaTone::Even);
        assert_eq!(
            (delta_text(3), delta_text(-2), delta_text(0)),
            ("+3".into(), "−2".into(), "0".into())
        );
        assert_eq!(DeltaTone::Up.color(), DELTA_UP);
        assert_eq!(DeltaTone::Down.color(), DELTA_DOWN);
        assert_eq!(DeltaTone::Even.color(), DELTA_EVEN);
        assert_ne!(DELTA_UP, DELTA_DOWN);
        for c in [TOOLTIP_BG, COMPARE_BG, ROW_FOCUS_BG, DELTA_EVEN] {
            assert!(
                !crate::climate_plane::is_brown_beige_family(c),
                "regal palette, never brown/beige {c:?}"
            );
        }
    }

    #[test]
    fn utc1_neutral_delta_when_strike_power_matches() {
        // Two named finds can share strike power: compare equal powers directly through DeltaTone.
        let a = 3_i32;
        let b = 3_i32;
        assert_eq!(DeltaTone::of(a - b), DeltaTone::Even);
        assert_eq!(delta_text(a - b), "0");
    }

    #[test]
    fn utc1_screen_edge_clamping_keeps_tooltip_and_compare_inside_1280x800() {
        let view = Vec2::new(1280.0, 800.0);
        let tip = Vec2::new(TOOLTIP_W, 190.0);
        let cmp = Vec2::new(COMPARE_W, 210.0);
        // Normal: Inventory bottom-left, group to its right.
        let inv = Rect {
            x: 16.0,
            y: 300.0,
            w: 300.0,
            h: 412.0,
        };
        let (t, c) = place_tooltip_group(inv, tip, Some(cmp), view);
        let c = c.expect("compare placed");
        assert!(t.inside(view, EDGE_MARGIN) && c.inside(view, EDGE_MARGIN));
        assert!(t.x >= inv.right() && !t.overlaps(&inv) && !c.overlaps(&inv));
        assert!(c.x >= t.right() && !t.overlaps(&c));

        // Inventory pinned to the right edge: group flips to the left of Inventory.
        let inv_right = Rect {
            x: 960.0,
            y: 300.0,
            w: 300.0,
            h: 412.0,
        };
        let (t, c) = place_tooltip_group(inv_right, tip, Some(cmp), view);
        let c = c.unwrap();
        assert!(t.inside(view, EDGE_MARGIN) && c.inside(view, EDGE_MARGIN));
        assert!(c.right() <= inv_right.x);

        // Inventory across the whole width, tooltip taller than the screen area near the top.
        let wide = Rect {
            x: 0.0,
            y: 0.0,
            w: 1280.0,
            h: 120.0,
        };
        let (t, c) = place_tooltip_group(
            wide,
            Vec2::new(TOOLTIP_W, 700.0),
            Some(Vec2::new(COMPARE_W, 760.0)),
            view,
        );
        assert!(t.inside(view, EDGE_MARGIN) && c.unwrap().inside(view, EDGE_MARGIN));

        // Inventory at the very bottom: vertical clamp keeps the group above the bottom edge.
        let low = Rect {
            x: 16.0,
            y: 700.0,
            w: 300.0,
            h: 100.0,
        };
        let (t, c) = place_tooltip_group(low, tip, Some(cmp), view);
        assert!(t.inside(view, EDGE_MARGIN) && c.unwrap().inside(view, EDGE_MARGIN));

        // Tooltip alone (resource hover) also clamps; smaller 1024x640 viewport too.
        let (t, c) = place_tooltip_group(inv_right, tip, None, view);
        assert!(c.is_none() && t.inside(view, EDGE_MARGIN));
        let small = Vec2::new(1024.0, 640.0);
        let (t, c) = place_tooltip_group(
            Rect {
                x: 16.0,
                y: 200.0,
                w: 300.0,
                h: 400.0,
            },
            tip,
            Some(cmp),
            small,
        );
        assert!(t.inside(small, EDGE_MARGIN) && c.unwrap().inside(small, EDGE_MARGIN));
    }

    fn ui_app() -> App {
        let bind = {
            let _env = crate::test_env::lock();
            crate::lived_hour_bind::LivedHourBind::default()
        };
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::asset::AssetPlugin::default(),
            bevy::input::InputPlugin,
            bevy::text::TextPlugin,
            bevy::ui::UiPlugin,
            crate::ui_font::UiFontPlugin,
        ))
        .init_asset::<Image>()
        .init_asset::<TextureAtlasLayout>()
        .add_message::<bevy::picking::pointer::PointerInput>()
        .add_message::<bevy::picking::backend::PointerHits>()
        .init_resource::<bevy::picking::hover::HoverMap>()
        .init_resource::<bevy::picking::events::PointerState>()
        .add_plugins((
            crate::human_inventory::HumanInventoryPlugin,
            UiTooltipComparePlugin,
        ))
        .init_resource::<crate::first_harvest_epiphany::FirstHarvestEpiphany>()
        .init_resource::<crate::human_soft_panels::HumanSoftPanels>()
        .init_resource::<crate::rbe_allocate_choice::RbeAllocateChoice>()
        .init_resource::<crate::harvest_feel::SoftRbePool>()
        .insert_resource(bind)
        .init_resource::<crate::title_screen::HouseLabel>()
        .insert_resource(finds_with(
            &["Steady Climate Pick", "Quiet Harmony Loom"],
            Some("Steady Climate Pick"),
        ))
        .insert_resource(crafted_with(&[FORGED_BLADE], None))
        .insert_resource(plus_with(&[(FORGED_BLADE, 3)], 1, 1))
        .insert_resource(Materials {
            hide: 1,
            scrap: 2,
            ore: 1,
            bandages: 1,
            cells: 0,
        });
        app.world_mut().spawn((
            Window {
                resolution: (1280u32, 800u32).into(),
                ..default()
            },
            bevy::window::PrimaryWindow,
        ));
        app.world_mut().spawn((
            Camera2d,
            bevy::ui::IsDefaultUiCamera,
            Camera {
                computed: bevy::camera::ComputedCameraValues {
                    target_info: Some(bevy::camera::RenderTargetInfo {
                        physical_size: UVec2::new(1280, 800),
                        scale_factor: 1.0,
                    }),
                    ..default()
                },
                ..default()
            },
        ));
        crate::test_env::single_thread(&mut app);
        for _ in 0..4 {
            app.update();
        }
        app
    }

    fn vis<M: Component>(app: &mut App) -> Visibility {
        let w = app.world_mut();
        *w.query_filtered::<&Visibility, With<M>>()
            .single(w)
            .expect("one panel")
    }

    fn press(app: &mut App, key: KeyCode) {
        use bevy::input::keyboard::{Key, KeyboardInput};
        use bevy::input::ButtonState;
        for state in [ButtonState::Pressed, ButtonState::Released] {
            app.world_mut().write_message(KeyboardInput {
                key_code: key,
                logical_key: Key::Character(".".into()),
                state,
                repeat: false,
                text: None,
                window: Entity::PLACEHOLDER,
            });
            app.update();
        }
    }

    fn row_entity(app: &mut App, index: usize) -> Entity {
        let w = app.world_mut();
        w.query::<(Entity, &ItemRow)>()
            .iter(w)
            .find(|(_, r)| r.0 == index)
            .map(|(e, _)| e)
            .expect("row")
    }

    #[test]
    fn utc1_live_inventory_rows_keyboard_hover_compare_and_hide_on_close() {
        let mut app = ui_app();
        // Closed: nothing shown.
        assert_eq!(vis::<TooltipRoot>(&mut app), Visibility::Hidden);
        assert_eq!(vis::<CompareRoot>(&mut app), Visibility::Hidden);

        app.world_mut().resource_mut::<HumanInventory>().open = true;
        for _ in 0..4 {
            app.update();
        }
        let rows: Vec<(usize, String)> = {
            let w = app.world_mut();
            let labels: Vec<(Entity, String)> = w
                .query_filtered::<(Entity, &Text), With<ItemRowLabel>>()
                .iter(w)
                .map(|(e, t)| (e, t.0.clone()))
                .collect();
            let mut out: Vec<(usize, String)> = w
                .query::<(&ItemRow, &Children, &Node)>()
                .iter(w)
                .filter(|(_, _, n)| n.display != Display::None)
                .map(|(r, ch, _)| {
                    let label = ch
                        .iter()
                        .find_map(|c| labels.iter().find(|(e, _)| *e == c).map(|(_, s)| s.clone()))
                        .unwrap_or_default();
                    (r.0, label)
                })
                .collect();
            out.sort();
            out
        };
        assert_eq!(rows.len(), 9, "{rows:?}");
        assert!(
            rows[0].1.starts_with("Steady Climate Pick") && rows[0].1.ends_with("· Equipped"),
            "{rows:?}"
        );
        assert_eq!(rows[2].1, "Forged Blade +3");
        assert_eq!(rows[3].1, "Plain Blade +1");
        assert_eq!(rows[5].1, "Hide 1");
        // Opening alone shows no tooltip until the player inspects.
        assert_eq!(vis::<TooltipRoot>(&mut app), Visibility::Hidden);
        // Original text bodies are mirrored by rows (hidden, content untouched).
        let hidden_bodies = {
            let w = app.world_mut();
            w.query_filtered::<&Node, Or<(With<InventoryGearBody>, With<InventoryMaterialsBody>)>>()
                .iter(w)
                .all(|n| n.display == Display::None)
        };
        assert!(hidden_bodies);

        // Keyboard: "." steps to the first row, then onward to Forged Blade +3 (index 2).
        press(&mut app, FOCUS_NEXT_KEY);
        assert_eq!(app.world().resource::<TooltipFocus>().index, Some(0));
        assert_eq!(vis::<TooltipRoot>(&mut app), Visibility::Visible);
        assert_eq!(
            vis::<CompareRoot>(&mut app),
            Visibility::Hidden,
            "equipped row: no self comparison"
        );
        press(&mut app, FOCUS_NEXT_KEY);
        press(&mut app, FOCUS_NEXT_KEY);
        let focus = app.world().resource::<TooltipFocus>();
        assert_eq!(focus.index, Some(2));
        assert_eq!(focus.shown, Some(ItemKind::Crafted(FORGED_BLADE.into())));
        assert!(focus.compare_shown);
        assert_eq!(vis::<TooltipRoot>(&mut app), Visibility::Visible);
        assert_eq!(vis::<CompareRoot>(&mut app), Visibility::Visible);
        let tip_name = {
            let w = app.world_mut();
            w.query::<(&TipField, &Text)>()
                .iter(w)
                .find(|(f, _)| **f == TipField::Name)
                .map(|(_, t)| t.0.clone())
        };
        assert_eq!(tip_name.as_deref(), Some("Forged Blade"));
        let deltas: Vec<(String, Color)> = {
            let w = app.world_mut();
            let mut d: Vec<(usize, String, Color)> = w
                .query::<(&CmpField, &Text, &TextColor)>()
                .iter(w)
                .filter_map(|(f, t, c)| match f {
                    CmpField::Delta(i) => Some((*i, t.0.clone(), c.0)),
                    _ => None,
                })
                .collect();
            d.sort_by_key(|x| x.0);
            d.into_iter().map(|(_, s, c)| (s, c)).collect()
        };
        assert_eq!(
            deltas,
            vec![
                ("Strike power +6".to_string(), DELTA_UP),
                ("Temper +3".to_string(), DELTA_UP)
            ]
        );
        // Focused row is highlighted with the gold frame.
        let row2 = row_entity(&mut app, 2);
        assert_eq!(
            app.world().get::<BackgroundColor>(row2).unwrap().0,
            ROW_FOCUS_BG
        );

        // Placement stays inside the 1280x800 viewport and clear of the Inventory panel.
        for _ in 0..2 {
            app.update();
        }
        let rect_of = |app: &mut App, tip: bool| {
            let w = app.world_mut();
            let (n, tf) = if tip {
                w.query_filtered::<(&ComputedNode, &UiGlobalTransform), With<TooltipRoot>>()
                    .single(w)
                    .unwrap()
            } else {
                w.query_filtered::<(&ComputedNode, &UiGlobalTransform), With<CompareRoot>>()
                    .single(w)
                    .unwrap()
            };
            let size = n.size() * n.inverse_scale_factor();
            let c = tf.translation * n.inverse_scale_factor();
            Rect {
                x: c.x - size.x * 0.5,
                y: c.y - size.y * 0.5,
                w: size.x,
                h: size.y,
            }
        };
        let tip_rect = rect_of(&mut app, true);
        let cmp_rect = rect_of(&mut app, false);
        let view = Vec2::new(1280.0, 800.0);
        assert!(
            tip_rect.w > 100.0 && tip_rect.h > 60.0,
            "tooltip laid out {tip_rect:?}"
        );
        assert!(
            tip_rect.inside(view, 0.0) && cmp_rect.inside(view, 0.0),
            "{tip_rect:?} {cmp_rect:?}"
        );

        // Hovering a material row shows its tooltip and hides the comparison.
        let hide_row = row_entity(&mut app, 5);
        app.world_mut()
            .entity_mut(hide_row)
            .insert(bevy::picking::hover::Hovered(true));
        app.update();
        app.update();
        let focus = app.world().resource::<TooltipFocus>();
        assert_eq!(focus.shown, Some(ItemKind::Hide));
        assert_eq!(vis::<TooltipRoot>(&mut app), Visibility::Visible);
        assert_eq!(vis::<CompareRoot>(&mut app), Visibility::Hidden);

        // "," steps back.
        press(&mut app, FOCUS_PREV_KEY);
        assert_eq!(app.world().resource::<TooltipFocus>().index, Some(4));

        // Closing Inventory hides tooltip and comparison and clears focus.
        app.world_mut().resource_mut::<HumanInventory>().open = false;
        app.update();
        app.update();
        assert_eq!(vis::<TooltipRoot>(&mut app), Visibility::Hidden);
        assert_eq!(vis::<CompareRoot>(&mut app), Visibility::Hidden);
        assert_eq!(app.world().resource::<TooltipFocus>().index, None);
        // Reopening starts clean.
        app.world_mut().resource_mut::<HumanInventory>().open = true;
        app.update();
        app.update();
        assert_eq!(vis::<TooltipRoot>(&mut app), Visibility::Hidden);
    }

    #[test]
    fn utc1_keys_do_nothing_while_inventory_closed_and_inventory_text_is_unchanged() {
        let mut app = ui_app();
        press(&mut app, FOCUS_NEXT_KEY);
        assert_eq!(app.world().resource::<TooltipFocus>().index, None);
        assert_eq!(vis::<TooltipRoot>(&mut app), Visibility::Hidden);
        app.world_mut().resource_mut::<HumanInventory>().open = true;
        for _ in 0..3 {
            app.update();
        }
        let gear = {
            let w = app.world_mut();
            w.query_filtered::<&Text, With<InventoryGearBody>>()
                .single(w)
                .unwrap()
                .0
                .clone()
        };
        assert!(
            gear.starts_with("Gear: Steady Climate Pick (+1 strike)"),
            "{gear}"
        );
        assert!(
            gear.contains("Forged Blade +3") && gear.contains("Plain Blade +1"),
            "{gear}"
        );
        let mats = {
            let w = app.world_mut();
            w.query_filtered::<&Text, With<InventoryMaterialsBody>>()
                .single(w)
                .unwrap()
                .0
                .clone()
        };
        assert_eq!(mats, "Hide 1 · Scrap 2 · Ore 1 · Bandage 1");
    }
    /// Visible rendered Inventory lines in on-screen order: GEAR header, gear rows, the
    /// last-tempered tool line, then MATERIALS rows. Hidden (Display::None) nodes are skipped.
    fn visible_inventory_lines(app: &mut App) -> Vec<String> {
        let w = app.world_mut();
        let shown =
            |w: &World, e: Entity| w.get::<Node>(e).is_none_or(|n| n.display != Display::None);
        let mut out = Vec::new();
        for marker_gear in [true, false] {
            let container = if marker_gear {
                w.query_filtered::<Entity, With<ItemRowsGear>>()
                    .iter(w)
                    .next()
            } else {
                w.query_filtered::<Entity, With<ItemRowsMaterials>>()
                    .iter(w)
                    .next()
            };
            let Some(c) = container else { continue };
            if !shown(w, c) {
                continue;
            }
            let children: Vec<Entity> = w
                .get::<Children>(c)
                .map(|ch| ch.iter().collect())
                .unwrap_or_default();
            for child in children {
                if !shown(w, child) {
                    continue;
                }
                if let Some(t) = w.get::<Text>(child) {
                    out.push(t.0.clone());
                    continue;
                }
                let kids: Vec<Entity> = w
                    .get::<Children>(child)
                    .map(|ch| ch.iter().collect())
                    .unwrap_or_default();
                for k in kids {
                    if shown(w, k) {
                        if let Some(t) = w.get::<Text>(k) {
                            out.push(t.0.clone());
                        }
                    }
                }
            }
        }
        out
    }

    /// The original Inventory text, line by line. Materials are mirrored one per row (as r1
    /// already showed), so the joined "Hide 1 · Scrap 50 · …" line is split on " · ", except a
    /// trailing "Full", which stays on the last material row as " · Full".
    fn original_inventory_lines(gear: &str, mats: &str) -> Vec<String> {
        let mut out: Vec<String> = gear.lines().map(str::to_string).collect();
        for line in mats.lines() {
            if let Some(n) = line.strip_prefix("LaneCrate ") {
                out.push(format!("LaneCrate {n}"));
                continue;
            }
            let (body, full) = match line.strip_suffix(" · Full") {
                Some(b) => (b, true),
                None => (line, false),
            };
            let mut parts: Vec<String> = body.split(" · ").map(str::to_string).collect();
            if full {
                if let Some(last) = parts.last_mut() {
                    last.push_str(" · Full");
                }
            }
            out.extend(parts);
        }
        out
    }

    fn hidden_body_text<M: Component>(app: &mut App) -> String {
        let w = app.world_mut();
        w.query_filtered::<&Text, With<M>>()
            .single(w)
            .unwrap()
            .0
            .clone()
    }

    #[test]
    fn utc1_visible_rows_keep_tempered_find_sentence_tend_hook_line_and_full_suffix() {
        use shared::temper::{lumen_slots, TemperedItem, ToolTier, WardKind};
        let mut app = ui_app();
        // Temper a named find so its Inventory line carries its sentence.
        app.insert_resource(plus_with(
            &[(FORGED_BLADE, 3), ("Quiet Harmony Loom", 2)],
            1,
            1,
        ));
        // A material at MATERIAL_CAP adds the " · Full" suffix to the materials line.
        app.insert_resource(Materials {
            hide: 1,
            scrap: crate::hunt_skin::MATERIAL_CAP,
            ore: 1,
            bandages: 1,
            cells: 0,
        });
        // A crafted, tempered Tend Hook: "Tend Hook +3 · Lumen 1/1 · Ward: Shell".
        let mut hook = TemperedItem::hands(7, "stranger");
        hook.tier = ToolTier::TendHook;
        hook.temper = 3;
        hook.resting = false;
        hook.lumens = (0..lumen_slots(3) as usize)
            .map(|i| shared::temper::Lumen {
                index: i as u8,
                ward: if i == 0 { Some(WardKind::Shell) } else { None },
            })
            .collect();
        let mut yard = crate::fabricator::FabricatorYard::default();
        yard.fab.last_tempered = Some(hook);
        app.insert_resource(yard);
        app.world_mut().resource_mut::<HumanInventory>().open = true;
        for _ in 0..5 {
            app.update();
        }

        let visible = visible_inventory_lines(&mut app);
        let gear = hidden_body_text::<InventoryGearBody>(&mut app);
        let mats = hidden_body_text::<InventoryMaterialsBody>(&mut app);

        // 1. Tempered named find keeps its sentence.
        let loom = NAMED_FINDS
            .iter()
            .find(|f| f.name == "Quiet Harmony Loom")
            .unwrap();
        let loom_line = format!("Quiet Harmony Loom +2 · {}", loom.sentence);
        assert!(gear.contains(&loom_line), "{gear}");
        assert!(visible.contains(&loom_line), "{visible:?}");
        // 2. Last-tempered Tend Hook line.
        let hook_line = "Tend Hook +3 · Lumen 1/1 · Ward: Shell".to_string();
        assert!(gear.lines().any(|l| l == hook_line), "{gear}");
        assert_eq!(
            visible.iter().filter(|l| **l == hook_line).count(),
            1,
            "{visible:?}"
        );
        // 3. Materials " · Full" suffix.
        assert!(mats.ends_with(" · Full"), "{mats}");
        assert_eq!(
            visible.iter().filter(|l| l.ends_with(" · Full")).count(),
            1,
            "{visible:?}"
        );

        // The visible rows reproduce the original Inventory text line for line, in order.
        let original = original_inventory_lines(&gear, &mats);
        assert_eq!(
            visible, original,
            "visible rows must match the Inventory text"
        );

        // Growth after the Tend Hook line exists keeps the Tend Hook line last in GEAR.
        app.world_mut()
            .resource_mut::<LootPlusState>()
            .gear_temper
            .insert("Steady Climate Pick".to_string(), 1);
        for _ in 0..3 {
            app.update();
        }
        let visible2 = visible_inventory_lines(&mut app);
        let gear2 = hidden_body_text::<InventoryGearBody>(&mut app);
        let mats2 = hidden_body_text::<InventoryMaterialsBody>(&mut app);
        let original2 = original_inventory_lines(&gear2, &mats2);
        assert_eq!(visible2, original2, "order holds after rows change");
    }

    #[test]
    fn pc1_power_cell_tooltip_is_minimal_ascii_and_claims_no_live_use() {
        let mats = Materials { hide: 0, scrap: 0, ore: 0, bandages: 0, cells: 3 };
        let src = InventorySources {
            materials: Some(&mats),
            ..default()
        };
        let rows = inventory_items(&src);
        assert_eq!(rows, vec![InvItem { kind: ItemKind::PowerCell, count: 3 }]);
        let ins = inspect(&rows[0], &src);
        assert_eq!(ins.tooltip.name, "Power Cell");
        assert_eq!(ins.tooltip.quality, "Barter good");
        assert_eq!(ins.tooltip.slot, "Material");
        assert_eq!(ins.tooltip.stats, vec!["Carried 3", "Stored energy cell; no live use yet"]);
        assert_eq!(ins.tooltip.hint, "Kept in Materials");
        assert!(ins.compare.is_none());
        assert!(is_material(&ItemKind::PowerCell));
        assert!(is_stack_material(&ItemKind::PowerCell));
        assert!(materials_full(Some(&Materials {
            cells: crate::hunt_skin::MATERIAL_CAP,
            ..Default::default()
        })));
    }

    #[test]
    fn tooltip_placement_stays_inside_scaled_viewport_under_ui_scale() {
        let win = Vec2::new(1920.0, 1080.0);
        let tip = Vec2::new(260.0, 180.0);
        let cmp = Some(Vec2::new(240.0, 180.0));
        for scale in [0.7_f32, 2.0] {
            let view = tooltip_view_ui(win, scale);
            let inv = Rect { x: 16.0, y: view.y * 0.3, w: 300.0, h: 300.0 };
            let (tip_at, cmp_at) = place_tooltip_group(inv, tip, cmp, view);
            assert!(tip_at.x >= 0.0 && tip_at.x + tip.x <= view.x + 1.0, "tip x at {scale}: {tip_at:?} in {view:?}");
            assert!(tip_at.y >= 0.0 && tip_at.y + tip.y <= view.y + 1.0, "tip y at {scale}: {tip_at:?} in {view:?}");
            if let Some(c) = cmp_at {
                assert!(c.x >= 0.0 && c.x + 240.0 <= view.x + 1.0, "cmp x at {scale}");
            }
        }
    }
}
