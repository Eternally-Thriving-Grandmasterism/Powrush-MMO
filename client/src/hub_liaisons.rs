//! HUB-LIAISONS-1: canon racial capital hub Liaison / Steward NPCs.
//!
//! Places the four canon offices from docs/design/STARTING_AREAS_GDD.md on the
//! office dais each capital hub already reserves for them:
//! - The Well (PlaceId::TheWell): Prism Choir Liaison (sections 4 and 10.1).
//! - TAUN (PlaceId::Taun): Relay Captain, Quellorian Alliance (section 6).
//! - The Brood Spire (PlaceId::BroodSpire): Dominion Commander, Draek Dominion
//!   (section 7).
//! - Stalactite City (PlaceId::StalactiteCity): Frame Steward, Cydruids of
//!   Heartwood (section 5).
//!
//! Each Liaison spawns only while its own PlaceId is current and despawns on
//! leaving. Walking within talk reach shows "E talk to <office>"; E opens a
//! grounded dialogue card with the office, the People / hub banner, the
//! verbatim canon motto and short orientation lines quoted from the GDD.
//! E, Esc, the Close button, leaving talk reach, opening the World Map, or
//! leaving the hub closes the card. Copy is ASCII and uses only canon names.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::ui::{Pressed, UiTargetCamera};
use bevy::ui_widgets::Button;
use shared::hex_travel::PlaceId;

use crate::hex_travel::HexTravelState;
use crate::human_presence::SoftPresence;
use crate::input::PlayerInput;
use crate::map_minimap::MapState;
use crate::ui_above_world::LivedUiCamera;

/// Ground distance (m) at which a hub Liaison offers "E talk".
pub const TALK_REACH: f32 = 4.2;
/// Ground distance (m) past which an open Liaison card closes on its own.
pub const TALK_LEAVE: f32 = 6.0;

/// One canon hub Liaison / Steward office.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HubLiaison {
    pub place: PlaceId,
    pub office: &'static str,
    pub banner: &'static str,
    pub motto: &'static str,
    pub lines: [&'static str; 2],
    /// Office dais / plinth center (x, z) reserved by the hub.
    pub spot: [f32; 2],
    /// Standing height on top of that dais / plinth.
    pub stand_y: f32,
    /// Return pad center (x, z) and its use radius.
    pub pad: [f32; 2],
    pub pad_radius: f32,
}

pub const HUB_LIAISONS: [HubLiaison; 4] = [
    HubLiaison {
        place: PlaceId::TheWell,
        office: "Prism Choir Liaison",
        banner: "Prism Choir - The Well",
        motto: "We are the note. We are the chord. We are the song.",
        lines: [
            "Prism Choir Liaison office under Lyrisse, Voice of the Prism Choir.",
            "Crystalline-organic artisans and wardens, disciplined and grounded.",
        ],
        spot: crate::the_well_hub::LIAISON_PLINTH_SPOT,
        stand_y: 0.38,
        pad: crate::the_well_hub::RETURN_PAD_SPOT,
        pad_radius: crate::the_well_hub::RETURN_PAD_USE_RADIUS,
    },
    HubLiaison {
        place: PlaceId::Taun,
        office: "Relay Captain",
        banner: "Quellorian Alliance - The Auroral Unification Nexus",
        motto: "Through harmony, we transcend.",
        lines: [
            "Relay Captain: the Quellorian Alliance office at TAUN.",
            "Disciplined, formal, precise. Resonance is Alliance technology.",
        ],
        spot: crate::taun_hub::LIAISON_DAIS_SPOT,
        stand_y: 0.38,
        pad: crate::taun_hub::RETURN_PAD_SPOT,
        pad_radius: crate::taun_hub::RETURN_PAD_USE_RADIUS,
    },
    HubLiaison {
        place: PlaceId::BroodSpire,
        office: "Dominion Commander",
        banner: "Draek Dominion - The Brood Spire",
        motto: "All will be one in the Brood.",
        lines: [
            "Dominion Commander: the Draek Dominion office at The Brood Spire.",
            "Hivemind empire under the Hivelord and the Crownstone; cold, ordered.",
        ],
        spot: crate::brood_spire_hub::COMMAND_DAIS_SPOT,
        stand_y: 0.24,
        pad: crate::brood_spire_hub::RETURN_PAD_SPOT,
        pad_radius: crate::brood_spire_hub::RETURN_PAD_USE_RADIUS,
    },
    HubLiaison {
        place: PlaceId::StalactiteCity,
        office: "Frame Steward",
        banner: "Cydruids of Heartwood - Stalactite City",
        motto: "The frame is worn. The grove is practiced. The person remains.",
        lines: [
            "Frame Steward: the Cydruids of Heartwood office at Stalactite City.",
            "Cydruids are humans housed in cyborg frames.",
        ],
        spot: crate::stalactite_city_hub::STEWARD_DAIS_SPOT,
        stand_y: 0.42,
        pad: crate::stalactite_city_hub::RETURN_PAD_SPOT,
        pad_radius: crate::stalactite_city_hub::RETURN_PAD_REACH,
    },
];

/// The Liaison that belongs to a place, if that place is a capital hub with one.
pub fn liaison_for(place: PlaceId) -> Option<&'static HubLiaison> {
    HUB_LIAISONS.iter().find(|l| l.place == place)
}

/// Prompt shown within talk reach, e.g. "E talk to Prism Choir Liaison".
pub fn talk_prompt(l: &HubLiaison) -> String {
    format!("E talk to {}", l.office)
}

fn ground_dist(a: [f32; 2], x: f32, z: f32) -> f32 {
    ((a[0] - x).powi(2) + (a[1] - z).powi(2)).sqrt()
}

/// True when (x, z) is within talk reach of the Liaison standing at its spot.
pub fn in_talk_reach(l: &HubLiaison, x: f32, z: f32) -> bool {
    ground_dist(l.spot, x, z) <= TALK_REACH
}

/// True when the Liaison and its whole talk reach stay outside the hub's
/// return pad use radius, so E talk never meets E return to Sanctuary.
pub fn clear_of_return_pad(l: &HubLiaison) -> bool {
    ground_dist(l.pad, l.spot[0], l.spot[1]) > l.pad_radius + TALK_LEAVE
}

/// Marker on a spawned hub Liaison root.
#[derive(Component, Debug, Clone, Copy)]
pub struct HubLiaisonNpc {
    pub place: PlaceId,
}

#[derive(Component)]
struct LiaisonPromptRoot;
#[derive(Component)]
struct LiaisonPromptText;
#[derive(Component)]
pub(crate) struct LiaisonCardRoot;
#[derive(Component)]
pub(crate) struct LiaisonCloseBtn;

/// Runtime state for the hub Liaison prompt and dialogue card.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct HubLiaisonState {
    /// Hub Liaison currently within talk reach.
    pub near: Option<PlaceId>,
    /// Hub whose Liaison card is open.
    pub open: Option<PlaceId>,
    opened_frame: bool,
    hold_e_until_release: bool,
}

pub struct HubLiaisonsPlugin;

impl Plugin for HubLiaisonsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HubLiaisonState>().add_systems(
            Update,
            (sync_hub_liaisons, hub_liaison_interact, hub_liaison_ui).chain(),
        );
    }
}

fn sync_hub_liaisons(
    mut cmd: Commands,
    travel: Option<Res<HexTravelState>>,
    mut meshes: Option<ResMut<Assets<Mesh>>>,
    mut mats: Option<ResMut<Assets<StandardMaterial>>>,
    existing: Query<(Entity, &HubLiaisonNpc)>,
    mut state: ResMut<HubLiaisonState>,
) {
    let place = travel.as_deref().map_or(PlaceId::Sanctuary, |t| t.current);
    let want = liaison_for(place);
    let mut present = false;
    for (e, npc) in &existing {
        if want.is_some() && npc.place == place {
            present = true;
        } else {
            cmd.entity(e).despawn();
        }
    }
    if want.is_none() && (state.open.is_some() || state.near.is_some()) {
        state.open = None;
        state.near = None;
    }
    let Some(l) = want else { return };
    if present {
        return;
    }
    let root = cmd
        .spawn((
            Name::new(format!("HubLiaison {}", l.office)),
            HubLiaisonNpc { place: l.place },
            Transform::from_xyz(l.spot[0], l.stand_y, l.spot[1]),
            Visibility::Visible,
        ))
        .id();
    let (Some(meshes), Some(mats)) = (meshes.as_deref_mut(), mats.as_deref_mut()) else {
        return;
    };
    dress_liaison(&mut cmd, root, meshes, mats, l.place);
}

/// Palette per People: (armour, trim, cloth, accent glow, skin / face plate).
type Palette = [[f32; 3]; 5];

fn palette(place: PlaceId) -> Palette {
    match place {
        // Ambrosian: pearl, prism-gold, blush-pink, cyan prism.
        PlaceId::TheWell => [
            [0.90, 0.87, 0.84],
            [0.84, 0.68, 0.31],
            [0.86, 0.62, 0.66],
            [0.22, 0.88, 1.00],
            [0.93, 0.84, 0.80],
        ],
        // Quellorian: ivory, pale gold, violet.
        PlaceId::Taun => [
            [0.91, 0.89, 0.82],
            [0.86, 0.76, 0.50],
            [0.46, 0.34, 0.70],
            [0.62, 0.42, 0.98],
            [0.88, 0.82, 0.74],
        ],
        // Draek: obsidian, corrupted gold, crimson-purple.
        PlaceId::BroodSpire => [
            [0.10, 0.09, 0.12],
            [0.62, 0.50, 0.22],
            [0.42, 0.10, 0.30],
            [0.92, 0.24, 0.56],
            [0.30, 0.26, 0.32],
        ],
        // Cydruid: machined slate, bronze, amber and cyan instrument lights.
        _ => [
            [0.34, 0.36, 0.40],
            [0.62, 0.44, 0.24],
            [0.24, 0.26, 0.30],
            [0.96, 0.66, 0.24],
            [0.72, 0.62, 0.54],
        ],
    }
}

fn lit(mats: &mut Assets<StandardMaterial>, c: [f32; 3], metallic: f32, rough: f32) -> Handle<StandardMaterial> {
    mats.add(StandardMaterial {
        base_color: Color::srgb(c[0], c[1], c[2]),
        metallic,
        perceptual_roughness: rough,
        ..default()
    })
}

fn glow(mats: &mut Assets<StandardMaterial>, c: [f32; 3]) -> Handle<StandardMaterial> {
    mats.add(StandardMaterial {
        base_color: Color::srgb(c[0], c[1], c[2]),
        emissive: LinearRgba::new(c[0] * 1.2, c[1] * 1.2, c[2] * 1.2, 1.0),
        metallic: 0.3,
        perceptual_roughness: 0.25,
        ..default()
    })
}

/// Grounded officer figure built from the sculpted Marshal kit (flat-crowned
/// helm, readable face plate, pauldrons, coat), recoloured per People. No
/// quest marker: hub quest hooks are a later slice.
fn dress_liaison(
    cmd: &mut Commands,
    root: Entity,
    meshes: &mut Assets<Mesh>,
    mats: &mut Assets<StandardMaterial>,
    place: PlaceId,
) {
    let [armour_c, trim_c, cloth_c, accent_c, face_c] = palette(place);
    let armour = lit(mats, armour_c, 0.55, 0.38);
    let trim = lit(mats, trim_c, 0.82, 0.26);
    let cloth = lit(mats, cloth_c, 0.12, 0.62);
    let face = lit(mats, face_c, 0.10, 0.55);
    let accent = glow(mats, accent_c);
    let steel = lit(mats, [0.55, 0.57, 0.62], 0.86, 0.24);

    let boot = meshes.add(crate::character_shapes::marshal_boot_mesh(0.44));
    let coat = meshes.add(crate::character_shapes::marshal_coat_skirt_mesh(0.62));
    let hem = meshes.add(crate::prop_shapes::octagonal_ring_mesh(0.30, 0.37, 0.05));
    let cuirass = meshes.add(crate::character_shapes::marshal_cuirass_mesh(0.62));
    let belt = meshes.add(crate::character_shapes::marshal_belt_mesh(0.25, 0.19, 0.11));
    let buckle = meshes.add(crate::prop_shapes::faceted_gem_mesh(0.065, 0.11));
    let pl = meshes.add(crate::character_shapes::marshal_pauldron_mesh(-1.0));
    let pr = meshes.add(crate::character_shapes::marshal_pauldron_mesh(1.0));
    let arm = meshes.add(crate::character_shapes::marshal_arm_mesh(0.52));
    let cape = meshes.add(crate::character_shapes::marshal_cape_mesh(0.56, 1.08));
    let head = meshes.add(crate::character_shapes::marshal_head_mesh());
    let helm = meshes.add(crate::character_shapes::marshal_helm_mesh());
    let brow = meshes.add(crate::character_shapes::marshal_brow_ridge_mesh());
    let staff = meshes.add(crate::character_shapes::marshal_staff_mesh(1.88));
    let finial = meshes.add(crate::prop_shapes::faceted_gem_mesh(0.11, 0.26));

    cmd.entity(root).with_children(|p| {
        let mut part = |name: &'static str, mesh: Handle<Mesh>, mat: Handle<StandardMaterial>, tf: Transform| {
            p.spawn((Name::new(name), Mesh3d(mesh), MeshMaterial3d(mat), tf));
        };
        for side in [-1.0_f32, 1.0] {
            part("HubLiaisonBoot", boot.clone(), steel.clone(), Transform::from_xyz(side * 0.14, 0.0, 0.0));
        }
        part("HubLiaisonCoat", coat, cloth.clone(), Transform::from_xyz(0.0, 0.155, 0.0));
        part("HubLiaisonCoatHem", hem, trim.clone(), Transform::from_xyz(0.0, 0.155, 0.0));
        part("HubLiaisonCuirass", cuirass, armour.clone(), Transform::from_xyz(0.0, 0.735, 0.0));
        part("HubLiaisonBelt", belt, trim.clone(), Transform::from_xyz(0.0, 0.715, 0.0));
        part("HubLiaisonBuckle", buckle, accent.clone(), Transform::from_xyz(0.0, 0.77, 0.19));
        part("HubLiaisonPauldronLeft", pl, trim.clone(), Transform::from_xyz(-0.34, 1.245, 0.0));
        part("HubLiaisonPauldronRight", pr, trim.clone(), Transform::from_xyz(0.34, 1.245, 0.0));
        part(
            "HubLiaisonArmLeft",
            arm.clone(),
            steel.clone(),
            Transform::from_xyz(-0.34, 1.185, 0.02).with_rotation(Quat::from_rotation_z(-0.18) * Quat::from_rotation_x(0.10)),
        );
        part(
            "HubLiaisonArmRight",
            arm,
            steel.clone(),
            Transform::from_xyz(0.34, 1.185, 0.05).with_rotation(Quat::from_rotation_z(0.24) * Quat::from_rotation_x(-0.34)),
        );
        part("HubLiaisonCape", cape, cloth, Transform::from_xyz(0.0, 1.285, -0.17));
        part("HubLiaisonHead", head, face, Transform::from_xyz(0.0, 1.335, 0.0));
        part("HubLiaisonHelm", helm, armour, Transform::from_xyz(0.0, 1.455, 0.0));
        part("HubLiaisonBrow", brow, trim, Transform::from_xyz(0.0, 1.56, 0.15));
        part("HubLiaisonStaff", staff, steel, Transform::from_xyz(0.46, 0.0, 0.16));
        part("HubLiaisonStaffFinial", finial, accent, Transform::from_xyz(0.46, 1.915, 0.16));
    });
}

#[derive(SystemParam)]
pub(crate) struct LiaisonInput<'w> {
    travel: Option<Res<'w, HexTravelState>>,
    presence: Option<Res<'w, SoftPresence>>,
    input: Option<Res<'w, PlayerInput>>,
    keys: Option<ResMut<'w, ButtonInput<KeyCode>>>,
    map: Option<Res<'w, MapState>>,
    epi: Option<ResMut<'w, crate::first_harvest_epiphany::FirstHarvestEpiphany>>,
}

pub(crate) fn hub_liaison_interact(
    mut state: ResMut<HubLiaisonState>,
    mut ctx: LiaisonInput,
    close_clicks: Query<(), (Added<Pressed>, With<LiaisonCloseBtn>)>,
    liaisons: Query<&HubLiaisonNpc>,
) {
    let place = ctx.travel.as_deref().map_or(PlaceId::Sanctuary, |t| t.current);
    let spawned = liaisons.iter().any(|n| n.place == place);
    let liaison = liaison_for(place).filter(|_| spawned);
    let Some(l) = liaison else {
        if state.open.is_some() || state.near.is_some() {
            state.open = None;
            state.near = None;
        }
        return;
    };
    let dist = ctx
        .presence
        .as_deref()
        .map_or(f32::MAX, |p| ground_dist(l.spot, p.position.x, p.position.z));
    state.near = (dist <= TALK_REACH).then_some(place);

    let pressed = ctx.input.as_deref().is_some_and(|i| i.interact);
    let held = ctx.input.as_deref().is_some_and(|i| i.interact_held || i.interact);
    let esc = ctx.keys.as_deref().is_some_and(|k| k.just_pressed(KeyCode::Escape));
    let map_open = ctx.map.as_deref().is_some_and(|m| m.world_open);
    let clicked = !close_clicks.is_empty();

    if state.open.is_some() {
        let leave = dist > TALK_LEAVE || map_open || state.open != Some(place);
        if leave || clicked || (esc && !state.opened_frame) || (pressed && !state.opened_frame) {
            state.open = None;
            state.hold_e_until_release = held;
            if esc {
                if let Some(k) = ctx.keys.as_deref_mut() {
                    k.clear_just_pressed(KeyCode::Escape);
                }
            }
        }
    } else if pressed && state.near.is_some() && !map_open && !state.hold_e_until_release {
        state.open = Some(place);
        state.opened_frame = true;
        state.hold_e_until_release = true;
    }
    if state.opened_frame && state.open.is_some() && !pressed {
        state.opened_frame = false;
    }
    if state.open.is_none() && !held {
        state.hold_e_until_release = false;
    }
    // While the card is open, or until E is released after it closes, E stays
    // with the Liaison and never reaches harvest / care handlers.
    if state.open.is_some() || state.hold_e_until_release {
        if let Some(epi) = ctx.epi.as_deref_mut() {
            epi.hunt_claims_e = true;
        }
    }
}

fn hub_liaison_ui(
    mut cmd: Commands,
    state: Res<HubLiaisonState>,
    cams: Query<Entity, With<LivedUiCamera>>,
    prompt_roots: Query<Entity, With<LiaisonPromptRoot>>,
    mut prompt_texts: Query<&mut Text, With<LiaisonPromptText>>,
    cards: Query<Entity, With<LiaisonCardRoot>>,
) {
    let Ok(cam) = cams.single() else { return };

    // Prompt: only while near and the card is closed.
    let prompt = state.near.filter(|_| state.open.is_none()).and_then(liaison_for);
    match (prompt, prompt_roots.iter().next()) {
        (Some(l), None) => {
            cmd.spawn((
                LiaisonPromptRoot,
                Node {
                    position_type: PositionType::Absolute,
                    bottom: Val::Px(150.0),
                    width: Val::Percent(100.0),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                UiTargetCamera(cam),
                GlobalZIndex(60),
            ))
            .with_children(|c| {
                c.spawn((
                    LiaisonPromptText,
                    Node { padding: UiRect::axes(Val::Px(12.0), Val::Px(5.0)), ..default() },
                    BackgroundColor(Color::srgba(0.04, 0.03, 0.08, 0.82)),
                    Text::new(talk_prompt(l)),
                    TextFont { font_size: FontSize::Px(18.0), ..default() },
                    TextColor(Color::srgb(0.96, 0.90, 0.70)),
                ));
            });
        }
        (Some(l), Some(_)) => {
            let want = talk_prompt(l);
            for mut t in &mut prompt_texts {
                if t.0 != want {
                    t.0 = want.clone();
                }
            }
        }
        (None, Some(_)) => {
            for e in &prompt_roots {
                cmd.entity(e).despawn();
            }
        }
        (None, None) => {}
    }

    // Card: spawned once per open, despawned when closed.
    let open = state.open.and_then(liaison_for);
    match (open, cards.iter().next()) {
        (Some(l), None) => spawn_card(&mut cmd, cam, l),
        (None, Some(_)) => {
            for e in &cards {
                cmd.entity(e).despawn();
            }
        }
        _ => {}
    }
}

fn spawn_card(cmd: &mut Commands, cam: Entity, l: &HubLiaison) {
    let [_, trim_c, _, _, _] = palette(l.place);
    let trim = Color::srgb(trim_c[0], trim_c[1], trim_c[2]);
    cmd.spawn((
        LiaisonCardRoot,
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(64.0),
            width: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            // Shift left so the card clears the bottom-right vitality panel.
            padding: UiRect::right(Val::Px(300.0)),
            ..default()
        },
        UiTargetCamera(cam),
        GlobalZIndex(70),
    ))
    .with_children(|wrap| {
        wrap.spawn((
            Node {
                width: Val::Px(640.0),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(18.0)),
                border: UiRect::all(Val::Px(2.0)),
                row_gap: Val::Px(8.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.045, 0.035, 0.090, 0.95)),
            BorderColor::all(trim),
        ))
        .with_children(|c| {
            c.spawn((
                Text::new(l.office),
                TextFont { font_size: FontSize::Px(24.0), ..default() },
                TextColor(Color::srgb(0.96, 0.90, 0.70)),
            ));
            c.spawn((
                Text::new(l.banner),
                TextFont { font_size: FontSize::Px(15.0), ..default() },
                TextColor(trim),
            ));
            c.spawn((
                Text::new(format!("\"{}\"", l.motto)),
                TextFont { font_size: FontSize::Px(18.0), ..default() },
                TextColor(Color::srgb(0.95, 0.93, 0.99)),
            ));
            for line in l.lines {
                c.spawn((
                    Text::new(line),
                    TextFont { font_size: FontSize::Px(15.0), ..default() },
                    TextColor(Color::srgb(0.80, 0.77, 0.90)),
                ));
            }
            c.spawn((
                Button,
                LiaisonCloseBtn,
                Node {
                    align_self: AlignSelf::FlexEnd,
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(5.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.22, 0.10, 0.36)),
                BorderColor::all(trim),
            ))
            .with_children(|b| {
                b.spawn((
                    Text::new("Close (E / Esc)"),
                    TextFont { font_size: FontSize::Px(14.0), ..default() },
                    TextColor(Color::srgb(0.95, 0.93, 0.99)),
                ));
            });
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::hex_travel::ALL_PLACES;

    fn test_app(place: PlaceId) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(HexTravelState { current: place })
            .insert_resource(SoftPresence::default())
            .insert_resource(PlayerInput::default())
            .insert_resource(MapState::default())
            .insert_resource(ButtonInput::<KeyCode>::default())
            .add_plugins(HubLiaisonsPlugin);
        app
    }

    fn set_place(app: &mut App, place: PlaceId) {
        app.world_mut().resource_mut::<HexTravelState>().current = place;
    }

    fn stand(app: &mut App, x: f32, z: f32) {
        app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(x, 0.9, z);
    }

    fn press_e(app: &mut App) {
        {
            let mut i = app.world_mut().resource_mut::<PlayerInput>();
            i.interact = true;
            i.interact_held = true;
        }
        app.update();
        let mut i = app.world_mut().resource_mut::<PlayerInput>();
        i.interact = false;
        i.interact_held = false;
    }

    fn roots(app: &mut App) -> Vec<PlaceId> {
        app.world_mut()
            .query::<&HubLiaisonNpc>()
            .iter(app.world())
            .map(|n| n.place)
            .collect()
    }

    fn state(app: &App) -> HubLiaisonState {
        app.world().resource::<HubLiaisonState>().clone()
    }

    #[test]
    fn hl1_exact_one_to_one_spawn_and_despawn_across_all_seven_places() {
        assert_eq!(ALL_PLACES.len(), 7);
        let mut app = test_app(PlaceId::Sanctuary);
        for from in ALL_PLACES {
            for to in ALL_PLACES {
                set_place(&mut app, from);
                app.update();
                set_place(&mut app, to);
                app.update();
                let got = roots(&mut app);
                match liaison_for(to) {
                    Some(l) => assert_eq!(got, vec![l.place], "{from:?} -> {to:?}"),
                    None => assert!(got.is_empty(), "{from:?} -> {to:?} leaked {got:?}"),
                }
            }
        }
        // Staying in one hub never duplicates the Liaison.
        set_place(&mut app, PlaceId::Taun);
        for _ in 0..5 {
            app.update();
        }
        assert_eq!(roots(&mut app), vec![PlaceId::Taun]);
    }

    #[test]
    fn hl1_liaisons_stand_on_office_dais_clear_of_return_pad() {
        for l in &HUB_LIAISONS {
            assert!(clear_of_return_pad(l), "{} overlaps return pad reach", l.office);
            let d = ground_dist(l.pad, l.spot[0], l.spot[1]);
            assert!(d - TALK_REACH > l.pad_radius, "{} talk reach touches pad", l.office);
        }
        assert_eq!(liaison_for(PlaceId::TheWell).unwrap().spot, crate::the_well_hub::LIAISON_PLINTH_SPOT);
        assert_eq!(liaison_for(PlaceId::Taun).unwrap().spot, crate::taun_hub::LIAISON_DAIS_SPOT);
        assert_eq!(liaison_for(PlaceId::BroodSpire).unwrap().spot, crate::brood_spire_hub::COMMAND_DAIS_SPOT);
        assert_eq!(liaison_for(PlaceId::StalactiteCity).unwrap().spot, crate::stalactite_city_hub::STEWARD_DAIS_SPOT);
        let mut app = test_app(PlaceId::TheWell);
        app.update();
        let tf = *app
            .world_mut()
            .query_filtered::<&Transform, With<HubLiaisonNpc>>()
            .single(app.world())
            .unwrap();
        assert_eq!((tf.translation.x, tf.translation.z), (0.0, -9.6));
    }

    #[test]
    fn hl1_e_opens_and_closes_dialogue_and_autoclose_on_hub_change() {
        for l in &HUB_LIAISONS {
            let mut app = test_app(l.place);
            app.update();
            // Arrival pad: no prompt, E does nothing for the Liaison.
            stand(&mut app, l.pad[0], l.pad[1]);
            press_e(&mut app);
            assert_eq!(state(&app).near, None, "{}", l.office);
            assert_eq!(state(&app).open, None, "{}", l.office);
            // Walk up to the Liaison.
            stand(&mut app, l.spot[0], l.spot[1] + 2.5);
            app.update();
            assert_eq!(state(&app).near, Some(l.place), "{}", l.office);
            press_e(&mut app);
            assert_eq!(state(&app).open, Some(l.place), "{} opens on E", l.office);
            app.update();
            press_e(&mut app);
            assert_eq!(state(&app).open, None, "{} closes on E", l.office);
            app.update();
            // Esc closes.
            press_e(&mut app);
            app.update();
            assert_eq!(state(&app).open, Some(l.place));
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::Escape);
            app.update();
            assert_eq!(state(&app).open, None, "{} closes on Esc", l.office);
            app.world_mut().resource_mut::<ButtonInput<KeyCode>>().reset_all();
            app.update();
            // World Map closes.
            press_e(&mut app);
            app.update();
            assert_eq!(state(&app).open, Some(l.place));
            app.world_mut().resource_mut::<MapState>().world_open = true;
            app.update();
            assert_eq!(state(&app).open, None, "{} closes on World Map", l.office);
            app.world_mut().resource_mut::<MapState>().world_open = false;
            app.update();
            // Walking away closes.
            press_e(&mut app);
            app.update();
            assert_eq!(state(&app).open, Some(l.place));
            stand(&mut app, l.spot[0], l.spot[1] + TALK_LEAVE + 1.0);
            app.update();
            assert_eq!(state(&app).open, None, "{} closes on walking away", l.office);
            // Hub change closes and despawns.
            stand(&mut app, l.spot[0], l.spot[1] + 2.5);
            app.update();
            press_e(&mut app);
            app.update();
            assert_eq!(state(&app).open, Some(l.place));
            set_place(&mut app, PlaceId::Sanctuary);
            app.update();
            assert_eq!(state(&app).open, None, "{} closes on leaving hub", l.office);
            assert!(roots(&mut app).is_empty());
        }
    }

    #[test]
    fn hl1_canon_copy_verbatim_mottos_and_banned_names_absent() {
        let well = liaison_for(PlaceId::TheWell).unwrap();
        let taun = liaison_for(PlaceId::Taun).unwrap();
        let tbs = liaison_for(PlaceId::BroodSpire).unwrap();
        let stal = liaison_for(PlaceId::StalactiteCity).unwrap();
        assert_eq!(well.office, "Prism Choir Liaison");
        assert_eq!(taun.office, "Relay Captain");
        assert_eq!(tbs.office, "Dominion Commander");
        assert_eq!(stal.office, "Frame Steward");
        assert_eq!(well.motto, "We are the note. We are the chord. We are the song.");
        assert_eq!(taun.motto, "Through harmony, we transcend.");
        assert_eq!(tbs.motto, "All will be one in the Brood.");
        assert_eq!(stal.motto, "The frame is worn. The grove is practiced. The person remains.");
        assert!(stal.banner.starts_with("Cydruids of Heartwood"));
        assert!(taun.banner.starts_with("Quellorian Alliance"));
        assert!(tbs.banner.starts_with("Draek Dominion"));
        assert_eq!(talk_prompt(well), "E talk to Prism Choir Liaison");
        assert_eq!(talk_prompt(stal), "E talk to Frame Steward");
        for l in &HUB_LIAISONS {
            let mut all = vec![l.office, l.banner, l.motto];
            all.extend(l.lines);
            for s in all {
                let low = s.to_ascii_lowercase();
                assert!(!low.contains("harmonic well"), "{s}");
                assert!(!low.contains("conclave"), "{s}");
                assert!(!low.contains("rootbound"), "{s}");
                assert!(!low.contains("canon"), "meta copy: {s}");
                assert!(s.is_ascii(), "non-ASCII copy: {s}");
            }
        }
        assert!(liaison_for(PlaceId::Sanctuary).is_none());
        assert!(liaison_for(PlaceId::Heartwood).is_none());
        assert!(liaison_for(PlaceId::Depths).is_none());
    }

    #[test]
    fn hl1_dialogue_card_and_prompt_spawn_with_ui_camera_and_despawn() {
        let mut app = test_app(PlaceId::StalactiteCity);
        app.world_mut().spawn((LivedUiCamera, Camera::default()));
        let l = liaison_for(PlaceId::StalactiteCity).unwrap();
        stand(&mut app, l.spot[0], l.spot[1] + 2.0);
        app.update();
        let prompts = app.world_mut().query::<&LiaisonPromptRoot>().iter(app.world()).count();
        assert_eq!(prompts, 1);
        let text = app
            .world_mut()
            .query_filtered::<&Text, With<LiaisonPromptText>>()
            .single(app.world())
            .unwrap()
            .0
            .clone();
        assert_eq!(text, "E talk to Frame Steward");
        press_e(&mut app);
        assert_eq!(app.world_mut().query::<&LiaisonCardRoot>().iter(app.world()).count(), 1);
        assert_eq!(app.world_mut().query::<&LiaisonPromptRoot>().iter(app.world()).count(), 0);
        let texts: Vec<String> = app.world_mut().query::<&Text>().iter(app.world()).map(|t| t.0.clone()).collect();
        assert!(texts.iter().any(|t| t == "Frame Steward"));
        assert!(texts.iter().any(|t| t.contains(l.motto)));
        set_place(&mut app, PlaceId::Heartwood);
        app.update();
        assert_eq!(app.world_mut().query::<&LiaisonCardRoot>().iter(app.world()).count(), 0);
        assert_eq!(app.world_mut().query::<&LiaisonPromptRoot>().iter(app.world()).count(), 0);
    }

    #[test]
    fn hl1_rig_no_liaison_wears_leaf_bark_green_skin_or_jade() {
        // Leaf / green skin: green clearly leads both other channels.
        fn is_leaf_or_green_skin(c: Color) -> bool {
            let c = c.to_srgba();
            c.green > c.red + 0.08 && c.green > c.blue + 0.08
        }
        // Bark brown: warm, R > G > B with a clear spread, darker than tan.
        fn is_bark(c: Color) -> bool {
            let c = c.to_srgba();
            c.red > c.green && c.green > c.blue && c.red - c.blue >= 0.12 && c.red <= 0.34
        }
        // Jade: the normalised linear hue of the Heartwood jade floor tint.
        let hue = |c: LinearRgba| {
            let m = c.red.max(c.green).max(c.blue).max(1e-6);
            [c.red / m, c.green / m, c.blue / m]
        };
        let jade = hue(crate::climate_plane::HEARTWOOD_GROUND_TINT.to_linear());
        let is_jade = |c: Color| {
            let l = c.to_linear();
            l.red.max(l.green).max(l.blue) > 0.02
                && hue(l).iter().zip(jade).all(|(a, b)| (a - b).abs() < 0.03)
        };
        // Non-vacuous: the guards catch leaf, green skin, bark and jade controls.
        assert!(is_leaf_or_green_skin(Color::srgb(0.30, 0.70, 0.30)));
        assert!(is_leaf_or_green_skin(Color::srgb(0.45, 0.78, 0.40)));
        assert!(is_bark(Color::srgb(0.45, 0.30, 0.18)) || is_bark(Color::srgb(0.30, 0.22, 0.14)));
        assert!(is_jade(crate::climate_plane::HEARTWOOD_GROUND_TINT));
        assert!(is_jade(Color::linear_rgb(0.021, 0.28, 0.21)));

        for place in [PlaceId::TheWell, PlaceId::Taun, PlaceId::BroodSpire, PlaceId::StalactiteCity] {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, AssetPlugin::default()))
                .init_asset::<Mesh>()
                .init_asset::<StandardMaterial>()
                .insert_resource(HexTravelState { current: place })
                .insert_resource(SoftPresence::default())
                .insert_resource(PlayerInput::default())
                .insert_resource(MapState::default())
                .insert_resource(ButtonInput::<KeyCode>::default())
                .add_plugins(HubLiaisonsPlugin);
            app.update();
            let world = app.world_mut();
            let roots: Vec<Entity> = world
                .query::<(Entity, &HubLiaisonNpc)>()
                .iter(world)
                .filter(|(_, n)| n.place == place)
                .map(|(e, _)| e)
                .collect();
            assert_eq!(roots.len(), 1, "{place:?}: exactly one Liaison");
            let mut stack = roots.clone();
            let mut checked = 0u32;
            while let Some(e) = stack.pop() {
                if let Some(children) = world.get::<Children>(e) {
                    stack.extend(children.iter());
                }
                if let Some(mat) = world.get::<MeshMaterial3d<StandardMaterial>>(e) {
                    let m = world.resource::<Assets<StandardMaterial>>().get(&mat.0).expect("material");
                    for c in [m.base_color, Color::LinearRgba(m.emissive)] {
                        assert!(!is_leaf_or_green_skin(c), "{place:?} leaf/green skin {:?}", c.to_srgba());
                        assert!(!is_bark(c), "{place:?} bark {:?}", c.to_srgba());
                        assert!(!is_jade(c), "{place:?} jade {:?}", c.to_srgba());
                        checked += 1;
                    }
                }
                if let Some(mesh) = world.get::<Mesh3d>(e) {
                    if let Some(bevy::mesh::VertexAttributeValues::Float32x4(cols)) =
                        world.resource::<Assets<Mesh>>().get(&mesh.0).and_then(|m| m.attribute(Mesh::ATTRIBUTE_COLOR))
                    {
                        for v in cols {
                            let c = Color::linear_rgba(v[0], v[1], v[2], v[3]);
                            assert!(!is_leaf_or_green_skin(c) && !is_bark(c) && !is_jade(c), "{place:?} vertex {v:?}");
                        }
                    }
                }
            }
            // 17 child parts per figure, base + emissive each.
            assert!(checked >= 34, "{place:?}: only {checked} child material colours walked");
        }
    }
}
