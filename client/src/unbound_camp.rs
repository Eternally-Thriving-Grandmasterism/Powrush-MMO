//! UNBOUND-CAMP-1: the canon Unbound camp landmark and its Camp Keeper office in Abyssal Depths.
//!
//! Canon: docs/design/FACTION_LEADERS.md section 8 (Vrendak the Unbound; seat: a camp of the
//! Unbound on the fractured Earth fringe, on ground the cities tolerate and can revoke; the camp
//! is not a new Place; lieutenants later include Camp Keeper, Broken-Link Speaker, Clinic Lead
//! and Standing Witness; visual: matte black plate, stolen gold circuitry gone dull) and
//! docs/WORLD_BIBLE.md:121 (the Unbound camp on the fractured Earth fringe). No new PlaceId.
//!
//! The camp stands on the outer fringe of PlaceId::Depths, away from the landing seat, the Peace
//! node, the three veins, the Deep Lantern and the Dominion Commander. It spawns only while
//! Depths is current and despawns on leaving. The Camp Keeper follows the hub_liaisons.rs office
//! pattern: walking within talk reach shows "E talk to Camp Keeper"; E opens a grounded dialogue
//! card; E, Esc, the Close button, leaving talk reach, opening the World Map, or leaving Depths
//! closes it. Copy is ASCII, single-line, and uses only canon names. No questline yet.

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

/// Camp deck center (x, z) on the outer south-west fringe of the Depths plate.
pub const CAMP_CENTER: [f32; 2] = [-16.0, 15.0];
/// Half extents (x, z) of the lowest deck plate: the camp footprint.
pub const CAMP_HALF: [f32; 2] = [3.6, 3.1];
/// Where the Camp Keeper stands, on the deck's landing-facing edge.
pub const KEEPER_SPOT: [f32; 2] = [-14.6, 13.6];
/// Deck top height the Camp Keeper stands on.
pub const DECK_TOP_Y: f32 = 0.30;
/// Salvaged plate leaning on the shelter side: full size (x, y, z).
pub const SALVAGE_PLATE_SIZE: [f32; 3] = [2.6, 0.10, 2.4];
/// Local centre of the salvaged plate. Y is set so the lowest rotated corner
/// sits flush on the upper deck (y = 0.30), with no sink and no floating gap.
pub const SALVAGE_PLATE_POS: [f32; 3] = [-2.7, 1.830_879, -1.2];

fn salvage_plate_rotation() -> Quat {
    Quat::from_rotation_z(-1.25) * Quat::from_rotation_y(0.3)
}
/// Ground distance (m) at which the Camp Keeper offers "E talk".
pub const TALK_REACH: f32 = 4.2;
/// Ground distance (m) past which an open Camp Keeper card closes on its own.
pub const TALK_LEAVE: f32 = 6.0;

pub const OFFICE: &str = "Camp Keeper";
pub const BANNER: &str = "The Unbound - camp on the fractured Earth fringe";
pub const LINES: [&str; 3] = [
    "Camp Keeper: an Unbound office at the camp on the fractured Earth fringe.",
    "Vrendak the Unbound leads the Unbound, Draeks who left the hivemind.",
    "The camp stands on ground the cities tolerate and can revoke.",
];

/// Prompt shown within talk reach.
pub fn talk_prompt() -> String {
    format!("E talk to {OFFICE}")
}

/// Every colour the camp and the Camp Keeper use (sRGB).
pub const OBSIDIAN: [f32; 3] = [0.07, 0.07, 0.10];
pub const CHARCOAL: [f32; 3] = [0.13, 0.14, 0.18];
pub const SLATE: [f32; 3] = [0.21, 0.23, 0.29];
pub const CRIMSON: [f32; 3] = [0.62, 0.06, 0.14];
pub const CRIMSON_DEEP: [f32; 3] = [0.40, 0.04, 0.10];
pub const DULL_GOLD: [f32; 3] = [0.95, 0.76, 0.24];
pub const STEEL: [f32; 3] = [0.55, 0.57, 0.64];
pub const FACE: [f32; 3] = [0.30, 0.28, 0.36];

pub const PALETTE: [[f32; 3]; 8] = [OBSIDIAN, CHARCOAL, SLATE, CRIMSON, CRIMSON_DEEP, DULL_GOLD, STEEL, FACE];

fn ground_dist(a: [f32; 2], x: f32, z: f32) -> f32 {
    ((a[0] - x).powi(2) + (a[1] - z).powi(2)).sqrt()
}

/// True when (x, z) is within talk reach of the Camp Keeper.
pub fn in_talk_reach(x: f32, z: f32) -> bool {
    ground_dist(KEEPER_SPOT, x, z) <= TALK_REACH
}

/// Yaw that turns the camp's local +z (its open front) toward the Depths landing seat.
fn front_yaw() -> f32 {
    let d = Vec2::new(-CAMP_CENTER[0], 1.1 - CAMP_CENTER[1]).normalize_or_zero();
    d.x.atan2(d.y)
}

/// Marker on the spawned Unbound Camp root.
#[derive(Component, Debug, Clone, Copy)]
pub struct UnboundCampRoot;

/// Marker on the spawned Camp Keeper root.
#[derive(Component, Debug, Clone, Copy)]
pub struct CampKeeperNpc;

#[derive(Component)]
struct KeeperPromptRoot;
#[derive(Component)]
struct KeeperPromptText;
#[derive(Component)]
pub(crate) struct KeeperCardRoot;
#[derive(Component)]
pub(crate) struct KeeperCloseBtn;

/// Runtime state for the Camp Keeper prompt and dialogue card.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct CampKeeperState {
    /// Camp Keeper within talk reach.
    pub near: bool,
    /// Camp Keeper card open.
    pub open: bool,
    opened_frame: bool,
    hold_e_until_release: bool,
}

pub struct UnboundCampPlugin;

impl Plugin for UnboundCampPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CampKeeperState>().add_systems(
            Update,
            (sync_unbound_camp, camp_keeper_interact, camp_keeper_ui).chain(),
        );
    }
}

fn sync_unbound_camp(
    mut cmd: Commands,
    travel: Option<Res<HexTravelState>>,
    mut meshes: Option<ResMut<Assets<Mesh>>>,
    mut mats: Option<ResMut<Assets<StandardMaterial>>>,
    camps: Query<Entity, With<UnboundCampRoot>>,
    keepers: Query<Entity, With<CampKeeperNpc>>,
    mut state: ResMut<CampKeeperState>,
) {
    let here = travel.as_deref().is_some_and(|t| t.current == PlaceId::Depths);
    if !here {
        for e in camps.iter().chain(keepers.iter()) {
            cmd.entity(e).despawn();
        }
        if state.open || state.near {
            state.open = false;
            state.near = false;
        }
        return;
    }
    if !camps.is_empty() {
        return;
    }
    let camp = cmd
        .spawn((
            Name::new("UnboundCamp"),
            UnboundCampRoot,
            Transform::from_xyz(CAMP_CENTER[0], 0.0, CAMP_CENTER[1]).with_rotation(Quat::from_rotation_y(front_yaw())),
            Visibility::Visible,
        ))
        .id();
    let keeper = cmd
        .spawn((
            Name::new("UnboundCamp Camp Keeper"),
            CampKeeperNpc,
            Transform::from_xyz(KEEPER_SPOT[0], DECK_TOP_Y, KEEPER_SPOT[1])
                .with_rotation(Quat::from_rotation_y(front_yaw())),
            Visibility::Visible,
        ))
        .id();
    let (Some(meshes), Some(mats)) = (meshes.as_deref_mut(), mats.as_deref_mut()) else {
        return;
    };
    dress_camp(&mut cmd, camp, meshes, mats);
    dress_keeper(&mut cmd, keeper, meshes, mats);
}

fn matte(mats: &mut Assets<StandardMaterial>, c: [f32; 3], metallic: f32, rough: f32) -> Handle<StandardMaterial> {
    mats.add(StandardMaterial {
        base_color: Color::srgb(c[0], c[1], c[2]),
        metallic,
        perceptual_roughness: rough,
        emissive: LinearRgba::new(c[0] * 0.10, c[1] * 0.10, c[2] * 0.10, 1.0),
        cull_mode: None,
        ..default()
    })
}

fn glow(mats: &mut Assets<StandardMaterial>, c: [f32; 3], k: f32) -> Handle<StandardMaterial> {
    mats.add(StandardMaterial {
        base_color: Color::srgb(c[0], c[1], c[2]),
        // Emissive is linear: convert the sRGB gold so the glow keeps its hue (a raw
        // sRGB triple read as linear turns pale and drifts into the beige family).
        emissive: LinearRgba::from(Color::srgb(c[0], c[1], c[2])) * k,
        metallic: 0.3,
        perceptual_roughness: 0.3,
        ..default()
    })
}

/// UNBOUND-CAMP-1: single Mesh3d spawn site for this file (entity_policy site guard).
fn part(
    p: &mut ChildSpawnerCommands,
    name: &'static str,
    mesh: Handle<Mesh>,
    mat: Handle<StandardMaterial>,
    tf: Transform,
) {
    p.spawn((Name::new(name), Mesh3d(mesh), MeshMaterial3d(mat), tf));
}

/// Angular salvaged-plate field shelter, broken-link banner mast, stepped matte deck plates,
/// deep crimson shelter roof and banner, dull-gold circuitry seams and a beacon brazier.
fn dress_camp(cmd: &mut Commands, root: Entity, meshes: &mut Assets<Mesh>, mats: &mut Assets<StandardMaterial>) {
    let obsidian = matte(mats, OBSIDIAN, 0.35, 0.72);
    let charcoal = matte(mats, CHARCOAL, 0.40, 0.70);
    let slate = matte(mats, SLATE, 0.45, 0.62);
    let crimson = matte(mats, CRIMSON, 0.05, 0.80);
    let crimson_deep = matte(mats, CRIMSON_DEEP, 0.05, 0.82);
    let seam = glow(mats, DULL_GOLD, 1.6);
    let fire = glow(mats, DULL_GOLD, 3.2);
    let steel = matte(mats, STEEL, 0.80, 0.35);

    let deck_low = meshes.add(Cuboid::new(CAMP_HALF[0] * 2.0, 0.10, CAMP_HALF[1] * 2.0));
    let deck_mid = meshes.add(Cuboid::new(6.2, 0.10, 5.2));
    let deck_top = meshes.add(Cuboid::new(5.2, 0.10, 4.2));
    let seam_x = meshes.add(Cuboid::new(5.0, 0.025, 0.06));
    let seam_z = meshes.add(Cuboid::new(0.06, 0.025, 4.0));
    let plate = meshes.add(Cuboid::new(2.6, 0.10, 2.4));
    let post = meshes.add(Cuboid::new(0.16, 2.3, 0.16));
    let back_plate = meshes.add(Cuboid::new(4.4, 1.9, 0.10));
    let shelter_roof = meshes.add(Cuboid::new(4.4, 0.08, 2.3));
    let crate_mesh = meshes.add(Cuboid::new(0.8, 0.6, 0.7));
    let mast = meshes.add(Cuboid::new(0.14, 4.6, 0.14));
    let mast_cap = meshes.add(Cuboid::new(0.26, 0.12, 0.26));
    let banner = meshes.add(crate::prop_shapes::banner_cloth_mesh(1.1, 2.2, 0.7));
    let link = meshes.add(crate::prop_shapes::octagonal_ring_mesh(0.16, 0.24, 0.06));
    let bowl = meshes.add(crate::prop_shapes::octagonal_plinth_mesh(0.42, 0.22, 0.05));
    let brazier_post = meshes.add(Cuboid::new(0.18, 0.9, 0.18));
    let flame = meshes.add(crate::prop_shapes::crystal_shard_mesh(0.22, 0.62));

    cmd.entity(root).with_children(|p| {
        // Stepped matte deck plates.
        part(p, "UnboundCampDeckLow", deck_low, obsidian.clone(), Transform::from_xyz(0.0, 0.05, 0.0));
        part(p, "UnboundCampDeckMid", deck_mid, charcoal.clone(), Transform::from_xyz(0.0, 0.15, 0.0));
        part(p, "UnboundCampDeckTop", deck_top, slate.clone(), Transform::from_xyz(0.0, 0.25, 0.0));
        // Dull-gold circuitry seams inlaid on the top plate.
        for z in [-1.7_f32, 1.7] {
            part(p, "UnboundCampSeam", seam_x.clone(), seam.clone(), Transform::from_xyz(0.0, 0.305, z));
        }
        for x in [-2.2_f32, 2.2] {
            part(p, "UnboundCampSeam", seam_z.clone(), seam.clone(), Transform::from_xyz(x, 0.305, 0.0));
        }
        // Field shelter at the back (-z): four angled posts, a leaning salvaged back plate,
        // a sloped crimson shelter roof of salvaged plate.
        for (x, z) in [(-2.0_f32, -1.9_f32), (2.0, -1.9), (-2.0, 0.3), (2.0, 0.3)] {
            part(
                p,
                "UnboundCampShelterPost",
                post.clone(),
                charcoal.clone(),
                Transform::from_xyz(x, 1.45, z).with_rotation(Quat::from_rotation_z(if x < 0.0 { 0.06 } else { -0.06 })),
            );
        }
        part(
            p,
            "UnboundCampShelterBack",
            back_plate,
            charcoal.clone(),
            Transform::from_xyz(0.0, 1.25, -1.95).with_rotation(Quat::from_rotation_x(-0.10) * Quat::from_rotation_z(0.04)),
        );
        part(
            p,
            "UnboundCampShelterRoof",
            shelter_roof,
            crimson.clone(),
            Transform::from_xyz(0.0, 2.66, -1.05).with_rotation(Quat::from_rotation_x(0.10) * Quat::from_rotation_z(-0.05)),
        );
        // Salvaged plates leaning on the shelter side. Raised so the lowest rotated
        // corner rests flush on the upper deck (y = 0.30) instead of sinking through it.
        part(
            p,
            "UnboundCampSalvagePlate",
            plate.clone(),
            slate.clone(),
            Transform::from_xyz(SALVAGE_PLATE_POS[0], SALVAGE_PLATE_POS[1], SALVAGE_PLATE_POS[2])
                .with_rotation(salvage_plate_rotation()),
        );
        part(p, "UnboundCampCrate", crate_mesh, crimson_deep, Transform::from_xyz(1.9, 0.60, 1.2).with_rotation(Quat::from_rotation_y(0.4)));
        // Broken-link banner mast: mast, crimson notched banner, two dull-gold link rings set apart.
        part(p, "UnboundCampMast", mast, steel.clone(), Transform::from_xyz(2.6, 2.6, -2.2));
        part(p, "UnboundCampMastCap", mast_cap, seam.clone(), Transform::from_xyz(2.6, 4.92, -2.2));
        part(p, "UnboundCampBanner", banner, crimson, Transform::from_xyz(2.6, 4.75, -2.1));
        part(
            p,
            "UnboundCampLinkUpper",
            link.clone(),
            seam.clone(),
            Transform::from_xyz(2.6, 3.3, -2.1).with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
        );
        part(
            p,
            "UnboundCampLinkLower",
            link,
            seam.clone(),
            Transform::from_xyz(2.78, 2.85, -2.1).with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2) * Quat::from_rotation_z(0.5)),
        );
        // Beacon brazier at the front corner.
        part(p, "UnboundCampBrazierPost", brazier_post, charcoal, Transform::from_xyz(-2.4, 0.75, 1.6));
        part(p, "UnboundCampBrazierBowl", bowl, steel, Transform::from_xyz(-2.4, 1.2, 1.6));
        part(p, "UnboundCampBrazierFlame", flame, fire, Transform::from_xyz(-2.4, 1.62, 1.6));
        // No warm point light: close up it washed the charcoal plates into a brown cast.
        // The beacon reads from the emissive dull-gold flame instead.
    });
}

/// Camp Keeper in the Unbound look: matte black plate, deep crimson cloak and trim, dull-gold
/// circuitry accents. Built from the sculpted Marshal office kit used by hub_liaisons.rs.
fn dress_keeper(cmd: &mut Commands, root: Entity, meshes: &mut Assets<Mesh>, mats: &mut Assets<StandardMaterial>) {
    let armour = matte(mats, OBSIDIAN, 0.45, 0.62);
    let cloth = matte(mats, CRIMSON_DEEP, 0.08, 0.78);
    let trim = glow(mats, DULL_GOLD, 0.9);
    let face = matte(mats, FACE, 0.10, 0.55);
    let steel = matte(mats, STEEL, 0.80, 0.30);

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
        for side in [-1.0_f32, 1.0] {
            part(p, "UnboundCampKeeperBoot", boot.clone(), steel.clone(), Transform::from_xyz(side * 0.14, 0.0, 0.0));
        }
        part(p, "UnboundCampKeeperCoat", coat, cloth.clone(), Transform::from_xyz(0.0, 0.155, 0.0));
        part(p, "UnboundCampKeeperCoatHem", hem, trim.clone(), Transform::from_xyz(0.0, 0.155, 0.0));
        part(p, "UnboundCampKeeperCuirass", cuirass, armour.clone(), Transform::from_xyz(0.0, 0.735, 0.0));
        part(p, "UnboundCampKeeperBelt", belt, trim.clone(), Transform::from_xyz(0.0, 0.715, 0.0));
        part(p, "UnboundCampKeeperBuckle", buckle, trim.clone(), Transform::from_xyz(0.0, 0.77, 0.19));
        part(p, "UnboundCampKeeperPauldronLeft", pl, trim.clone(), Transform::from_xyz(-0.34, 1.245, 0.0));
        part(p, "UnboundCampKeeperPauldronRight", pr, trim.clone(), Transform::from_xyz(0.34, 1.245, 0.0));
        part(
            p,
            "UnboundCampKeeperArmLeft",
            arm.clone(),
            steel.clone(),
            Transform::from_xyz(-0.34, 1.185, 0.02).with_rotation(Quat::from_rotation_z(-0.18) * Quat::from_rotation_x(0.10)),
        );
        part(
            p,
            "UnboundCampKeeperArmRight",
            arm,
            steel.clone(),
            Transform::from_xyz(0.34, 1.185, 0.05).with_rotation(Quat::from_rotation_z(0.24) * Quat::from_rotation_x(-0.34)),
        );
        part(p, "UnboundCampKeeperCloak", cape, cloth, Transform::from_xyz(0.0, 1.285, -0.17));
        part(p, "UnboundCampKeeperHead", head, face, Transform::from_xyz(0.0, 1.335, 0.0));
        part(p, "UnboundCampKeeperHelm", helm, armour, Transform::from_xyz(0.0, 1.455, 0.0));
        part(p, "UnboundCampKeeperBrow", brow, trim.clone(), Transform::from_xyz(0.0, 1.56, 0.15));
        part(p, "UnboundCampKeeperStaff", staff, steel, Transform::from_xyz(0.46, 0.0, 0.16));
        part(p, "UnboundCampKeeperStaffFinial", finial, trim, Transform::from_xyz(0.46, 1.915, 0.16));
    });
}

#[derive(SystemParam)]
pub(crate) struct KeeperInput<'w> {
    travel: Option<Res<'w, HexTravelState>>,
    presence: Option<Res<'w, SoftPresence>>,
    input: Option<Res<'w, PlayerInput>>,
    keys: Option<ResMut<'w, ButtonInput<KeyCode>>>,
    map: Option<Res<'w, MapState>>,
    epi: Option<ResMut<'w, crate::first_harvest_epiphany::FirstHarvestEpiphany>>,
}

pub(crate) fn camp_keeper_interact(
    mut state: ResMut<CampKeeperState>,
    mut ctx: KeeperInput,
    close_clicks: Query<(), (Added<Pressed>, With<KeeperCloseBtn>)>,
    keepers: Query<(), With<CampKeeperNpc>>,
    quests: Option<Res<crate::starting_quests::StartingQuestState>>,
) {
    // UNBOUND-QUEST-1: until the Unbound Salvage quest is complete, E at the Camp Keeper opens
    // the shared quest card (quest_unbound.rs) instead of this plain card.
    let quest_owns_e = quests
        .as_deref()
        .is_some_and(|q| q.unbound_phase != crate::starting_quests::QuestPhase::AllCompleted);
    let here = ctx.travel.as_deref().is_some_and(|t| t.current == PlaceId::Depths);
    if !here || keepers.is_empty() {
        if state.open || state.near {
            state.open = false;
            state.near = false;
        }
        return;
    }
    let dist = ctx
        .presence
        .as_deref()
        .map_or(f32::MAX, |p| ground_dist(KEEPER_SPOT, p.position.x, p.position.z));
    state.near = dist <= TALK_REACH;

    let pressed = ctx.input.as_deref().is_some_and(|i| i.interact);
    let held = ctx.input.as_deref().is_some_and(|i| i.interact_held || i.interact);
    let esc = ctx.keys.as_deref().is_some_and(|k| k.just_pressed(KeyCode::Escape));
    let map_open = ctx.map.as_deref().is_some_and(|m| m.world_open);
    let clicked = !close_clicks.is_empty();

    if state.open {
        let leave = dist > TALK_LEAVE || map_open;
        if leave || clicked || (esc && !state.opened_frame) || (pressed && !state.opened_frame) {
            state.open = false;
            state.hold_e_until_release = held;
            if esc {
                if let Some(k) = ctx.keys.as_deref_mut() {
                    k.clear_just_pressed(KeyCode::Escape);
                }
            }
        }
    } else if pressed && state.near && !map_open && !state.hold_e_until_release && !quest_owns_e {
        state.open = true;
        state.opened_frame = true;
        state.hold_e_until_release = true;
    }
    if state.opened_frame && state.open && !pressed {
        state.opened_frame = false;
    }
    if !state.open && !held {
        state.hold_e_until_release = false;
    }
    // While the card is open, or until E is released after it closes, E stays with the
    // Camp Keeper and never reaches harvest / tend handlers.
    if state.open || state.hold_e_until_release {
        if let Some(epi) = ctx.epi.as_deref_mut() {
            epi.hunt_claims_e = true;
        }
    }
}

fn camp_keeper_ui(
    mut cmd: Commands,
    state: Res<CampKeeperState>,
    cams: Query<Entity, With<LivedUiCamera>>,
    prompt_roots: Query<Entity, With<KeeperPromptRoot>>,
    mut prompt_texts: Query<&mut Text, With<KeeperPromptText>>,
    cards: Query<Entity, With<KeeperCardRoot>>,
    quests: Option<Res<crate::starting_quests::StartingQuestState>>,
) {
    let Ok(cam) = cams.single() else { return };
    let quest_done = quests
        .as_deref()
        .is_some_and(|q| q.unbound_phase == crate::starting_quests::QuestPhase::AllCompleted);
    let gold = Color::srgb(DULL_GOLD[0], DULL_GOLD[1], DULL_GOLD[2]);

    let want_prompt = state.near && !state.open;
    match (want_prompt, prompt_roots.iter().next()) {
        (true, None) => {
            cmd.spawn((
                KeeperPromptRoot,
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
                    KeeperPromptText,
                    Node { padding: UiRect::axes(Val::Px(12.0), Val::Px(5.0)), ..default() },
                    BackgroundColor(Color::srgba(0.04, 0.03, 0.06, 0.82)),
                    Text::new(talk_prompt()),
                    TextFont { font_size: FontSize::Px(18.0), ..default() },
                    TextColor(gold),
                ));
            });
        }
        (true, Some(_)) => {
            let want = talk_prompt();
            for mut t in &mut prompt_texts {
                if t.0 != want {
                    t.0 = want.clone();
                }
            }
        }
        (false, Some(_)) => {
            for e in &prompt_roots {
                cmd.entity(e).despawn();
            }
        }
        (false, None) => {}
    }

    match (state.open, cards.iter().next()) {
        (true, None) => spawn_card(&mut cmd, cam, quest_done),
        (false, Some(_)) => {
            for e in &cards {
                cmd.entity(e).despawn();
            }
        }
        _ => {}
    }
}

fn spawn_card(cmd: &mut Commands, cam: Entity, quest_done: bool) {
    let trim = Color::srgb(CRIMSON[0], CRIMSON[1], CRIMSON[2]);
    cmd.spawn((
        KeeperCardRoot,
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(64.0),
            width: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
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
            BackgroundColor(Color::srgba(0.045, 0.035, 0.060, 0.95)),
            BorderColor::all(trim),
        ))
        .with_children(|c| {
            c.spawn((
                Text::new(OFFICE),
                TextFont { font_size: FontSize::Px(24.0), ..default() },
                TextColor(Color::srgb(DULL_GOLD[0], DULL_GOLD[1], DULL_GOLD[2])),
            ));
            c.spawn((
                Text::new(BANNER),
                TextFont { font_size: FontSize::Px(15.0), ..default() },
                TextColor(Color::srgb(0.92, 0.42, 0.48)),
            ));
            for line in LINES {
                c.spawn((
                    Text::new(line),
                    TextFont { font_size: FontSize::Px(15.0), ..default() },
                    TextColor(Color::srgb(0.86, 0.84, 0.92)),
                ));
            }
            if quest_done {
                c.spawn((
                    Text::new(crate::quest_unbound::KEEPER_DONE_LINE),
                    TextFont { font_size: FontSize::Px(15.0), ..default() },
                    TextColor(Color::srgb(DULL_GOLD[0], DULL_GOLD[1], DULL_GOLD[2])),
                ));
            }
            c.spawn((
                Button,
                KeeperCloseBtn,
                Node {
                    align_self: AlignSelf::FlexEnd,
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(5.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.24, 0.05, 0.09)),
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
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .insert_resource(HexTravelState { current: place })
            .insert_resource(SoftPresence::default())
            .insert_resource(PlayerInput::default())
            .insert_resource(MapState::default())
            .insert_resource(ButtonInput::<KeyCode>::default())
            .add_plugins(UnboundCampPlugin);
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
        app.update();
    }

    fn counts(app: &mut App) -> (usize, usize) {
        let camps = app.world_mut().query::<&UnboundCampRoot>().iter(app.world()).count();
        let keepers = app.world_mut().query::<&CampKeeperNpc>().iter(app.world()).count();
        (camps, keepers)
    }

    fn descendants(world: &World, root: Entity) -> Vec<Entity> {
        let mut out = Vec::new();
        let mut stack = vec![root];
        while let Some(e) = stack.pop() {
            out.push(e);
            if let Some(children) = world.get::<Children>(e) {
                stack.extend(children.iter());
            }
        }
        out
    }

    #[test]
    fn unbound_camp_spawns_only_in_depths_and_cleans_up_on_leave() {
        assert_eq!(ALL_PLACES.len(), 7);
        let mut app = test_app(PlaceId::Sanctuary);
        for from in ALL_PLACES {
            for to in ALL_PLACES {
                set_place(&mut app, from);
                app.update();
                set_place(&mut app, to);
                app.update();
                app.update();
                let want = if to == PlaceId::Depths { (1, 1) } else { (0, 0) };
                assert_eq!(counts(&mut app), want, "{from:?} -> {to:?}");
            }
        }
        // Leaving Depths removes every camp and keeper mesh, not only the roots.
        set_place(&mut app, PlaceId::Depths);
        app.update();
        let named = |app: &mut App| {
            app.world_mut()
                .query::<&Name>()
                .iter(app.world())
                .filter(|n| n.as_str().starts_with("UnboundCamp"))
                .count()
        };
        assert!(named(&mut app) > 20, "camp and keeper parts spawned");
        set_place(&mut app, PlaceId::Sanctuary);
        app.update();
        assert_eq!(named(&mut app), 0, "no Unbound Camp entity survives leaving Depths");
    }

    #[test]
    fn unbound_camp_footprint_and_keeper_clear_of_spawn_portals_and_npcs() {
        let spawn = Vec2::new(0.0, 1.1);
        let commander = Vec2::from_array(crate::starting_quests::DEPTHS_QUEST_GIVER_SPOT);
        let lantern = Vec2::new(0.0, -7.4);
        let peace = Vec2::ZERO;
        let center = Vec2::from_array(CAMP_CENTER);
        let keeper = Vec2::from_array(KEEPER_SPOT);
        // Footprint radius of the lowest deck plate, plus the keeper talk reach.
        let foot = Vec2::from_array(CAMP_HALF).length();
        for (name, at, clear) in [
            ("spawn pad", spawn, 6.0),
            ("Peace node", peace, 6.0),
            ("Dominion Commander", commander, 6.0),
            ("Deep Lantern", lantern, 6.0),
        ] {
            assert!(center.distance(at) > foot + clear, "{name}: camp too close ({})", center.distance(at));
            assert!(keeper.distance(at) > TALK_LEAVE + 3.2, "{name}: keeper talk reach too close");
        }
        for v in crate::depths_landing::VEIN_SPOTS {
            let v = Vec2::from_array(v);
            assert!(center.distance(v) > foot + crate::depths_landing::VEIN_USE_RADIUS + 3.0, "vein {v}");
            assert!(keeper.distance(v) > TALK_LEAVE + crate::depths_landing::VEIN_USE_RADIUS, "vein {v} keeper");
        }
        // Inside the Depths plate rail (PLAY_HALF - body radius) with the whole footprint.
        let rail = crate::terrain::PLAY_HALF - 1.0;
        for s in [-1.0_f32, 1.0] {
            assert!((CAMP_CENTER[0] + s * CAMP_HALF[0]).abs() < rail);
            assert!((CAMP_CENTER[1] + s * CAMP_HALF[1]).abs() < rail);
        }
        // Outer fringe: well away from the landing cluster.
        assert!(center.length() > 18.0, "camp sits on the outer fringe");
        // The keeper stands on the deck.
        assert!((keeper.x - center.x).abs() < CAMP_HALF[0] && (keeper.y - center.y).abs() < CAMP_HALF[1]);
        // Spawned transforms agree with the constants.
        let mut app = test_app(PlaceId::Depths);
        app.update();
        let world = app.world_mut();
        let camp_tf = world.query_filtered::<&Transform, With<UnboundCampRoot>>().single(world).copied().unwrap();
        let keeper_tf = world.query_filtered::<&Transform, With<CampKeeperNpc>>().single(world).copied().unwrap();
        assert!((camp_tf.translation.xz() - center).length() < 1e-4);
        assert!((keeper_tf.translation.xz() - keeper).length() < 1e-4);
        assert!((keeper_tf.translation.y - DECK_TOP_Y).abs() < 1e-4);
    }

    #[test]
    fn unbound_camp_colours_pass_not_brown_beige_and_rig_rules() {
        for c in PALETTE {
            let col = Color::srgb(c[0], c[1], c[2]);
            assert!(!crate::climate_plane::is_brown_beige_family(col), "palette {c:?} is brown/beige");
        }
        let mut app = test_app(PlaceId::Depths);
        app.update();
        let world = app.world_mut();
        let roots: Vec<Entity> = world
            .query_filtered::<Entity, Or<(With<UnboundCampRoot>, With<CampKeeperNpc>)>>()
            .iter(world)
            .collect();
        assert_eq!(roots.len(), 2);
        let mut checked = 0u32;
        for root in roots {
            for e in descendants(world, root) {
                if let Some(mat) = world.get::<MeshMaterial3d<StandardMaterial>>(e) {
                    let m = world.resource::<Assets<StandardMaterial>>().get(&mat.0).expect("material");
                    let em = m.emissive;
                    for c in [m.base_color, Color::LinearRgba(em)] {
                        let s = c.to_srgba();
                        assert!(!crate::climate_plane::is_brown_beige_family(c), "brown/beige {s:?}");
                        // ART_BIBLE rig rules: no leaf / green skin, no bark, no jade on bodies.
                        assert!(!(s.green > s.red + 0.08 && s.green > s.blue + 0.08), "leaf/green {s:?}");
                        checked += 1;
                    }
                }
                if let Some(light) = world.get::<PointLight>(e) {
                    assert!(!crate::climate_plane::is_brown_beige_family(light.color), "brazier light");
                }
            }
        }
        assert!(checked >= 60, "only {checked} material colours walked");
        // Every UI colour on the card and prompt.
        for c in [DULL_GOLD, CRIMSON, [0.92, 0.42, 0.48], [0.24, 0.05, 0.09]] {
            assert!(!crate::climate_plane::is_brown_beige_family(Color::srgb(c[0], c[1], c[2])), "ui {c:?}");
        }
    }

    #[test]
    fn unbound_camp_keeper_dialogue_copy_is_ascii_canon_and_opens_on_interaction() {
        let copy: Vec<&str> = [OFFICE, BANNER, LINES[0], LINES[1], LINES[2]].to_vec();
        for s in &copy {
            assert!(s.is_ascii(), "{s}");
            assert!(!s.contains('\n') && !s.contains('\n'), "single line: {s}");
            assert!(!s.contains("  "), "{s}");
        }
        assert_eq!(talk_prompt(), "E talk to Camp Keeper");
        assert!(BANNER.contains("The Unbound") && BANNER.contains("fractured Earth fringe"));
        assert!(LINES[1].contains("Vrendak the Unbound"));
        assert!(LINES[2].contains("ground the cities tolerate and can revoke"));
        let canon = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../docs/design/FACTION_LEADERS.md")).unwrap_or_default();
        if !canon.is_empty() {
            for phrase in ["Camp Keeper", "Vrendak the Unbound", "fractured Earth fringe", "ground the cities tolerate and can revoke"] {
                assert!(canon.contains(phrase), "canon phrase missing: {phrase}");
            }
        }
        assert!(include_str!("unbound_camp.rs").is_ascii());

        let mut app = test_app(PlaceId::Depths);
        app.update();
        // Far away: E does nothing.
        stand(&mut app, 0.0, 1.1);
        press_e(&mut app);
        assert!(!app.world().resource::<CampKeeperState>().open);
        // Within talk reach: prompt, then E opens the card.
        stand(&mut app, KEEPER_SPOT[0] + 1.5, KEEPER_SPOT[1]);
        app.update();
        assert!(app.world().resource::<CampKeeperState>().near);
        assert!(in_talk_reach(KEEPER_SPOT[0] + 1.5, KEEPER_SPOT[1]));
        press_e(&mut app);
        assert!(app.world().resource::<CampKeeperState>().open, "E opens the Camp Keeper card");
        // E again closes it.
        press_e(&mut app);
        assert!(!app.world().resource::<CampKeeperState>().open, "E closes the card");
        // Reopen, then leave Depths: card closes and the keeper is gone.
        press_e(&mut app);
        assert!(app.world().resource::<CampKeeperState>().open);
        set_place(&mut app, PlaceId::Heartwood);
        app.update();
        let st = app.world().resource::<CampKeeperState>();
        assert!(!st.open && !st.near);
        assert_eq!(counts(&mut app), (0, 0));
    }

    #[test]
    fn unbound_camp_salvage_plate_corners_rest_flush_on_the_upper_deck() {
        let mut app = test_app(PlaceId::Depths);
        app.update();
        let world = app.world_mut();
        let camp = world
            .query_filtered::<(Entity, &Transform), With<UnboundCampRoot>>()
            .single(world)
            .map(|(e, t)| (e, *t))
            .expect("camp root");
        let plate = descendants(world, camp.0)
            .into_iter()
            .find(|e| world.get::<Name>(*e).is_some_and(|n| n.as_str() == "UnboundCampSalvagePlate"))
            .expect("salvage plate");
        let local = *world.get::<Transform>(plate).expect("plate transform");
        let root = camp.1;
        let half = Vec3::from_array(SALVAGE_PLATE_SIZE) * 0.5;
        let mut corners = Vec::new();
        for sx in [-1.0_f32, 1.0] {
            for sy in [-1.0_f32, 1.0] {
                for sz in [-1.0_f32, 1.0] {
                    let corner = local.transform_point(Vec3::new(sx * half.x, sy * half.y, sz * half.z));
                    corners.push(root.transform_point(corner));
                }
            }
        }
        assert_eq!(corners.len(), 8);
        let min_y = corners.iter().map(|c| c.y).fold(f32::INFINITY, f32::min);
        let max_y = corners.iter().map(|c| c.y).fold(f32::NEG_INFINITY, f32::max);
        let low: Vec<Vec3> = corners.iter().copied().filter(|c| (c.y - min_y).abs() < 0.05).collect();
        assert!(!low.is_empty());
        for c in &low {
            let local_xz = root.rotation.inverse() * (*c - root.translation);
            assert!(
                local_xz.x.abs() <= 2.6 + 1e-3 && local_xz.z.abs() <= 2.1 + 1e-3,
                "lowest corner not over upper deck {local_xz:?}"
            );
        }
        assert!(min_y >= 0.0, "salvage plate sinks into the ground: min_y {min_y}");
        assert!(min_y >= 0.29, "salvage plate sinks into the upper deck: min_y {min_y}");
        assert!(
            (min_y - DECK_TOP_Y).abs() < 0.002,
            "salvage plate is not flush on the upper deck: min_y {min_y}"
        );
        println!("salvage plate corners min_y={min_y:.6} max_y={max_y:.6}");
    }
}
