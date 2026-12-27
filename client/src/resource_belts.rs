//! RESOURCE-BELTS-1: biome-logical, strategic resource belts on the World Map.
//!
//! Sherif's rulings: resources spawn in biome-logical habitats (t3387u) and are
//! placed as strategic belts that drive settlement siting and supply lines
//! (t3544u). Names stay inside Powrush Lore Canon (t3495u): places are
//! Sanctuary, Heartwood and Depths, and belt labels use existing map words
//! (Ore Vein, Forest groves, Moat water, Rocky rim).
//!
//! Ore belts follow ore_vein vein spots. Depths has no mineable ore
//! (vein_spots for Depths is empty; its crystals are tended lantern veins),
//! so Depths carries no ore-seam belts. Markers stay hidden on unexplored
//! World Map fog, the same rule as World Map landmarks.
//!
//! The World Map (Y / click minimap) gains a Resource Belts toggle. It starts
//! OFF so the default map stays uncluttered. When ON, colour-coded geometric
//! Node markers (no font glyphs) mark each belt, and a dark legend card
//! explains belt type, habitat and supply value.

use bevy::prelude::*;
use bevy::ui::{FocusPolicy, Pressed};
use bevy::ui::UiTransform;
use bevy::ui_widgets::Button;
use shared::hex_travel::PlaceId;

use crate::map_minimap::{terrain_at, MapState, MapView, Terrain, WorldCloseBtn, WorldMapFog};
use crate::ore_vein::vein_spots;
use crate::ui_kit;

/// Density tier, Cities: Skylines / WoW style.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BeltDensity {
    Sparse,
    Rich,
    StrategicBelt,
}

impl BeltDensity {
    pub fn label(self) -> &'static str {
        match self {
            Self::Sparse => "Sparse",
            Self::Rich => "Rich",
            Self::StrategicBelt => "Strategic Belt",
        }
    }
}

/// Ground a belt is anchored to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BeltHabitat {
    RockyRidge,
    HighlandSlope,
    SubmergedShelf,
    ForestCanopy,
    ShadedGlade,
}

impl BeltHabitat {
    pub fn label(self) -> &'static str {
        match self {
            Self::RockyRidge => "Rocky ridge",
            Self::HighlandSlope => "Highland slope",
            Self::SubmergedShelf => "Submerged shelf",
            Self::ForestCanopy => "Forest canopy",
            Self::ShadedGlade => "Shaded glade",
        }
    }

    pub fn is_ore_ground(self) -> bool {
        matches!(
            self,
            Self::RockyRidge | Self::HighlandSlope | Self::SubmergedShelf
        )
    }

    pub fn is_forest_ground(self) -> bool {
        matches!(self, Self::ForestCanopy | Self::ShadedGlade)
    }
}

/// What the belt yields.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BeltKind {
    OreSeam,
    HerbGrove,
    TimberGrove,
}

impl BeltKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::OreSeam => "Ore seam",
            Self::HerbGrove => "Herb and fungi grove",
            Self::TimberGrove => "Timber grove",
        }
    }
}

/// One deterministic resource belt.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResourceBelt {
    pub place: PlaceId,
    pub kind: BeltKind,
    pub habitat: BeltHabitat,
    pub density: BeltDensity,
    /// World (x, z) centre.
    pub center: [f32; 2],
    /// Radius in metres.
    pub radius: f32,
    /// Why a guild or settlement would site an outpost or supply route here.
    pub supply_note: &'static str,
}

impl ResourceBelt {
    /// Habitat rule: ore on rock, highland or submerged shelf; herbs, fungi
    /// and timber in forest canopy or shaded glade.
    pub fn habitat_fits(self) -> bool {
        match self.kind {
            BeltKind::OreSeam => self.habitat.is_ore_ground(),
            BeltKind::HerbGrove | BeltKind::TimberGrove => self.habitat.is_forest_ground(),
        }
    }

    /// Ground under the belt centre matches its habitat, checked against
    /// that realm's own layout rather than Sanctuary's painter alone.
    pub fn terrain_fits(self) -> bool {
        match self.place {
            PlaceId::Sanctuary => sanctuary_terrain_fits(self),
            PlaceId::Heartwood => heartwood_terrain_fits(self),
            // Depths is one wet-stone landing with no mineable ore and no
            // authored groves, so no Depths belt can fit.
            PlaceId::Depths | PlaceId::TheWell | PlaceId::Taun | PlaceId::BroodSpire | PlaceId::StalactiteCity => false,
        }
    }
}


fn near(center: [f32; 2], spots: &[[f32; 2]], radius: f32) -> bool {
    spots.iter().any(|s| {
        let dx = center[0] - s[0];
        let dz = center[1] - s[1];
        (dx * dx + dz * dz).sqrt() <= radius
    })
}

fn sanctuary_terrain_fits(b: ResourceBelt) -> bool {
    let t = terrain_at(b.center[0], b.center[1]);
    match b.habitat {
        BeltHabitat::RockyRidge | BeltHabitat::HighlandSlope => t == Terrain::Rock,
        BeltHabitat::SubmergedShelf => t == Terrain::Water,
        BeltHabitat::ForestCanopy | BeltHabitat::ShadedGlade => t == Terrain::Forest,
    }
}

/// Heartwood is Verdant Heartwood canopy. Ore sits on its own yard vein
/// spots, not on Sanctuary's rocky rim. Groves sit on canopy or shaded
/// glade, off the pond, the lamp disk and the vein rocks.
fn heartwood_terrain_fits(b: ResourceBelt) -> bool {
    let [x, z] = b.center;
    match b.habitat {
        BeltHabitat::RockyRidge | BeltHabitat::HighlandSlope => {
            near(b.center, vein_spots(PlaceId::Heartwood), 2.5)
        }
        BeltHabitat::SubmergedShelf => shared::heartwood_lamp::in_disk(
            x,
            z,
            shared::heartwood_lamp::WATER_POND_CENTER,
            shared::heartwood_lamp::WATER_POND_RADIUS,
        ),
        BeltHabitat::ForestCanopy | BeltHabitat::ShadedGlade => {
            let on_pond = shared::heartwood_lamp::in_disk(
                x,
                z,
                shared::heartwood_lamp::WATER_POND_CENTER,
                shared::heartwood_lamp::WATER_POND_RADIUS,
            );
            let on_lamp = shared::heartwood_lamp::in_disk(
                x,
                z,
                shared::heartwood_lamp::LAMP_DISK_CENTER,
                shared::heartwood_lamp::LAMP_DISK_RADIUS,
            );
            let on_vein = near(b.center, vein_spots(PlaceId::Heartwood), 2.5);
            !on_pond && !on_lamp && !on_vein
        }
    }
}

/// A belt marker draws only while the overlay is on, the World Map is
/// open, the belt belongs to the current place, and its cell is revealed.
/// Unexplored fog hides the belt, matching World Map landmarks.
pub fn belt_marker_visible(
    world_open: bool,
    overlay_on: bool,
    place: PlaceId,
    belt: &ResourceBelt,
    fog: &WorldMapFog,
) -> bool {
    world_open
        && overlay_on
        && belt.place == place
        && fog.is_revealed(belt.center[0], belt.center[1])
}

const fn belt(
    place: PlaceId,
    kind: BeltKind,
    habitat: BeltHabitat,
    density: BeltDensity,
    center: [f32; 2],
    radius: f32,
    supply_note: &'static str,
) -> ResourceBelt {
    ResourceBelt {
        place,
        kind,
        habitat,
        density,
        center,
        radius,
        supply_note,
    }
}

/// Authored belts. Centres follow the live Sanctuary layout the World Map paints:
/// rocky court rim (veins at +/-34 on x and 34 on z), forest ring between the
/// court (42 m) and the moat (48 m), and the moat shelf (48-66 m).
pub const RESOURCE_BELTS: &[ResourceBelt] = &[
    belt(
        PlaceId::Sanctuary,
        BeltKind::OreSeam,
        BeltHabitat::RockyRidge,
        BeltDensity::Rich,
        [34.0, 0.0],
        5.0,
        "East rocky rim: ore for the forge, short haul to the yard",
    ),
    belt(
        PlaceId::Sanctuary,
        BeltKind::OreSeam,
        BeltHabitat::RockyRidge,
        BeltDensity::Rich,
        [-34.0, 0.0],
        5.0,
        "West rocky rim: ore seam facing the supply road",
    ),
    belt(
        PlaceId::Sanctuary,
        BeltKind::OreSeam,
        BeltHabitat::HighlandSlope,
        BeltDensity::StrategicBelt,
        [0.0, 34.0],
        5.5,
        "North highland slope: strategic belt where ore meets the forest road",
    ),
    belt(
        PlaceId::Sanctuary,
        BeltKind::OreSeam,
        BeltHabitat::SubmergedShelf,
        BeltDensity::Sparse,
        [0.0, -56.0],
        6.0,
        "South moat shelf: sparse submerged seam, reached by the shore route",
    ),
    belt(
        PlaceId::Sanctuary,
        BeltKind::HerbGrove,
        BeltHabitat::ForestCanopy,
        BeltDensity::Rich,
        [32.0, 32.0],
        4.0,
        "North-east forest canopy: herbs and fungi beside the ore road",
    ),
    belt(
        PlaceId::Sanctuary,
        BeltKind::TimberGrove,
        BeltHabitat::ShadedGlade,
        BeltDensity::Rich,
        [-32.0, 32.0],
        4.0,
        "North-west shaded glade: timber for outposts and supply carts",
    ),
    belt(
        PlaceId::Sanctuary,
        BeltKind::HerbGrove,
        BeltHabitat::ShadedGlade,
        BeltDensity::StrategicBelt,
        [-32.0, -32.0],
        4.0,
        "South-west glade: strategic belt crossing the moat supply line",
    ),
    belt(
        PlaceId::Heartwood,
        BeltKind::TimberGrove,
        BeltHabitat::ForestCanopy,
        BeltDensity::StrategicBelt,
        [32.0, -32.0],
        4.5,
        "Heartwood forest canopy: strategic timber belt for guild stores",
    ),
    belt(
        PlaceId::Heartwood,
        BeltKind::HerbGrove,
        BeltHabitat::ShadedGlade,
        BeltDensity::Rich,
        [-32.0, 32.0],
        4.0,
        "Heartwood shaded glade: rich herbs and fungi",
    ),
    belt(
        PlaceId::Heartwood,
        BeltKind::OreSeam,
        BeltHabitat::RockyRidge,
        BeltDensity::Rich,
        [4.5, -4.0],
        3.0,
        "Heartwood yard vein: ore beside the lamp, short haul to the Lip",
    ),
    belt(
        PlaceId::Heartwood,
        BeltKind::OreSeam,
        BeltHabitat::RockyRidge,
        BeltDensity::Rich,
        [-5.0, -5.0],
        3.0,
        "Heartwood yard vein: ore on the west yard supply path",
    ),
    belt(
        PlaceId::Heartwood,
        BeltKind::OreSeam,
        BeltHabitat::RockyRidge,
        BeltDensity::StrategicBelt,
        [7.0, -9.0],
        3.0,
        "Heartwood yard vein: strategic ore where the supply path leaves the yard",
    ),
];

pub fn belts_for(place: PlaceId) -> impl Iterator<Item = &'static ResourceBelt> {
    RESOURCE_BELTS.iter().filter(move |b| b.place == place)
}

/// Legend rows: belt type, habitat, strategic value.
pub const LEGEND: [(&str, &str); 4] = [
    ("Ore seam", "Rocky ridge, highland slope, submerged shelf"),
    ("Herb and fungi grove", "Forest canopy and shaded glade"),
    ("Timber grove", "Forest canopy and shaded glade"),
    ("Strategic Belt", "Rich corridor for outposts and supply lines"),
];

pub const TOGGLE_LABEL: &str = "Resource Belts";

/// Overlay toggle. OFF by default.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ResourceBeltsOverlay {
    pub on: bool,
}

impl ResourceBeltsOverlay {
    pub fn toggle(&mut self) {
        self.on = !self.on;
    }
}

/// Selected revealed belt shown on the Belt Detail card. None means hidden.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BeltDetail {
    pub selected: Option<usize>,
}

/// Fields shown on the Belt Detail card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BeltDetailFields {
    pub name: &'static str,
    pub tier: &'static str,
    pub habitat: &'static str,
    pub supply_note: &'static str,
}

impl BeltDetail {
    /// Select a belt only when its marker is revealed on the open World Map.
    /// A fogged, hidden, or out-of-range id is rejected and does not fill the card.
    pub fn select(
        &mut self,
        index: usize,
        world_open: bool,
        overlay_on: bool,
        place: PlaceId,
        fog: &WorldMapFog,
    ) -> bool {
        let Some(belt) = RESOURCE_BELTS.get(index) else {
            return false;
        };
        if !belt_marker_visible(world_open, overlay_on, place, belt, fog) {
            return false;
        }
        self.selected = Some(index);
        true
    }

    pub fn clear(&mut self) {
        self.selected = None;
    }

    /// Drop the card when the overlay is off, the World Map is closed, the
    /// place changed, or the selected belt is no longer revealed.
    pub fn clear_if_inactive(
        &mut self,
        world_open: bool,
        overlay_on: bool,
        place: PlaceId,
        fog: &WorldMapFog,
    ) {
        let Some(index) = self.selected else {
            return;
        };
        let keep = RESOURCE_BELTS
            .get(index)
            .is_some_and(|belt| belt_marker_visible(world_open, overlay_on, place, belt, fog));
        if !keep {
            self.selected = None;
        }
    }

    pub fn fields(&self) -> Option<BeltDetailFields> {
        let belt = RESOURCE_BELTS.get(self.selected?)?;
        Some(BeltDetailFields {
            name: belt.kind.label(),
            tier: belt.density.label(),
            habitat: belt.habitat.label(),
            supply_note: belt.supply_note,
        })
    }
}

#[derive(Component)]
struct BeltsToggleBtn;
#[derive(Component)]
struct BeltsToggleLabel;
#[derive(Component)]
struct BeltMarker(usize);
#[derive(Component)]
struct BeltsLegend;
#[derive(Component)]
struct BeltDetailCard;
#[derive(Component)]
struct BeltDetailBadge;
#[derive(Component, Clone, Copy)]
enum BeltDetailLine {
    Name,
    Tier,
    Habitat,
    Note,
}

const ORE: Color = Color::srgb(0.55, 0.78, 1.0);
const HERB: Color = Color::srgb(0.45, 0.95, 0.55);
const TIMBER: Color = Color::srgb(0.95, 0.78, 0.32);
const STRATEGIC: Color = Color::srgb(1.0, 0.42, 0.72);
const LEGEND_BG: Color = Color::srgba(0.03, 0.025, 0.055, 0.94);
const GOLD: Color = Color::srgb(0.86, 0.70, 0.32);
const TEXT: Color = Color::srgb(0.94, 0.92, 0.98);
const TEXT_DIM: Color = Color::srgb(0.78, 0.74, 0.88);

fn marker_color(b: &ResourceBelt) -> Color {
    if b.density == BeltDensity::StrategicBelt {
        return STRATEGIC;
    }
    match b.kind {
        BeltKind::OreSeam => ORE,
        BeltKind::HerbGrove => HERB,
        BeltKind::TimberGrove => TIMBER,
    }
}

pub struct ResourceBeltsPlugin;

impl Plugin for ResourceBeltsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ResourceBeltsOverlay>()
            .init_resource::<BeltDetail>()
            .add_systems(Startup, attach_belts_ui.after(crate::map_minimap::spawn_maps))
            .add_systems(Update, (toggle_belts, select_belt_marker, sync_belts, sync_detail_card).chain());
    }
}

fn attach_belts_ui(
    mut commands: Commands,
    close: Query<Entity, With<WorldCloseBtn>>,
    parents: Query<&ChildOf>,
    view: Query<Entity, With<crate::map_minimap::WorldMapView>>,
    roots: Query<Entity, With<crate::map_minimap::WorldMapRoot>>,
) {
    let Ok(close) = close.single() else { return };
    let Ok(parent) = parents.get(close) else { return };
    let button = commands
        .spawn((
            BeltsToggleBtn,
            Button,
            Node {
                padding: UiRect::axes(Val::Px(10.0), Val::Px(3.0)),
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(5.0)),
                margin: UiRect::left(Val::Px(12.0)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.20, 0.09, 0.32)),
            BorderColor::all(GOLD),
        ))
        .with_children(|b| {
            b.spawn((
                BeltsToggleLabel,
                Text::new(TOGGLE_LABEL),
                ui_kit::font(14.0),
                TextColor(GOLD),
            ));
        })
        .id();
    commands.entity(parent.parent()).insert_children(1, &[button]);

    let Ok(view) = view.single() else { return };
    for (i, b) in RESOURCE_BELTS.iter().enumerate() {
        let uv = MapView::full().project(b.center[0], b.center[1]);
        let size = (b.radius / crate::map_minimap::MAP_HALF) * 500.0;
        let size = size.clamp(14.0, 34.0);
        let diamond = b.kind == BeltKind::OreSeam;
        let mut e = commands.spawn((
            BeltMarker(i),
            Button,
            FocusPolicy::Block,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(uv.x * 100.0),
                top: Val::Percent(uv.y * 100.0),
                width: Val::Px(size),
                height: Val::Px(size),
                margin: UiRect {
                    left: Val::Px(-size / 2.0),
                    top: Val::Px(-size / 2.0),
                    ..default()
                },
                border: UiRect::all(Val::Px(2.0)),
                border_radius: if diamond {
                    BorderRadius::all(Val::Px(2.0))
                } else {
                    BorderRadius::all(Val::Percent(50.0))
                },
                display: Display::None,
                ..default()
            },
            BackgroundColor(marker_color(b).with_alpha(0.55)),
            BorderColor::all(marker_color(b)),
        ));
        if diamond {
            e.insert(UiTransform::from_rotation(Rot2::degrees(45.0)));
        }
        let id = e.id();
        commands.entity(view).add_child(id);
    }

    let Ok(root) = roots.single() else { return };
    commands.entity(root).with_children(|root| {
        root.spawn((
            BeltsLegend,
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(16.0),
                top: Val::Px(372.0),
                width: Val::Px(250.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(6.0),
                padding: UiRect::all(Val::Px(10.0)),
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(6.0)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(LEGEND_BG),
            BorderColor::all(GOLD),
        ))
        .with_children(|card| {
            card.spawn((
                Text::new("RESOURCE BELTS"),
                ui_kit::font(15.0),
                TextColor(GOLD),
            ));
            let swatches = [ORE, HERB, TIMBER, STRATEGIC];
            for (i, (name, detail)) in LEGEND.iter().enumerate() {
                card.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(8.0),
                    align_items: AlignItems::FlexStart,
                    ..default()
                })
                .with_children(|row| {
                    row.spawn((
                        Node {
                            width: Val::Px(14.0),
                            height: Val::Px(14.0),
                            margin: UiRect::top(Val::Px(2.0)),
                            border: UiRect::all(Val::Px(1.5)),
                            border_radius: if i == 0 {
                                BorderRadius::all(Val::Px(2.0))
                            } else {
                                BorderRadius::all(Val::Percent(50.0))
                            },
                            flex_shrink: 0.0,
                            ..default()
                        },
                        BackgroundColor(swatches[i].with_alpha(0.7)),
                        BorderColor::all(swatches[i]),
                    ));
                    row.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        ..default()
                    })
                    .with_children(|col| {
                        col.spawn((Text::new(*name), ui_kit::font(13.0), TextColor(TEXT)));
                        col.spawn((
                            Text::new(*detail),
                            ui_kit::font(11.0),
                            TextColor(TEXT_DIM),
                        ));
                    });
                });
            }
        });
    });

    commands.entity(root).with_children(|root| {
        root.spawn((
            BeltDetailCard,
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(16.0),
                top: Val::Px(548.0),
                width: Val::Px(250.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(4.0),
                padding: UiRect::all(Val::Px(10.0)),
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(6.0)),
                display: Display::Flex,
                ..default()
            },
            BackgroundColor(LEGEND_BG),
            Visibility::Hidden,
            BorderColor::all(GOLD),
        ))
        .with_children(|card| {
            card.spawn((
                Text::new("BELT DETAIL"),
                ui_kit::font(15.0),
                TextColor(GOLD),
            ));
            card.spawn(Node {
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(8.0),
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|row| {
                row.spawn((
                    BeltDetailBadge,
                    UiTransform::IDENTITY,
                    Node {
                        width: Val::Px(14.0),
                        height: Val::Px(14.0),
                        border: UiRect::all(Val::Px(1.5)),
                        border_radius: BorderRadius::all(Val::Px(2.0)),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    BackgroundColor(ORE.with_alpha(0.7)),
                    BorderColor::all(ORE),
                ));
                row.spawn((
                    BeltDetailLine::Name,
                    Text::new(""),
                    ui_kit::font(13.0),
                    TextColor(TEXT),
                ));
            });
            card.spawn((
                BeltDetailLine::Tier,
                Text::new(""),
                ui_kit::font(12.0),
                TextColor(TEXT),
            ));
            card.spawn((
                BeltDetailLine::Habitat,
                Text::new(""),
                ui_kit::font(12.0),
                TextColor(TEXT_DIM),
            ));
            card.spawn((
                BeltDetailLine::Note,
                Text::new(""),
                ui_kit::font(11.0),
                TextColor(TEXT_DIM),
            ));
        });
    });
}


fn select_belt_marker(
    state: Res<MapState>,
    overlay: Res<ResourceBeltsOverlay>,
    fog: Res<WorldMapFog>,
    mut detail: ResMut<BeltDetail>,
    pressed: Query<&BeltMarker, Added<Pressed>>,
) {
    for marker in &pressed {
        detail.select(marker.0, state.world_open, overlay.on, state.place, &fog);
    }
}

fn toggle_belts(
    state: Res<MapState>,
    mut overlay: ResMut<ResourceBeltsOverlay>,
    pressed: Query<(), (Added<Pressed>, With<BeltsToggleBtn>)>,
) {
    if state.world_open && !pressed.is_empty() {
        overlay.toggle();
    }
}



fn sync_belts(
    state: Res<MapState>,
    overlay: Res<ResourceBeltsOverlay>,
    fog: Res<WorldMapFog>,
    mut detail: ResMut<BeltDetail>,
    mut markers: Query<(&BeltMarker, &mut Node), Without<BeltsLegend>>,
    mut legend: Query<&mut Node, (With<BeltsLegend>, Without<BeltMarker>)>,
    mut label: Query<&mut Text, With<BeltsToggleLabel>>,
) {
    detail.clear_if_inactive(state.world_open, overlay.on, state.place, &fog);
    for (marker, mut node) in &mut markers {
        let belt = &RESOURCE_BELTS[marker.0];
        let visible = belt_marker_visible(state.world_open, overlay.on, state.place, belt, &fog);
        node.display = if visible { Display::Flex } else { Display::None };
    }
    for mut node in &mut legend {
        node.display = if state.world_open && overlay.on { Display::Flex } else { Display::None };
    }
    let want = if overlay.on {
        "Resource Belts: On"
    } else {
        TOGGLE_LABEL
    };
    for mut text in &mut label {
        set_text(&mut text, want);
    }
}

fn sync_detail_card(
    state: Res<MapState>,
    overlay: Res<ResourceBeltsOverlay>,
    detail: Res<BeltDetail>,
    mut card: Query<&mut Visibility, With<BeltDetailCard>>,
    mut texts: Query<(&mut Text, &BeltDetailLine)>,
    mut badges: Query<
        (&mut BackgroundColor, &mut BorderColor, &mut Node, &mut UiTransform),
        With<BeltDetailBadge>,
    >,
) {
    let fields = detail.fields();
    let show_card = state.world_open && overlay.on && fields.is_some();
    for mut vis in &mut card {
        *vis = if show_card {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    let Some(fields) = fields else {
        return;
    };
    for (mut text, line) in &mut texts {
        let want = match line {
            BeltDetailLine::Name => fields.name,
            BeltDetailLine::Tier => fields.tier,
            BeltDetailLine::Habitat => fields.habitat,
            BeltDetailLine::Note => fields.supply_note,
        };
        set_text(&mut text, want);
    }
    let Some(index) = detail.selected else {
        return;
    };
    let belt = &RESOURCE_BELTS[index];
    let color = marker_color(belt);
    let diamond = belt.kind == BeltKind::OreSeam;
    for (mut bg, mut border, mut node, mut tf) in &mut badges {
        *bg = BackgroundColor(color.with_alpha(0.7));
        *border = BorderColor::all(color);
        node.border_radius = if diamond {
            BorderRadius::all(Val::Px(2.0))
        } else {
            BorderRadius::all(Val::Percent(50.0))
        };
        tf.rotation = if diamond {
            Rot2::degrees(45.0)
        } else {
            Rot2::IDENTITY
        };
    }
}

fn set_text(text: &mut Text, want: &str) {
    if text.as_str() != want {
        **text = want.to_string();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rb1_ore_only_in_rocky_hilly_or_underwater_habitats() {
        let mut n = 0;
        for b in RESOURCE_BELTS.iter().filter(|b| b.kind == BeltKind::OreSeam) {
            n += 1;
            assert!(b.habitat.is_ore_ground(), "{b:?}");
            assert!(b.habitat_fits());
            assert!(b.terrain_fits(), "ore belt off rock/water: {b:?}");
        }
        assert!(n >= 3);
    }

    #[test]
    fn rb1_herbs_and_timber_only_in_forest_habitats() {
        let mut n = 0;
        for b in RESOURCE_BELTS
            .iter()
            .filter(|b| matches!(b.kind, BeltKind::HerbGrove | BeltKind::TimberGrove))
        {
            n += 1;
            assert!(b.habitat.is_forest_ground(), "{b:?}");
            assert!(b.terrain_fits(), "grove off forest: {b:?}");
        }
        assert!(n >= 3);
    }

    #[test]
    fn rb1_strategic_belts_carry_supply_line_siting_metadata() {
        let strategic: Vec<_> = RESOURCE_BELTS
            .iter()
            .filter(|b| b.density == BeltDensity::StrategicBelt)
            .collect();
        assert!(!strategic.is_empty());
        for b in strategic {
            assert!(!b.supply_note.is_empty());
            let note = b.supply_note.to_ascii_lowercase();
            assert!(
                note.contains("supply") || note.contains("outpost") || note.contains("strategic"),
                "{note}"
            );
        }
        for place in [PlaceId::Sanctuary, PlaceId::Heartwood] {
            assert!(belts_for(place).count() >= 2, "{place:?}");
        }
        assert_eq!(belts_for(PlaceId::Depths).count(), 0);
    }

    #[test]
    fn rb1_overlay_toggle_defaults_off_and_legend_entries_are_complete() {
        let mut overlay = ResourceBeltsOverlay::default();
        assert!(!overlay.on);
        overlay.toggle();
        assert!(overlay.on);
        overlay.toggle();
        assert!(!overlay.on);
        assert_eq!(LEGEND.len(), 4);
        for (name, detail) in LEGEND {
            assert!(!name.is_empty() && !detail.is_empty());
            assert!(name.is_ascii() && detail.is_ascii());
        }
        assert!(TOGGLE_LABEL.is_ascii());
    }

    #[test]
    fn rb1_fogged_belt_cells_stay_hidden_and_revealed_cells_render() {
        let east = RESOURCE_BELTS
            .iter()
            .find(|b| b.place == PlaceId::Sanctuary && b.center == [34.0, 0.0])
            .unwrap();
        let west = RESOURCE_BELTS
            .iter()
            .find(|b| b.place == PlaceId::Sanctuary && b.center == [-34.0, 0.0])
            .unwrap();
        let mut fog = WorldMapFog::default();
        assert!(!fog.is_revealed(east.center[0], east.center[1]));
        assert!(!belt_marker_visible(
            true,
            true,
            PlaceId::Sanctuary,
            east,
            &fog
        ));
        fog.reveal_around(east.center[0], east.center[1]);
        assert!(fog.is_revealed(east.center[0], east.center[1]));
        assert!(belt_marker_visible(
            true,
            true,
            PlaceId::Sanctuary,
            east,
            &fog
        ));
        assert!(!fog.is_revealed(west.center[0], west.center[1]));
        assert!(!belt_marker_visible(
            true,
            true,
            PlaceId::Sanctuary,
            west,
            &fog
        ));
        assert!(!belt_marker_visible(
            true,
            false,
            PlaceId::Sanctuary,
            east,
            &fog
        ));
        assert!(!belt_marker_visible(
            false,
            true,
            PlaceId::Sanctuary,
            east,
            &fog
        ));
    }

    #[test]
    fn rb1_ore_belts_match_real_vein_spots_per_place() {
        for place in [PlaceId::Sanctuary, PlaceId::Heartwood, PlaceId::Depths] {
            let spots = vein_spots(place);
            for b in belts_for(place).filter(|b| b.kind == BeltKind::OreSeam) {
                if b.habitat == BeltHabitat::SubmergedShelf {
                    assert_eq!(place, PlaceId::Sanctuary, "submerged seam only in Sanctuary");
                    continue;
                }
                assert!(
                    spots.contains(&b.center),
                    "ore belt {:?} not on a real vein in {place:?}",
                    b.center
                );
            }
        }
        assert!(vein_spots(PlaceId::Depths).is_empty());
        assert!(belts_for(PlaceId::Depths).all(|b| b.kind != BeltKind::OreSeam));
        assert_eq!(belts_for(PlaceId::Depths).count(), 0);
        let heartwood_ore: Vec<_> = belts_for(PlaceId::Heartwood)
            .filter(|b| b.kind == BeltKind::OreSeam)
            .map(|b| b.center)
            .collect();
        assert_eq!(heartwood_ore, vec![[4.5, -4.0], [-5.0, -5.0], [7.0, -9.0]]);
        for b in RESOURCE_BELTS {
            assert!(b.terrain_fits(), "habitat does not match realm ground: {b:?}");
        }
        let fake = belt(
            PlaceId::Heartwood,
            BeltKind::OreSeam,
            BeltHabitat::RockyRidge,
            BeltDensity::Sparse,
            [34.0, 0.0],
            4.5,
            "not a Heartwood vein",
        );
        assert!(!fake.terrain_fits());
    }

    fn east_index() -> usize {
        RESOURCE_BELTS
            .iter()
            .position(|b| b.place == PlaceId::Sanctuary && b.center == [34.0, 0.0])
            .unwrap()
    }

    fn west_index() -> usize {
        RESOURCE_BELTS
            .iter()
            .position(|b| b.place == PlaceId::Sanctuary && b.center == [-34.0, 0.0])
            .unwrap()
    }

    #[test]
    fn rb2_selecting_revealed_belt_populates_detail_card_fields() {
        let east = east_index();
        let belt = RESOURCE_BELTS[east];
        let mut fog = WorldMapFog::default();
        fog.reveal_around(belt.center[0], belt.center[1]);
        let mut detail = BeltDetail::default();
        assert!(detail.select(east, true, true, PlaceId::Sanctuary, &fog));
        let fields = detail.fields().expect("detail fields");
        assert_eq!(fields.name, belt.kind.label());
        assert_eq!(fields.tier, belt.density.label());
        assert_eq!(fields.habitat, belt.habitat.label());
        assert_eq!(fields.supply_note, belt.supply_note);
        assert!(!fields.name.is_empty());
        assert!(!fields.supply_note.is_empty());
        assert!(fields.name.is_ascii() && fields.tier.is_ascii());
        assert!(fields.habitat.is_ascii() && fields.supply_note.is_ascii());
    }

    #[test]
    fn rb2_selecting_fogged_belt_is_rejected() {
        let east = east_index();
        let west = west_index();
        let mut fog = WorldMapFog::default();
        fog.reveal_around(RESOURCE_BELTS[east].center[0], RESOURCE_BELTS[east].center[1]);
        let mut detail = BeltDetail::default();
        assert!(detail.select(east, true, true, PlaceId::Sanctuary, &fog));
        assert!(!fog.is_revealed(
            RESOURCE_BELTS[west].center[0],
            RESOURCE_BELTS[west].center[1]
        ));
        assert!(!detail.select(west, true, true, PlaceId::Sanctuary, &fog));
        assert_eq!(detail.selected, Some(east));
        let mut hidden = BeltDetail::default();
        assert!(!hidden.select(west, true, true, PlaceId::Sanctuary, &fog));
        assert_eq!(hidden.selected, None);
        assert!(hidden.fields().is_none());
        assert!(!hidden.select(RESOURCE_BELTS.len() + 3, true, true, PlaceId::Sanctuary, &fog));
        assert!(hidden.fields().is_none());
    }

    #[test]
    fn rb2_overlay_off_or_world_map_closed_clears_detail_card() {
        let east = east_index();
        let belt = RESOURCE_BELTS[east];
        let mut fog = WorldMapFog::default();
        fog.reveal_around(belt.center[0], belt.center[1]);
        let mut detail = BeltDetail::default();
        assert!(detail.select(east, true, true, PlaceId::Sanctuary, &fog));
        detail.clear_if_inactive(true, false, PlaceId::Sanctuary, &fog);
        assert_eq!(detail.selected, None);
        assert!(detail.fields().is_none());

        assert!(detail.select(east, true, true, PlaceId::Sanctuary, &fog));
        detail.clear_if_inactive(false, true, PlaceId::Sanctuary, &fog);
        assert_eq!(detail.selected, None);

        assert!(detail.select(east, true, true, PlaceId::Sanctuary, &fog));
        detail.clear_if_inactive(true, true, PlaceId::Heartwood, &fog);
        assert_eq!(detail.selected, None);
    }

    #[test]
    fn pih1_orbital_and_civic_hubs_have_empty_wild_resources_and_peace_difficulty() {
        use crate::difficulty::{AreaDifficulty, DifficultyTier, GateFacts};
        use crate::ore_vein::vein_spots;

        // Orbital hubs (TAUN, The Brood Spire) and The Well civic plaza have zero wild belts and zero ore veins.
        for place in [PlaceId::TheWell, PlaceId::Taun, PlaceId::BroodSpire, PlaceId::StalactiteCity] {
            assert_eq!(
                RESOURCE_BELTS.iter().filter(|b| b.place == place).count(),
                0,
                "{place:?} must have zero wild resource_belts"
            );
            assert!(
                vein_spots(place).is_empty(),
                "{place:?} must have zero wild ore_vein spots"
            );
            let probe = belt(place, BeltKind::OreSeam, BeltHabitat::RockyRidge, BeltDensity::Rich, [0.0, 0.0], 4.0, "probe");
            assert!(!probe.terrain_fits(), "{place:?} must reject wild belt terrain_fits");
        }

        // Legacy 3-slot AreaDifficulty save stays backward-compatible and keeps new Peace hubs Sheltered.
        let mut diff = AreaDifficulty::from_save(Some(1), Some([0, 2, 0]), Some([1, 1, 0]));
        assert_eq!(diff.tier(PlaceId::Sanctuary), DifficultyTier::Sheltered);
        assert_eq!(diff.tier(PlaceId::Heartwood), DifficultyTier::Steady);
        assert_eq!(diff.tier(PlaceId::Depths), DifficultyTier::Steady);
        for hub in [PlaceId::TheWell, PlaceId::Taun, PlaceId::BroodSpire, PlaceId::StalactiteCity] {
            assert_eq!(diff.tier(hub), DifficultyTier::Sheltered);
            assert!(diff
                .pick(hub, DifficultyTier::Steady, true, GateFacts { total_level: 99, wellsworn: true })
                .is_err());
        }
    }
}

