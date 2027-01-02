/*!
 * Human Inventory — v22.10.0 + S3 Pause face (v23.2.52)
 *
 * Watch reads cycles: ~ means vitality wants to go home.
 * Companion word when trust or a ride is live.
 * I satchel shows Pause/Ledger face: House · week · lethal if declared.
 * Quiet copy: everything you gather is kept here, ready when you need it.
 * Contact: info@Rathor.ai | Yoi ⚡
 */

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use shared::pause_ledger_face::face_from;
use shared::temper::{lumen_slots, TemperedItem, ToolTier, WardKind, NAMED_FINDS};

use crate::companion_bond::CompanionBond;
use crate::hud_anchor_registry::{HudSlab, PICKUP, WATCH};
use crate::first_harvest_epiphany::FirstHarvestEpiphany;
use crate::harvest_feel::SoftRbePool;
use crate::hex_travel::HexTravelState;
use crate::human_soft_panels::HumanSoftPanels;
use crate::lived_hour_bind::LivedHourBind;
use crate::local_settings::LocalSettingsState;
use crate::loot_drops::{find_line, save_finds, FoundFinds};
use crate::title_screen::{HouseLabel, TITLE_TEXT_PRIMARY, TITLE_TEXT_SECONDARY};
use crate::ui_kit;
use crate::ui_above_world::{LivedUiPlate, LIVED_UI_Z_LEDGER};
use crate::living_freshness::LivingFreshness;
use crate::rbe_allocate_choice::RbeAllocateChoice;
use crate::soft_play_bindings;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SatchelSlot {
    Vitality = 0,
    Harmony = 1,
    Joy = 2,
}

impl SatchelSlot {
    pub fn name(self) -> &'static str {
        match self {
            SatchelSlot::Vitality => "Vitality",
            SatchelSlot::Harmony => "Harmony",
            SatchelSlot::Joy => "Joy",
        }
    }
}

#[derive(Resource, Debug)]
pub struct HumanInventory {
    pub open: bool,
    pub selected: SatchelSlot,
    pub pickup_until: f64,
    pub pickup_line: String,
    pub last_seen_harvests: u32,
    pub first_open_lived: bool,
}

impl Default for HumanInventory {
    fn default() -> Self {
        Self {
            open: false,
            selected: SatchelSlot::Vitality,
            pickup_until: 0.0,
            pickup_line: String::new(),
            last_seen_harvests: 0,
            first_open_lived: false,
        }
    }
}

/// CARD PICKUP-STRIP-SCALE-1 — always-on satchel strip spawn size.
const WATCH_STRIP_FONT_BASE: f32 = ui_kit::TYPE_SMALL;
/// CARD PICKUP-STRIP-SCALE-1 — pickup flash spawn size.
const PICKUP_FLASH_FONT_BASE: f32 = ui_kit::TYPE_CUE;

#[derive(Component)]
pub(crate) struct WatchStripRoot;
#[derive(Component)]
struct WatchStripText;
/// Watch-strip or pickup-flash base px. Plate type stays on [`SatchelFontBase`].
#[derive(Component, Clone, Copy, Debug, PartialEq)]
struct StripFlashFontBase(f32);
/// Unified Inventory panel title (Sherif 2026-12-18: "Inventory" + "Inventory full").
pub const INVENTORY_TITLE: &str = "Inventory";
/// Unified Inventory panel width in logical px (matches the zero-overlap HUD layout contract).
pub const INVENTORY_WIDTH: f32 = 300.0;

/// Modular action-button hook for INV-UNIFIED-1 / LOOT-PLUS-1 / SALVAGE-1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InventoryAction {
    Equip,
    Combine,
    Salvage,
    SalvageGuard,
    UseBandage,
}

impl InventoryAction {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Equip => "Equip",
            Self::Combine => "Combine",
            Self::Salvage => "Salvage",
            Self::SalvageGuard => "Guard: High quality",
            Self::UseBandage => "Use Bandage",
        }
    }
}

/// Returns only actions that are valid right now (UI-DOCTRINE-1: 0 greyed buttons).
pub fn valid_inventory_actions(
    finds: Option<&FoundFinds>,
    crafted: Option<&crate::forge::CraftedGear>,
    plus: Option<&crate::loot_plus::LootPlusState>,
    materials: Option<&crate::hunt_skin::Materials>,
    combat: Option<&crate::combat_core::CombatState>,
) -> Vec<InventoryAction> {
    let mut actions = Vec::new();
    if finds.is_some_and(|f| !f.names.is_empty()) || crafted.is_some_and(|c| !c.items.is_empty()) {
        actions.push(InventoryAction::Equip);
    }
    if crate::loot_plus::can_combine(finds, crafted, plus) {
        actions.push(InventoryAction::Combine);
    }
    if crate::salvage::can_salvage(crafted, plus, finds) {
        actions.push(InventoryAction::Salvage);
        actions.push(InventoryAction::SalvageGuard);
    }
    if crate::salvage::can_use_bandage(materials, combat) {
        actions.push(InventoryAction::UseBandage);
    }
    actions
}

/// FORGE-1: unified Equip cycle across owned named finds and crafted gear, then empty.
/// Routed through shared::economy_intent::apply_intent (InventoryOp::EquipGear / UnequipGear).
pub fn cycle_all_equipped(finds: Option<&mut FoundFinds>, crafted: Option<&mut crate::forge::CraftedGear>) -> bool {
    use shared::economy_intent::{
        apply_intent, EconomyIntent, EconomyState, GearEntry, InventoryOp, ItemId,
    };

    enum Pick { Find(&'static str), Crafted(String) }
    let mut pool: Vec<Pick> = Vec::new();
    let mut state = EconomyState::default();
    if let Some(f) = finds.as_deref() {
        for n in NAMED_FINDS.iter().map(|n| n.name).filter(|n| f.names.contains(n)) {
            pool.push(Pick::Find(n));
            let id = ItemId::from_gear_name(n);
            state.named_finds.insert(
                id.clone(),
                GearEntry {
                    id,
                    name: n.to_string(),
                    count: 1,
                },
            );
        }
        if let Some(eq) = f.equipped_find().map(|n| n.name) {
            state.equipped_gear = Some(ItemId::from_gear_name(eq));
        }
    }
    if let Some(c) = crafted.as_deref() {
        for n in c.distinct_names() {
            pool.push(Pick::Crafted(n.to_string()));
            let id = ItemId::from_gear_name(n);
            state.crafted_gear.insert(
                id.clone(),
                GearEntry {
                    id,
                    name: n.to_string(),
                    count: c.count(n) as u32,
                },
            );
        }
        if state.equipped_gear.is_none() {
            if let Some(eq) = c.equipped_name() {
                state.equipped_gear = Some(ItemId::from_gear_name(eq));
            }
        }
    }
    if pool.is_empty() { return false; }
    let cur = if let Some(eq) = finds.as_deref().and_then(|f| f.equipped_find()).map(|f| f.name) {
        pool.iter().position(|p| matches!(p, Pick::Find(n) if *n == eq))
    } else if let Some(eq) = crafted.as_deref().and_then(|c| c.equipped_name()) {
        pool.iter().position(|p| matches!(p, Pick::Crafted(n) if n == eq))
    } else {
        None
    };
    let next = match cur {
        None => Some(0),
        Some(i) if i + 1 < pool.len() => Some(i + 1),
        Some(_) => None,
    };
    let op = match next.map(|i| &pool[i]) {
        Some(Pick::Find(name)) => InventoryOp::EquipGear {
            item_id: ItemId::from_gear_name(name),
        },
        Some(Pick::Crafted(name)) => InventoryOp::EquipGear {
            item_id: ItemId::from_gear_name(name),
        },
        None => InventoryOp::UnequipGear,
    };
    let Ok(applied) = apply_intent(&state, &EconomyIntent::InventoryMove(op)) else {
        return false;
    };
    match (next.map(|i| &pool[i]), applied.state.equipped_gear) {
        (Some(Pick::Find(name)), Some(_)) => {
            if let Some(c) = crafted { c.clear_equipped(); }
            if let Some(f) = finds { if f.equip_named(name) { save_finds(f); } }
        }
        (Some(Pick::Crafted(name)), Some(_)) => {
            if let Some(f) = finds {
                if f.equipped.is_some() { f.clear_equipped(); save_finds(f); }
            }
            if let Some(c) = crafted { c.equip(name); }
        }
        _ => {
            if let Some(f) = finds {
                if f.equipped.is_some() { f.clear_equipped(); save_finds(f); }
            }
            if let Some(c) = crafted { c.clear_equipped(); }
        }
    }
    true
}

#[derive(Component)]
pub(crate) struct SatchelRoot;
#[derive(Component)]
struct InventoryTitle;
#[derive(Component)]
struct InventoryFaceText;
#[derive(Component)]
pub(crate) struct InventoryGearBody;
#[derive(Component)]
struct InventoryMaterialsSection;
#[derive(Component)]
pub(crate) struct InventoryMaterialsBody;
#[derive(Component)]
struct InventorySurplusHeader;
#[derive(Component)]
struct InventorySurplusBody;
#[derive(Component)]
struct InventoryDetailText;
#[derive(Component)]
struct InventoryActionRow;
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
struct InventoryActionButton(InventoryAction);
#[derive(Component)]
struct InventorySalvageGuardLabel;
#[derive(Component)]
pub(crate) struct InventorySalvageConfirmBox;
#[derive(Component)]
pub(crate) struct InventorySalvageConfirmHeader;
#[derive(Component)]
pub(crate) struct InventorySalvageConfirmBody;
#[derive(Component)]
struct InventorySalvageProceedBtn;
#[derive(Component)]
struct InventorySalvageProceedLabel;
#[derive(Component)]
struct InventorySalvageCancelBtn;
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct SatchelFontBase(pub f32);
#[derive(Component)]
struct PickupFlashRoot;
#[derive(Component)]
struct PickupFlashText;

/// BANDAGE-USE-1: lowered bottom anchor so expanded Step 2 crimson warning never overlaps top-left Now card on 1280x800.
pub const INVENTORY_BOTTOM: Val = Val::Percent(11.0);

/// HUD-FIRST-RUN-POLISH-1: plain in-world line above the highlighted item's hint.
const INVENTORY_KEPT_LINE: &str = "Everything you gather is kept here, ready when you need it.";
const SATCHEL_LEGEND: &str =
    "I close · 1–3 choose · R share with the yard · 4 equip · 5 combine · 6 salvage · B bandage";
#[derive(Component)]
pub(crate) struct SatchelLegend;

pub struct HumanInventoryPlugin;

impl Plugin for HumanInventoryPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HumanInventory>()
            .init_resource::<crate::salvage::SalvageConfirmState>()
            .add_systems(Startup, spawn_inventory_surfaces)
            .add_systems(
                Update,
                (
                    toggle_satchel,
                    slot_select_when_open,
                    equip_when_open.before(update_satchel),
                    combine_when_open.before(update_satchel),
                    salvage_when_open.before(update_satchel),
                    bandage_hotkey.before(update_satchel),
                    inventory_action_buttons.before(update_satchel),
                    salvage_confirm_buttons.before(update_satchel),
                    notice_pickup,
                    feed_allocate_surplus,
                    update_watch_strip,
                    update_satchel,
                    update_salvage_confirm_box.after(update_satchel),
                    update_satchel_legend,
                    update_pickup_flash,
                    scale_satchel_fonts,
                    scale_strip_and_flash_fonts,
                ),
            );
    }
}

fn spawn_inventory_surfaces(mut commands: Commands) {
    commands
        .spawn((
            (
                Node {
                    position_type: PositionType::Absolute,
                    bottom: WATCH.bottom(),
                    left: WATCH.left(),
                    width: Val::Px(340.0),
                    padding: UiRect::all(Val::Px(ui_kit::SPACE_L)),
                    border: UiRect::all(Val::Px(ui_kit::BORDER_HAIRLINE)),
                    ..default()
                },
                ui_kit::plate(),
                crate::ui_frame::plate_frame(),
                Visibility::Hidden,
            ),
            WatchStripRoot,
            HudSlab(WATCH.id),
        ))
        .with_children(|p| {
            p.spawn((
                (
Text::new(""),
ui_kit::font(WATCH_STRIP_FONT_BASE),
TextColor(TITLE_TEXT_PRIMARY),
),
                WatchStripText,
                StripFlashFontBase(WATCH_STRIP_FONT_BASE),
            ));
        });

    commands
        .spawn((
            (
                Node {
                    position_type: PositionType::Absolute,
                    bottom: INVENTORY_BOTTOM,
                    left: Val::Px(16.0),
                    width: Val::Px(INVENTORY_WIDTH),
                    padding: UiRect::all(Val::Px(ui_kit::SPACE_2XL)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(ui_kit::SPACE_M),
                    border: UiRect::all(Val::Px(ui_kit::BORDER_PLATE)),
                    ..default()
                },
                // Opaque I Inventory face — regal dark/gold/purple unified panel (never separate bag windows).
                ui_kit::plate(),
                crate::ui_frame::plate_frame(),
                Visibility::Hidden,
            ),
            GlobalZIndex(LIVED_UI_Z_LEDGER),
            SatchelRoot,
            LivedUiPlate,
        ))
        .with_children(|p| {
            // Top header bar: "Inventory" title on left, House/week face on right.
            p.spawn(Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                column_gap: Val::Px(ui_kit::SPACE_M),
                ..default()
            })
            .with_children(|hdr| {
                hdr.spawn((
                    (
                        Text::new(INVENTORY_TITLE),
                        ui_kit::font(ui_kit::TYPE_LABEL),
                        TextColor(ui_kit::TITLE_BORDER),
                    ),
                    InventoryTitle,
                    SatchelFontBase(ui_kit::TYPE_LABEL),
                ));
                hdr.spawn((
                    (
                        Text::new(""),
                        ui_kit::font(ui_kit::TYPE_HINT),
                        TextColor(TITLE_TEXT_SECONDARY),
                    ),
                    InventoryFaceText,
                    SatchelFontBase(ui_kit::TYPE_HINT),
                ));
            });

            // Unified modular body: Gear & Actions, Materials (reveal-as-relevant), Abundance.
            p.spawn(Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(ui_kit::SPACE_S),
                ..default()
            })
            .with_children(|cols| {
                // Gear / Finds + modular Action bar (0 greyed buttons).
                cols.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(ui_kit::SPACE_S),
                    ..default()
                })
                .with_children(|left| {
                    left.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::all(Val::Px(ui_kit::SPACE_M)),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(ui_kit::SPACE_XS),
                            border: UiRect::all(Val::Px(ui_kit::BORDER_HAIRLINE)),
                            ..default()
                        },
                        BackgroundColor(ui_kit::TITLE_BTN_BG),
                        BorderColor::all(ui_kit::TITLE_BORDER_MUTED),
                    ))
                    .with_children(|sec| {
                        sec.spawn((
                            (
                                Text::new("GEAR"),
                                ui_kit::font(ui_kit::TYPE_HINT),
                                TextColor(ui_kit::TITLE_BORDER),
                            ),
                            SatchelFontBase(ui_kit::TYPE_HINT),
                        ));
                        sec.spawn((
                            (
                                Text::new(""),
                                ui_kit::font(ui_kit::TYPE_READ),
                                TextColor(TITLE_TEXT_PRIMARY),
                            ),
                            InventoryGearBody,
                            SatchelFontBase(ui_kit::TYPE_READ),
                        ));
                    });

                    // Action bar: hidden when no action is valid (UI-DOCTRINE-1: 0 greyed buttons).
                    left.spawn((
                        Node {
                            display: Display::None,
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(ui_kit::SPACE_S),
                            flex_wrap: FlexWrap::Wrap,
                            ..default()
                        },
                        InventoryActionRow,
                    ))
                    .with_children(|bar| {
                        for action in [
                            InventoryAction::Equip,
                            InventoryAction::Combine,
                            InventoryAction::Salvage,
                            InventoryAction::SalvageGuard,
                            InventoryAction::UseBandage,
                        ] {
                            bar.spawn((
                                Interaction::None,
                                Node {
                                    display: Display::None,
                                    padding: UiRect::axes(
                                        Val::Px(ui_kit::SPACE_L),
                                        Val::Px(ui_kit::SPACE_XS),
                                    ),
                                    border: UiRect::all(Val::Px(ui_kit::BORDER_HAIRLINE)),
                                    ..default()
                                },
                                BackgroundColor(ui_kit::TITLE_BTN_BG),
                                BorderColor::all(ui_kit::TITLE_BORDER),
                                InventoryActionButton(action),
                            ))
                            .with_children(|btn| {
                                let mut label_cmd = btn.spawn((
                                    (
                                        Text::new(action.label()),
                                        ui_kit::font(ui_kit::TYPE_SMALL),
                                        TextColor(TITLE_TEXT_PRIMARY),
                                    ),
                                    SatchelFontBase(ui_kit::TYPE_SMALL),
                                ));
                                if action == InventoryAction::SalvageGuard {
                                    label_cmd.insert(InventorySalvageGuardLabel);
                                }
                            });
                        }
                    });

                    // SALVAGE-1: inline two-step confirmation box (Step 1 regal purple/gold, Step 2 crimson warning).
                    left.spawn((
                        Node {
                            display: Display::None,
                            width: Val::Percent(100.0),
                            padding: UiRect::axes(Val::Px(ui_kit::SPACE_S), Val::Px(ui_kit::SPACE_XS)),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(ui_kit::SPACE_XS),
                            border: UiRect::all(Val::Px(crate::salvage::STEP1_BORDER_PX)),
                            ..default()
                        },
                        BackgroundColor(crate::salvage::STEP1_BG),
                        BorderColor::all(crate::salvage::STEP1_BORDER),
                        InventorySalvageConfirmBox,
                    ))
                    .with_children(|cbox| {
                        cbox.spawn((
                            Node { display: Display::None, ..default() },
                            Text::new(crate::salvage::STEP2_HEADER),
                            ui_kit::font(ui_kit::TYPE_HINT),
                            TextColor(crate::salvage::STEP2_HEADER_COLOR),
                            InventorySalvageConfirmHeader,
                            SatchelFontBase(ui_kit::TYPE_HINT),
                        ));
                        cbox.spawn((
                            (
                                Text::new(""),
                                ui_kit::font(ui_kit::TYPE_SMALL),
                                TextColor(TITLE_TEXT_PRIMARY),
                            ),
                            InventorySalvageConfirmBody,
                            SatchelFontBase(ui_kit::TYPE_SMALL),
                        ));
                        cbox.spawn(Node {
                            width: Val::Percent(100.0),
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(ui_kit::SPACE_S),
                            ..default()
                        })
                        .with_children(|crow| {
                            crow.spawn((
                                Interaction::None,
                                Node {
                                    padding: UiRect::axes(
                                        Val::Px(ui_kit::SPACE_L),
                                        Val::Px(ui_kit::SPACE_XS),
                                    ),
                                    border: UiRect::all(Val::Px(ui_kit::BORDER_HAIRLINE)),
                                    ..default()
                                },
                                BackgroundColor(crate::salvage::STEP1_CONFIRM_BG),
                                BorderColor::all(crate::salvage::STEP1_BORDER),
                                InventorySalvageProceedBtn,
                            ))
                            .with_children(|btn| {
                                btn.spawn((
                                    (
                                        Text::new(crate::salvage::STEP1_CONFIRM_LABEL),
                                        ui_kit::font(ui_kit::TYPE_SMALL),
                                        TextColor(TITLE_TEXT_PRIMARY),
                                    ),
                                    InventorySalvageProceedLabel,
                                    SatchelFontBase(ui_kit::TYPE_SMALL),
                                ));
                            });
                            crow.spawn((
                                Interaction::None,
                                Node {
                                    padding: UiRect::axes(
                                        Val::Px(ui_kit::SPACE_L),
                                        Val::Px(ui_kit::SPACE_XS),
                                    ),
                                    border: UiRect::all(Val::Px(ui_kit::BORDER_HAIRLINE)),
                                    ..default()
                                },
                                BackgroundColor(ui_kit::TITLE_BTN_BG),
                                BorderColor::all(ui_kit::TITLE_BORDER_MUTED),
                                InventorySalvageCancelBtn,
                            ))
                            .with_children(|btn| {
                                btn.spawn((
                                    (
                                        Text::new(crate::salvage::CANCEL_LABEL),
                                        ui_kit::font(ui_kit::TYPE_SMALL),
                                        TextColor(TITLE_TEXT_SECONDARY),
                                    ),
                                    SatchelFontBase(ui_kit::TYPE_SMALL),
                                ));
                            });
                        });
                    });
                });

                // Materials (reveal-as-relevant) + Abundance pools.
                cols.spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(ui_kit::SPACE_S),
                    ..default()
                })
                .with_children(|right| {
                    right.spawn((
                        Node {
                            display: Display::None,
                            width: Val::Percent(100.0),
                            padding: UiRect::all(Val::Px(ui_kit::SPACE_M)),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(ui_kit::SPACE_XS),
                            border: UiRect::all(Val::Px(ui_kit::BORDER_HAIRLINE)),
                            ..default()
                        },
                        BackgroundColor(ui_kit::TITLE_BTN_BG),
                        BorderColor::all(ui_kit::TITLE_BORDER_MUTED),
                        InventoryMaterialsSection,
                    ))
                    .with_children(|sec| {
                        sec.spawn((
                            (
                                Text::new("MATERIALS"),
                                ui_kit::font(ui_kit::TYPE_HINT),
                                TextColor(ui_kit::TITLE_BORDER),
                            ),
                            SatchelFontBase(ui_kit::TYPE_HINT),
                        ));
                        sec.spawn((
                            (
                                Text::new(""),
                                ui_kit::font(ui_kit::TYPE_READ),
                                TextColor(TITLE_TEXT_PRIMARY),
                            ),
                            InventoryMaterialsBody,
                            SatchelFontBase(ui_kit::TYPE_READ),
                        ));
                    });

                    right.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::all(Val::Px(ui_kit::SPACE_M)),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(ui_kit::SPACE_XS),
                            border: UiRect::all(Val::Px(ui_kit::BORDER_HAIRLINE)),
                            ..default()
                        },
                        BackgroundColor(ui_kit::TITLE_BTN_BG),
                        BorderColor::all(ui_kit::TITLE_BORDER_MUTED),
                    ))
                    .with_children(|sec| {
                        sec.spawn((
                            (
                                Text::new("ABUNDANCE"),
                                ui_kit::font(ui_kit::TYPE_HINT),
                                TextColor(ui_kit::TITLE_BORDER),
                            ),
                            InventorySurplusHeader,
                            SatchelFontBase(ui_kit::TYPE_HINT),
                        ));
                        sec.spawn((
                            (
                                Text::new(""),
                                ui_kit::font(ui_kit::TYPE_READ),
                                TextColor(TITLE_TEXT_PRIMARY),
                            ),
                            InventorySurplusBody,
                            SatchelFontBase(ui_kit::TYPE_READ),
                        ));
                    });
                });
            });

            // Quiet detail / active slot tooltip line.
            p.spawn((
                (
                    Text::new(""),
                    ui_kit::font(ui_kit::TYPE_HINT),
                    TextColor(TITLE_TEXT_SECONDARY),
                ),
                InventoryDetailText,
                SatchelFontBase(ui_kit::TYPE_HINT),
            ));

            // Footer legend.
            p.spawn((
                (
                    Text::new(SATCHEL_LEGEND),
                    ui_kit::font(ui_kit::TYPE_HINT),
                    TextColor(TITLE_TEXT_SECONDARY),
                ),
                SatchelFontBase(ui_kit::TYPE_HINT),
                SatchelLegend,
            ));
        });

    commands
        .spawn((
            (
                Node {
                    position_type: PositionType::Absolute,
                    top: PICKUP.top(),
                    left: PICKUP.left(),
                    width: Val::Px(360.0),
                    margin: PICKUP.margin(),
                    padding: UiRect::axes(Val::Px(ui_kit::SPACE_2XL), Val::Px(ui_kit::SPACE_M)),
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(Val::Px(ui_kit::BORDER_HAIRLINE)),
                    ..default()
                },
                ui_kit::plate(),
                Visibility::Hidden,
            ),
            PickupFlashRoot,
            HudSlab(PICKUP.id),
        ))
        .with_children(|p| {
            p.spawn((
                (
Text::new(""),
ui_kit::font(PICKUP_FLASH_FONT_BASE),
TextColor(TITLE_TEXT_PRIMARY),
),
                PickupFlashText,
                StripFlashFontBase(PICKUP_FLASH_FONT_BASE),
            ));
        });
}

/// INVENTORY-COPY-CLEANUP-1: first-open line while nothing has been harvested this session.
/// Names the materials the unified Inventory actually lists: Ore, Hide, and Scrap.
pub const INVENTORY_READY_LINE: &str =
    "Inventory is ready — mine Ore, skin Hide, or gather Scrap";

pub(crate) fn toggle_satchel(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut inv: ResMut<HumanInventory>,
    harvest: Res<FirstHarvestEpiphany>,
    pads: Query<&Gamepad>,
    (door, label, licences, places, edit): (Option<Res<crate::title_screen::LaunchDoor>>, Option<Res<crate::title_screen::HouseLabel>>, Option<Res<crate::licences_screen::LicencesScreen>>, Option<Res<crate::hex_travel::PlacesPlate>>, Option<Res<crate::hud_edit_mode::HudEditMode>>),
) {
    let pad_live = door.is_none_or(|d| *d == crate::title_screen::LaunchDoor::InYard) && !label.is_some_and(|l| l.settings_open) && !licences.is_some_and(|l| l.open) && !places.is_some_and(|p| p.open) && !edit.is_some_and(|e| e.active);
    let pad = |b| pad_live && pads.iter().any(|g| g.just_pressed(b));
    if !(keyboard.just_pressed(soft_play_bindings::INVENTORY) || pad(GamepadButton::DPadDown)) {
        return;
    }
    inv.open = !inv.open;
    if inv.open {
        inv.first_open_lived = true;
        if harvest.harvests_this_session == 0 {
            inv.pickup_line = INVENTORY_READY_LINE.into();
            inv.pickup_until = 9999.0;
        }
    }
}

fn slot_select_when_open(
    keyboard: Res<ButtonInput<KeyCode>>,
    panels: Res<HumanSoftPanels>,
    allocate: Res<RbeAllocateChoice>,
    mut inv: ResMut<HumanInventory>,
) {
    if !inv.open || panels.realm_open || allocate.panel_open {
        return;
    }
    if keyboard.just_pressed(KeyCode::Digit1) || keyboard.just_pressed(KeyCode::Digit1) {
        inv.selected = SatchelSlot::Vitality;
    } else if keyboard.just_pressed(KeyCode::Digit2) || keyboard.just_pressed(KeyCode::Digit2) {
        inv.selected = SatchelSlot::Harmony;
    } else if keyboard.just_pressed(KeyCode::Digit3) || keyboard.just_pressed(KeyCode::Digit3) {
        inv.selected = SatchelSlot::Joy;
    }
}

fn equip_when_open(
    keyboard: Res<ButtonInput<KeyCode>>,
    gates: ActionGates,
    mut finds: ResMut<FoundFinds>,
    mut crafted: Option<ResMut<crate::forge::CraftedGear>>,
) {
    if !keyboard.just_pressed(KeyCode::Digit4) || !gates.inv.open || gates.panels.realm_open || gates.allocate.panel_open || gates.label.settings_open {
        return;
    }
    cycle_all_equipped(Some(&mut finds), crafted.as_deref_mut());
}

#[derive(SystemParam)]
struct ActionGates<'w> {
    panels: Res<'w, HumanSoftPanels>,
    allocate: Res<'w, RbeAllocateChoice>,
    label: Res<'w, HouseLabel>,
    inv: Res<'w, HumanInventory>,
}

#[derive(SystemParam)]
struct CombineWrite<'w> {
    time: Res<'w, Time>,
    inv: ResMut<'w, HumanInventory>,
    epi: Option<ResMut<'w, FirstHarvestEpiphany>>,
    plus: Option<ResMut<'w, crate::loot_plus::LootPlusState>>,
}

#[derive(SystemParam)]
pub(crate) struct SalvageWrite<'w> {
    time: Res<'w, Time>,
    inv: ResMut<'w, HumanInventory>,
    epi: Option<ResMut<'w, FirstHarvestEpiphany>>,
    plus: Option<ResMut<'w, crate::loot_plus::LootPlusState>>,
    crafted: Option<ResMut<'w, crate::forge::CraftedGear>>,
    materials: Option<ResMut<'w, crate::hunt_skin::Materials>>,
    combat: Option<ResMut<'w, crate::combat_core::CombatState>>,
    confirm: Option<ResMut<'w, crate::salvage::SalvageConfirmState>>,
    settings: Option<ResMut<'w, LocalSettingsState>>,
}

fn salvage_mode(settings: Option<&LocalSettingsState>) -> crate::salvage::SalvageConfirmMode {
    settings.map_or(crate::salvage::SalvageConfirmMode::HighQuality, |s| {
        crate::salvage::SalvageConfirmMode::from_setting(&s.inner.salvage_double_confirm)
    })
}

fn emit_inventory_toast(time: &Time, inv: &mut HumanInventory, epi: Option<&mut FirstHarvestEpiphany>, line: String) {
    let until = time.elapsed_secs_f64() + crate::hunt_skin::ADDED_SECS;
    inv.pickup_line = line.clone();
    inv.pickup_until = until;
    if let Some(epi) = epi {
        epi.pulse_line = line;
        epi.pulse_until = until;
    }
}

fn run_salvage_step(sw: &mut SalvageWrite, mut finds: Option<&mut FoundFinds>) {
    let Some(confirm) = sw.confirm.as_deref_mut() else { return };
    let mode = salvage_mode(sw.settings.as_deref());
    let target = match &confirm.stage {
        crate::salvage::SalvagePromptStage::Step1(t)
        | crate::salvage::SalvagePromptStage::Step2HighQuality(t) => t.clone(),
        crate::salvage::SalvagePromptStage::Idle => {
            let Some(t) = crate::salvage::next_salvage_target(
                sw.crafted.as_deref(),
                sw.plus.as_deref(),
                finds.as_deref(),
            ) else {
                return;
            };
            t
        }
    };
    if !crate::salvage::target_still_owned(
        &target,
        sw.crafted.as_deref(),
        sw.plus.as_deref(),
        finds.as_deref(),
    ) {
        confirm.cancel();
        return;
    }
    if let Some(exec_target) = confirm.step_request(target, mode) {
        let Some(mats) = sw.materials.as_deref_mut() else { return };
        let named = matches!(
            exec_target,
            crate::salvage::SalvageTarget::NamedFind { .. }
        );
        let outcome = crate::salvage::execute_salvage(
            &exec_target,
            sw.crafted.as_deref_mut(),
            sw.plus.as_deref_mut(),
            finds.as_deref_mut(),
            mats,
        );
        if named && matches!(outcome, crate::salvage::SalvageOutcome::Salvaged(_)) {
            if let Some(f) = finds.as_deref() {
                save_finds(f);
            }
        }
        match outcome {
            crate::salvage::SalvageOutcome::Salvaged(y) => {
                emit_inventory_toast(&sw.time, &mut sw.inv, sw.epi.as_deref_mut(), crate::salvage::salvaged_line(y));
            }
            crate::salvage::SalvageOutcome::InventoryFull => {
                emit_inventory_toast(&sw.time, &mut sw.inv, sw.epi.as_deref_mut(), crate::hunt_skin::INVENTORY_FULL.to_string());
            }
            crate::salvage::SalvageOutcome::NothingToSalvage => {}
        }
    }
}

pub(crate) fn salvage_when_open(
    keyboard: Res<ButtonInput<KeyCode>>,
    panels: Res<HumanSoftPanels>,
    allocate: Res<RbeAllocateChoice>,
    label: Res<HouseLabel>,
    mut sw: SalvageWrite,
    mut finds: Option<ResMut<FoundFinds>>,
    mut salvage_esc: Option<ResMut<crate::ui_modal_esc::SalvageEscAnswered>>,
) {
    if !sw.inv.open || panels.realm_open || allocate.panel_open || label.settings_open {
        return;
    }
    if sw.confirm.as_deref().is_some_and(crate::salvage::SalvageConfirmState::is_open)
        && (keyboard.just_pressed(KeyCode::Digit7) || keyboard.just_pressed(KeyCode::Escape))
    {
        if let Some(c) = sw.confirm.as_deref_mut() {
            c.cancel();
        }
        // CREATOR-PLAYER-POLISH-1: this Esc belongs to the salvage prompt only.
        if keyboard.just_pressed(KeyCode::Escape) {
            if let Some(m) = salvage_esc.as_deref_mut() {
                m.0 = true;
            }
        }
        return;
    }
    if keyboard.just_pressed(KeyCode::Digit6) {
        run_salvage_step(&mut sw, finds.as_deref_mut());
    }
}

fn run_use_bandage(
    time: &Time,
    inv: &mut HumanInventory,
    epi: Option<&mut FirstHarvestEpiphany>,
    materials: Option<&mut crate::hunt_skin::Materials>,
    combat: Option<&mut crate::combat_core::CombatState>,
) -> bool {
    let (Some(mats), Some(combat)) = (materials, combat) else { return false };
    match crate::salvage::use_bandage(mats, combat) {
        crate::salvage::BandageOutcome::Healed { actual, .. } => {
            emit_inventory_toast(time, inv, epi, crate::salvage::bandage_used_line(actual));
            true
        }
        crate::salvage::BandageOutcome::FullHealth | crate::salvage::BandageOutcome::NoBandages => false,
    }
}

#[derive(SystemParam)]
struct BandageGates<'w> {
    panels: Res<'w, HumanSoftPanels>,
    allocate: Res<'w, RbeAllocateChoice>,
    label: Res<'w, HouseLabel>,
    door: Option<Res<'w, crate::title_screen::LaunchDoor>>,
    persona: Option<Res<'w, crate::title_screen::PersonaCreatorState>>,
    licences: Option<Res<'w, crate::licences_screen::LicencesScreen>>,
    places: Option<Res<'w, crate::hex_travel::PlacesPlate>>,
    edit: Option<Res<'w, crate::hud_edit_mode::HudEditMode>>,
}

/// BANDAGE-USE-1: B hotkey uses a Bandage in-world or with Inventory open (suppressed while typing or in blocking overlays).
fn bandage_hotkey(
    keyboard: Res<ButtonInput<KeyCode>>,
    gates: BandageGates,
    time: Res<Time>,
    mut inv: ResMut<HumanInventory>,
    mut epi: Option<ResMut<FirstHarvestEpiphany>>,
    mut materials: Option<ResMut<crate::hunt_skin::Materials>>,
    mut combat: Option<ResMut<crate::combat_core::CombatState>>,
) {
    if !keyboard.just_pressed(KeyCode::KeyB) {
        return;
    }
    let live = gates.door.as_deref().is_none_or(|d| *d == crate::title_screen::LaunchDoor::InYard)
        && !gates.persona.as_deref().is_some_and(|p| p.open)
        && !gates.panels.realm_open
        && !gates.allocate.panel_open
        && !gates.label.settings_open
        && !gates.licences.as_deref().is_some_and(|l| l.open)
        && !gates.places.as_deref().is_some_and(|p| p.open)
        && !gates.edit.as_deref().is_some_and(|e| e.active);
    if !live {
        return;
    }
    run_use_bandage(
        &time,
        &mut inv,
        epi.as_deref_mut(),
        materials.as_deref_mut(),
        combat.as_deref_mut(),
    );
}

fn run_combine(
    finds: Option<&FoundFinds>,
    crafted: Option<&crate::forge::CraftedGear>,
    cw: &mut CombineWrite,
) {
    let Some(plus) = cw.plus.as_deref_mut() else { return };
    if let Some((name, level)) = crate::loot_plus::combine_equipped(finds, crafted, plus) {
        let line = crate::loot_plus::combined_line(&name, level);
        let until = cw.time.elapsed_secs_f64() + crate::hunt_skin::ADDED_SECS;
        cw.inv.pickup_line = line.clone();
        cw.inv.pickup_until = until;
        if let Some(epi) = cw.epi.as_deref_mut() {
            epi.pulse_line = line;
            epi.pulse_until = until;
        }
    }
}

fn combine_when_open(
    keyboard: Res<ButtonInput<KeyCode>>,
    panels: Res<HumanSoftPanels>,
    allocate: Res<RbeAllocateChoice>,
    label: Res<HouseLabel>,
    finds: Option<Res<FoundFinds>>,
    crafted: Option<Res<crate::forge::CraftedGear>>,
    mut cw: CombineWrite,
) {
    if !keyboard.just_pressed(KeyCode::Digit5)
        || !cw.inv.open
        || panels.realm_open
        || allocate.panel_open
        || label.settings_open
    {
        return;
    }
    run_combine(finds.as_deref(), crafted.as_deref(), &mut cw);
}

fn inventory_action_buttons(
    panels: Res<HumanSoftPanels>,
    allocate: Res<RbeAllocateChoice>,
    label: Res<HouseLabel>,
    mut finds: Option<ResMut<FoundFinds>>,
    mut sw: SalvageWrite,
    mut buttons: Query<
        (&Interaction, &InventoryActionButton, &mut BackgroundColor),
        Changed<Interaction>,
    >,
) {
    let live = sw.inv.open
        && !panels.realm_open
        && !allocate.panel_open
        && !label.settings_open;
    for (interaction, action, mut bg) in &mut buttons {
        match interaction {
            Interaction::Pressed if live => {
                *bg = BackgroundColor(ui_kit::TITLE_BTN_ACTIVE_BG);
                match action.0 {
                    InventoryAction::Equip => {
                        if let Some(c) = sw.confirm.as_deref_mut() { c.cancel(); }
                        cycle_all_equipped(finds.as_deref_mut(), sw.crafted.as_deref_mut());
                    }
                    InventoryAction::Combine => {
                        if let Some(c) = sw.confirm.as_deref_mut() { c.cancel(); }
                        if let Some(plus) = sw.plus.as_deref_mut() {
                            if let Some((name, level)) = crate::loot_plus::combine_equipped(
                                finds.as_deref(),
                                sw.crafted.as_deref(),
                                plus,
                            ) {
                                emit_inventory_toast(
                                    &sw.time,
                                    &mut sw.inv,
                                    sw.epi.as_deref_mut(),
                                    crate::loot_plus::combined_line(&name, level),
                                );
                            }
                        }
                    }
                    InventoryAction::Salvage => {
                        run_salvage_step(&mut sw, finds.as_deref_mut());
                    }
                    InventoryAction::SalvageGuard => {
                        if let Some(c) = sw.confirm.as_deref_mut() { c.cancel(); }
                        if let Some(settings) = sw.settings.as_deref_mut() {
                            settings.inner.cycle_salvage_double_confirm();
                            settings.mark_and_persist();
                        }
                    }
                    InventoryAction::UseBandage => {
                        if let Some(c) = sw.confirm.as_deref_mut() { c.cancel(); }
                        run_use_bandage(
                            &sw.time,
                            &mut sw.inv,
                            sw.epi.as_deref_mut(),
                            sw.materials.as_deref_mut(),
                            sw.combat.as_deref_mut(),
                        );
                    }
                }
            }
            Interaction::Hovered if live => {
                *bg = BackgroundColor(ui_kit::TITLE_BTN_ACTIVE_BG);
            }
            _ => {
                *bg = BackgroundColor(ui_kit::TITLE_BTN_BG);
            }
        }
    }
}

fn salvage_confirm_buttons(
    panels: Res<HumanSoftPanels>,
    allocate: Res<RbeAllocateChoice>,
    label: Res<HouseLabel>,
    mut finds: Option<ResMut<FoundFinds>>,
    mut sw: SalvageWrite,
    proceed_q: Query<&Interaction, (Changed<Interaction>, With<InventorySalvageProceedBtn>, Without<InventorySalvageCancelBtn>)>,
    cancel_q: Query<&Interaction, (Changed<Interaction>, With<InventorySalvageCancelBtn>, Without<InventorySalvageProceedBtn>)>,
) {
    let live = sw.inv.open
        && sw.confirm.as_deref().is_some_and(crate::salvage::SalvageConfirmState::is_open)
        && !panels.realm_open
        && !allocate.panel_open
        && !label.settings_open;
    if !live {
        return;
    }
    for interaction in &cancel_q {
        if *interaction == Interaction::Pressed {
            if let Some(c) = sw.confirm.as_deref_mut() { c.cancel(); }
            return;
        }
    }
    for interaction in &proceed_q {
        if *interaction == Interaction::Pressed {
            run_salvage_step(&mut sw, finds.as_deref_mut());
        }
    }
}

/// CARD FLESH-SATCHEL-LINE — the one pickup flash may name the Place stood in.
/// Absent `HexTravelState` keeps the walked line word for word.
fn satchel_grew_line(last_credit: f32, place: Option<&str>) -> String {
    match place {
        Some(place) => format!("+{:.1} vitality  ·  inventory grew in {place}", last_credit),
        None => format!("+{:.1} vitality  ·  inventory grew", last_credit),
    }
}

fn notice_pickup(
    pool: Res<SoftRbePool>,
    time: Res<Time>,
    mut inv: ResMut<HumanInventory>,
    travel: Option<Res<HexTravelState>>,
) {
    if pool.harvests == inv.last_seen_harvests {
        return;
    }
    inv.last_seen_harvests = pool.harvests;
    if pool.harvests == 1 { return; } // UI-CALM-1: the first harvest's credit rides the Pulse
    inv.pickup_until = time.elapsed_secs_f64() + 1.8;
    let place = travel.as_ref().map(|state| state.chip_name());
    inv.pickup_line = satchel_grew_line(pool.last_credit, place);
}

fn feed_allocate_surplus(
    pool: Res<SoftRbePool>,
    mut allocate: ResMut<RbeAllocateChoice>,
    mut last: Local<u32>,
) {
    if pool.harvests == *last {
        return;
    }
    *last = pool.harvests;
    if pool.last_credit > 0.0 {
        allocate.note_surplus(pool.last_credit);
    }
}

/// SANCTUARY-GUIDE-SYNC-1: concise watch-strip droid hint, shown only once the Mining Droid is owned.
pub(crate) fn watch_strip_droid_hint(owned: bool, deployed: bool) -> Option<&'static str> {
    if !owned {
        None
    } else if deployed {
        Some("V Recall Droid")
    } else {
        Some("V Deploy Droid")
    }
}

fn update_watch_strip(
    pool: Res<SoftRbePool>,
    harvest: Res<FirstHarvestEpiphany>,
    fresh: Option<Res<LivingFreshness>>,
    bond: Option<Res<CompanionBond>>,
    mut root: Query<&mut Visibility, With<WatchStripRoot>>,
    mut text_q: Query<&mut Text, With<WatchStripText>>,
    (time, calm, worker_droid): (
        Option<Res<Time>>,
        Option<Res<crate::first_harvest_epiphany::CalmQueue>>,
        Option<Res<crate::worker_droid::WorkerDroidState>>,
    ),
) {
    let now = time.map_or(0.0, |t| t.elapsed_secs_f64()); // UI-CALM-1: Watch waits for the burst
    let droid_hint = worker_droid
        .as_deref()
        .and_then(|d| watch_strip_droid_hint(d.owned, d.deployed));
    let show = (harvest.first_harvest_lived || pool.harvests > 0 || droid_hint.is_some())
        && calm.as_deref().is_none_or(|c| c.done(now));
    for mut vis in &mut root {
        vis.set_if_neq(if show { Visibility::Visible } else { Visibility::Hidden });
    }
    let aging = fresh.map(|f| f.age > 24.0 && pool.vitality >= 0.45).unwrap_or(false);
    let vmark = if aging { "~" } else { "" };
    let companion = match bond {
        Some(b) if b.mounted => "ride",
        Some(b) if b.nearby && b.trust >= 0.55 => "E ride",
        Some(b) if b.trust >= 0.32 => "walk",
        _ => "",
    };
    let base_hint = if companion.is_empty() { "I inventory" } else { companion };
    let second_line = match droid_hint {
        Some(hint) => format!("{base_hint}  ·  {hint}"),
        None => base_hint.to_string(),
    };
    let line = format!(
        "vitality {:.1}{}  harmony {:.1}  joy {:.1}\n{}",
        pool.vitality, vmark, pool.harmony, pool.joy, second_line
    );
    for mut text in &mut text_q {
        if text.as_str() != line {
            **text = line.clone();
        }
    }
}


/// CARD PLAYTEST-HUD-COPY-1 — one tooltip line for the highlighted satchel item:
/// what it is and what to do with it. Reuses the plate's own words.
fn satchel_slot_tooltip(slot: SatchelSlot) -> &'static str {
    match slot {
        SatchelSlot::Vitality => {
            "Vitality · grows with each tend (E) · R share with the yard"
        }
        SatchelSlot::Harmony => "Harmony · grows as you care for the yard · R share with the yard",
        SatchelSlot::Joy => "Joy · grows as the yard thrives · R share with the yard",
    }
}

/// MERCY_TEMPER T3 — tool name on the existing I satchel face.
fn tool_tier_satchel_name(tier: ToolTier) -> &'static str {
    match tier {
        ToolTier::Hands => "Hands",
        ToolTier::TendHook => "Tend Hook",
        ToolTier::LaneCrateMk1 => "Lane Crate Mk1",
        ToolTier::ClimatePick => "Climate Pick",
        ToolTier::MendSpindle => "Mend Spindle",
        ToolTier::HarmonyLoom => "Harmony Loom",
    }
}

fn ward_kind_satchel_name(ward: WardKind) -> &'static str {
    match ward {
        WardKind::Shell => "Shell",
        WardKind::Current => "Current",
        WardKind::Reserve => "Reserve",
        WardKind::Dawn => "Dawn",
        WardKind::Book => "Book",
    }
}

/// Satchel temper line: `Tend Hook +N · Lumen a/b · Ward: Shell` (or resting).
/// Hidden by caller when no tempered item is present — keeps Hour 1–3 clean.
pub fn satchel_temper_display(item: &TemperedItem) -> String {
    let name = tool_tier_satchel_name(item.tier);
    if item.resting {
        return format!("{name} +{} · resting", item.temper);
    }
    let slots = lumen_slots(item.temper);
    let seated = item.lumens.iter().filter(|l| l.ward.is_some()).count();
    let mut line = format!("{name} +{} · Lumen {}/{}", item.temper, seated, slots);
    if let Some(ward) = item.lumens.iter().find_map(|l| l.ward) {
        line.push_str(&format!(" · Ward: {}", ward_kind_satchel_name(ward)));
    }
    line
}

/// CARD UI-SCALE-SLABS-2 — satchel plate type follows `text_scale` (11–22).
pub fn satchel_font_px(base: f32, text_scale: f32) -> f32 {
    ui_kit::scaled_px(base, text_scale)
}

/// CARD PICKUP-STRIP-SCALE-1 — watch strip and pickup flash follow the same step.
/// Plate bases stay on [`scale_satchel_fonts`]. Width and padding stay fixed.
fn scale_strip_and_flash_fonts(
    settings: Option<Res<LocalSettingsState>>,
    mut q: Query<(&StripFlashFontBase, &mut TextFont)>,
) {
    let scale = match &settings {
        Some(state) => state.inner.text_scale,
        None => 1.0,
    };
    for (base, mut font) in &mut q {
        let px = satchel_font_px(base.0, scale);
        match font.font_size {
            FontSize::Px(current) if (current - px / 1.2).abs() <= 0.01 => {}
            _ => font.font_size = FontSize::Px(px / 1.2),
        }
    }
}

fn scale_satchel_fonts(
    settings: Option<Res<LocalSettingsState>>,
    mut q: Query<(&SatchelFontBase, &mut TextFont)>,
) {
    let scale = match &settings {
        Some(state) => state.inner.text_scale,
        None => 1.0,
    };
    for (base, mut font) in &mut q {
        let px = satchel_font_px(base.0, scale);
        match font.font_size {
            FontSize::Px(current) if (current - px / 1.2).abs() <= 0.01 => {}
            _ => font.font_size = FontSize::Px(px / 1.2),
        }
    }
}

#[derive(SystemParam)]
struct InventoryRead<'w, 's> {
    inv: Res<'w, HumanInventory>,
    pool: Res<'w, SoftRbePool>,
    bind: Res<'w, LivedHourBind>,
    house_label: Res<'w, HouseLabel>,
    yard: Option<Res<'w, crate::fabricator::FabricatorYard>>,
    finds: Option<Res<'w, FoundFinds>>,
    crafted: Option<Res<'w, crate::forge::CraftedGear>>,
    loot_plus: Option<Res<'w, crate::loot_plus::LootPlusState>>,
    materials: Option<Res<'w, crate::hunt_skin::Materials>>,
    bladehold: Option<Res<'w, crate::bladehold::BladeholdState>>,
    combat: Option<Res<'w, crate::combat_core::CombatState>>,
    pads: Query<'w, 's, (), With<Gamepad>>,
    settings: Option<Res<'w, LocalSettingsState>>,
}

type FaceTextQ<'w, 's> = Query<'w, 's, &'static mut Text, (With<InventoryFaceText>, Without<InventoryGearBody>, Without<InventoryMaterialsBody>, Without<InventorySurplusHeader>, Without<InventorySurplusBody>, Without<InventoryDetailText>)>;
type GearTextQ<'w, 's> = Query<'w, 's, &'static mut Text, (With<InventoryGearBody>, Without<InventoryFaceText>, Without<InventoryMaterialsBody>, Without<InventorySurplusHeader>, Without<InventorySurplusBody>, Without<InventoryDetailText>)>;
type MatTextQ<'w, 's> = Query<'w, 's, &'static mut Text, (With<InventoryMaterialsBody>, Without<InventoryFaceText>, Without<InventoryGearBody>, Without<InventorySurplusHeader>, Without<InventorySurplusBody>, Without<InventoryDetailText>)>;
type SurpHdrQ<'w, 's> = Query<'w, 's, &'static mut Text, (With<InventorySurplusHeader>, Without<InventoryFaceText>, Without<InventoryGearBody>, Without<InventoryMaterialsBody>, Without<InventorySurplusBody>, Without<InventoryDetailText>)>;
type SurpTextQ<'w, 's> = Query<'w, 's, &'static mut Text, (With<InventorySurplusBody>, Without<InventoryFaceText>, Without<InventoryGearBody>, Without<InventoryMaterialsBody>, Without<InventorySurplusHeader>, Without<InventoryDetailText>)>;
type DetailTextQ<'w, 's> = Query<'w, 's, &'static mut Text, (With<InventoryDetailText>, Without<InventoryFaceText>, Without<InventoryGearBody>, Without<InventoryMaterialsBody>, Without<InventorySurplusHeader>, Without<InventorySurplusBody>)>;
type MatSecNodeQ<'w, 's> = Query<'w, 's, &'static mut Node, (With<InventoryMaterialsSection>, Without<InventoryActionRow>, Without<InventoryActionButton>)>;
type ActRowNodeQ<'w, 's> = Query<'w, 's, &'static mut Node, (With<InventoryActionRow>, Without<InventoryMaterialsSection>, Without<InventoryActionButton>)>;
type ActBtnNodeQ<'w, 's> = Query<'w, 's, (&'static InventoryActionButton, &'static mut Node), (Without<InventoryMaterialsSection>, Without<InventoryActionRow>)>;

#[derive(SystemParam)]
struct InventoryTextViews<'w, 's> {
    face: FaceTextQ<'w, 's>,
    gear: GearTextQ<'w, 's>,
    materials: MatTextQ<'w, 's>,
    surplus_hdr: SurpHdrQ<'w, 's>,
    surplus: SurpTextQ<'w, 's>,
    detail: DetailTextQ<'w, 's>,
}

#[derive(SystemParam)]
struct InventoryLayoutViews<'w, 's> {
    root: Query<'w, 's, &'static mut Visibility, With<SatchelRoot>>,
    materials_sec: MatSecNodeQ<'w, 's>,
    action_row: ActRowNodeQ<'w, 's>,
    action_btns: ActBtnNodeQ<'w, 's>,
}

fn set_text(q: &mut Query<&mut Text, impl bevy::ecs::query::QueryFilter>, value: &str) {
    for mut text in q.iter_mut() {
        if text.as_str() != value {
            **text = value.to_string();
        }
    }
}

fn update_satchel(
    read: InventoryRead,
    mut texts: InventoryTextViews,
    mut layout: InventoryLayoutViews,
) {
    for mut vis in &mut layout.root {
        vis.set_if_neq(if read.inv.open { Visibility::Visible } else { Visibility::Hidden });
    }
    if !read.inv.open {
        return;
    }
    // S3 Pause face on unified Inventory header.
    let face = face_from(
        &read.house_label.house,
        &read.bind.week,
        read.bind.standing.declared_lethal,
    );
    set_text(&mut texts.face, &face);

    // Gear & Finds section (equipped line + owned finds + crafted gear + tempered tool).
    let equipped_name = read
        .finds
        .as_ref()
        .and_then(|f| f.equipped_find())
        .map(|f| f.name)
        .or_else(|| read.crafted.as_deref().and_then(|c| c.equipped_name()));
    let equipped_line = crate::gear_power::equipped_gear_line_with_plus(
        read.finds.as_deref(),
        read.crafted.as_deref(),
        read.loot_plus.as_deref(),
    );
    let plus_ref = read.loot_plus.as_deref();
    let find_rows: String = NAMED_FINDS
        .iter()
        .filter(|n| read.finds.as_ref().is_some_and(|f| f.names.contains(&n.name)))
        .map(|n| {
            let lvl = plus_ref.map_or(0, |p| p.temper_of(n.name));
            let mut row = if lvl > 0 {
                format!("{} · {}", crate::loot_plus::gear_display_name(n.name, lvl), n.sentence)
            } else {
                find_line(n)
            };
            if equipped_name == Some(n.name) {
                row.push_str(" · Equipped");
            }
            format!("\n{row}")
        })
        .collect();
    let crafted_rows: String = read
        .crafted
        .as_deref()
        .map(|c| {
            c.distinct_names()
                .into_iter()
                .map(|name| {
                    let count = c.count(name);
                    let shown = crate::loot_plus::gear_display_name(
                        name,
                        plus_ref.map_or(0, |p| p.temper_of(name)),
                    );
                    let mut row = if count > 1 { format!("{shown} ×{count}") } else { shown };
                    if equipped_name == Some(name) {
                        row.push_str(" · Equipped");
                    }
                    format!("\n{row}")
                })
                .collect()
        })
        .unwrap_or_default();
    let drop_lines: String = plus_ref
        .map(|p| {
            crate::loot_plus::drop_rows(p)
                .into_iter()
                .map(|r| format!("\n{r}"))
                .collect()
        })
        .unwrap_or_default();
    let temper_block = read
        .yard
        .as_ref()
        .and_then(|y| y.fab.last_tempered.as_ref())
        .map(|item| format!("\n{}", satchel_temper_display(item)))
        .unwrap_or_default();
    let gear_text = format!("{equipped_line}{find_rows}{crafted_rows}{drop_lines}{temper_block}");
    set_text(&mut texts.gear, &gear_text);

    // Action bar: only valid actions render (UI-DOCTRINE-1: 0 greyed buttons).
    let actions = valid_inventory_actions(
        read.finds.as_deref(),
        read.crafted.as_deref(),
        plus_ref,
        read.materials.as_deref(),
        read.combat.as_deref(),
    );
    let row_display = if actions.is_empty() { Display::None } else { Display::Flex };
    for mut node in &mut layout.action_row {
        if node.display != row_display {
            node.display = row_display;
        }
    }
    for (btn, mut node) in &mut layout.action_btns {
        let want = if actions.contains(&btn.0) { Display::Flex } else { Display::None };
        if node.display != want {
            node.display = want;
        }
    }

    // Materials section (reveal-as-relevant: hidden until Hide, Scrap, or LaneCrate is carried).
    let mut mat_lines: Vec<String> = Vec::new();
    if let Some(m) = read.materials.as_deref() {
        if let Some(mut line) = crate::hunt_skin::materials_line(m) {
            if m.hide >= crate::hunt_skin::MATERIAL_CAP || m.scrap >= crate::hunt_skin::MATERIAL_CAP || m.ore >= crate::hunt_skin::MATERIAL_CAP || m.bandages >= crate::hunt_skin::MATERIAL_CAP || m.cells >= crate::hunt_skin::MATERIAL_CAP {
                line.push_str(" · Full");
            }
            mat_lines.push(line);
        }
    }
    if let Some(n) = read.yard.as_ref().map(|y| y.fab.crate_stock).filter(|n| *n > 0) {
        mat_lines.push(format!("LaneCrate {n}"));
    }
    if let Some(n) = read.bladehold.as_deref().map(|b| b.honor_fragments).filter(|n| *n > 0) {
        mat_lines.push(format!("{} {n}", crate::bladehold::HONOR_FRAGMENT_NAME));
    }
    let mat_display = if mat_lines.is_empty() { Display::None } else { Display::Flex };
    for mut node in &mut layout.materials_sec {
        if node.display != mat_display {
            node.display = mat_display;
        }
    }
    set_text(&mut texts.materials, &mat_lines.join("\n"));

    // Abundance / surplus section.
    let mark = |slot: SatchelSlot| if read.inv.selected == slot { ">" } else { " " };
    let surplus_hdr = format!("ABUNDANCE · Harvests {}", read.pool.harvests);
    set_text(&mut texts.surplus_hdr, &surplus_hdr);
    let surplus_text = format!(
        "{} [1] Vitality   {:.1}\n{} [2] Harmony    {:.1}\n{} [3] Joy        {:.1}",
        mark(SatchelSlot::Vitality),
        read.pool.vitality,
        mark(SatchelSlot::Harmony),
        read.pool.harmony,
        mark(SatchelSlot::Joy),
        read.pool.joy,
    );
    set_text(&mut texts.surplus, &surplus_text);

    // Detail / tooltip line.
    let owned = shared::local_settings::LocalSettings::default();
    let live = read.settings.as_ref().map(|s| &s.inner).unwrap_or(&owned);
    let mut tip = satchel_slot_tooltip(read.inv.selected).to_string();
    if !read.pads.is_empty() {
        crate::input::apply_pad_tokens(
            &mut tip,
            &[("E", crate::input::PadVerb::Use), ("R", crate::input::PadVerb::Allocate)],
            live,
        );
    }
    let detail_text = format!("{INVENTORY_KEPT_LINE}\n{tip}");
    set_text(&mut texts.detail, &detail_text);
}

#[derive(SystemParam)]
struct SalvageBoxViews<'w, 's> {
    cbox: Query<'w, 's, (&'static mut Node, &'static mut BackgroundColor, &'static mut BorderColor), (With<InventorySalvageConfirmBox>, Without<InventorySalvageConfirmHeader>, Without<InventorySalvageProceedBtn>)>,
    header: Query<'w, 's, &'static mut Node, (With<InventorySalvageConfirmHeader>, Without<InventorySalvageConfirmBox>, Without<InventorySalvageProceedBtn>)>,
    body: Query<'w, 's, &'static mut Text, (With<InventorySalvageConfirmBody>, Without<InventorySalvageProceedLabel>, Without<InventorySalvageGuardLabel>)>,
    proceed_btn: Query<'w, 's, (&'static mut BackgroundColor, &'static mut BorderColor), (With<InventorySalvageProceedBtn>, Without<InventorySalvageConfirmBox>)>,
    proceed_lbl: Query<'w, 's, &'static mut Text, (With<InventorySalvageProceedLabel>, Without<InventorySalvageConfirmBody>, Without<InventorySalvageGuardLabel>)>,
    guard_lbl: Query<'w, 's, &'static mut Text, (With<InventorySalvageGuardLabel>, Without<InventorySalvageConfirmBody>, Without<InventorySalvageProceedLabel>)>,
}

fn update_salvage_confirm_box(
    inv: Res<HumanInventory>,
    crafted: Option<Res<crate::forge::CraftedGear>>,
    plus: Option<Res<crate::loot_plus::LootPlusState>>,
    finds: Option<Res<FoundFinds>>,
    settings: Option<Res<LocalSettingsState>>,
    mut confirm: ResMut<crate::salvage::SalvageConfirmState>,
    mut views: SalvageBoxViews,
) {
    if !inv.open {
        if confirm.is_open() {
            confirm.cancel();
        }
        for (mut node, _, _) in &mut views.cbox {
            if node.display != Display::None {
                node.display = Display::None;
            }
        }
        return;
    }

    // Keep Guard toggle label synced with persisted setting.
    let guard_text = crate::salvage::guard_button_label(salvage_mode(settings.as_deref()));
    set_text(&mut views.guard_lbl, &guard_text);

    // Auto-cancel if staged target is no longer owned.
    let still_valid = match &confirm.stage {
        crate::salvage::SalvagePromptStage::Idle => true,
        crate::salvage::SalvagePromptStage::Step1(t)
        | crate::salvage::SalvagePromptStage::Step2HighQuality(t) => {
            crate::salvage::target_still_owned(
                t,
                crafted.as_deref(),
                plus.as_deref(),
                finds.as_deref(),
            )
        }
    };
    if !still_valid {
        confirm.cancel();
    }

    match &confirm.stage {
        crate::salvage::SalvagePromptStage::Idle => {
            for (mut node, _, _) in &mut views.cbox {
                if node.display != Display::None {
                    node.display = Display::None;
                }
            }
        }
        crate::salvage::SalvagePromptStage::Step1(_) => {
            for (mut node, mut bg, mut border) in &mut views.cbox {
                node.display = Display::Flex;
                node.border = UiRect::all(Val::Px(crate::salvage::STEP1_BORDER_PX));
                *bg = BackgroundColor(crate::salvage::STEP1_BG);
                *border = BorderColor::all(crate::salvage::STEP1_BORDER);
            }
            for mut hnode in &mut views.header {
                hnode.display = Display::None;
            }
            set_text(&mut views.body, "");
            for (mut bg, mut border) in &mut views.proceed_btn {
                *bg = BackgroundColor(crate::salvage::STEP1_CONFIRM_BG);
                *border = BorderColor::all(crate::salvage::STEP1_BORDER);
            }
            set_text(&mut views.proceed_lbl, crate::salvage::STEP1_CONFIRM_LABEL);
        }
        crate::salvage::SalvagePromptStage::Step2HighQuality(_) => {
            for (mut node, mut bg, mut border) in &mut views.cbox {
                node.display = Display::Flex;
                node.border = UiRect::all(Val::Px(crate::salvage::STEP2_BORDER_PX));
                *bg = BackgroundColor(crate::salvage::STEP2_BG);
                *border = BorderColor::all(crate::salvage::STEP2_BORDER);
            }
            for mut hnode in &mut views.header {
                hnode.display = Display::Flex;
            }
            set_text(&mut views.body, "");
            for (mut bg, mut border) in &mut views.proceed_btn {
                *bg = BackgroundColor(crate::salvage::STEP2_CONFIRM_BG);
                *border = BorderColor::all(crate::salvage::STEP2_BORDER);
            }
            set_text(&mut views.proceed_lbl, crate::salvage::STEP2_CONFIRM_LABEL);
        }
    }
}

fn update_satchel_legend(pads: Query<(), With<Gamepad>>, settings: Option<Res<LocalSettingsState>>, mut legend: Query<&mut Text, With<SatchelLegend>>) {
    let owned = shared::local_settings::LocalSettings::default();
    let live = settings.as_ref().map(|s| &s.inner).unwrap_or(&owned);
    let mut line = SATCHEL_LEGEND.to_string();
    if !pads.is_empty() { crate::input::apply_pad_tokens(&mut line, &[("I", crate::input::PadVerb::Satchel), ("R", crate::input::PadVerb::Allocate)], live); }
    for mut text in &mut legend {
        if text.as_str() != line { **text = line.clone(); }
    }
}

fn update_pickup_flash(
    inv: Res<HumanInventory>,
    time: Res<Time>,
    mut root: Query<&mut Visibility, With<PickupFlashRoot>>,
    mut text_q: Query<&mut Text, With<PickupFlashText>>,
) {
    let now = time.elapsed_secs_f64();
    let show = now < inv.pickup_until && !inv.pickup_line.is_empty() && inv.pickup_until < 9000.0;
    for mut vis in &mut root {
        vis.set_if_neq(if show { Visibility::Visible } else { Visibility::Hidden });
    }
    if show {
        for mut text in &mut text_q {
            if text.as_str() != inv.pickup_line {
            **text = inv.pickup_line.clone();
        }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::house_name::HouseName;
    use shared::pause_ledger_face::{face_from, face_is_steward_honest, LETHAL_DECLARED_LINE};
    use shared::temper::temper_copy_is_honest;
    use shared::week_audit::WeekAudit;

    /// CARD PLAYTEST-HUD-COPY-1 — every satchel item has a named tooltip line.
    #[test]
    fn satchel_tooltip_names_each_item_and_its_use() {
        for (slot, word) in [
            (SatchelSlot::Vitality, "Vitality"),
            (SatchelSlot::Harmony, "Harmony"),
            (SatchelSlot::Joy, "Joy"),
        ] {
            let line = satchel_slot_tooltip(slot);
            assert!(line.starts_with(word), "{line}");
            assert!(line.contains("R share with the yard"), "{line}");
            assert!(!line.contains('\n'), "one line: {line}");
        }
    }

    /// CARD HUD-ANCHOR-REGISTRY-2B — Watch and Pickup read the registry.
    /// Satchel uses `INVENTORY_BOTTOM` (`bottom: Val::Percent(11.0)`, lowered in BANDAGE-USE-1) and is not a joiner.
    #[test]
    fn watch_and_pickup_styles_match_coded_places_satchel_stays() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_systems(Startup, spawn_inventory_surfaces);
        app.update();

        let mut watch_q = app
            .world_mut()
            .query_filtered::<&Node, With<WatchStripRoot>>();
        let watch = watch_q.single(app.world()).unwrap().clone();
        let watch_coded = Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(16.0),
            left: Val::Px(16.0),
            width: Val::Px(340.0),
            padding: UiRect::all(Val::Px(10.0)),
            border: UiRect::all(Val::Px(1.0)),
            ..default()
        };
        assert_eq!(watch, watch_coded);
        assert_eq!(watch.margin, UiRect::default());
        assert_eq!(watch.bottom, WATCH.bottom());
        assert_eq!(watch.left, WATCH.left());
        assert_eq!(watch.width, Val::Px(WATCH.width));

        let mut satchel_q = app
            .world_mut()
            .query_filtered::<&Node, With<SatchelRoot>>();
        let satchel = satchel_q.single(app.world()).unwrap().clone();
        let satchel_coded = Node {
            position_type: PositionType::Absolute,
            bottom: INVENTORY_BOTTOM,
            left: Val::Px(16.0),
            width: Val::Px(INVENTORY_WIDTH),
            padding: UiRect::all(Val::Px(14.0)),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(ui_kit::SPACE_M),
            border: UiRect::all(Val::Px(1.5)),
            ..default()
        };
        assert_eq!(satchel, satchel_coded);
        assert!(crate::hud_anchor_registry::CODED_JOINERS
            .iter()
            .all(|place| place.id != "Satchel"));

        let mut pickup_q = app
            .world_mut()
            .query_filtered::<&Node, With<PickupFlashRoot>>();
        let pickup = pickup_q.single(app.world()).unwrap().clone();
        let pickup_coded = Node {
            position_type: PositionType::Absolute,
            top: Val::Percent(38.0),
            left: Val::Percent(50.0),
            width: Val::Px(360.0),
            margin: UiRect::left(Val::Px(-180.0)),
            padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
            justify_content: JustifyContent::Center,
            border: UiRect::all(Val::Px(1.0)),
            ..default()
        };
        assert_eq!(pickup, pickup_coded);
        assert_eq!(pickup.top, PICKUP.top());
        assert_eq!(pickup.left, PICKUP.left());
        assert_eq!(pickup.margin, PICKUP.margin());
        assert_eq!(pickup.width, Val::Px(PICKUP.width));
    }

    #[test]
    fn slots_are_three() {
        assert_eq!(SatchelSlot::Vitality as u8, 0);
        assert_eq!(SatchelSlot::Joy as u8, 2);
    }

    #[test]
    fn pause_face_on_satchel_has_house_and_week() {
        let mut house = HouseName::default();
        house.confirm("Satchel Keep");
        let mut week = WeekAudit::default();
        week.sync_from_climate(5, 3);
        let face = face_from(&house, &week, false);
        assert!(face.contains("Satchel Keep"));
        assert!(face.contains("5 tons"));
        assert!(face.contains("3 restored"));
        assert!(!face.contains(LETHAL_DECLARED_LINE));
        assert!(face_is_steward_honest(&face));
        assert!(!face.to_lowercase().contains("peer"));
    }

    #[test]
    fn pause_face_lethal_gate() {
        let mut week = WeekAudit::default();
        week.sync_from_climate(1, 1);
        let quiet = face_from(&HouseName::default(), &week, false);
        assert!(!quiet.contains(LETHAL_DECLARED_LINE));
        let lethal = face_from(&HouseName::default(), &week, true);
        assert!(lethal.contains(LETHAL_DECLARED_LINE));
        assert!(lethal.contains("Unnamed House") || lethal.contains("this week"));
    }

    #[test]
    fn satchel_face_unnamed_week_zero_no_lethal() {
        let mut house = HouseName::default();
        house.skip();
        let week = WeekAudit::default();
        let face = face_from(&house, &week, false);
        assert!(face.contains("Unnamed House"));
        assert!(face.contains("0 tons"));
        assert!(face.contains("0 restored"));
        assert!(!face.contains(LETHAL_DECLARED_LINE));
        assert!(face_is_steward_honest(&face));
    }

    fn tend_hook(temper: u8, resting: bool, ward: Option<WardKind>) -> TemperedItem {
        let mut item = TemperedItem::hands(7, "stranger");
        item.tier = ToolTier::TendHook;
        item.temper = temper;
        item.resting = resting;
        let want = lumen_slots(temper) as usize;
        item.lumens = (0..want)
            .map(|i| shared::temper::Lumen {
                index: i as u8,
                ward: if i == 0 { ward } else { None },
            })
            .collect();
        item
    }

    #[test]
    fn satchel_temper_display_plus_n_lumen_ward() {
        let with_ward = tend_hook(3, false, Some(WardKind::Shell));
        let line = satchel_temper_display(&with_ward);
        assert_eq!(line, "Tend Hook +3 · Lumen 1/1 · Ward: Shell");
        assert!(temper_copy_is_honest(&line));

        let bare = tend_hook(1, false, None);
        let bare_line = satchel_temper_display(&bare);
        assert_eq!(bare_line, "Tend Hook +1 · Lumen 0/0");
        assert!(temper_copy_is_honest(&bare_line));

        let resting = tend_hook(4, true, None);
        let rest_line = satchel_temper_display(&resting);
        assert_eq!(rest_line, "Tend Hook +4 · resting");
        assert!(temper_copy_is_honest(&rest_line));
        assert!(!rest_line.to_lowercase().contains("gold"));
        assert!(!rest_line.to_lowercase().contains("mall"));
        assert!(!rest_line.to_lowercase().contains("p2w"));
    }

    /// CARD FLESH-SATCHEL-LINE — Place dresses the pickup line; no travel keeps it exact.
    #[test]
    fn flesh_satchel_line_names_chip_or_keeps_walked_line() {
        use shared::hex_travel::PlaceId;

        assert_eq!(
            satchel_grew_line(1.2, None),
            "+1.2 vitality  ·  inventory grew"
        );

        let cases = [
            (PlaceId::Sanctuary, "Sanctuary Prime"),
            (PlaceId::Heartwood, "Heartwood"),
            (PlaceId::Depths, "Depths"),
        ];
        for (id, name) in cases {
            let travel = HexTravelState { current: id };
            assert_eq!(travel.chip_name(), name);
            assert_eq!(
                satchel_grew_line(1.2, Some(travel.chip_name())),
                format!("+1.2 vitality  ·  inventory grew in {name}")
            );
        }

        let dressed = satchel_grew_line(0.4, Some("Heartwood"));
        let low = dressed.to_lowercase();
        assert!(!low.contains("gold"));
        assert!(!low.contains("market"));
        assert!(!low.contains("xp"));
        assert!(!dressed.contains("Threshold"));
    }

    /// CARD UI-SCALE-SLABS-2 — identity at 1.0, 1.35 step, clamp 11–22.
    #[test]
    fn satchel_font_px_follows_text_scale() {
        for base in [14.0_f32, 13.5, 11.0] {
            assert_eq!(satchel_font_px(base, 1.0), base);
            assert_eq!(satchel_font_px(base, 0.1), 11.0);
            assert_eq!(satchel_font_px(base, 5.0), base * 5.0);
        }
        assert!((satchel_font_px(14.0, 1.35) - 18.9).abs() < 1e-4);
        assert!((satchel_font_px(13.5, 1.35) - 18.225).abs() < 1e-4);
        assert!((satchel_font_px(11.0, 1.35) - 14.85).abs() < 1e-4);
    }

    /// CARD UI-SCALE-SLABS-2 — spawn stays at each plate base; one text-scale
    /// bump resizes the three satchel texts and leaves their strings alone.
    /// Peace defaults are explicit so the test does not read disk.
    #[test]
    fn satchel_plate_fonts_track_text_scale_bump() {
        use bevy::MinimalPlugins;
        use shared::local_settings::LocalSettings;

        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(LocalSettingsState {
                inner: LocalSettings::peace_defaults(),
                dirty: false,
            })
            .add_systems(Startup, spawn_inventory_surfaces)
            .add_systems(Update, scale_satchel_fonts);

        app.update();
        let spawned = satchel_font_rows(&mut app);
        assert!(spawned.len() >= 10, "unified panel scales all text nodes: {}", spawned.len());
        assert!(spawned.iter().any(|(b, _, _)| *b == ui_kit::TYPE_LABEL));
        assert!(spawned.iter().any(|(b, _, _)| *b == ui_kit::TYPE_READ));
        assert!(spawned.iter().any(|(b, _, _)| *b == ui_kit::TYPE_HINT));
        for (base, px, _) in &spawned {
            assert_eq!(*px, *base / 1.2);
        }

        app.world_mut()
            .resource_mut::<LocalSettingsState>()
            .inner
            .bump_text_scale();
        let new_scale = app
            .world()
            .resource::<LocalSettingsState>()
            .inner
            .text_scale;
        app.update();

        let after = satchel_font_rows(&mut app);
        assert_eq!(after.len(), spawned.len());
        for (before, (base, px, value)) in spawned.iter().zip(after.iter()) {
            assert_eq!(before.0, *base);
            assert_eq!(*px, satchel_font_px(*base, new_scale) / 1.2);
            assert_eq!(value, &before.2);
        }
    }

    // compiler-forced: removed World::iter_entities (deprecated since 0.17.0; the 0.17→0.18 guide does not name it).
    fn satchel_font_rows(app: &mut App) -> Vec<(f32, f32, String)> {
        let mut rows = Vec::new();
        let mut fonts = app
            .world_mut()
            .query::<(&SatchelFontBase, &Text, &TextFont)>();
        for (base, text, font) in fonts.iter(app.world()) {
            let FontSize::Px(size) = font.font_size else {
                panic!("satchel font size is {:?}", font.font_size);
            };
            rows.push((base.0, size, text.as_str().to_string()));
        }
        rows.sort_by(|a, b| a.0.partial_cmp(&b.0).expect("satchel font base").then_with(|| a.2.cmp(&b.2)));
        rows
    }

    /// CARD PICKUP-STRIP-SCALE-1 — strip 13 and flash 16 follow the satchel
    /// text_scale step. Identity at 1.0, 1.35 step, clamp 11–22.
    /// Plate bases stay 14 / 13.5 / 11.
    #[test]
    fn strip_and_flash_font_px_follows_text_scale() {
        for base in [WATCH_STRIP_FONT_BASE, PICKUP_FLASH_FONT_BASE] {
            assert_eq!(satchel_font_px(base, 1.0), base);
            assert_eq!(satchel_font_px(base, 0.1), 11.0);
            assert_eq!(satchel_font_px(base, 5.0), base * 5.0);
        }
        assert!((satchel_font_px(WATCH_STRIP_FONT_BASE, 1.35) - 17.55).abs() < 1e-4);
        assert!((satchel_font_px(PICKUP_FLASH_FONT_BASE, 1.35) - 21.6).abs() < 1e-4);
        assert_eq!(satchel_font_px(14.0, 1.0), 14.0);
        assert_eq!(satchel_font_px(13.5, 1.0), 13.5);
        assert_eq!(satchel_font_px(11.0, 1.0), 11.0);
    }

    /// CARD PICKUP-STRIP-SCALE-1 — spawn stays 13 and 16; one text-scale bump
    /// resizes the strip and the flash and leaves their strings alone.
    /// The three satchel plate fonts still follow `satchel_font_px`.
    #[test]
    fn strip_and_flash_fonts_track_text_scale_bump() {
        use bevy::MinimalPlugins;
        use shared::local_settings::LocalSettings;

        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(LocalSettingsState {
                inner: LocalSettings::peace_defaults(),
                dirty: false,
            })
            .add_systems(Startup, spawn_inventory_surfaces)
            .add_systems(Update, (scale_satchel_fonts, scale_strip_and_flash_fonts));

        app.update();
        let strip = strip_flash_font_rows(&mut app);
        assert_eq!(strip.len(), 2);
        assert_eq!(
            strip
                .iter()
                .map(|(base, px, value, kind)| (*base, *px, value.as_str(), *kind))
                .collect::<Vec<_>>(),
            vec![
                (WATCH_STRIP_FONT_BASE, WATCH_STRIP_FONT_BASE / 1.2, "", "strip"),
                (PICKUP_FLASH_FONT_BASE, PICKUP_FLASH_FONT_BASE / 1.2, "", "flash"),
            ]
        );
        let plate = satchel_font_rows(&mut app);
        assert!(plate.len() >= 10, "unified panel font rows: {}", plate.len());
        for (base, px, _) in &plate {
            assert_eq!(*px, *base / 1.2);
        }

        app.world_mut()
            .resource_mut::<LocalSettingsState>()
            .inner
            .bump_text_scale();
        let new_scale = app
            .world()
            .resource::<LocalSettingsState>()
            .inner
            .text_scale;
        app.update();

        let after = strip_flash_font_rows(&mut app);
        assert_eq!(after.len(), 2);
        for (before, (base, px, value, kind)) in strip.iter().zip(after.iter()) {
            assert_eq!(before.0, *base);
            assert_eq!(before.3, *kind);
            assert_eq!(*px, satchel_font_px(*base, new_scale) / 1.2);
            assert_eq!(value, &before.2);
            assert!(*px > *base / 1.2);
        }
        let plate_after = satchel_font_rows(&mut app);
        assert_eq!(plate_after.len(), plate.len());
        for (before, (base, px, value)) in plate.iter().zip(plate_after.iter()) {
            assert_eq!(before.0, *base);
            assert_eq!(*px, satchel_font_px(*base, new_scale) / 1.2);
            assert_eq!(value, &before.2);
        }

        for extreme in [0.1_f32, 5.0] {
            app.world_mut()
                .resource_mut::<LocalSettingsState>()
                .inner
                .text_scale = extreme;
            app.update();
            for (base, px, _, _) in strip_flash_font_rows(&mut app) {
                assert_eq!(px, satchel_font_px(base, extreme) / 1.2);
            }
            for (base, px, _) in satchel_font_rows(&mut app) {
                assert_eq!(px, satchel_font_px(base, extreme) / 1.2);
            }
        }
    }

    /// CARD PICKUP-STRIP-SCALE-1 — no settings resource keeps the spawn sizes.
    #[test]
    fn strip_and_flash_fonts_stay_spawn_size_without_settings() {
        use bevy::MinimalPlugins;

        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_systems(Startup, spawn_inventory_surfaces)
            .add_systems(Update, scale_strip_and_flash_fonts);
        app.update();
        let rows = strip_flash_font_rows(&mut app);
        assert_eq!(
            rows.iter()
                .map(|(base, px, _, kind)| (*base, *px, *kind))
                .collect::<Vec<_>>(),
            vec![
                (WATCH_STRIP_FONT_BASE, WATCH_STRIP_FONT_BASE / 1.2, "strip"),
                (PICKUP_FLASH_FONT_BASE, PICKUP_FLASH_FONT_BASE / 1.2, "flash"),
            ]
        );
    }

    // compiler-forced: removed World::iter_entities (deprecated since 0.17.0; the 0.17→0.18 guide does not name it).
    fn strip_flash_font_rows(app: &mut App) -> Vec<(f32, f32, String, &'static str)> {
        let mut rows = Vec::new();
        let mut fonts = app.world_mut().query::<(
            &StripFlashFontBase,
            Option<&WatchStripText>,
            Option<&PickupFlashText>,
            &Text,
            &TextFont,
        )>();
        for (base, watch, pickup, text, font) in fonts.iter(app.world()) {
            let kind = if watch.is_some() {
                "strip"
            } else if pickup.is_some() {
                "flash"
            } else {
                panic!("StripFlashFontBase without strip or flash text");
            };
            let FontSize::Px(size) = font.font_size else {
                panic!("strip font size is {:?}", font.font_size);
            };
            rows.push((base.0, size, text.as_str().to_string(), kind));
        }
        rows.sort_by(|a, b| a.0.partial_cmp(&b.0).expect("strip flash font base"));
        rows
    }

    /// CARD UI-KIT-1 — watch, satchel and pickup spawn from the ui_kit tokens only.
    #[test]
    fn satchel_surfaces_spawn_from_ui_kit_tokens() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).add_systems(Startup, spawn_inventory_surfaces);
        app.update();
        let world = app.world_mut();
        let fills: Vec<Color> = world.query_filtered::<&BackgroundColor, Without<Text>>().iter(world).map(|c| c.0).filter(|c| *c != Color::NONE).collect();
        assert_eq!(fills.iter().filter(|c| **c == ui_kit::TITLE_PLATE_BG).count(), 3);
        assert!(fills.iter().all(|c| *c == ui_kit::TITLE_PLATE_BG || *c == ui_kit::TITLE_BTN_BG), "{fills:?}");
        assert!(world.query_filtered::<&BorderColor, Without<Text>>().iter(world).filter(|b| **b != BorderColor::DEFAULT).all(|b| *b == BorderColor::all(ui_kit::TITLE_BORDER) || *b == BorderColor::all(ui_kit::TITLE_BORDER_MUTED)));
        let scale = [ui_kit::TYPE_CUE, ui_kit::TYPE_LABEL, ui_kit::TYPE_READ, ui_kit::TYPE_SMALL, ui_kit::TYPE_HINT];
        let fonts: Vec<FontSize> = world.query::<&TextFont>().iter(world).map(|f| f.font_size).collect();
        assert!(fonts.len() >= 12);
        assert!(fonts.iter().all(|f| scale.iter().any(|px| *f == FontSize::Px(px / 1.2))), "{fonts:?}");
        assert_eq!(satchel_font_px(ui_kit::TYPE_READ, 1.35), ui_kit::scaled_px(13.5, 1.35));
    }

    #[test]
    fn satchel_temper_display_absent_keeps_hour_clean() {
        // No last_tempered → helper is simply not called; empty block stays empty.
        let empty = Option::<&TemperedItem>::None;
        let block = empty
            .map(|item| format!("\n\n{}", satchel_temper_display(item)))
            .unwrap_or_default();
        assert!(block.is_empty());
    }

    use crate::combat_core::{land_hit_paid, CombatState, HIT};
    use crate::combat_text::{hook_player_strike, CombatTextQueue};
    use crate::difficulty::DifficultyTier::Sworn;
    use crate::loot_drops::tests::{in_user_dir, OLD_FINDS};
    use crate::loot_drops::{load_finds, loot_hash, roll_named_find, FINDS_SAVE, LOOT_BASE_CHANCE, LOOT_BPS};
    use crate::skill_xp::SkillXp;
    use shared::hex_travel::PlaceId;

    fn two() -> FoundFinds { FoundFinds { names: vec![NAMED_FINDS[1].name, NAMED_FINDS[4].name], pending: None, equipped: None, dry: 0, lift: Default::default() } }

    fn dir_satchel(dir: &std::path::Path, old: Option<&[u8]>, finds: Option<FoundFinds>) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(HumanInventory { open: true, ..default() })
            .insert_resource(SoftRbePool { vitality: 2.5, harmony: 1.5, joy: 0.5, harvests: 3, ..default() })
            .insert_resource(LivedHourBind::default()).insert_resource(HouseLabel::default())
            .init_resource::<ButtonInput<KeyCode>>().init_resource::<HumanSoftPanels>().init_resource::<RbeAllocateChoice>()
            .add_systems(Startup, spawn_inventory_surfaces).add_systems(Update, (equip_when_open.before(update_satchel), update_satchel));
        if let Some(bytes) = old { std::fs::write(dir.join(FINDS_SAVE), bytes).unwrap(); app.init_resource::<FoundFinds>().add_systems(Startup, load_finds); }
        if let Some(f) = finds { app.insert_resource(f); } else { app.init_resource::<FoundFinds>(); }
        crate::test_env::single_thread(&mut app);
        app.update();
        app
    }

    /// HUNT-SKIN-1 HS1-I1 — the satchel lists the materials line once there is any hide or scrap, and nothing before.
    #[test]
    fn hs1_i1_the_satchel_shows_hide_and_scrap_once_carried() {
        with_satchel("hs1-i1", None, |app| {
            app.insert_resource(crate::hunt_skin::Materials::default()); app.update();
            assert!(!body(app).contains("Hide"), "no materials yet: no line");
            app.insert_resource(crate::hunt_skin::Materials { hide: 2, scrap: 1, ore: 0, bandages: 0, cells: 0 }); app.update();
            assert!(body(app).contains("Hide 2 · Scrap 1"), "{}", body(app));
        });
    }

      fn with_satchel(tag: &str, finds: Option<FoundFinds>, run: impl FnOnce(&mut App)) { in_user_dir(tag, |dir| run(&mut dir_satchel(dir, None, finds))); }
    /// H1: MinimalPlugins I satchel, open, in a temp user dir. `old` seeds the finds save and runs `load_finds`.
    fn open_satchel(tag: &str, old: Option<&[u8]>, finds: Option<FoundFinds>) -> App {
        in_user_dir(tag, |dir| dir_satchel(dir, old, finds))
    }
    fn body(app: &mut App) -> String {
        let w = app.world_mut();
        let face = w.query_filtered::<&Text, With<InventoryFaceText>>().single(w).unwrap().as_str().to_string();
        let gear = w.query_filtered::<&Text, With<InventoryGearBody>>().single(w).unwrap().as_str().to_string();
        let mat_vis = w.query_filtered::<&Node, With<InventoryMaterialsSection>>().single(w).unwrap().display != Display::None;
        let mats = if mat_vis { w.query_filtered::<&Text, With<InventoryMaterialsBody>>().single(w).unwrap().as_str().to_string() } else { String::new() };
        let shdr = w.query_filtered::<&Text, With<InventorySurplusHeader>>().single(w).unwrap().as_str().to_string();
        let surp = w.query_filtered::<&Text, With<InventorySurplusBody>>().single(w).unwrap().as_str().to_string();
        let detail = w.query_filtered::<&Text, With<InventoryDetailText>>().single(w).unwrap().as_str().to_string();
        [face, shdr, surp, gear, mats, detail].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join("\n\n")
    }
    fn tap4(app: &mut App) {
        let mut kb = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        kb.release(KeyCode::Digit4); kb.press(KeyCode::Digit4);
        drop(kb); app.update();
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().clear_just_pressed(KeyCode::Digit4);
    }
    fn rows(body: &str) -> Vec<&'static str> { NAMED_FINDS.iter().filter(|n| body.contains(n.sentence)).map(|n| n.name).collect() }
    fn landed(s: u32) -> Option<FoundFinds> { let mut f = FoundFinds::default(); f.drop_once(Sworn, s, 1).then_some(f) }
    fn all() -> FoundFinds { FoundFinds { names: NAMED_FINDS.iter().map(|n| n.name).collect(), pending: None, equipped: None, dry: 0, lift: Default::default() } }

    /// LTS1 (H1) — a forced-roll find lands exactly one `find_line` row on I; goods, harvests, tooltip and three slots stay.
    #[test]
    fn lts1_forced_roll_find_lands_one_row_on_i() {
        let f = (0..2048).find_map(landed).expect("a forced roll lands a find");
        let body = body(&mut open_satchel("lts1", None, Some(f.clone())));
        let named = NAMED_FINDS.iter().find(|n| n.name == f.names[0]).unwrap();
        assert_eq!((body.matches(find_line(named).as_str()).count(), rows(&body)), (1, f.names.clone()), "{body}");
        assert!(["[1] Vitality   2.5", "[2] Harmony    1.5", "[3] Joy        0.5", "Harvests 3"].iter().all(|w| body.contains(w)), "{body}");
        assert!(body.ends_with(satchel_slot_tooltip(SatchelSlot::Vitality)) && SatchelSlot::Joy as u8 == 2);
    }

    /// LTS2 (H1 + H3) — the exact old newline save loads on relaunch and shows on I, each row once, with no pending pulse.
    #[test]
    fn lts2_old_newline_finds_load_and_show_on_i() {
        let mut app = open_satchel("lts2-i", Some(OLD_FINDS), None);
        let names = vec![NAMED_FINDS[1].name, NAMED_FINDS[4].name];
        assert_eq!(app.world().resource::<FoundFinds>(), &FoundFinds { names: names.clone(), pending: None, equipped: None, dry: 0, lift: Default::default() });
        let body = body(&mut app);
        assert_eq!(rows(&body), names, "{body}");
        for n in [&NAMED_FINDS[1], &NAMED_FINDS[4]] { assert_eq!(body.matches(&find_line(n)).count(), 1, "{body}"); }
    }

    /// LTS6 — a roll that would pick an owned name lands an unowned one instead (LOOT-NOREPEAT-1); the owned name keeps one row.
    #[test]
    fn lts6_owned_find_rolled_again_stays_one_row() {
        let owned = FoundFinds { pending: None, ..(0..2048).find_map(landed).unwrap() };
        let pick = |h: u32| roll_named_find(Sworn, LOOT_BASE_CHANCE, None, (h % LOOT_BPS) as u16, loot_hash(h, 1, 1)).map(|f| f.name);
        let s = (0..8192).find(|s| pick(loot_hash(*s, 1, 1)) == Some(owned.names[0])).expect("a roll that picks the owned name");
        let mut again = owned.clone();
        assert!(again.drop_once(Sworn, s, 1) && again.names.len() == 2 && again.names[0] == owned.names[0] && again.names[1] != owned.names[0]);
        let line = find_line(NAMED_FINDS.iter().find(|n| n.name == owned.names[0]).unwrap());
        let mut app = open_satchel("lts6", None, Some(again));
        assert_eq!(body(&mut app).matches(&line).count(), 1);
        let mut app = open_satchel("lts6-dup", None, Some(FoundFinds { names: vec![owned.names[0]; 2], pending: None, equipped: None, dry: 0, lift: Default::default() }));
        assert_eq!(body(&mut app).matches(&line).count(), 1, "a repeated name still shows once");
    }

    /// LTS7 — every find owned, and I still shows no %, chance, weight, standing, temper, Lumen count or Ward.
    #[test]
    fn lts7_no_odds_on_i() {
        let mut app = open_satchel("lts7", None, Some(all()));
        let body = body(&mut app);
        for banned in ["%", "chance", "odds", "weight", "+", "Lumen ", "Ward", "0.25", "Kept", "Proven", "Storied"] {
            assert!(!body.contains(banned), "{banned} in {body}");
        }
        let src = include_str!("human_inventory.rs").split("#[cfg(test)]").next().unwrap();
        assert!(["LOOT_BASE_CHANCE", "roll_named_find", "find_weight", "standing_weight", ".standing()"].iter().all(|w| !src.contains(w)));
    }

    /// LTS8 — showing finds leaves SoftRbePool goods and the goods lines as they were (R5: a find is not stock).
    #[test]
    fn lts8_finds_leave_pool_amounts() {
        let mut bare = open_satchel("lts8-bare", None, None);
        let mut with = open_satchel("lts8", None, Some(all()));
        let pool = with.world().resource::<SoftRbePool>();
        assert_eq!((pool.vitality, pool.harmony, pool.joy, pool.harvests), (2.5, 1.5, 0.5, 3));
        let goods = |b: String| b.lines().filter(|l| l.contains("] ") || l.starts_with("Harvests")).map(str::to_string).collect::<Vec<_>>();
        assert_eq!(goods(body(&mut bare)), goods(body(&mut with)));
    }

    /// A yard whose Fabricator JSON carries `crate_stock: n`.
    fn crate_yard(n: u32) -> crate::fabricator::FabricatorYard {
        let raw = format!(r#"{{"planted":true,"reserve":0.0,"pack":{{"repair":true,"logi":true}},"last_line":"","crate_stock":{n}}}"#);
        crate::fabricator::FabricatorYard { fab: serde_json::from_str(&raw).unwrap(), bench_glow: 0.0 }
    }

    /// WU6 (H1) — stocked LaneCrate is one `LaneCrate n` line after the LTS find rows and before temper.
    /// Stock 0 adds nothing; removing the line gives back the exact old body; slots stay three.
    #[test]
    fn wu6_lane_crate_stock_is_one_line_after_finds() {
        let mut app = open_satchel("wu6", None, Some(all()));
        let before = body(&mut app);
        assert_eq!((rows(&before), before.matches("LaneCrate").count()), (all().names, 0), "{before}");
        app.insert_resource(crate_yard(0));
        app.update();
        assert_eq!(body(&mut app), before, "stock 0 adds no line");
        app.insert_resource(crate_yard(2));
        app.update();
        let after = body(&mut app);
        assert_eq!((after.matches("LaneCrate").count(), after.matches("\n\nLaneCrate 2\n").count()), (1, 1), "{after}");
        assert_eq!(rows(&after), all().names, "{after}");
        let at = after.find("LaneCrate 2").unwrap();
        assert!(NAMED_FINDS.iter().all(|n| after.find(n.sentence).unwrap() < at) && after.find("Harvests 3").unwrap() < at);
        assert_eq!(after.replacen("\n\nLaneCrate 2", "", 1), before);
        assert!(shared::fabricator::manufacture_copy_is_honest("LaneCrate 2") && SatchelSlot::Joy as u8 == 2);
        assert!(after.ends_with(satchel_slot_tooltip(SatchelSlot::Vitality)));

        let item = TemperedItem { tier: ToolTier::TendHook, ..TemperedItem::hands(1, "hands") };
        app.world_mut().resource_mut::<crate::fabricator::FabricatorYard>().fab.last_tempered = Some(item.clone());
        app.update();
        let tempered = body(&mut app);
        assert!(tempered.contains("LaneCrate 2") && tempered.contains(&satchel_temper_display(&item)), "{tempered}");
    }

    #[test]
    fn g1_digit4_equips_first_owned_and_saves() {
        in_user_dir("g1", |dir| {
            let mut app = dir_satchel(dir, None, Some(two()));
            tap4(&mut app);
            assert_eq!((app.world().resource::<FoundFinds>().equipped, std::fs::read_to_string(dir.join(FINDS_SAVE)).unwrap().contains("equipped")), (Some(NAMED_FINDS[1].name), true));
        });
    }
    #[test]
    fn g2_equipped_find_bonus_on_land_hit() {
        let finds = FoundFinds { equipped: Some(NAMED_FINDS[1].name), ..two() };
        let (mut c, mut s, b) = (CombatState::default(), SkillXp::default(), 0u32);
        let (hit, _) = land_hit_paid(&mut c, &mut s, true, Sworn, None, Some(&finds));
        let mut q = CombatTextQueue::default();
        hook_player_strike(&mut q, PlaceId::Sanctuary, b, c.predator_taken, hit, Vec3::ZERO);
        assert!((hit, c.predator_taken - b >= HIT + 1, c.predator_taken - b) == (true, true, q.events[0].amount));
    }
    #[test]
    fn g3_one_press_one_equipped_row() {
        with_satchel("g3", Some(two()), |app| {
            let before = app.world().resource::<FoundFinds>().names.clone();
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::Digit4);
            app.update();
            let eq = app.world().resource::<FoundFinds>().equipped;
            assert_eq!((body(app).matches(" · Equipped").count(), &app.world().resource::<FoundFinds>().names), (1, &before));
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().clear_just_pressed(KeyCode::Digit4);
            app.update();
            assert_eq!(app.world().resource::<FoundFinds>().equipped, eq);
        });
    }
    #[test]
    fn g4_cycle_two_finds_then_empty() {
        with_satchel("g4", Some(two()), |app| {
            tap4(app); tap4(app); tap4(app);
            let f = app.world().resource::<FoundFinds>();
            let (mut c, mut s) = (CombatState::default(), SkillXp::default());
            assert_eq!((f.equipped, f.encode().contains("equipped"), land_hit_paid(&mut c, &mut s, true, Sworn, None, Some(f)).0, c.predator_taken), (None, false, true, HIT));
        });
    }
    #[test]
    fn g5_load_finds_restores_equipped_fail_closed() {
        in_user_dir("g5", |dir| {
            tap4(&mut dir_satchel(dir, None, Some(two())));
            let mut r = App::new(); r.add_plugins(MinimalPlugins).init_resource::<FoundFinds>().add_systems(Startup, load_finds); crate::test_env::single_thread(&mut r); r.update();
            assert_eq!(r.world().resource::<FoundFinds>().equipped, Some(NAMED_FINDS[1].name));
        });
        for json in [r#"{"schema":"powrush_finds_v1","names":["Steady Climate Pick"],"equipped":"Quiet Harmony Loom"}"#, r#"{"schema":"powrush_finds_v1","names":["Steady Climate Pick"],"equipped":"no such"}"#] {
            assert!(FoundFinds::decode(Some(json)).equipped.is_none());
        }
    }
    #[test]
    fn g6_equip_gated_and_empty_owned_no_save() {
        with_satchel("g6", Some(two()), |app| {
            tap4(app);
            let on = app.world().resource::<FoundFinds>().equipped;
            app.world_mut().resource_mut::<HumanInventory>().open = false; tap4(app);
            app.world_mut().resource_mut::<HumanInventory>().open = true;
            app.world_mut().resource_mut::<HumanSoftPanels>().realm_open = true; tap4(app);
            app.world_mut().resource_mut::<HumanSoftPanels>().realm_open = false;
            app.world_mut().resource_mut::<RbeAllocateChoice>().panel_open = true; tap4(app);
            app.world_mut().resource_mut::<RbeAllocateChoice>().panel_open = false;
            app.world_mut().resource_mut::<HouseLabel>().settings_open = true; tap4(app);
            assert_eq!(app.world().resource::<FoundFinds>().equipped, on);
        });
        in_user_dir("g6e", |dir| { tap4(&mut dir_satchel(dir, None, Some(FoundFinds::default()))); assert!(!dir.join(FINDS_SAVE).exists()); });
    }
    #[test]
    fn g7_no_double_bracket_on_i() {
        with_satchel("g7", Some(all()), |app| { tap4(app); assert!(!body(app).contains("[[")); });
    }
    #[test]
    fn g8_fresh_profile_gear_line_and_hint() {
        let mut app = open_satchel("g8", None, None);
        assert!(body(&mut app).contains("Gear: none equipped") && { let w = app.world_mut(); w.query::<&Text>().iter(w).any(|t| t.contains("4 equip")) });
    }
    #[test] fn hud_plate_hp1_1_satchel_carries_sliced_frame() {
        for assets in [false, true] {
            let mut app = App::new();
            app.add_plugins(MinimalPlugins);
            if assets { app.add_plugins(bevy::asset::AssetPlugin::default()).init_asset::<Image>(); }
            app.add_systems(Startup, spawn_inventory_surfaces).update();
            if assets { assert!(app.world().resource::<Assets<Image>>().get(crate::ui_frame::FRAME_IMAGE.id()).is_none(), "HP1-1"); }
            let w = app.world_mut();
            let root = w.query_filtered::<Entity, With<SatchelRoot>>().single(w).unwrap();
            assert_eq!(w.get::<ImageNode>(root).cloned().map(|i| (i.image.id(), i.visual_box, i.image_mode)), Some((crate::ui_frame::FRAME_IMAGE.id(), VisualBox::PaddingBox, NodeImageMode::Sliced(crate::ui_frame::frame_slicer()))), "HP1-1");
        }
    }
    #[test] fn hud_plate_hp1_3_watch_and_pickup_carry_no_image() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).add_systems(Startup, spawn_inventory_surfaces).update();
        let w = app.world_mut();
        assert!(w.query_filtered::<&ImageNode, With<PickupFlashRoot>>().iter(w).next().is_none(), "HP1-3");
    }
    #[test] fn hud_plate_hp1_2_open_padding_box_covers_frame() {
        for scale in [0.85_f32, shared::local_settings::TEXT_SCALE_MAX] {
            let bind = { let _env = crate::test_env::lock(); LivedHourBind::default() };
            let mut app = App::new();
            app.insert_resource(LocalSettingsState { inner: shared::local_settings::LocalSettings { text_scale: scale, ..shared::local_settings::LocalSettings::peace_defaults() }, dirty: false }).insert_resource(HumanInventory { open: true, ..default() }).insert_resource(SoftRbePool::default()).insert_resource(bind).insert_resource(HouseLabel::default()).add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default(), bevy::input::InputPlugin, bevy::text::TextPlugin, bevy::ui::UiPlugin, crate::ui_font::UiFontPlugin)).init_asset::<Image>().init_asset::<TextureAtlasLayout>().add_message::<bevy::picking::pointer::PointerInput>().add_message::<bevy::picking::backend::PointerHits>().init_resource::<bevy::picking::hover::HoverMap>().init_resource::<bevy::picking::events::PointerState>().add_systems(Startup, spawn_inventory_surfaces).add_systems(Update, (scale_satchel_fonts, update_satchel));
            app.world_mut().spawn((Camera2d, bevy::ui::IsDefaultUiCamera, Camera { computed: bevy::camera::ComputedCameraValues { target_info: Some(bevy::camera::RenderTargetInfo { physical_size: UVec2::new(1280, 720), scale_factor: 1. }), ..default() }, ..default() }));
            (app.update(), app.update());
            let (logical, open) = { let w = app.world_mut(); let (node, vis) = w.query_filtered::<(&ComputedNode, &Visibility), With<SatchelRoot>>().single(w).unwrap(); (node.padding_box().size() * node.inverse_scale_factor, *vis) };
            assert!(open == Visibility::Visible && logical.x >= 24. && logical.y >= 24., "HP1-2 {scale} {logical}");
        }
    }
    fn hp2_ui(w: u32, h: u32, s: f32) -> App {
        let mut app = App::new(); app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default(), bevy::input::InputPlugin, bevy::text::TextPlugin, bevy::ui::UiPlugin, crate::ui_font::UiFontPlugin)).init_asset::<Image>().init_asset::<TextureAtlasLayout>().add_message::<bevy::picking::pointer::PointerInput>().add_message::<bevy::picking::backend::PointerHits>().init_resource::<bevy::picking::hover::HoverMap>().init_resource::<bevy::picking::events::PointerState>().add_systems(Startup, spawn_inventory_surfaces);
        app.world_mut().spawn((Camera2d, bevy::ui::IsDefaultUiCamera, Camera { computed: bevy::camera::ComputedCameraValues { target_info: Some(bevy::camera::RenderTargetInfo { physical_size: UVec2::new(w, h), scale_factor: s }), ..default() }, ..default() })); app
    }
    fn hp2_root(app: &mut App) -> Entity { let w = app.world_mut(); w.query_filtered::<Entity, With<WatchStripRoot>>().single(w).unwrap() }
    #[test] fn hud_plate_hp2_a_watch_carries_sliced_frame() {
        let mut app = App::new(); app.add_plugins(MinimalPlugins).add_systems(Startup, spawn_inventory_surfaces).update(); let root = hp2_root(&mut app);
        assert_eq!(app.world().get::<ImageNode>(root).cloned().map(|i| (i.image.id(), i.visual_box, i.image_mode)), Some((crate::ui_frame::FRAME_IMAGE.id(), VisualBox::PaddingBox, NodeImageMode::Sliced(crate::ui_frame::frame_slicer()))), "HP2-a watch frame missing");
    }
    #[test] fn hud_plate_hp2_b_watch_text_has_no_image() {
        let mut app = App::new(); app.add_plugins(MinimalPlugins).add_systems(Startup, spawn_inventory_surfaces).update(); let w = app.world_mut();
        assert_eq!(w.query_filtered::<Option<&ImageNode>, With<WatchStripText>>().iter(w).map(|i| i.is_some()).collect::<Vec<_>>(), vec![false], "HP2-b watch");
    }
    #[test] fn hud_plate_hp2_c_watch_layout_matches_without_image() {
        for (w, h, s) in [(1280u32, 720u32, 1f32), (2560, 1440, 2.)] {
            let mut app = hp2_ui(w, h, s); (app.update(), app.update()); let root = hp2_root(&mut app);
            let at = |app: &App| (app.world().get::<ComputedNode>(root).unwrap().size(), app.world().get::<bevy::ui::UiGlobalTransform>(root).unwrap().translation); let framed = at(&app);
            app.world_mut().entity_mut(root).remove::<ImageNode>(); app.update(); assert_eq!(at(&app), framed, "HP2-c watch {w}x{h}");
        }
    }
    #[test] fn hud_plate_hp2_d_watch_corner_is_one_at_text_scale_085() {
        let mut app = hp2_ui(1280, 720, 1.); app.insert_resource(crate::local_settings::LocalSettingsState { inner: shared::local_settings::LocalSettings { text_scale: 0.85, ..shared::local_settings::LocalSettings::peace_defaults() }, dirty: false }).add_systems(Update, (scale_strip_and_flash_fonts, |mut q: Query<&mut Text, With<WatchStripText>>| for mut t in &mut q { t.0 = "Harvests 1 · Vitality 1.2".into(); })); (app.update(), app.update()); let root = hp2_root(&mut app); let n = app.world().get::<ComputedNode>(root).unwrap(); let pad = n.padding_box().size() * n.inverse_scale_factor;
        assert!(pad.x >= 24. && pad.y >= 24. && (pad / crate::ui_frame::FRAME_PX as f32).min_element().min(crate::ui_frame::frame_slicer().max_corner_scale) == 1., "HP2-d watch {pad}");
    }

    /// HUMAN-INVENTORY-VIS-NEQ-1 HI1–HI10. Last tape of (Visibility, changed) on the satchel, watch and pickup roots.
    type HiVis = Vec<(Visibility, bool)>;
    #[derive(Resource, Default)] struct HiTape(HiVis, HiVis, HiVis);
    fn hi_row(v: Ref<Visibility>) -> (Visibility, bool) { (*v, v.is_changed()) }
    fn hi_tape(s: Query<Ref<Visibility>, With<SatchelRoot>>, w: Query<Ref<Visibility>, With<WatchStripRoot>>, p: Query<Ref<Visibility>, With<PickupFlashRoot>>, mut t: ResMut<HiTape>) {
        t.0.extend(s.iter().map(hi_row)); t.1.extend(w.iter().map(hi_row)); t.2.extend(p.iter().map(hi_row));
    }
    fn hi_arm(mut app: App) -> App { app.init_resource::<HiTape>().add_systems(Last, hi_tape); app.update(); app.world_mut().insert_resource(HiTape::default()); app }
    fn hi_run(app: &mut App, n: usize) -> HiTape { for _ in 0..n { app.update(); } std::mem::take(&mut *app.world_mut().resource_mut::<HiTape>()) }
    fn hi_hide<R: Component>(app: &mut App) { let e = app.world_mut().query_filtered::<Entity, With<R>>().single(app.world()).unwrap(); *app.world_mut().get_mut::<Visibility>(e).unwrap() = Visibility::Hidden; }
    /// (B) MinimalPlugins + spawn_inventory_surfaces with update_watch_strip and update_pickup_flash, 100 ms manual steps; `hud` adds (C) HudLayoutPlugin, Classic, InYard, PlacesPlate.
    fn hi_b(hud: bool) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).init_resource::<SoftRbePool>().init_resource::<FirstHarvestEpiphany>().init_resource::<HumanInventory>().insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_millis(100))).add_systems(Startup, spawn_inventory_surfaces).add_systems(Update, (update_watch_strip, update_pickup_flash));
        if hud { app.add_plugins(crate::hud_presets::HudLayoutPlugin).insert_resource(crate::hud_presets::ActiveHudPreset { id: Some(crate::hud_presets::HudPresetId::Classic) }).insert_resource(crate::title_screen::LaunchDoor::InYard).init_resource::<crate::hex_travel::PlacesPlate>(); }
        app.update(); hi_arm(app)
    }
    /// A live pickup flash: the 1.8 s window notice_pickup opens, from now.
    fn hi_pickup(app: &mut App) { let until = app.world().resource::<Time>().elapsed_secs_f64() + 1.8; let mut inv = app.world_mut().resource_mut::<HumanInventory>(); (inv.pickup_line, inv.pickup_until) = ("x".into(), until); }
    const IV: Visibility = Visibility::Visible;
    const IH: Visibility = Visibility::Hidden;
    #[test] fn human_inventory_vis_neq_1_hi1_satchel_steady_open_unmarked() { let mut app = hi_arm(open_satchel("hi1", None, None)); assert_eq!(hi_run(&mut app, 3).0, vec![(IV, false); 3], "HI1 satchel steady open"); }
    #[test] fn human_inventory_vis_neq_1_hi2_satchel_close_reopen_marks_once_each() {
        let mut app = hi_arm(open_satchel("hi2", None, None)); app.world_mut().resource_mut::<HumanInventory>().open = false;
        assert_eq!(hi_run(&mut app, 2).0, vec![(IH, true), (IH, false)], "HI2 satchel close: Hidden once, then quiet");
        app.world_mut().resource_mut::<HumanInventory>().open = true;
        assert_eq!(hi_run(&mut app, 2).0, vec![(IV, true), (IV, false)], "HI2 satchel reopen: Visible once, then quiet");
    }
    #[test] fn human_inventory_vis_neq_1_hi3_satchel_direct_hidden_restored_once() { let mut app = hi_arm(open_satchel("hi3", None, None)); hi_hide::<SatchelRoot>(&mut app); assert_eq!(hi_run(&mut app, 2).0, vec![(IV, true), (IV, false)], "HI3 satchel direct Hidden write: restored once, then quiet"); }
    #[test] fn human_inventory_vis_neq_1_hi4_watch_steady_hidden_unmarked() { let mut app = hi_b(false); assert_eq!(hi_run(&mut app, 3).1, vec![(IH, false); 3], "HI4 watch steady hidden"); }
    #[test] fn human_inventory_vis_neq_1_hi5_watch_first_harvest_marks_once() { let mut app = hi_b(false); app.world_mut().resource_mut::<SoftRbePool>().harvests = 1; assert_eq!(hi_run(&mut app, 2).1, vec![(IV, true), (IV, false)], "HI5 watch first harvest: Visible once, then quiet"); }
    #[test] fn human_inventory_vis_neq_1_hi6_watch_direct_hidden_restored_once() {
        let mut app = hi_b(false); app.world_mut().resource_mut::<SoftRbePool>().harvests = 1; hi_run(&mut app, 2); hi_hide::<WatchStripRoot>(&mut app);
        assert_eq!(hi_run(&mut app, 2).1, vec![(IV, true), (IV, false)], "HI6 watch direct Hidden write: restored once, then quiet");
    }
    #[test] fn human_inventory_vis_neq_1_hi7_pickup_steady_hidden_and_sentinel_unmarked() {
        let mut app = hi_b(false); assert_eq!(hi_run(&mut app, 3).2, vec![(IH, false); 3], "HI7 pickup steady hidden");
        { let mut inv = app.world_mut().resource_mut::<HumanInventory>(); (inv.pickup_line, inv.pickup_until) = ("x".into(), 9999.0); }
        assert_eq!(hi_run(&mut app, 2).2, vec![(IH, false); 2], "HI7 9999 sentinel stays hidden and quiet");
    }
    #[test] fn human_inventory_vis_neq_1_hi8_pickup_flash_on_then_off_once_each() {
        let mut app = hi_b(false); hi_pickup(&mut app);
        assert_eq!(hi_run(&mut app, 2).2, vec![(IV, true), (IV, false)], "HI8 pickup flash on: Visible once, then quiet");
        let t = hi_run(&mut app, 20).2; let k = t.iter().position(|r| r.0 == IH).expect("HI8 flash ends");
        assert_eq!(t, [vec![(IV, false); k], vec![(IH, true)], vec![(IH, false); 19 - k]].concat(), "HI8 pickup flash off: Hidden once, then quiet");
    }
    #[test] fn human_inventory_vis_neq_1_hi9_pickup_direct_hidden_restored_once() { let mut app = hi_b(false); hi_pickup(&mut app); hi_run(&mut app, 2); hi_hide::<PickupFlashRoot>(&mut app); assert_eq!(hi_run(&mut app, 2).2, vec![(IV, true), (IV, false)], "HI9 pickup direct Hidden write: restored once, then quiet"); }
    #[test] fn human_inventory_vis_neq_1_hi10_real_hud_layout_classic_in_yard() {
        let mut app = hi_b(true); app.world_mut().resource_mut::<SoftRbePool>().harvests = 1; hi_run(&mut app, 2);
        assert_eq!(hi_run(&mut app, 2).1, vec![(IV, false); 2], "HI10 watch steady under Classic InYard");
        hi_pickup(&mut app);
        let t = hi_run(&mut app, 2); assert_eq!((t.1, t.2), (vec![(IV, false); 2], vec![(IH, true); 2]), "HI10 live pickup clean-hidden, changed every frame on main and branch alike");
        app.world_mut().resource_mut::<crate::hex_travel::PlacesPlate>().open = true;
        let t = hi_run(&mut app, 2); assert!(t.1 == vec![(IH, true); 2] && t.2.iter().all(|r| r.0 == IH), "HI10 Places open hides watch and pickup");
        app.world_mut().resource_mut::<crate::hex_travel::PlacesPlate>().open = false;
        assert_eq!(hi_run(&mut app, 2).1, vec![(IV, true), (IV, false)], "HI10 Places close: watch restored once, then quiet");
        hi_run(&mut app, 15); assert_eq!(hi_run(&mut app, 2).2, vec![(IH, false); 2], "HI10 pickup after expiry: Hidden and quiet");
        app.world_mut().resource_mut::<crate::hud_presets::ActiveHudPreset>().id = Some(crate::hud_presets::HudPresetId::Management);
        app.world_mut().spawn((Node::default(), Visibility::Visible, HudSlab(crate::hud_anchor_registry::ID_PULSE))); hi_pickup(&mut app);
        let t = hi_run(&mut app, 2); let yielded = app.world().resource::<crate::hud_presets::HudYielded>().0.contains(&PICKUP.id);
        assert_eq!((t.2.last().unwrap().0, yielded), (IH, true), "HI10 Management with a Pulse sentinel: Pickup yields by R2 into HudYielded");
    }
    fn satchel_app() -> App {
        let bind = { let _env = crate::test_env::lock(); LivedHourBind::default() };
        let mut app = App::new();
        app.add_plugins((bevy::MinimalPlugins, bevy::input::InputPlugin, HumanInventoryPlugin)).init_resource::<FirstHarvestEpiphany>().init_resource::<HumanSoftPanels>().init_resource::<RbeAllocateChoice>().init_resource::<SoftRbePool>().insert_resource(bind).init_resource::<HouseLabel>().init_resource::<FoundFinds>();
        crate::test_env::single_thread(&mut app);
        app
    }
    fn satchel_open(app: &App) -> bool { app.world().resource::<HumanInventory>().open }
    fn hold(app: &mut App, button: GamepadButton, frames: usize) {
        use bevy::input::gamepad::{GamepadConnection, GamepadConnectionEvent, RawGamepadButtonChangedEvent, RawGamepadEvent};
        let found = app.world_mut().query_filtered::<Entity, With<Gamepad>>().iter(app.world()).next();
        let id = found.unwrap_or_else(|| {
            let id = app.world_mut().spawn_empty().id();
            app.world_mut().write_message(GamepadConnectionEvent::new(id, GamepadConnection::Connected { name: "pad".into(), vendor_id: None, product_id: None }));
            app.update();
            id
        });
        for _ in 0..frames {
            app.world_mut().write_message(RawGamepadEvent::Button(RawGamepadButtonChangedEvent::new(id, button, 1.0)));
            app.update();
        }
    }
    fn release(app: &mut App, button: GamepadButton) {
        use bevy::input::gamepad::{RawGamepadButtonChangedEvent, RawGamepadEvent}; let id = app.world_mut().query_filtered::<Entity, With<Gamepad>>().iter(app.world()).next().unwrap(); app.world_mut().write_message(RawGamepadEvent::Button(RawGamepadButtonChangedEvent::new(id, button, 0.0))); app.update();
    }
    #[test] fn pad_satchel_s1_tap_opens_then_closes() {
        let mut app = satchel_app(); hold(&mut app, GamepadButton::DPadDown, 1); assert!(app.world().resource::<HumanInventory>().open && app.world().resource::<HumanInventory>().first_open_lived, "S1 tap opens");
        release(&mut app, GamepadButton::DPadDown); hold(&mut app, GamepadButton::DPadDown, 1); assert!(!satchel_open(&app), "S1 tap closes");
    }
    #[test] fn pad_satchel_s2_hold_opens_once() {
        let mut app = satchel_app(); hold(&mut app, GamepadButton::DPadDown, 4);
        assert!(app.world().resource::<HumanInventory>().open && app.world().resource::<HumanInventory>().first_open_lived, "S2 held 4 frames opens once, no flicker");
    }
    fn key_i(app: &mut App) {
        use bevy::input::{keyboard::{Key, KeyboardInput}, ButtonState};
        for state in [ButtonState::Released, ButtonState::Pressed] { app.world_mut().write_message(KeyboardInput { key_code: KeyCode::KeyI, logical_key: Key::Character("i".into()), state, repeat: false, text: None, window: Entity::PLACEHOLDER }); app.update(); }
    }
    fn arm_gate(app: &mut App, kind: u8, on: bool) {
        use crate::title_screen::LaunchDoor;
        match kind {
            0 => app.world_mut().resource_mut::<HouseLabel>().settings_open = on,
            1 => if app.world().get_resource::<crate::licences_screen::LicencesScreen>().is_none() { let mut s = crate::licences_screen::LicencesScreen::default(); s.open = on; app.insert_resource(s); } else { app.world_mut().resource_mut::<crate::licences_screen::LicencesScreen>().open = on; },
            2 => if app.world().get_resource::<crate::hex_travel::PlacesPlate>().is_none() { let mut p = crate::hex_travel::PlacesPlate::default(); p.open = on; app.insert_resource(p); } else { app.world_mut().resource_mut::<crate::hex_travel::PlacesPlate>().open = on; },
            3 => if app.world().get_resource::<crate::hud_edit_mode::HudEditMode>().is_none() { let mut e = crate::hud_edit_mode::HudEditMode::default(); e.active = on; app.insert_resource(e); } else { app.world_mut().resource_mut::<crate::hud_edit_mode::HudEditMode>().active = on; },
            _ => { app.insert_resource(if on { [LaunchDoor::Title, LaunchDoor::NameHouse, LaunchDoor::HouseDress][(kind - 4) as usize] } else { LaunchDoor::InYard }); }
        }
    }
    #[test] fn pad_satchel_s3_i_and_dpad_down_flip_once() {
        use bevy::input::gamepad::{RawGamepadButtonChangedEvent, RawGamepadEvent}; use bevy::input::{keyboard::{Key, KeyboardInput}, ButtonState};
        let mut app = satchel_app(); hold(&mut app, GamepadButton::DPadDown, 0);
        let id = app.world_mut().query_filtered::<Entity, With<Gamepad>>().iter(app.world()).next().unwrap();
        app.world_mut().write_message(KeyboardInput { key_code: KeyCode::KeyI, logical_key: Key::Character("i".into()), state: ButtonState::Pressed, repeat: false, text: None, window: Entity::PLACEHOLDER });
        app.world_mut().write_message(RawGamepadEvent::Button(RawGamepadButtonChangedEvent::new(id, GamepadButton::DPadDown, 1.0))); app.update();
        assert!(satchel_open(&app), "S3 I and D-pad Down in one frame flip once");
    }
    #[test] fn pad_satchel_s4_gates_block_then_clear_missing_fails_closed() {
        for kind in 0..7 {
            let mut closed = satchel_app(); arm_gate(&mut closed, kind, true); hold(&mut closed, GamepadButton::DPadDown, 1); assert!(!satchel_open(&closed), "S4 gate {kind} from closed stays closed");
            release(&mut closed, GamepadButton::DPadDown); arm_gate(&mut closed, kind, false); hold(&mut closed, GamepadButton::DPadDown, 1); assert!(satchel_open(&closed), "S4 gate {kind} clear toggles open");
            let mut opened = satchel_app(); opened.world_mut().resource_mut::<HumanInventory>().open = true; arm_gate(&mut opened, kind, true); hold(&mut opened, GamepadButton::DPadDown, 1); assert!(satchel_open(&opened), "S4 gate {kind} from open stays open");
            release(&mut opened, GamepadButton::DPadDown); arm_gate(&mut opened, kind, false); hold(&mut opened, GamepadButton::DPadDown, 1); assert!(!satchel_open(&opened), "S4 gate {kind} clear toggles closed");
        }
        let mut app = satchel_app(); let id = app.world_mut().spawn_empty().id(); app.world_mut().write_message(bevy::input::gamepad::RawGamepadEvent::Button(bevy::input::gamepad::RawGamepadButtonChangedEvent::new(id, GamepadButton::DPadDown, 1.0))); app.update(); assert!(!satchel_open(&app), "S4 missing gamepad resource fails closed");
    }
    #[test] fn pad_satchel_s5_other_buttons_idle_no_pad_no_panic() {
        let mut app = satchel_app(); for button in [GamepadButton::DPadUp, GamepadButton::DPadLeft, GamepadButton::DPadRight, GamepadButton::Select, GamepadButton::South, GamepadButton::East, GamepadButton::West, GamepadButton::North] { hold(&mut app, button, 1); release(&mut app, button); }
        assert!(!satchel_open(&app), "S5 other buttons do not toggle");
        let mut bare = satchel_app(); key_i(&mut bare); assert!(satchel_open(&bare), "S5 no pad, I toggles, no panic");
    }
    #[test] fn pad_satchel_s6_keyboard_parity_under_settings() {
        let mut app = satchel_app(); app.world_mut().resource_mut::<HouseLabel>().settings_open = true; key_i(&mut app); assert!(satchel_open(&app), "S6 I opens under settings_open"); key_i(&mut app); assert!(!satchel_open(&app), "S6 I closes under settings_open");
    }
    fn g_legend(app: &mut App) -> String {
        app.world_mut().query_filtered::<&Text, With<SatchelLegend>>().single(app.world()).unwrap().as_str().to_string()
    }
    fn g_off(app: &mut App) {
        use bevy::input::gamepad::{GamepadConnection, GamepadConnectionEvent};
        let id = app.world_mut().query_filtered::<Entity, With<Gamepad>>().single(app.world()).unwrap();
        app.world_mut().write_message(GamepadConnectionEvent::new(id, GamepadConnection::Disconnected));
        app.update();
    }
    /// PAD-PROMPTS-2b G1. No pad: the satchel legend and all three tooltips stay the keyboard literals.
    #[test]
    fn pad_prompts_2b_g1_satchel_keyboard() {
        let mut app = satchel_app();
        app.world_mut().resource_mut::<HumanInventory>().open = true;
        app.update();
        assert_eq!(g_legend(&mut app), SATCHEL_LEGEND);
        assert!(body(&mut app)
            .ends_with("Vitality · grows with each tend (E) · R share with the yard"));
        app.world_mut().resource_mut::<HumanInventory>().selected = SatchelSlot::Harmony;
        app.update();
        assert!(body(&mut app)
            .ends_with("Harmony · grows as you care for the yard · R share with the yard"));
        app.world_mut().resource_mut::<HumanInventory>().selected = SatchelSlot::Joy;
        app.update();
        assert!(body(&mut app).ends_with("Joy · grows as the yard thrives · R share with the yard"));
    }
    /// PAD-PROMPTS-2b G4. Real D-pad Down swaps I and R. "1–3 choose" and "4 equip" stay.
    #[test]
    fn pad_prompts_2b_g4_satchel_legend_dpad() {
        let mut app = satchel_app();
        hold(&mut app, GamepadButton::DPadDown, 1);
        let line = g_legend(&mut app);
        assert_eq!(line, "D-pad Down close · 1–3 choose · D-pad Up share with the yard · 4 equip · 5 combine · 6 salvage · B bandage");
        assert!(line.contains("1–3 choose") && line.contains("4 equip") && line.contains("B bandage"), "{line}");
    }
    /// PAD-PROMPTS-2b G5. Tooltip (E) becomes (A) and R becomes D-pad Up. south_use off keeps (E).
    #[test]
    fn pad_prompts_2b_g5_tooltip_under_pad() {
        let mut app = satchel_app();
        hold(&mut app, GamepadButton::DPadDown, 1);
        app.update();
        assert!(
            body(&mut app).ends_with(
                "Vitality · grows with each tend (A) · D-pad Up share with the yard"
            ),
            "{}",
            body(&mut app)
        );
        app.world_mut().resource_mut::<HumanInventory>().selected = SatchelSlot::Harmony;
        app.update();
        assert!(body(&mut app)
            .ends_with("Harmony · grows as you care for the yard · D-pad Up share with the yard"));
        app.world_mut().resource_mut::<HumanInventory>().selected = SatchelSlot::Joy;
        app.update();
        assert!(body(&mut app)
            .ends_with("Joy · grows as the yard thrives · D-pad Up share with the yard"));
        let mut off = satchel_app();
        off.insert_resource(LocalSettingsState { inner: shared::local_settings::LocalSettings { gamepad_south_use: false, ..Default::default() }, dirty: false });
        hold(&mut off, GamepadButton::DPadDown, 1);
        off.update();
        assert!(
            body(&mut off).ends_with(
                "Vitality · grows with each tend (E) · D-pad Up share with the yard"
            ),
            "{}",
            body(&mut off)
        );
        off.world_mut().resource_mut::<HumanInventory>().selected = SatchelSlot::Harmony;
        off.update();
        assert!(body(&mut off)
            .ends_with("Harmony · grows as you care for the yard · D-pad Up share with the yard"));
    }
    /// PAD-PROMPTS-2b G6. No swapped key token, Upeserve, or Upight. The kept phrases stay. Unplug restores keyboard text.
    #[test]
    fn pad_prompts_2b_g6_satchel_tokens() {
        let mut app = satchel_app();
        hold(&mut app, GamepadButton::DPadDown, 1);
        app.update();
        let line = g_legend(&mut app);
        let tip = body(&mut app);
        assert_eq!(line, "D-pad Down close · 1–3 choose · D-pad Up share with the yard · 4 equip · 5 combine · 6 salvage · B bandage");
        assert!(line.contains("1–3 choose") && line.contains("4 equip") && line.contains("B bandage"), "{line}");
        assert!(!line.contains("I close") && !line.contains("R allocate") && !line.contains("Upeserve") && !line.contains("Upight"), "{line}");
        assert!(
            tip.ends_with(
                "Vitality · grows with each tend (A) · D-pad Up share with the yard"
            ) && !tip.contains("(E)")
                && !tip.contains("R allocate")
                && !tip.contains("Upeserve")
                && !tip.contains("Upight"),
            "{tip}"
        );
        g_off(&mut app);
        assert_eq!(g_legend(&mut app), SATCHEL_LEGEND);
        assert!(body(&mut app)
            .ends_with("Vitality · grows with each tend (E) · R share with the yard"));
    }

    /// INV-UNIFIED-1 U1 — one unified panel titled "Inventory" (never "SATCHEL" or separate bag windows),
    /// and watch strip uses "I inventory" (one name per object).
    #[test]
    fn inv1_u1_title_is_inventory_and_one_unified_panel() {
        let mut app = open_satchel("inv1-u1", None, None);
        let w = app.world_mut();
        assert_eq!(w.query_filtered::<Entity, With<SatchelRoot>>().iter(w).count(), 1, "one unified panel");
        let title = w.query_filtered::<&Text, With<InventoryTitle>>().single(w).unwrap().as_str().to_string();
        assert_eq!(title, INVENTORY_TITLE);
        assert!(!w.query::<&Text>().iter(w).any(|t| t.as_str() == "SATCHEL"), "no stale SATCHEL header");
        let mut wapp = satchel_app();
        wapp.world_mut().resource_mut::<SoftRbePool>().harvests = 1;
        wapp.update();
        let watch = wapp.world_mut().query_filtered::<&Text, With<WatchStripText>>().single(wapp.world()).unwrap().as_str().to_string();
        assert!(watch.contains("I inventory") && !watch.contains("I satchel"), "{watch}");
    }

    /// INV-UNIFIED-1 U2 — 0 greyed buttons: Equip action hides when 0 finds are owned, shows when finds exist,
    /// and clicking Equip cycles the equipped find just like key 4.
    #[test]
    fn inv1_u2_zero_greyed_buttons_equip_shows_only_with_finds() {
        with_satchel("inv1-u2-empty", None, |app| {
            assert!(valid_inventory_actions(Some(app.world().resource::<FoundFinds>()), None, None, None, None).is_empty());
            let w = app.world_mut();
            assert_eq!(w.query_filtered::<&Node, With<InventoryActionRow>>().single(w).unwrap().display, Display::None);
            for (_, btn_node) in w.query::<(&InventoryActionButton, &Node)>().iter(w) {
                assert_eq!(btn_node.display, Display::None);
            }
        });
        in_user_dir("inv1-u2-click", |dir| {
            let mut app = dir_satchel(dir, None, Some(two()));
            app.add_systems(Update, inventory_action_buttons.before(update_satchel));
            app.update();
            assert_eq!(valid_inventory_actions(Some(app.world().resource::<FoundFinds>()), None, None, None, None), vec![InventoryAction::Equip, InventoryAction::Salvage, InventoryAction::SalvageGuard]);
            {
                let w = app.world_mut();
                assert_eq!(w.query_filtered::<&Node, With<InventoryActionRow>>().single(w).unwrap().display, Display::Flex);
                let btn_e = w.query::<(Entity, &InventoryActionButton)>().iter(w)
                    .find(|(_, a)| a.0 == InventoryAction::Equip).unwrap().0;
                *w.get_mut::<Interaction>(btn_e).unwrap() = Interaction::Pressed;
            }
            app.update();
            assert_eq!(app.world().resource::<FoundFinds>().equipped, Some(NAMED_FINDS[1].name));
            assert!(body(&mut app).contains(" · Equipped"));
        });
    }

    /// INV-UNIFIED-1 U3 — Materials section reveals only once Hide, Scrap, or LaneCrate is carried, and marks Full at cap 50.
    #[test]
    fn inv1_u3_materials_section_reveals_as_relevant_and_marks_cap() {
        with_satchel("inv1-u3", None, |app| {
            app.insert_resource(crate::hunt_skin::Materials::default());
            app.update();
            {
                let w = app.world_mut();
                assert_eq!(w.query_filtered::<&Node, With<InventoryMaterialsSection>>().single(w).unwrap().display, Display::None);
            }
            app.insert_resource(crate::hunt_skin::Materials { hide: crate::hunt_skin::MATERIAL_CAP, scrap: 3, ore: 0, bandages: 0, cells: 0 });
            app.update();
            {
                let w = app.world_mut();
                assert_eq!(w.query_filtered::<&Node, With<InventoryMaterialsSection>>().single(w).unwrap().display, Display::Flex);
            }
            let b = body(app);
            assert!(b.contains("Hide 50 · Scrap 3 · Full"), "{b}");
        });
    }

    /// FORGE-1 FG1-I1 — unified Inventory lists Forged Blade in GEAR, shows Equip action without named finds, and cycles Equip cleanly.
    #[test]
    fn fg1_i1_crafted_gear_shows_in_inventory_and_equips() {
        with_satchel("fg1-i1", None, |app| {
            let mut g = crate::forge::CraftedGear::default();
            g.add(crate::forge::FORGED_BLADE);
            app.insert_resource(g);
            app.update();
            assert_eq!(valid_inventory_actions(Some(app.world().resource::<FoundFinds>()), Some(app.world().resource::<crate::forge::CraftedGear>()), None, None, None), vec![InventoryAction::Equip, InventoryAction::Salvage, InventoryAction::SalvageGuard]);
            let b = body(app);
            assert!(b.contains("Forged Blade"), "{b}");
            assert!(b.contains("Gear: none equipped"), "{b}");
            let mut finds = app.world_mut().resource_mut::<FoundFinds>().clone();
            let mut crafted = app.world_mut().resource_mut::<crate::forge::CraftedGear>().clone();
            assert!(cycle_all_equipped(Some(&mut finds), Some(&mut crafted)));
            app.insert_resource(finds);
            app.insert_resource(crafted);
            app.update();
            let b2 = body(app);
            assert!(b2.contains("Gear: Forged Blade"), "{b2}");
            assert!(b2.contains("Forged Blade · Equipped"), "{b2}");
        });
    }

    /// INV-UNIFIED-1 U4 — Unified panel keeps all three surplus slots selectable and shows Materials + Gear together.
    #[test]
    fn inv1_u4_unified_panel_shows_gear_materials_and_surplus_together() {
        let mut f = two();
        f.equipped = Some(NAMED_FINDS[1].name);
        with_satchel("inv1-u4", Some(f), |app| {
            app.insert_resource(crate::hunt_skin::Materials { hide: 4, scrap: 2, ore: 0, bandages: 0, cells: 0 });
            app.world_mut().resource_mut::<HumanInventory>().selected = SatchelSlot::Harmony;
            app.update();
            let b = body(app);
            assert!(b.contains(&format!("Gear: {}", NAMED_FINDS[1].name)), "{b}");
            assert!(b.contains("Hide 4 · Scrap 2"), "{b}");
            assert!(b.contains("> [2] Harmony"), "{b}");
            assert!(b.ends_with(satchel_slot_tooltip(SatchelSlot::Harmony)), "{b}");
        });
    }

    /// GEAR-FELT-1 GF1-I1 — unified Inventory GEAR line shows (+N strike) for equipped Forged Blade and named finds.
    #[test]
    fn gf1_i1_inventory_gear_line_shows_strike_bonus_live() {
        let mut g = crate::forge::CraftedGear::default();
        g.add(crate::forge::FORGED_BLADE);
        with_satchel("gf1-i1", Some(two()), |app| {
            app.insert_resource(g);
            app.update();
            assert!(body(app).contains("Gear: none equipped"));
            // Press 4: equips first owned named find (Steady Climate Pick, Kept = +1 strike).
            tap4(app);
            let b1 = body(app);
            assert!(b1.contains(&format!("Gear: {} (+1 strike)", NAMED_FINDS[1].name)), "{b1}");
            // Press 4 twice more: next owned named find, then Forged Blade (+4 strike).
            tap4(app);
            tap4(app);
            let b3 = body(app);
            assert!(b3.contains("Gear: Forged Blade (+4 strike)"), "{b3}");
            assert!(b3.contains("Forged Blade · Equipped"), "{b3}");
        });
    }

    /// LOOT-PLUS-1 — unified Inventory shows +1/+2 drops and live Combine button when equipped & < +9,
    /// updates header/row to "+1 (+5 strike)" with toast on click, and hides Combine when out of drops or at +9.
    #[test]
    fn lp1_inventory_combine_button_and_display() {
        in_user_dir("lp1-inv-combine", |dir| {
            let mut app = dir_satchel(dir, None, None);
            app.add_systems(Update, inventory_action_buttons.before(update_satchel));
            let mut g = crate::forge::CraftedGear::default();
            g.add(crate::forge::FORGED_BLADE);
            assert!(g.equip(crate::forge::FORGED_BLADE));
            app.insert_resource(g);
            app.insert_resource(crate::loot_plus::LootPlusState {
                plus1_drops: 1,
                plus2_drops: 1,
                ..Default::default()
            });
            app.update();

            let before = body(&mut app);
            assert!(before.contains("Gear: Forged Blade (+4 strike)"), "{before}");
            assert!(before.contains("Plain Blade +1"), "{before}");
            assert!(before.contains("Plain Blade +2"), "{before}");
            {
                let w = app.world_mut();
                let combine_e = w.query::<(Entity, &InventoryActionButton, &Node)>().iter(w)
                    .find(|(_, a, _)| a.0 == InventoryAction::Combine)
                    .map(|(e, _, n)| (e, n.display))
                    .unwrap();
                assert_eq!(combine_e.1, Display::Flex, "Combine visible when equipped + drops held");
                *w.get_mut::<Interaction>(combine_e.0).unwrap() = Interaction::Pressed;
            }
            app.update();

            let after = body(&mut app);
            assert!(after.contains("Gear: Forged Blade +1 (+5 strike)"), "{after}");
            assert!(after.contains("Forged Blade +1 · Equipped"), "{after}");
            assert!(!after.contains("Plain Blade +1"), "consumed +1 drop removed: {after}");
            assert!(after.contains("Plain Blade +2"), "remaining +2 drop still listed: {after}");
            assert_eq!(app.world().resource::<HumanInventory>().pickup_line, "Forged Blade +1 · combined");

            // At +9 cap, Combine button hides (0 greyed buttons)
            app.world_mut().resource_mut::<crate::loot_plus::LootPlusState>()
                .gear_temper.insert(crate::forge::FORGED_BLADE.to_string(), crate::loot_plus::TEMPER_MAX);
            app.update();
            let w = app.world_mut();
            let cap_disp = w.query::<(&InventoryActionButton, &Node)>().iter(w)
                .find(|(a, _)| a.0 == InventoryAction::Combine)
                .map(|(_, n)| n.display)
                .unwrap();
            assert_eq!(cap_disp, Display::None, "Combine hidden at +9 cap");
        });
    }

    /// SALVAGE-1 SV1-I1 — unified Inventory renders Salvage + Guard actions only when salvageable,
    /// runs 1-click salvage for Plain Blade +1, and runs visually distinct Step 1 -> Step 2 double-confirm
    /// for high-quality Forged Blade +3, hiding Salvage cleanly once empty (0 greyed buttons).
    #[test]
    fn sv1_i1_inventory_salvage_and_distinct_double_confirm_ui() {
        let mut g = crate::forge::CraftedGear::default();
        g.add(crate::forge::FORGED_BLADE);
        g.equip(crate::forge::FORGED_BLADE);
        let mut plus = crate::loot_plus::LootPlusState { plus1_drops: 1, ..Default::default() };
        plus.gear_temper.insert(crate::forge::FORGED_BLADE.to_string(), 3);
        with_satchel("sv1-i1", None, |app| {
            app.init_resource::<crate::salvage::SalvageConfirmState>()
                .add_systems(
                    Update,
                    (
                        inventory_action_buttons.before(update_satchel),
                        salvage_confirm_buttons.before(update_satchel),
                        update_salvage_confirm_box.after(update_satchel),
                    ),
                );
            app.insert_resource(g);
            app.insert_resource(plus);
            app.insert_resource(crate::hunt_skin::Materials::default());
            app.insert_resource(LocalSettingsState::default());
            app.update();

            // Salvage button visible when salvageable items exist.
            let salvage_e = {
                let w = app.world_mut();
                let (e, _, node) = w.query::<(Entity, &InventoryActionButton, &Node)>().iter(w)
                    .find(|(_, a, _)| a.0 == InventoryAction::Salvage).unwrap();
                assert_eq!(node.display, Display::Flex);
                e
            };

            // Click 1: Plain Blade +1 salvages immediately (1-click under HighQuality default).
            *app.world_mut().get_mut::<Interaction>(salvage_e).unwrap() = Interaction::Pressed;
            app.update();
            *app.world_mut().get_mut::<Interaction>(salvage_e).unwrap() = Interaction::None;
            app.update();
            assert_eq!(app.world().resource::<crate::hunt_skin::Materials>().scrap, 1);
            assert_eq!(app.world().resource::<HumanInventory>().pickup_line, "Salvaged · Scrap 1");
            assert!(!app.world().resource::<crate::salvage::SalvageConfirmState>().is_open());

            // Click 2: Forged Blade +3 is high-quality -> opens Step 1 (regal purple/gold style).
            *app.world_mut().get_mut::<Interaction>(salvage_e).unwrap() = Interaction::Pressed;
            app.update();
            *app.world_mut().get_mut::<Interaction>(salvage_e).unwrap() = Interaction::None;
            app.update();
            let (s1_disp, s1_bg, s1_border, s1_hdr) = {
                let w = app.world_mut();
                let (disp, bg, bc) = {
                    let (n, bg, bc) = w.query_filtered::<(&Node, &BackgroundColor, &BorderColor), With<InventorySalvageConfirmBox>>().single(w).unwrap();
                    (n.display, bg.0, *bc)
                };
                let hdr = w.query_filtered::<&Node, With<InventorySalvageConfirmHeader>>().single(w).unwrap().display;
                (disp, bg, bc, hdr)
            };
            assert_eq!(s1_disp, Display::Flex);
            assert_eq!(s1_bg, crate::salvage::STEP1_BG);
            assert_eq!(s1_border, BorderColor::all(crate::salvage::STEP1_BORDER));
            assert_eq!(s1_hdr, Display::None, "Step 1 uses standard style without crimson header");

            // Click Proceed -> transitions to Step 2 (visually distinct crimson/ruby warning style).
            let proceed_e = {
                let w = app.world_mut();
                w.query_filtered::<Entity, With<InventorySalvageProceedBtn>>().single(w).unwrap()
            };
            *app.world_mut().get_mut::<Interaction>(proceed_e).unwrap() = Interaction::Pressed;
            app.update();
            *app.world_mut().get_mut::<Interaction>(proceed_e).unwrap() = Interaction::None;
            app.update();
            let (s2_bg, s2_border, s2_hdr, s2_lbl) = {
                let w = app.world_mut();
                let (bg, bc) = {
                    let (_, bg, bc) = w.query_filtered::<(&Node, &BackgroundColor, &BorderColor), With<InventorySalvageConfirmBox>>().single(w).unwrap();
                    (bg.0, *bc)
                };
                let hdr = w.query_filtered::<&Node, With<InventorySalvageConfirmHeader>>().single(w).unwrap().display;
                let lbl = w.query_filtered::<&Text, With<InventorySalvageProceedLabel>>().single(w).unwrap().as_str().to_string();
                (bg, bc, hdr, lbl)
            };
            assert_ne!(s2_bg, s1_bg, "Step 2 background differs visually from Step 1");
            assert_ne!(s2_border, s1_border, "Step 2 border differs visually from Step 1");
            assert_eq!(s2_hdr, Display::Flex, "Step 2 shows high-quality warning header");
            assert_eq!(s2_lbl, crate::salvage::STEP2_CONFIRM_LABEL);

            // Click Confirm Salvage -> executes, awards Scrap + Bandage, hides Salvage (0 greyed buttons).
            *app.world_mut().get_mut::<Interaction>(proceed_e).unwrap() = Interaction::Pressed;
            app.update();
            *app.world_mut().get_mut::<Interaction>(proceed_e).unwrap() = Interaction::None;
            app.update();
            let mats = *app.world().resource::<crate::hunt_skin::Materials>();
            assert_eq!((mats.scrap, mats.bandages), (3, 1));
            assert_eq!(app.world().resource::<HumanInventory>().pickup_line, "Salvaged · Scrap 2, Bandage 1");
            let w = app.world_mut();
            let salvage_after = w.query::<(&InventoryActionButton, &Node)>().iter(w)
                .find(|(a, _)| a.0 == InventoryAction::Salvage).unwrap().1.display;
            assert_eq!(salvage_after, Display::None, "Salvage hides when nothing salvageable remains");
        });
    }

    /// BANDAGE-USE-1 — Use Bandage button strictly obeys zero-greyed-buttons (hidden at full HP or 0 bandages)
    /// and heals +60 HP (clamped to max), decrements Bandages, and fires clean-HUD toast on click.
    #[test]
    fn bu1_use_bandage_button_zero_greyed_and_heals_on_click() {
        let mut app = open_satchel("bu1-btn", None, None);
        app.init_resource::<FirstHarvestEpiphany>();
        app.insert_resource(crate::hunt_skin::Materials { bandages: 1, ..Default::default() });
        app.insert_resource(crate::combat_core::CombatState::default()); // full HP
        app.add_systems(Update, (bandage_hotkey.before(update_satchel), inventory_action_buttons.before(update_satchel)));
        app.update();

        let btn_display = |app: &mut App| -> Display {
            let w = app.world_mut();
            w.query::<(&InventoryActionButton, &Node)>()
                .iter(w)
                .find(|(a, _)| a.0 == InventoryAction::UseBandage)
                .unwrap()
                .1
                .display
        };

        assert_eq!(InventoryAction::UseBandage.label(), "Use Bandage");
        // Full HP + 1 bandage -> hidden (0 greyed buttons).
        assert_eq!(btn_display(&mut app), Display::None);

        // Injured (155 / 200) + 1 bandage -> shown.
        app.world_mut().resource_mut::<crate::combat_core::CombatState>().player_taken = 45;
        app.update();
        assert_eq!(btn_display(&mut app), Display::Flex);

        // Trigger Use Bandage -> heals +45 HP (clamped to 200), decrements bandages to 0, hides button.
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::KeyB);
        app.update();
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().reset_all();

        assert_eq!(app.world().resource::<crate::combat_core::CombatState>().player_taken, 0);
        assert_eq!(app.world().resource::<crate::hunt_skin::Materials>().bandages, 0);
        assert_eq!(app.world().resource::<FirstHarvestEpiphany>().pulse_line, "Bandage used · +45 HP");
        assert_eq!(btn_display(&mut app), Display::None);
    }

    /// BANDAGE-USE-1 — B hotkey heals both in-world (Inventory closed) and with Inventory open,
    /// and is suppressed while typing in NameHouse / PersonaCreator or blocking overlays.
    #[test]
    fn bu1_hotkey_b_heals_in_world_and_when_inventory_open_and_respects_typing_gates() {
        let mut app = open_satchel("bu1-key", None, None);
        app.init_resource::<FirstHarvestEpiphany>();
        app.insert_resource(crate::hunt_skin::Materials { bandages: 3, ..Default::default() });
        app.insert_resource(crate::combat_core::CombatState { player_taken: 135, ..Default::default() });
        app.insert_resource(crate::title_screen::LaunchDoor::InYard);
        app.insert_resource(crate::title_screen::PersonaCreatorState::default());
        app.add_systems(Update, bandage_hotkey.before(update_satchel));

        // 1) Suppressed while typing in NameHouse.
        *app.world_mut().resource_mut::<crate::title_screen::LaunchDoor>() = crate::title_screen::LaunchDoor::NameHouse;
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::KeyB);
        app.update();
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().reset_all();
        assert_eq!(app.world().resource::<crate::combat_core::CombatState>().player_taken, 135);
        assert_eq!(app.world().resource::<crate::hunt_skin::Materials>().bandages, 3);

        // 2) Suppressed while PersonaCreator is open.
        *app.world_mut().resource_mut::<crate::title_screen::LaunchDoor>() = crate::title_screen::LaunchDoor::InYard;
        app.world_mut().resource_mut::<crate::title_screen::PersonaCreatorState>().open = true;
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::KeyB);
        app.update();
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().reset_all();
        assert_eq!(app.world().resource::<crate::combat_core::CombatState>().player_taken, 135);

        // 3) In-world (Inventory closed) -> heals +60 HP (135 -> 75 taken).
        app.world_mut().resource_mut::<crate::title_screen::PersonaCreatorState>().open = false;
        app.world_mut().resource_mut::<HumanInventory>().open = false;
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::KeyB);
        app.update();
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().reset_all();
        assert_eq!(app.world().resource::<crate::combat_core::CombatState>().player_taken, 75);
        assert_eq!(app.world().resource::<crate::hunt_skin::Materials>().bandages, 2);
        assert_eq!(app.world().resource::<FirstHarvestEpiphany>().pulse_line, "Bandage used · +60 HP");

        // 4) Inventory open -> heals another +60 HP (75 -> 15 taken).
        app.world_mut().resource_mut::<HumanInventory>().open = true;
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::KeyB);
        app.update();
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().reset_all();
        assert_eq!(app.world().resource::<crate::combat_core::CombatState>().player_taken, 15);
        assert_eq!(app.world().resource::<crate::hunt_skin::Materials>().bandages, 1);
    }

    /// BANDAGE-USE-1 — Inventory anchor is lowered to 11% (clearance below Now card) and legend lists live controls.
    #[test]
    fn bu1_inventory_anchor_lowered_and_legend_lists_live_controls() {
        assert_eq!(INVENTORY_BOTTOM, Val::Percent(11.0));
        for token in ["4 equip", "5 combine", "6 salvage", "B bandage"] {
            assert!(SATCHEL_LEGEND.contains(token), "legend missing {token}: {SATCHEL_LEGEND}");
        }
    }

    /// SANCTUARY-GUIDE-SYNC-1 — contextual V discoverability: Forge prompt surfaces "V Worker Droids"
    /// before owning the droid, and the bottom-right watch strip surfaces "V Deploy Droid" / "V Recall Droid"
    /// beside "I inventory" only once owned.
    #[test]
    fn sgs1_watch_strip_and_forge_droid_hints() {
        assert_eq!(crate::find_label::forge_world_line("E", false), "E Forge · V Worker Droids");
        assert_eq!(crate::find_label::forge_world_line("E", true), "E Forge");

        let mut app = hi_b(false);
        app.init_resource::<crate::worker_droid::WorkerDroidState>();
        app.world_mut().resource_mut::<SoftRbePool>().harvests = 1;
        hi_run(&mut app, 2);
        let text_unowned = app.world_mut().query_filtered::<&Text, With<WatchStripText>>().single(app.world()).unwrap().as_str().to_string();
        assert!(text_unowned.contains("I inventory") && !text_unowned.contains("Droid") && !text_unowned.contains("Satchel"), "{text_unowned}");

        app.world_mut().resource_mut::<crate::worker_droid::WorkerDroidState>().owned = true;
        app.world_mut().resource_mut::<crate::worker_droid::WorkerDroidState>().deployed = false;
        hi_run(&mut app, 2);
        let text_stowed = app.world_mut().query_filtered::<&Text, With<WatchStripText>>().single(app.world()).unwrap().as_str().to_string();
        assert!(text_stowed.contains("I inventory") && text_stowed.contains("V Deploy Droid"), "{text_stowed}");

        app.world_mut().resource_mut::<crate::worker_droid::WorkerDroidState>().deployed = true;
        hi_run(&mut app, 2);
        let text_deployed = app.world_mut().query_filtered::<&Text, With<WatchStripText>>().single(app.world()).unwrap().as_str().to_string();
        assert!(text_deployed.contains("I inventory") && text_deployed.contains("V Recall Droid"), "{text_deployed}");
    }

    /// HUD-FIRST-RUN-POLISH-1: plain in-world Inventory copy, no Greek math symbols.
    #[test]
    fn hfr1_inventory_copy_is_plain_in_world_without_greek_symbols() {
        let mut lines: Vec<String> =
            vec![INVENTORY_KEPT_LINE.to_string(), SATCHEL_LEGEND.to_string()];
        for slot in [
            SatchelSlot::Vitality,
            SatchelSlot::Harmony,
            SatchelSlot::Joy,
        ] {
            lines.push(satchel_slot_tooltip(slot).to_string());
        }
        lines.push(
            crate::thriving_moments::ThrivingKind::FirstInventoryOpen
                .line()
                .to_string(),
        );
        for line in &lines {
            for bad in ['\u{3c4}', '\u{3c0}', '\u{3a4}', '\u{3a0}'] {
                assert!(!line.contains(bad), "Greek symbol in {line}");
            }
            let lower = line.to_lowercase();
            assert!(!lower.contains("hoarded"), "out-of-world copy: {line}");
            assert!(
                !lower.contains("allocate surplus"),
                "out-of-world copy: {line}"
            );
        }
        assert_eq!(
            INVENTORY_KEPT_LINE,
            "Everything you gather is kept here, ready when you need it."
        );
        // The footer legend uses the same plain wording as the slot lines.
        assert!(
            SATCHEL_LEGEND.contains("R share with the yard"),
            "{SATCHEL_LEGEND}"
        );
        assert!(!SATCHEL_LEGEND.contains("allocate"), "{SATCHEL_LEGEND}");
        for token in [
            "I close",
            "1\u{2013}3 choose",
            "R share with the yard",
            "4 equip",
            "5 combine",
            "6 salvage",
            "B bandage",
        ] {
            assert!(SATCHEL_LEGEND.contains(token), "legend missing {token}");
        }
    }

    /// INVENTORY-COPY-CLEANUP-1: the empty-inventory ready line names real materials,
    /// and does not use the old glow placeholder.
    #[test]
    fn inventory_copy_cleanup_1_ready_line_drops_harvest_a_glow() {
        assert!(!INVENTORY_READY_LINE.contains("harvest a glow"));
        assert!(!INVENTORY_READY_LINE.contains("tend a glow"));
        assert!(INVENTORY_READY_LINE.contains("Ore"));
        assert!(INVENTORY_READY_LINE.contains("Hide"));
        assert!(INVENTORY_READY_LINE.contains("Scrap"));
        assert_eq!(
            INVENTORY_READY_LINE,
            "Inventory is ready — mine Ore, skin Hide, or gather Scrap"
        );
    }

    fn base_cycle_all_equipped(finds: Option<&mut FoundFinds>, crafted: Option<&mut crate::forge::CraftedGear>) -> bool {
        enum Pick { Find(&'static str), Crafted(String) }
        let mut pool: Vec<Pick> = Vec::new();
        if let Some(f) = finds.as_deref() {
            for n in NAMED_FINDS.iter().map(|n| n.name).filter(|n| f.names.contains(n)) {
                pool.push(Pick::Find(n));
            }
        }
        if let Some(c) = crafted.as_deref() {
            for n in c.distinct_names() {
                pool.push(Pick::Crafted(n.to_string()));
            }
        }
        if pool.is_empty() { return false; }
        let cur = if let Some(eq) = finds.as_deref().and_then(|f| f.equipped_find()).map(|f| f.name) {
            pool.iter().position(|p| matches!(p, Pick::Find(n) if *n == eq))
        } else if let Some(eq) = crafted.as_deref().and_then(|c| c.equipped_name()) {
            pool.iter().position(|p| matches!(p, Pick::Crafted(n) if n == eq))
        } else {
            None
        };
        let next = match cur {
            None => Some(0),
            Some(i) if i + 1 < pool.len() => Some(i + 1),
            Some(_) => None,
        };
        match next.map(|i| &pool[i]) {
            Some(Pick::Find(name)) => {
                if let Some(c) = crafted { c.clear_equipped(); }
                if let Some(f) = finds { if f.equip_named(name) { save_finds(f); } }
            }
            Some(Pick::Crafted(name)) => {
                if let Some(f) = finds {
                    if f.equipped.is_some() { f.clear_equipped(); save_finds(f); }
                }
                if let Some(c) = crafted { c.equip(name); }
            }
            None => {
                if let Some(f) = finds {
                    if f.equipped.is_some() { f.clear_equipped(); save_finds(f); }
                }
                if let Some(c) = crafted { c.clear_equipped(); }
            }
        }
        true
    }

    #[test]
    fn intent_seam_2_golden_cycle_all_equipped_matches_base() {
        crate::loot_drops::tests::in_user_dir("is2-cycle", |dir| {
            let path = dir.join(crate::loot_drops::FINDS_SAVE);
            let clear_file = || {
                if path.exists() {
                    std::fs::remove_file(&path).expect("remove previous finds save");
                }
            };
            let saved = || std::fs::read(&path).ok();

            // 1. Empty pool refusal: returns false and leaves state and save unchanged.
            let mut f_empty_old = FoundFinds::default();
            let mut c_empty_old = crate::forge::CraftedGear::default();
            let (mut f_empty_new, mut c_empty_new) = (f_empty_old.clone(), c_empty_old.clone());
            clear_file();
            assert!(!base_cycle_all_equipped(Some(&mut f_empty_old), Some(&mut c_empty_old)));
            let saved_old = saved();
            clear_file();
            assert!(!cycle_all_equipped(Some(&mut f_empty_new), Some(&mut c_empty_new)));
            let saved_new = saved();
            assert_eq!((&f_empty_new, &c_empty_new), (&f_empty_old, &c_empty_old));
            assert_eq!((f_empty_new.equipped, c_empty_new.equipped_name()), (None, None));
            assert_eq!(saved_old, None);
            assert_eq!(saved_new, None);
            assert_eq!(
                format!("{:?}", (&f_empty_new, &c_empty_new)).into_bytes(),
                format!("{:?}", (FoundFinds::default(), crate::forge::CraftedGear::default())).into_bytes()
            );
            assert!(!base_cycle_all_equipped(None, None));
            assert!(!cycle_all_equipped(None, None));
            assert_eq!(saved(), None);

            // 2. Full cycle: Find0 -> Find1 -> Crafted -> None -> Find0.
            let n0 = NAMED_FINDS[0].name;
            let n1 = NAMED_FINDS[1].name;
            let mut f_old = FoundFinds { names: vec![n0, n1], ..Default::default() };
            let mut c_old = crate::forge::CraftedGear::default();
            c_old.add(crate::forge::FORGED_BLADE);
            let (mut f_new, mut c_new) = (f_old.clone(), c_old.clone());

            let expected: [(Option<&'static str>, Option<&str>, bool); 7] = [
                (Some(n0), None, true),
                (Some(n1), None, true),
                (None, Some(crate::forge::FORGED_BLADE), true),
                (None, None, false),
                (Some(n0), None, true),
                (Some(n1), None, true),
                (None, Some(crate::forge::FORGED_BLADE), true),
            ];
            for (want_find, want_crafted, want_write) in expected {
                clear_file();
                let r_old = base_cycle_all_equipped(Some(&mut f_old), Some(&mut c_old));
                let saved_old = saved();
                clear_file();
                let r_new = cycle_all_equipped(Some(&mut f_new), Some(&mut c_new));
                let saved_new = saved();
                assert!(r_old && r_new);
                assert_eq!((&f_new, &c_new), (&f_old, &c_old));
                assert_eq!(f_new.equipped, want_find);
                assert_eq!(c_new.equipped_name(), want_crafted);
                let want_saved = want_write.then(|| {
                    FoundFinds { names: vec![n0, n1], equipped: want_find, ..Default::default() }
                        .encode()
                        .into_bytes()
                });
                assert_eq!(saved_old, want_saved);
                assert_eq!(saved_new, want_saved);
                assert_eq!(saved_new, saved_old);
            }

            // 3. Named find only: the final step clears and saves the equipped find.
            let mut f_old = FoundFinds {
                names: vec![n0], equipped: Some(n0), ..Default::default()
            };
            let mut f_new = f_old.clone();
            clear_file();
            assert!(base_cycle_all_equipped(Some(&mut f_old), None));
            let saved_old = saved();
            clear_file();
            assert!(cycle_all_equipped(Some(&mut f_new), None));
            let saved_new = saved();
            let cleared = FoundFinds { names: vec![n0], ..Default::default() };
            assert_eq!(f_new.equipped, None);
            assert_eq!(f_old, cleared);
            assert_eq!(f_new, cleared);
            assert_eq!(saved_old, Some(cleared.encode().into_bytes()));
            assert_eq!(saved_new, Some(cleared.encode().into_bytes()));

            // 4. Crafted only, with and without an empty finds resource: no finds write.
            let mut c_old = crate::forge::CraftedGear::default();
            c_old.add(crate::forge::FORGED_BLADE);
            let mut c_new = c_old.clone();
            let mut empty_old = FoundFinds::default();
            let mut empty_new = FoundFinds::default();
            for step in 0..4 {
                clear_file();
                let (r_old, r_new);
                if step < 2 {
                    r_old = base_cycle_all_equipped(Some(&mut empty_old), Some(&mut c_old));
                } else {
                    r_old = base_cycle_all_equipped(None, Some(&mut c_old));
                }
                let saved_old = saved();
                clear_file();
                if step < 2 {
                    r_new = cycle_all_equipped(Some(&mut empty_new), Some(&mut c_new));
                } else {
                    r_new = cycle_all_equipped(None, Some(&mut c_new));
                }
                assert!(r_old && r_new);
                let want = if step % 2 == 0 { Some(crate::forge::FORGED_BLADE) } else { None };
                assert_eq!(c_new.equipped_name(), want);
                assert_eq!(c_old, c_new);
                assert_eq!(empty_old, empty_new);
                assert_eq!(saved_old, None);
                assert_eq!(saved(), None);
            }
        });
    }
}
