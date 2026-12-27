//! ITEM-LINK-WOW-1 — WoW-style bracketed item links and Conquer Online-style
//! quality-bordered icon tiles.
//!
//! Sherif 2026-12-26 12:38-12:39 PM ET (t3608u, t3609u): items are linkable in
//! chat, and a delete/salvage confirmation shows the name in its quality colour
//! with brackets, plus the icon with a quality-coloured border and glow.
//!
//! ITEM-LINKS-GLOW-1: the Item links log icons now carry the same quality
//! border, outer glow and glow ring as Inventory, the preview and the salvage
//! confirmations; Rare and Epic link text is brightened for legible contrast
//! on the dark link log and both confirmation backgrounds; and each icon gets
//! a quality-coloured Outline ring outside its border so the glow reads.

use bevy::prelude::*;
use bevy::ui::UiTransform;
use bevy::ui_widgets::Button;
use bevy::ui::{BoxShadow, Outline, ShadowStyle};

use crate::loot_plus::{drop_label, gear_display_name, LootPlusState};
use crate::salvage::SalvageTarget;

/// Quality tiers used for link colour and icon border/glow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemQuality {
    Common,
    Uncommon,
    Rare,
    Epic,
}

impl ItemQuality {
    /// Canonical quality colour (WoW-style: white, green, blue, purple).
    pub fn color(self) -> Color {
        match self {
            Self::Common => Color::srgb(0.95, 0.95, 0.95),
            Self::Uncommon => Color::srgb(0.12, 1.0, 0.0),
            Self::Rare => Color::srgb(0.45, 0.76, 1.0),
            Self::Epic => Color::srgb(0.85, 0.60, 1.0),
        }
    }

    /// Icon border thickness in px. Higher quality gets a heavier frame.
    pub fn border_px(self) -> f32 {
        match self {
            Self::Common => 1.0,
            Self::Uncommon => 1.5,
            Self::Rare => 2.0,
            Self::Epic => 2.5,
        }
    }

    /// Conquer Online-style glow blur in px, subtle on common and richer by tier.
    pub fn glow_blur_px(self) -> f32 {
        match self {
            Self::Common => 3.0,
            Self::Uncommon => 6.0,
            Self::Rare => 9.0,
            Self::Epic => 13.0,
        }
    }

    /// Glow spread in px.
    pub fn glow_spread_px(self) -> f32 {
        match self {
            Self::Common => 0.0,
            Self::Uncommon => 1.0,
            Self::Rare => 2.0,
            Self::Epic => 3.0,
        }
    }

    /// Glow alpha: subtle on Common, stronger and warmer by tier.
    pub fn glow_alpha(self) -> f32 {
        match self {
            Self::Common => 0.45,
            Self::Uncommon => 0.65,
            Self::Rare => 0.80,
            Self::Epic => 0.95,
        }
    }

    /// Outer glow-ring (Outline) width in px.
    pub fn ring_px(self) -> f32 {
        match self {
            Self::Common => 1.0,
            Self::Uncommon => 1.0,
            Self::Rare => 1.5,
            Self::Epic => 2.0,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Common => "Common",
            Self::Uncommon => "Uncommon",
            Self::Rare => "Rare",
            Self::Epic => "Epic",
        }
    }
}

/// Bracketed item reference, including any +N already in the display name.
pub fn bracketed_item_link(display_name: &str) -> String {
    format!("[{display_name}]")
}

/// WoW-style bracketed item link: "[Item Name]", or "[Item Name +N]" when
/// tempered above 0.
pub fn format_item_link(name: &str, temper: u8) -> String {
    bracketed_item_link(&gear_display_name(name, temper))
}

/// Crisp per-quality look for an item icon badge and its bracketed link.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QualityVisual {
    pub text_color: Color,
    pub border_color: Color,
    pub glow_color: Color,
    pub icon_bg: Color,
    pub glyph: &'static str,
}

/// Dark icon tile fill behind the quality emblem.
pub const ICON_BG: Color = Color::srgb(0.08, 0.07, 0.10);

pub fn quality_visual(quality: ItemQuality) -> QualityVisual {
    let c = quality.color();
    let s = c.to_srgba();
    QualityVisual {
        text_color: c,
        border_color: c,
        glow_color: Color::srgba(s.red, s.green, s.blue, quality.glow_alpha()),
        icon_bg: ICON_BG,
        glyph: "diamond",
    }
}

/// Conquer Online-style outer glow ring drawn just outside the icon border.
pub fn icon_outline(quality: ItemQuality) -> Outline {
    let v = quality_visual(quality);
    let g = v.glow_color.to_srgba();
    Outline {
        width: Val::Px(quality.ring_px()),
        offset: Val::Px(1.0),
        color: Color::srgba(g.red, g.green, g.blue, (g.alpha * 0.8).min(1.0)),
    }
}

/// Relative luminance contrast ratio between two colours (WCAG).
pub fn contrast_ratio(a: Color, b: Color) -> f32 {
    fn lin(u: f32) -> f32 {
        if u <= 0.04045 { u / 12.92 } else { ((u + 0.055) / 1.055).powf(2.4) }
    }
    fn lum(c: Color) -> f32 {
        let s = c.to_srgba();
        0.2126 * lin(s.red) + 0.7152 * lin(s.green) + 0.0722 * lin(s.blue)
    }
    let (x, y) = (lum(a), lum(b));
    let (hi, lo) = if x >= y { (x, y) } else { (y, x) };
    (hi + 0.05) / (lo + 0.05)
}

/// Quality for a salvage/delete target.
pub fn quality_of_target(target: &SalvageTarget) -> ItemQuality {
    match target {
        SalvageTarget::PlusDrop(tier) if *tier >= 2 => ItemQuality::Uncommon,
        SalvageTarget::PlusDrop(_) => ItemQuality::Common,
        SalvageTarget::Crafted { temper, .. } if *temper >= 6 => ItemQuality::Epic,
        SalvageTarget::Crafted { .. } => ItemQuality::Rare,
        SalvageTarget::NamedFind { .. } => ItemQuality::Epic,
    }
}

/// One item that can be linked.
#[derive(Debug, Clone, PartialEq)]
pub struct LinkedItem {
    pub name: String,
    pub quality: ItemQuality,
}

impl LinkedItem {
    pub fn link_text(&self) -> String {
        bracketed_item_link(&self.name)
    }
}

/// Items held in Inventory that can be linked.
pub fn held_link_items(
    finds: Option<&crate::loot_drops::FoundFinds>,
    crafted: Option<&crate::forge::CraftedGear>,
    plus: Option<&LootPlusState>,
) -> Vec<LinkedItem> {
    let mut out = Vec::new();
    if let Some(f) = finds {
        for name in &f.names {
            let lvl = plus.map_or(0, |p| p.temper_of(name));
            out.push(LinkedItem {
                name: gear_display_name(name, lvl),
                quality: ItemQuality::Epic,
            });
        }
    }
    if let Some(c) = crafted {
        for name in c.distinct_names() {
            let lvl = plus.map_or(0, |p| p.temper_of(name));
            let quality = if lvl >= 6 { ItemQuality::Epic } else { ItemQuality::Rare };
            out.push(LinkedItem {
                name: gear_display_name(name, lvl),
                quality,
            });
        }
    }
    if let Some(p) = plus {
        if p.plus1_drops > 0 {
            out.push(LinkedItem { name: drop_label(1), quality: ItemQuality::Common });
        }
        if p.plus2_drops > 0 {
            out.push(LinkedItem { name: drop_label(2), quality: ItemQuality::Uncommon });
        }
    }
    out
}

/// Two-layer outer glow: a tight bright halo plus a wider soft bloom.
pub fn icon_shadow(quality: ItemQuality) -> BoxShadow {
    let v = quality_visual(quality);
    let g = v.glow_color.to_srgba();
    let layer = |alpha: f32, spread: f32, blur: f32| ShadowStyle {
        color: Color::srgba(g.red, g.green, g.blue, alpha),
        x_offset: Val::Px(0.0),
        y_offset: Val::Px(0.0),
        spread_radius: Val::Px(spread),
        blur_radius: Val::Px(blur),
    };
    BoxShadow(vec![
        layer(g.alpha, quality.glow_spread_px(), quality.glow_blur_px() * 0.5),
        layer(g.alpha * 0.7, quality.glow_spread_px() + 1.0, quality.glow_blur_px() * 1.4),
    ])
}

/// Local item-link log. Powrush has no public chat box, so linked items post here.
#[derive(Resource, Debug, Default, Clone)]
pub struct ItemLinkLog {
    pub rows: Vec<LinkedItem>,
    pub inspected: Option<LinkedItem>,
}

pub fn post_item_link(log: &mut ItemLinkLog, item: LinkedItem) {
    log.rows.push(item);
    if log.rows.len() > 6 {
        let drop = log.rows.len() - 6;
        log.rows.drain(0..drop);
    }
}

pub fn inspect_item_link(log: &mut ItemLinkLog, index: usize) -> Option<LinkedItem> {
    let item = log.rows.get(index).cloned()?;
    log.inspected = Some(item.clone());
    Some(item)
}

pub const LINK_BUTTON: &str = "Link";
pub const LINK_LOG_TITLE: &str = "Item links";

#[derive(Component)]
pub(crate) struct ItemLinkIconRow;
#[derive(Component)]
pub(crate) struct ItemLinkIconTile(pub usize);
#[derive(Component)]
pub(crate) struct ItemLinkIconGlyph(pub usize);
#[derive(Component)]
pub(crate) struct ItemLinkButton;
#[derive(Component)]
pub(crate) struct ItemLinkLogRoot;
#[derive(Component)]
pub(crate) struct ItemLinkLogLine(pub usize);
#[derive(Component)]
pub(crate) struct ItemLinkTipRoot;
#[derive(Component)]
pub(crate) struct ItemLinkTipText;
#[derive(Component)]
pub(crate) struct ItemLinkTipIcon;
#[derive(Component)]
pub(crate) struct ConfirmItemIcon;
#[derive(Component)]
pub(crate) struct ConfirmItemIconGlyph;
#[derive(Component)]
pub(crate) struct ItemLinkLogEmblem(pub usize);
#[derive(Component)]
pub(crate) struct ItemLinkLogIcon(pub usize);
#[derive(Component)]
pub(crate) struct ItemLinkTipEmblem;
#[derive(Component)]
pub(crate) struct ConfirmLinkSpan;
#[derive(Component)]
pub(crate) struct ConfirmPrefixSpan;
#[derive(Component)]
pub(crate) struct ConfirmSuffixSpan;


type IconRowNode<'w, 's> = Query<'w, 's, &'static mut Node, With<ItemLinkIconRow>>;
type IconTileQ<'w, 's> = Query<'w, 's, (&'static ItemLinkIconTile, &'static mut Node, &'static mut BorderColor, &'static mut BoxShadow, &'static mut Outline), (Without<ItemLinkIconRow>, Without<ConfirmItemIcon>)>;
type LogRootQ<'w, 's> = Query<'w, 's, (&'static mut Node, &'static mut Visibility), (With<ItemLinkLogRoot>, Without<ItemLinkTipRoot>, Without<ItemLinkLogIcon>)>;
type LogLineQ<'w, 's> = Query<'w, 's, (&'static ItemLinkLogLine, &'static mut Node, &'static Children), (Without<ItemLinkLogRoot>, Without<ItemLinkTipRoot>, Without<ItemLinkTipIcon>, Without<ItemLinkLogIcon>)>;
type LogTextQ<'w, 's> = Query<'w, 's, (&'static mut Text, &'static mut TextColor), Without<ItemLinkTipText>>;
type TipRootQ<'w, 's> = Query<'w, 's, (&'static mut Node, &'static mut Visibility), (With<ItemLinkTipRoot>, Without<ItemLinkLogRoot>, Without<ItemLinkLogIcon>)>;
type TipIconQ<'w, 's> = Query<'w, 's, (&'static mut BorderColor, &'static mut BoxShadow, &'static mut Node, &'static mut Outline), (With<ItemLinkTipIcon>, Without<ItemLinkTipRoot>, Without<ItemLinkLogRoot>)>;
type ConfirmLinkQ<'w, 's> = Query<'w, 's, (&'static mut TextSpan, &'static mut TextColor), (With<ConfirmLinkSpan>, Without<ConfirmPrefixSpan>, Without<ConfirmSuffixSpan>, Without<ConfirmItemIconGlyph>)>;

type LogIconQ<'w, 's> = Query<
    'w,
    's,
    (&'static ItemLinkLogIcon, &'static mut Node, &'static mut BorderColor, &'static mut BoxShadow, &'static mut Outline),
    (Without<ItemLinkTipIcon>, Without<ItemLinkIconTile>, Without<ItemLinkLogLine>, Without<ItemLinkLogRoot>, Without<ItemLinkTipRoot>),
>;
type ConfirmIconQ<'w, 's> = Query<'w, 's, (&'static mut Node, &'static mut BorderColor, &'static mut BoxShadow, &'static mut Outline), With<ConfirmItemIcon>>;
type ConfirmPrefixQ<'w, 's> = Query<'w, 's, &'static mut TextSpan, (With<ConfirmPrefixSpan>, Without<ConfirmLinkSpan>, Without<ConfirmSuffixSpan>)>;
type ConfirmSuffixQ<'w, 's> = Query<'w, 's, &'static mut TextSpan, (With<ConfirmSuffixSpan>, Without<ConfirmPrefixSpan>, Without<ConfirmLinkSpan>)>;

#[derive(bevy::ecs::system::SystemParam)]
struct LinkItems<'w> {
    finds: Option<Res<'w, crate::loot_drops::FoundFinds>>,
    crafted: Option<Res<'w, crate::forge::CraftedGear>>,
    plus: Option<Res<'w, LootPlusState>>,
}

const ICON_SLOTS: usize = 6;

pub struct ItemLinkPlugin;

impl Plugin for ItemLinkPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ItemLinkLog>()
            .add_systems(Startup, spawn_item_link_surfaces)
            // PostStartup: Inventory surfaces are spawned in Startup by HumanInventoryPlugin.
            .add_systems(PostStartup, attach_inventory_link_ui)
            .add_systems(Update, (sync_inventory_icons, handle_item_link_input, sync_link_log, sync_confirm_item_look).chain());
    }
}

fn icon_tile_node(quality: ItemQuality) -> Node {
    Node {
        width: Val::Px(28.0),
        height: Val::Px(28.0),
        border: UiRect::all(Val::Px(quality.border_px())),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    }
}


fn emblem_bundle(size: f32) -> (Node, BackgroundColor, UiTransform) {
    (
        Node {
            width: Val::Px(size),
            height: Val::Px(size),
            ..default()
        },
        BackgroundColor(Color::srgb(0.92, 0.90, 0.84)),
        UiTransform::from_rotation(Rot2::degrees(45.0)),
    )
}

fn spawn_item_link_surfaces(mut commands: Commands) {
    commands
        .spawn((
            ItemLinkLogRoot,
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(16.0),
                bottom: Val::Px(150.0),
                width: Val::Px(280.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(2.0),
                padding: UiRect::all(Val::Px(6.0)),
                display: Display::None,
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.04, 0.03, 0.07, 0.94)),
            BorderColor::all(Color::srgb(0.72, 0.62, 0.32)),
            Visibility::Hidden,
        ))
        .with_children(|root| {
            root.spawn((
                Text::new(LINK_LOG_TITLE),
                crate::ui_kit::font(crate::ui_kit::TYPE_HINT),
                TextColor(Color::srgb(0.85, 0.78, 0.55)),
            ));
            for i in 0..6 {
                root.spawn((
                    ItemLinkLogLine(i),
                    Button,
                    Node {
                        display: Display::None,
                        flex_direction: FlexDirection::Row,
                        column_gap: Val::Px(6.0),
                        align_items: AlignItems::Center,
                        ..default()
                    },
                ))
                .with_children(|line| {
                    line.spawn((
                        ItemLinkLogIcon(i),
                        Node {
                            width: Val::Px(18.0),
                            height: Val::Px(18.0),
                            border: UiRect::all(Val::Px(1.0)),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.08, 0.07, 0.10)),
                        BorderColor::all(Color::WHITE),
                        icon_shadow(ItemQuality::Common),
                        icon_outline(ItemQuality::Common),
                    ))
                    .with_children(|tile| {
                        let (node, bg, rot) = emblem_bundle(7.0);
                        tile.spawn((ItemLinkLogEmblem(i), node, bg, rot));
                    });
                    line.spawn((
                        Text::new(""),
                        crate::ui_kit::font(crate::ui_kit::TYPE_SMALL),
                        TextColor(Color::WHITE),
                    ));
                });
            }
        });

    commands
        .spawn((
            ItemLinkTipRoot,
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(16.0),
                bottom: Val::Px(280.0),
                width: Val::Px(220.0),
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(8.0),
                padding: UiRect::all(Val::Px(8.0)),
                align_items: AlignItems::Center,
                display: Display::None,
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.04, 0.08, 0.94)),
            BorderColor::all(Color::srgb(0.72, 0.62, 0.32)),
            Visibility::Hidden,
        ))
        .with_children(|tip| {
            tip.spawn((
                ItemLinkTipIcon,
                icon_tile_node(ItemQuality::Common),
                BackgroundColor(Color::srgb(0.08, 0.07, 0.10)),
                BorderColor::all(Color::WHITE),
                icon_shadow(ItemQuality::Common),
                icon_outline(ItemQuality::Common),
            ))
            .with_children(|tile| {
                let (node, bg, rot) = emblem_bundle(10.0);
                tile.spawn((ItemLinkTipEmblem, node, bg, rot));
            });
            tip.spawn((
                ItemLinkTipText,
                Text::new(""),
                crate::ui_kit::font(crate::ui_kit::TYPE_SMALL),
                TextColor(Color::WHITE),
            ));
        });
}

/// Spawn the inventory icon row, Link button, and confirmation icon/spans.
/// Called from Inventory startup after its surfaces exist.
pub(crate) fn attach_inventory_link_ui(
    mut commands: Commands,
    gear: Query<Entity, With<crate::human_inventory::InventoryGearBody>>,
    confirm_box_q: Query<Entity, With<crate::human_inventory::InventorySalvageConfirmBox>>,
    confirm_body_q: Query<Entity, With<crate::human_inventory::InventorySalvageConfirmBody>>,
    header: Query<Entity, With<crate::human_inventory::InventorySalvageConfirmHeader>>,
    parents: Query<&ChildOf>,
) {
    let Ok(gear_body) = gear.single() else { return };
    let Ok(confirm_box) = confirm_box_q.single() else { return };
    let Ok(confirm_body) = confirm_body_q.single() else { return };
    let gear_parent = parents.get(gear_body).map(|c| c.parent()).unwrap_or(gear_body);
    let row = commands
        .spawn((
            ItemLinkIconRow,
            Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(6.0),
                align_items: AlignItems::Center,
                flex_wrap: FlexWrap::Wrap,
                display: Display::None,
                margin: UiRect::top(Val::Px(4.0)),
                ..default()
            },
        ))
        .with_children(|row| {
            for i in 0..ICON_SLOTS {
                row.spawn((
                    ItemLinkIconTile(i),
                    Button,
                    icon_tile_node(ItemQuality::Common),
                    BackgroundColor(Color::srgb(0.08, 0.07, 0.10)),
                    BorderColor::all(Color::WHITE),
                    icon_shadow(ItemQuality::Common),
                    icon_outline(ItemQuality::Common),
                ))
                .with_children(|tile| {
                    let (node, bg, rot) = emblem_bundle(10.0);
                    tile.spawn((ItemLinkIconGlyph(i), node, bg, rot));
                });
            }
            row.spawn((
                ItemLinkButton,
                Button,
                Node {
                    padding: UiRect::axes(Val::Px(8.0), Val::Px(3.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(crate::ui_kit::TITLE_BTN_BG),
                BorderColor::all(crate::ui_kit::TITLE_BORDER),
            ))
            .with_children(|btn| {
                btn.spawn((
                    Text::new(LINK_BUTTON),
                    crate::ui_kit::font(crate::ui_kit::TYPE_SMALL),
                    TextColor(Color::srgb(0.95, 0.92, 0.82)),
                ));
            });
        })
        .id();
    commands.entity(gear_parent).add_child(row);

    let icon = commands
        .spawn((
            ConfirmItemIcon,
            icon_tile_node(ItemQuality::Common),
            BackgroundColor(Color::srgb(0.08, 0.07, 0.10)),
            BorderColor::all(Color::WHITE),
            icon_shadow(ItemQuality::Common),
            icon_outline(ItemQuality::Common),
        ))
        .with_children(|tile| {
            let (node, bg, rot) = emblem_bundle(10.0);
            tile.spawn((ConfirmItemIconGlyph, node, bg, rot));
        })
        .id();
    let text_col = commands
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(2.0),
            flex_grow: 1.0,
            ..default()
        })
        .id();
    let look_row = commands
        .spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            column_gap: Val::Px(6.0),
            align_items: AlignItems::Center,
            ..default()
        })
        .id();
    commands.entity(look_row).add_children(&[icon, text_col]);
    commands.entity(confirm_box).insert_children(0, &[look_row]);
    if let Ok(header) = header.single() {
        commands.entity(text_col).add_child(header);
    }
    commands.entity(text_col).add_child(confirm_body);

    commands.entity(confirm_body).with_children(|body| {
        body.spawn((ConfirmPrefixSpan, TextSpan::new(""), crate::ui_kit::font(crate::ui_kit::TYPE_HINT), TextColor(Color::srgb(0.95, 0.93, 0.88))));
        body.spawn((ConfirmLinkSpan, TextSpan::new(""), crate::ui_kit::font(crate::ui_kit::TYPE_HINT), TextColor(Color::WHITE)));
        body.spawn((ConfirmSuffixSpan, TextSpan::new(""), crate::ui_kit::font(crate::ui_kit::TYPE_HINT), TextColor(Color::srgb(0.95, 0.93, 0.88))));
    });
}

fn sync_inventory_icons(
    inv: Res<crate::human_inventory::HumanInventory>,
    finds: Option<Res<crate::loot_drops::FoundFinds>>,
    crafted: Option<Res<crate::forge::CraftedGear>>,
    plus: Option<Res<LootPlusState>>,
    mut row: IconRowNode,
    mut tiles: IconTileQ,
    mut glyphs: Query<(&ItemLinkIconGlyph, &mut BackgroundColor)>,
) {
    let items = held_link_items(finds.as_deref(), crafted.as_deref(), plus.as_deref());
    let show = inv.open && !items.is_empty();
    for mut node in &mut row {
        node.display = if show { Display::Flex } else { Display::None };
    }
    for (tile, mut node, mut border, mut shadow, mut outline) in &mut tiles {
        if let Some(item) = items.get(tile.0).filter(|_| show) {
            node.display = Display::Flex;
            node.border = UiRect::all(Val::Px(item.quality.border_px()));
            *border = BorderColor::all(item.quality.color());
            *shadow = icon_shadow(item.quality);
            *outline = icon_outline(item.quality);
        } else {
            node.display = Display::None;
        }
    }
    for (glyph, mut color) in &mut glyphs {
        if let Some(item) = items.get(glyph.0) {
            *color = BackgroundColor(item.quality.color());
        }
    }
}

fn handle_item_link_input(
    keys: Res<ButtonInput<KeyCode>>,
    inv: Res<crate::human_inventory::HumanInventory>,
    items_src: LinkItems,
    mut log: ResMut<ItemLinkLog>,
    tiles: Query<&ItemLinkIconTile, Added<bevy::ui::Pressed>>,
    link_btn: Query<(), (Added<bevy::ui::Pressed>, With<ItemLinkButton>)>,
    lines: Query<&ItemLinkLogLine, Added<bevy::ui::Pressed>>,
) {
    let items = held_link_items(items_src.finds.as_deref(), items_src.crafted.as_deref(), items_src.plus.as_deref());
    let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    if inv.open && keys.just_pressed(KeyCode::Digit8) {
        if let Some(item) = log.inspected.clone().or_else(|| items.first().cloned()) {
            post_item_link(&mut log, item);
        }
    }
    if inv.open {
        for tile in &tiles {
            let Some(item) = items.get(tile.0).cloned() else { continue };
            if shift {
                post_item_link(&mut log, item);
            } else {
                log.inspected = Some(item);
            }
        }
        if !link_btn.is_empty() {
            if let Some(item) = log.inspected.clone().or_else(|| items.first().cloned()) {
                post_item_link(&mut log, item);
            }
        }
    }
    for line in &lines {
        inspect_item_link(&mut log, line.0);
    }
}


#[derive(bevy::ecs::system::SystemParam)]
struct LinkEmblems<'w, 's> {
    log: Query<'w, 's, (&'static ItemLinkLogEmblem, &'static mut BackgroundColor)>,
    tip: Query<'w, 's, &'static mut BackgroundColor, (With<ItemLinkTipEmblem>, Without<ItemLinkLogEmblem>)>,
    tip_text: Query<'w, 's, (&'static mut Text, &'static mut TextColor), With<ItemLinkTipText>>,
    tip_icon: TipIconQ<'w, 's>,
    log_icon: LogIconQ<'w, 's>,
}

fn sync_link_log(
    log: Res<ItemLinkLog>,
    mut root: LogRootQ,
    mut lines: LogLineQ,
    mut texts: LogTextQ,
    mut tip_root: TipRootQ,
    mut emblems: LinkEmblems,
) {
    let show_log = !log.rows.is_empty();
    for (mut node, mut vis) in &mut root {
        node.display = if show_log { Display::Flex } else { Display::None };
        *vis = if show_log { Visibility::Visible } else { Visibility::Hidden };
    }
    for (line, mut node, children) in &mut lines {
        let item = log.rows.get(line.0);
        node.display = if item.is_some() { Display::Flex } else { Display::None };
        let Some(item) = item else { continue };
        for child in children.iter() {
            if let Ok((mut text, mut color)) = texts.get_mut(child) {
                let want = item.link_text();
                if text.as_str() != want {
                    **text = want;
                }
                *color = TextColor(item.quality.color());
            }
        }
    }
    for (icon, mut node, mut border, mut shadow, mut outline) in &mut emblems.log_icon {
        if let Some(item) = log.rows.get(icon.0) {
            node.border = UiRect::all(Val::Px(item.quality.border_px()));
            *border = BorderColor::all(quality_visual(item.quality).border_color);
            *shadow = icon_shadow(item.quality);
            *outline = icon_outline(item.quality);
        }
    }
    for (emblem, mut bg) in &mut emblems.log {
        if let Some(item) = log.rows.get(emblem.0) {
            *bg = BackgroundColor(item.quality.color());
        }
    }
    let tip = log.inspected.as_ref();
    for (mut node, mut vis) in &mut tip_root {
        node.display = if tip.is_some() { Display::Flex } else { Display::None };
        *vis = if tip.is_some() { Visibility::Visible } else { Visibility::Hidden };
    }
    if let Some(item) = tip {
        for (mut text, mut color) in &mut emblems.tip_text {
            let want = format!("{}
{}", item.link_text(), item.quality.label());
            if text.as_str() != want {
                **text = want;
            }
            *color = TextColor(item.quality.color());
        }
        for (mut border, mut shadow, mut node, mut outline) in &mut emblems.tip_icon {
            *border = BorderColor::all(item.quality.color());
            *shadow = icon_shadow(item.quality);
            *outline = icon_outline(item.quality);
            node.border = UiRect::all(Val::Px(item.quality.border_px()));
        }
        for mut bg in &mut emblems.tip {
            *bg = BackgroundColor(item.quality.color());
        }
    }
}

fn sync_confirm_item_look(
    confirm: Res<crate::salvage::SalvageConfirmState>,
    mut icon: ConfirmIconQ,
    mut glyph: Query<&mut BackgroundColor, With<ConfirmItemIconGlyph>>,
    mut prefix: ConfirmPrefixQ,
    mut link: ConfirmLinkQ,
    mut suffix: ConfirmSuffixQ,
    mut body: Query<&mut Text, With<crate::human_inventory::InventorySalvageConfirmBody>>,
) {
    use crate::salvage::{salvage_yield, SalvagePromptStage};
    let staged = match &confirm.stage {
        SalvagePromptStage::Idle => None,
        SalvagePromptStage::Step1(t) => Some((t, false)),
        SalvagePromptStage::Step2HighQuality(t) => Some((t, true)),
    };
    let Some((target, step2)) = staged else {
        for (mut node, _, _, _) in &mut icon {
            node.display = Display::None;
        }
        return;
    };
    let quality = quality_of_target(target);
    let link_text = bracketed_item_link(&target.display_name());
    let (pre, suf) = if step2 {
        ("Destroy ".to_string(), format!(" permanently for {}?", salvage_yield(target).summary()))
    } else {
        ("Salvage ".to_string(), format!(" → {}?", salvage_yield(target).summary()))
    };
    for mut text in &mut body {
        if !text.as_str().is_empty() {
            **text = String::new();
        }
    }
    for mut span in &mut prefix {
        if span.0 != pre {
            span.0 = pre.clone();
        }
    }
    for (mut span, mut color) in &mut link {
        if span.0 != link_text {
            span.0 = link_text.clone();
        }
        *color = TextColor(quality.color());
    }
    for mut span in &mut suffix {
        if span.0 != suf {
            span.0 = suf.clone();
        }
    }
    for (mut node, mut border, mut shadow, mut outline) in &mut icon {
        node.display = Display::Flex;
        node.border = UiRect::all(Val::Px(quality.border_px()));
        *border = BorderColor::all(quality.color());
        *shadow = icon_shadow(quality);
        *outline = icon_outline(quality);
    }
    for mut color in &mut glyph {
        *color = BackgroundColor(quality.color());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ilw1_bracketed_item_link_and_quality_colours() {
        assert_eq!(bracketed_item_link("Plain Blade +1"), "[Plain Blade +1]");
        assert_eq!(bracketed_item_link("Forged Blade +3"), "[Forged Blade +3]");
        assert_eq!(ItemQuality::Common.color(), Color::srgb(0.95, 0.95, 0.95));
        assert_eq!(ItemQuality::Uncommon.color(), Color::srgb(0.12, 1.0, 0.0));
        assert_eq!(ItemQuality::Rare.color(), Color::srgb(0.45, 0.76, 1.0));
        assert_eq!(ItemQuality::Epic.color(), Color::srgb(0.85, 0.60, 1.0));
        assert_eq!(quality_of_target(&SalvageTarget::PlusDrop(1)), ItemQuality::Common);
        assert_eq!(quality_of_target(&SalvageTarget::PlusDrop(2)), ItemQuality::Uncommon);
        assert_eq!(
            quality_of_target(&SalvageTarget::Crafted { name: "Forged Blade".into(), temper: 3, equipped: false }),
            ItemQuality::Rare
        );
        assert_eq!(
            quality_of_target(&SalvageTarget::NamedFind { name: "Find".into(), temper: 1, shown_temper: 1, equipped: false }),
            ItemQuality::Epic
        );
    }

    #[test]
    fn ilw1_icon_border_and_glow_scale_with_quality() {
        let tiers = [ItemQuality::Common, ItemQuality::Uncommon, ItemQuality::Rare, ItemQuality::Epic];
        for pair in tiers.windows(2) {
            assert!(pair[1].border_px() > pair[0].border_px());
            assert!(pair[1].glow_blur_px() > pair[0].glow_blur_px());
            assert!(pair[1].glow_spread_px() >= pair[0].glow_spread_px());
        }
        let shadow = icon_shadow(ItemQuality::Epic);
        assert_eq!(shadow.0.len(), 2);
        assert_eq!(shadow.0[1].blur_radius, Val::Px(ItemQuality::Epic.glow_blur_px() * 1.4));
    }

    #[test]
    fn ilw1_link_from_inventory_posts_and_inspects() {
        let plus = LootPlusState { plus2_drops: 1, ..LootPlusState::default() };
        let items = held_link_items(None, None, Some(&plus));
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].link_text(), "[Plain Blade +2]");
        assert_eq!(items[0].quality, ItemQuality::Uncommon);
        let mut log = ItemLinkLog::default();
        post_item_link(&mut log, items[0].clone());
        assert_eq!(log.rows.len(), 1);
        let seen = inspect_item_link(&mut log, 0).expect("inspect");
        assert_eq!(seen.link_text(), "[Plain Blade +2]");
        assert_eq!(log.inspected.as_ref().map(|i| i.link_text()), Some("[Plain Blade +2]".into()));
    }

    #[test]
    fn ilw1_confirmation_references_use_brackets_on_both_steps() {
        let target = SalvageTarget::PlusDrop(2);
        let link = bracketed_item_link(&target.display_name());
        assert_eq!(link, "[Plain Blade +2]");
        let step1 = format!("Salvage {link} → {}?", crate::salvage::salvage_yield(&target).summary());
        let step2 = format!("Destroy {link} permanently for {}?", crate::salvage::salvage_yield(&target).summary());
        assert!(step1.contains("[Plain Blade +2]"));
        assert!(step2.contains("[Plain Blade +2]"));
        assert_eq!(quality_of_target(&target), ItemQuality::Uncommon);
        // Prompt helpers themselves now carry the brackets.
        assert!(crate::salvage::step1_prompt_line(&target).contains("[Plain Blade +2]"));
        assert!(crate::salvage::step2_prompt_line(&target).contains("[Plain Blade +2]"));
    }

    const ILG1_TIERS: [ItemQuality; 4] =
        [ItemQuality::Common, ItemQuality::Uncommon, ItemQuality::Rare, ItemQuality::Epic];

    #[test]
    fn ilg1_format_item_link_base_and_tempered() {
        assert_eq!(format_item_link("Forged Blade", 0), "[Forged Blade]");
        assert_eq!(format_item_link("Forged Blade", 3), "[Forged Blade +3]");
        assert_eq!(format_item_link("Plain Blade", 1), "[Plain Blade +1]");
        assert_eq!(format_item_link("Neighbour's Mend Spindle", 0), "[Neighbour's Mend Spindle]");
        // Temper is capped at the Temper +9 track.
        assert_eq!(format_item_link("Forged Blade", 200), format!("[Forged Blade +{}]", crate::loot_plus::TEMPER_MAX));
    }

    #[test]
    fn ilg1_quality_visuals_distinct_and_glow_escalates() {
        let vis: Vec<QualityVisual> = ILG1_TIERS.iter().map(|q| quality_visual(*q)).collect();
        for i in 0..vis.len() {
            for j in (i + 1)..vis.len() {
                assert_ne!(vis[i].text_color, vis[j].text_color);
                assert_ne!(vis[i].border_color, vis[j].border_color);
                assert_ne!(vis[i].glow_color, vis[j].glow_color);
            }
            assert_eq!(vis[i].text_color, vis[i].border_color, "link text matches icon border");
            assert_eq!(vis[i].icon_bg, ICON_BG);
        }
        for pair in ILG1_TIERS.windows(2) {
            assert!(pair[1].glow_alpha() > pair[0].glow_alpha());
            assert!(pair[1].glow_blur_px() > pair[0].glow_blur_px());
            assert!(pair[1].border_px() > pair[0].border_px());
            assert!(pair[1].ring_px() >= pair[0].ring_px());
            let a = icon_shadow(pair[0]);
            let b = icon_shadow(pair[1]);
            assert_eq!((a.0.len(), b.0.len()), (2, 2));
            assert_eq!(a.0[1].blur_radius, Val::Px(pair[0].glow_blur_px() * 1.4));
            assert_eq!(b.0[1].blur_radius, Val::Px(pair[1].glow_blur_px() * 1.4));
        }
        let ring = icon_outline(ItemQuality::Epic);
        assert_eq!(ring.width, Val::Px(ItemQuality::Epic.ring_px()));
        assert_eq!(ring.offset, Val::Px(1.0));
    }

    #[test]
    fn ilg1_link_text_contrast_is_legible_on_every_surface() {
        let surfaces = [
            Color::srgb(0.04, 0.03, 0.07),
            crate::salvage::STEP1_BG,
            crate::salvage::STEP2_BG,
            Color::srgb(0.05, 0.04, 0.08),
        ];
        for q in ILG1_TIERS {
            for bg in surfaces {
                let ratio = contrast_ratio(quality_visual(q).text_color, bg);
                assert!(ratio >= 4.5, "{} contrast {ratio} on {bg:?}", q.label());
            }
        }
        // The earlier Rare blue fell below 4.5 on the confirmations.
        assert!(contrast_ratio(Color::srgb(0.0, 0.44, 0.87), crate::salvage::STEP2_BG) < 4.5);
    }

    fn ilg1_app() -> App {
        let bind = { let _env = crate::test_env::lock(); crate::lived_hour_bind::LivedHourBind::default() };
        let mut app = App::new();
        app.add_plugins((
            bevy::MinimalPlugins,
            bevy::input::InputPlugin,
            crate::human_inventory::HumanInventoryPlugin,
            ItemLinkPlugin,
        ))
        .insert_resource(bind)
        .init_resource::<crate::first_harvest_epiphany::FirstHarvestEpiphany>()
        .init_resource::<crate::human_soft_panels::HumanSoftPanels>()
        .init_resource::<crate::rbe_allocate_choice::RbeAllocateChoice>()
        .init_resource::<crate::harvest_feel::SoftRbePool>()
        .init_resource::<crate::title_screen::HouseLabel>()
        .init_resource::<crate::loot_drops::FoundFinds>();
        crate::test_env::single_thread(&mut app);
        let mut finds = crate::loot_drops::FoundFinds::default();
        finds.names.push("Neighbour's Mend Spindle");
        app.insert_resource(finds);
        let mut gear = crate::forge::CraftedGear::default();
        gear.add(crate::forge::FORGED_BLADE);
        app.insert_resource(gear);
        app.insert_resource(LootPlusState { plus1_drops: 1, plus2_drops: 1, ..Default::default() });
        app.world_mut().resource_mut::<crate::human_inventory::HumanInventory>().open = true;
        app.update();
        app.update();
        app
    }

    fn ilg1_icon_look(app: &App, e: Entity) -> (Display, BorderColor, usize, Outline) {
        let w = app.world();
        let n = w.get::<Node>(e).unwrap();
        (n.display, *w.get::<BorderColor>(e).unwrap(), w.get::<BoxShadow>(e).unwrap().0.len(), *w.get::<Outline>(e).unwrap())
    }

    #[test]
    fn ilg1_linking_item_into_feed_shows_quality_icon_and_inspects() {
        let mut app = ilg1_app();
        let items = held_link_items(
            app.world().get_resource::<crate::loot_drops::FoundFinds>(),
            app.world().get_resource::<crate::forge::CraftedGear>(),
            app.world().get_resource::<LootPlusState>(),
        );
        assert!(items.len() >= 3, "{items:?}");
        // Shift-click each Inventory icon tile to post it to the Item links feed.
        for i in 0..items.len() {
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::ShiftLeft);
            let tile = {
                let w = app.world_mut();
                w.query::<(Entity, &ItemLinkIconTile)>().iter(w).find(|(_, t)| t.0 == i).map(|(e, _)| e).unwrap()
            };
            app.world_mut().entity_mut(tile).insert(bevy::ui::Pressed);
            app.update();
            app.world_mut().entity_mut(tile).remove::<bevy::ui::Pressed>();
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().release(KeyCode::ShiftLeft);
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().clear();
            app.update();
        }
        let rows = app.world().resource::<ItemLinkLog>().rows.clone();
        assert_eq!(rows.len(), items.len());
        for (i, item) in rows.iter().enumerate() {
            let line = {
                let w = app.world_mut();
                w.query::<(Entity, &ItemLinkLogLine)>().iter(w).find(|(_, l)| l.0 == i).map(|(e, _)| e).unwrap()
            };
            assert_eq!(app.world().get::<Node>(line).unwrap().display, Display::Flex);
            let kids: Vec<Entity> = app.world().get::<Children>(line).unwrap().iter().collect();
            let text = kids.iter().find_map(|k| app.world().get::<Text>(*k).map(|t| (t.0.clone(), app.world().get::<TextColor>(*k).unwrap().0))).unwrap();
            assert_eq!(text.0, item.link_text());
            assert!(text.0.starts_with('[') && text.0.ends_with(']'));
            assert_eq!(text.1, item.quality.color());
            let icon = kids.iter().copied().find(|k| app.world().get::<ItemLinkLogIcon>(*k).is_some()).expect("log icon");
            let (_, border, layers, ring) = ilg1_icon_look(&app, icon);
            assert_eq!(border, BorderColor::all(item.quality.color()), "log icon border follows quality");
            assert_eq!(layers, 2);
            assert_eq!(ring.width, Val::Px(item.quality.ring_px()));
            assert_eq!(app.world().get::<Node>(icon).unwrap().border, UiRect::all(Val::Px(item.quality.border_px())));
        }
        // Clicking a posted link opens the inspect preview.
        let line0 = {
            let w = app.world_mut();
            w.query::<(Entity, &ItemLinkLogLine)>().iter(w).find(|(_, l)| l.0 == 0).map(|(e, _)| e).unwrap()
        };
        app.world_mut().entity_mut(line0).insert(bevy::ui::Pressed);
        app.update();
        app.world_mut().entity_mut(line0).remove::<bevy::ui::Pressed>();
        app.update();
        let seen = app.world().resource::<ItemLinkLog>().inspected.clone().expect("inspected");
        assert_eq!(seen, rows[0]);
        let tip = {
            let w = app.world_mut();
            w.query_filtered::<Entity, With<ItemLinkTipIcon>>().single(w).unwrap()
        };
        let (_, border, layers, _) = ilg1_icon_look(&app, tip);
        assert_eq!(border, BorderColor::all(seen.quality.color()));
        assert_eq!(layers, 2);
        let tip_text = {
            let w = app.world_mut();
            w.query_filtered::<&Text, With<ItemLinkTipText>>().single(w).unwrap().0.clone()
        };
        assert!(tip_text.starts_with(&seen.link_text()), "{tip_text}");
    }

    fn ilg1_check_confirm(app: &mut App, target: &SalvageTarget) {
        let quality = quality_of_target(target);
        let icon = {
            let w = app.world_mut();
            w.query_filtered::<Entity, With<ConfirmItemIcon>>().single(w).unwrap()
        };
        let (display, border, layers, ring) = ilg1_icon_look(app, icon);
        assert_eq!(display, Display::Flex, "confirm icon visible");
        assert_eq!(border, BorderColor::all(quality.color()));
        assert_eq!(layers, 2, "confirm icon glows");
        assert_eq!(ring, icon_outline(quality));
        let (span, color) = {
            let w = app.world_mut();
            let (s, c) = w.query_filtered::<(&TextSpan, &TextColor), With<ConfirmLinkSpan>>().single(w).unwrap();
            (s.0.clone(), c.0)
        };
        assert_eq!(span, bracketed_item_link(&target.display_name()));
        assert_eq!(color, quality.color());
    }

    #[test]
    fn ilg1_salvage_confirm_windows_show_glowing_icon_and_bracketed_link() {
        let mut app = ilg1_app();
        let step1 = SalvageTarget::Crafted { name: crate::forge::FORGED_BLADE.to_string(), temper: 3, equipped: false };
        app.world_mut().resource_mut::<crate::salvage::SalvageConfirmState>().stage =
            crate::salvage::SalvagePromptStage::Step1(step1.clone());
        app.update();
        ilg1_check_confirm(&mut app, &step1);
        assert_eq!(quality_of_target(&step1), ItemQuality::Rare);

        app.world_mut().resource_mut::<crate::salvage::SalvageConfirmState>().stage =
            crate::salvage::SalvagePromptStage::Step2HighQuality(step1.clone());
        app.update();
        ilg1_check_confirm(&mut app, &step1);

        let named = SalvageTarget::NamedFind { name: "Neighbour's Mend Spindle".into(), temper: 1, shown_temper: 0, equipped: false };
        app.world_mut().resource_mut::<crate::salvage::SalvageConfirmState>().stage =
            crate::salvage::SalvagePromptStage::Step2HighQuality(named.clone());
        app.update();
        ilg1_check_confirm(&mut app, &named);
        assert_eq!(quality_of_target(&named), ItemQuality::Epic);

        let plus = SalvageTarget::PlusDrop(1);
        app.world_mut().resource_mut::<crate::salvage::SalvageConfirmState>().stage =
            crate::salvage::SalvagePromptStage::Step1(plus.clone());
        app.update();
        ilg1_check_confirm(&mut app, &plus);
    }

}
