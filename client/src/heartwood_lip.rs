//! U6 — Heartwood Lip dress and water bath.
//!
//! The Lip is fixed, place-scoped geometry: two walkway capsules and hanging
//! ribs, all outside the shared lamp disk. A pond step only returns the local
//! body to dry Lip ground; it never invokes house/embassy persistence.
//! Contact: info@Rathor.ai. Independent of xAI.

use bevy::prelude::*;

use shared::heartwood_lamp::{
    heartwood_bath_return, HeartwoodLipKind, HEARTWOOD_LIP_INSTANCES, WATER_POND_CENTER,
    WATER_POND_RADIUS,
};
use shared::hex_travel::{write_hex_named, HexClimateFile, PlaceId};
use shared::threshold_shelf::{
    resolve_threshold_use, threshold_use_in_reach, ThresholdPeaceNode, ThresholdShelfState,
    ThresholdUse, ThresholdVerb, THRESHOLD_NODE_CENTER, THRESHOLD_NODE_RADIUS,
    THRESHOLD_SHELF_CENTER, THRESHOLD_SHELF_SIZE,
};

use shared::local_settings::GraphicsPreset;

use crate::first_harvest_epiphany::FirstHarvestEpiphany;
use crate::hex_travel::HexTravelState;
use crate::human_presence::SoftPresence;
use crate::input::PlayerInput;
use crate::lived_hour_bind::LivedHourBind;
use crate::local_settings::LocalSettingsState;
use crate::climate_plane::{PropMesh, PropMeshFit};

const STAND_HEIGHT: f32 = 0.90;

/// CARD HEARTWOOD-VIVID-1 — the Lip props stay living-wood in shape (capsule logs, ribs, shelf), never bark-brown. Props only;
/// no body or character uses these colours. HEARTWOOD-LOOK-1: royal purple with red well under blue (was orchid and plum,
/// 0.48 / 0.34 / 0.55 red, which read pink under the gold sun).
pub(crate) const HEARTWOOD_LOG: Color = Color::srgb(0.24, 0.10, 0.64);
pub(crate) const HEARTWOOD_RIB: Color = Color::srgb(0.18, 0.07, 0.48);
pub(crate) const HEARTWOOD_SHELF: Color = Color::srgb(0.30, 0.14, 0.72);
/// HEARTWOOD-LOOK-1 — the Threshold orb wears the wells' amber lamp, the room's one warm accent (was a pale mint 0.42, 0.60, 0.48).
pub(crate) const THRESHOLD_ORB: Color = crate::climate_plane::HEARTWOOD_AMBER_LAMP;
/// HEARTWOOD-LOOK-1 — the orb's glow: the amber lamp in linear light at this share, so it reads lit like a well.
const THRESHOLD_ORB_GLOW: f32 = 0.6;

/// HEARTWOOD-LOOK-2 — the pond is vivid sapphire water (was the bath's dark teal 0.06, 0.24, 0.28 at 0.78 alpha, which read as a hole
/// in the green floor). Opaque and lit from within so shade cannot darken it. Heartwood's pond only; the Sanctuary moat keeps its bath.
pub(crate) const HEARTWOOD_POND: Color = Color::srgb(0.14, 0.50, 0.96);
/// HEARTWOOD-LOOK-2 — the pond's glow: the pond colour in linear light at this share.
pub(crate) const HEARTWOOD_POND_GLOW: f32 = 0.35;

/// HEARTWOOD-LOOK-2 — the bath's shading and roughness at this preset, wearing the pond colour, opaque, with the glow.
pub(crate) fn heartwood_pond_material(preset: GraphicsPreset) -> StandardMaterial {
    StandardMaterial {
        base_color: HEARTWOOD_POND,
        emissive: HEARTWOOD_POND.to_linear() * HEARTWOOD_POND_GLOW,
        alpha_mode: AlphaMode::Opaque,
        ..crate::water::bath_material(preset)
    }
}

#[derive(Component)]
struct HeartwoodLipProp;

#[derive(Component)]
pub(crate) struct HeartwoodWater;

#[derive(Component)]
struct ThresholdShelf;

#[derive(Component)]
struct ThresholdPeaceOrb;

#[derive(Resource, Debug, Default)]
struct HeartwoodLipState {
    active: bool,
}

#[derive(Resource, Debug, Default)]
pub struct ThresholdShelfSession {
    pub shelf: ThresholdShelfState,
    pub node: ThresholdPeaceNode,
    pub near: bool,
    pub last_line: String,
}

pub struct HeartwoodLipPlugin;

impl Plugin for HeartwoodLipPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HeartwoodLipState>()
            .init_resource::<ThresholdShelfSession>()
            // Claim the Use before the harvest tap reads it (same PreUpdate
            // seat the well / crownstone / embassy doors already use).
            .add_systems(PreUpdate, mark_threshold_near)
            .add_systems(
                Update,
                (
                    sync_heartwood_lip,
                    apply_heartwood_water_bath,
                    use_threshold_shelf,
                )
                    .chain(),
            );
    }
}

fn sync_heartwood_lip(
    mut commands: Commands,
    travel: Res<HexTravelState>,
    mut state: ResMut<HeartwoodLipState>,
    mut threshold: ResMut<ThresholdShelfSession>,
    mut presence: ResMut<SoftPresence>,
    existing: Query<
        Entity,
        Or<(
            With<HeartwoodLipProp>,
            With<HeartwoodWater>,
            With<ThresholdShelf>,
            With<ThresholdPeaceOrb>,
        )>,
    >,
    settings: Option<Res<LocalSettingsState>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let heartwood = travel.current == PlaceId::Heartwood;
    if heartwood == state.active {
        return;
    }

    for entity in &existing {
        commands.entity(entity).despawn();
    }
    state.active = heartwood;
    threshold.shelf = ThresholdShelfState::default();
    threshold.node = ThresholdPeaceNode::default();
    threshold.near = false;
    threshold.last_line.clear();
    if !heartwood {
        return;
    }

    let walkway_mesh = meshes.add(Capsule3d::new(0.32, 2.0));
    let rib_mesh = meshes.add(Cuboid::new(0.16, 0.16, 3.0));
    let walkway_material = materials.add(StandardMaterial {
        base_color: HEARTWOOD_LOG,
        perceptual_roughness: 0.94,
        ..default()
    });
    let rib_material = materials.add(StandardMaterial {
        base_color: HEARTWOOD_RIB,
        perceptual_roughness: 0.95,
        ..default()
    });

    for (index, instance) in HEARTWOOD_LIP_INSTANCES.iter().enumerate() {
        let (mesh, material, rotation, label, dress) = match instance.kind {
            HeartwoodLipKind::WalkwayCapsule => (
                walkway_mesh.clone(),
                walkway_material.clone(),
                Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
                "HeartwoodWalkwayCapsule",
                PropMesh { rel: "models/kenney-nature-kit/log_large.glb", primitive: 0, fit: PropMeshFit::Log },
            ),
            HeartwoodLipKind::HangingRib => (
                rib_mesh.clone(),
                rib_material.clone(),
                Quat::IDENTITY,
                "HeartwoodHangingRib",
                PropMesh { rel: "models/kenney-fantasy-town-kit/pillar-wood.glb", primitive: 0, fit: PropMeshFit::Rib },
            ),
        };
        commands.spawn((
            (
                Mesh3d(mesh),
                MeshMaterial3d(material),
                Transform {
                    translation: Vec3::from_array(instance.center),
                    rotation,
                    ..default()
                },
            ),
            dress,
            HeartwoodLipProp,
            Name::new(format!("{label}_{index}")),
        ));
    }

    commands.spawn((
        (
            Mesh3d(meshes.add(Cuboid::new(
                THRESHOLD_SHELF_SIZE[0],
                THRESHOLD_SHELF_SIZE[1],
                THRESHOLD_SHELF_SIZE[2],
            ))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: HEARTWOOD_SHELF,
                emissive: LinearRgba::new(0.016, 0.007, 0.002, 1.0),
                perceptual_roughness: 0.93,
                ..default()
            })),
            Transform::from_translation(Vec3::from_array(THRESHOLD_SHELF_CENTER)),
        ),
        ThresholdShelf,
        Name::new("ThresholdShelfLookTend"),
    ));

    commands.spawn((
        (
            Mesh3d(meshes.add(Sphere::new(THRESHOLD_NODE_RADIUS))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: THRESHOLD_ORB,
                emissive: THRESHOLD_ORB.to_linear() * THRESHOLD_ORB_GLOW,
                perceptual_roughness: 0.58,
                ..default()
            })),
            Transform::from_translation(Vec3::from_array(THRESHOLD_NODE_CENTER)),
        ),
        ThresholdPeaceOrb,
        Name::new("ThresholdPeaceNode"),
    ));

    let preset = settings
        .as_ref()
        .map(|state| state.inner.graphics_preset)
        .unwrap_or(GraphicsPreset::Medium);
    commands.spawn((
        (
            Mesh3d(meshes.add(Cylinder::new(WATER_POND_RADIUS, 0.04))),
            MeshMaterial3d(materials.add(heartwood_pond_material(preset))),
            Transform::from_xyz(WATER_POND_CENTER[0], 0.01, WATER_POND_CENTER[1]),
        ),
        HeartwoodWater,
        crate::water::BathMark,
        Name::new("HeartwoodBath"),
    ));

    set_presence_on_dry_lip(&mut presence);
}

fn set_presence_on_dry_lip(presence: &mut SoftPresence) {
    if let Some([x, z]) = heartwood_bath_return(
        PlaceId::Heartwood,
        WATER_POND_CENTER[0],
        WATER_POND_CENTER[1],
    ) {
        presence.position = Vec3::new(x, STAND_HEIGHT, z);
        presence.velocity = Vec3::ZERO;
        presence.grounded = true;
    }
}

pub fn apply_bath_to_presence(place: PlaceId, presence: &mut SoftPresence) -> bool {
    let Some([x, z]) = heartwood_bath_return(place, presence.position.x, presence.position.z)
    else {
        return false;
    };
    presence.position = Vec3::new(x, STAND_HEIGHT, z);
    presence.velocity = Vec3::ZERO;
    presence.grounded = true;
    true
}

fn apply_heartwood_water_bath(travel: Res<HexTravelState>, mut presence: ResMut<SoftPresence>) {
    let _ = apply_bath_to_presence(travel.current, &mut presence);
}

/// Reach test plus the harvest hand-off. Runs in PreUpdate so
/// `handle_interact_harvest` sees `threshold_near` on the same Use edge and
/// returns before any Take, thriving line, or stock credit.
fn mark_threshold_near(
    travel: Res<HexTravelState>,
    presence: Res<SoftPresence>,
    mut session: ResMut<ThresholdShelfSession>,
    epiphany: Option<ResMut<FirstHarvestEpiphany>>,
) {
    let in_reach = threshold_use_in_reach(travel.current, presence.position.x, presence.position.z);
    session.near = in_reach;
    if let Some(mut epiphany) = epiphany {
        if epiphany.threshold_near != in_reach {
            epiphany.threshold_near = in_reach;
        }
    }
}

fn use_threshold_shelf(
    input: Res<PlayerInput>,
    travel: Res<HexTravelState>,
    mut session: ResMut<ThresholdShelfSession>,
    mut bind: Option<ResMut<LivedHourBind>>,
    ctx: (Option<Res<crate::title_screen::LaunchDoor>>, Option<Res<crate::title_screen::HouseLabel>>, Option<Res<crate::licences_screen::LicencesScreen>>, Option<Res<crate::hex_travel::PlacesPlate>>),
) {
    if !session.near {
        return;
    }
    if !session.shelf.looked {
        let _ = session.shelf.apply(ThresholdVerb::Look);
        session.last_line = session.node.speech();
        info!(target: "powrush::threshold", "{}", session.last_line);
    }
    if !input.interact || crate::title_screen::keys_captured(ctx.0.as_deref(), ctx.1.as_deref(), ctx.2.as_deref(), ctx.3.as_deref()) {
        return;
    }
    // At the pipe the Peace Use is a Tend, never a harvest Take.
    if resolve_threshold_use(session.near) != ThresholdUse::Tend {
        return;
    }
    let _ = session.shelf.apply(ThresholdVerb::Tend);
    session.last_line = session.node.tend();
    if let Some(bind) = bind.as_deref_mut() {
        ink_room_tend(travel.current, bind);
    }
    info!(target: "powrush::threshold", "{}", session.last_line);
}

/// The pipe Tend leaves restored ink on the room it happened in, then writes
/// that room's own hex file so the ink survives without waiting for a leave.
/// The hex_id guard means one room's numbers can never land in another's file.
/// INK-ROOM-WARN-1. True when the room's hex file was written. False when the guard refuses the room (nothing to write)
/// or the write failed (a `warn!` line, never player text). Callers may ignore it.
pub fn ink_room_tend(place: PlaceId, bind: &mut LivedHourBind) -> bool {
    if bind.climate.hex_id != place.as_str() {
        return false;
    }
    bind.room_tend();
    let file = HexClimateFile::from_parts(place, bind.climate.clone(), bind.standing.clone());
    match write_hex_named(&file) {
        Ok(()) => true,
        Err(e) if shared::hex_travel::hex_write_kept_newer(&e) => false,
        Err(e) => { warn!(target: "powrush::threshold", "room ink write failed: {e}"); false }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::input::gamepad::GamepadRumbleRequest;
    use bevy::MinimalPlugins;

    use crate::abundance_journey_echo::AbundanceJourneyEcho;
    use crate::first_session_guidance::FirstSessionGuidance;
    use crate::harvest_feel::SoftRbePool;
    use crate::hour_sacred::HourSacred;
    use crate::lived_hour_support::RbeUiSync;
    use crate::living_practice_loop::{LivingPracticeLoop, SoftPlayerRealm};
    use crate::mercy_harvest_nodes::{MercyHarvestNode, NearbyMercyNode};
    use crate::soft_play_bindings;
    use crate::thriving_moments::{ThrivingKind, ThrivingMoments};
    use crate::world_answer::WorldAnswer;
    use shared::heartwood_lamp::{
        heartwood_lip_is_valid, in_heartwood_lamp_disk, in_heartwood_water, HeartwoodLipKind,
        HEARTWOOD_BATH_RETURN,
    };
    use shared::hex_travel::{confirm_leave, hex_file_name, places_eligible, read_hex_named};
    use shared::user_persist::{persist_path, USER_DIR_OVERRIDE_ENV};
    use shared::stranger_loop_proof::hour_three_held_fixture;
    use shared::threshold_shelf::{
        threshold_node_is_valid, threshold_shelf_is_valid, visit_threshold, ThresholdPeaceNode,
        ThresholdShelfState, ThresholdVerb, THRESHOLD_PEACE_VERBS, THRESHOLD_SHELF_CENTER,
    };

    /// HEARTWOOD-LOOK-1 P1 — the prop colours this card touches (the rig test is hwl1_r2 in living_ecology.rs). Entering Heartwood spawns
    /// the Lip; every log, rib and the shelf wear royal purple (red at most 45 percent of blue), none of them leaf, green-skin, bark or the
    /// banned brown and beige family, and none has a child mesh. The Threshold orb wears the amber lamp and glows amber.
    #[test]
    fn hwl1_p1_lip_props_are_royal_purple_and_the_orb_is_the_amber_lamp() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default())).init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<Image>();
        app.insert_resource(HexTravelState { current: PlaceId::Heartwood });
        app.init_resource::<HeartwoodLipState>().init_resource::<ThresholdShelfSession>().init_resource::<SoftPresence>();
        app.add_systems(Update, sync_heartwood_lip);
        app.update();
        let leaf = |c: Color| { let c = c.to_srgba(); c.green > c.red + 0.08 && c.green > c.blue + 0.08 };
        let bark = |c: Color| { let c = c.to_srgba(); c.red > c.green && c.green > c.blue && c.red - c.blue >= 0.12 && c.red <= 0.34 };
        let world = app.world_mut();
        let mut props = world.query_filtered::<(&MeshMaterial3d<StandardMaterial>, Option<&Children>), Or<(With<HeartwoodLipProp>, With<ThresholdShelf>)>>();
        let handles: Vec<Handle<StandardMaterial>> = props.iter(world).map(|(m, kids)| { assert!(kids.is_none(), "a prop has no child mesh"); m.0.clone() }).collect();
        let mut orb = world.query_filtered::<&MeshMaterial3d<StandardMaterial>, With<ThresholdPeaceOrb>>();
        let orb_handle = orb.single(world).unwrap().0.clone();
        let mats = world.resource::<Assets<StandardMaterial>>();
        let seen: Vec<Color> = handles.iter().map(|h| mats.get(h).unwrap().base_color).collect();
        assert_eq!(seen.len(), HEARTWOOD_LIP_INSTANCES.len() + 1, "every Lip instance and the shelf");
        for c in &seen {
            let s = c.to_srgba();
            assert!(s.red <= 0.45 * s.blue && s.blue >= 0.4, "royal purple, not pink: {s:?}");
            assert!(!leaf(*c) && !bark(*c) && !crate::climate_plane::is_brown_beige_family(*c), "{s:?}");
        }
        let orb = mats.get(&orb_handle).unwrap();
        assert_eq!(orb.base_color, crate::climate_plane::HEARTWOOD_AMBER_LAMP, "the orb is the amber lamp");
        let e = orb.emissive;
        assert!(e.red > e.green && e.green > e.blue && e.red > 0.3, "it glows amber: {e:?}");
        assert!(!leaf(orb.base_color) && !bark(orb.base_color) && !crate::climate_plane::is_brown_beige_family(orb.base_color));
    }

    /// HEARTWOOD-LOOK-2 T3 (rig colour pinned) — the Heartwood pond is vivid sapphire (blue well over red and green), opaque and glowing at
    /// every preset, not the bath's dark teal that read as a hole; and the Lip spawns the pond wearing exactly that material.
    #[test]
    fn hwl2_t3_pond_is_vivid_sapphire_water_not_a_hole() {
        let s = HEARTWOOD_POND.to_srgba();
        assert_eq!((s.red, s.green, s.blue), (0.14, 0.50, 0.96));
        assert!(s.blue > s.green + 0.4 && s.green > s.red + 0.3, "vivid blue, not pink or brown: {s:?}");
        assert!(!crate::climate_plane::is_brown_beige_family(HEARTWOOD_POND));
        let bath = crate::water::bath_material(GraphicsPreset::Medium).base_color.to_srgba();
        assert!(s.blue > bath.blue + 0.5 && s.green > bath.green + 0.2, "far brighter than the old dark bath {bath:?}");
        assert_eq!(HEARTWOOD_POND_GLOW, 0.35);
        for preset in GraphicsPreset::ALL {
            let m = heartwood_pond_material(preset);
            assert_eq!((m.base_color, m.alpha_mode), (HEARTWOOD_POND, AlphaMode::Opaque), "{preset:?}");
            let want = HEARTWOOD_POND.to_linear() * HEARTWOOD_POND_GLOW;
            assert_eq!((m.emissive.red, m.emissive.green, m.emissive.blue), (want.red, want.green, want.blue), "{preset:?}");
            assert!(m.emissive.blue > m.emissive.green && m.emissive.green > m.emissive.red && m.emissive.blue > 0.2, "{:?}", m.emissive);
        }
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default())).init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<Image>();
        app.insert_resource(HexTravelState { current: PlaceId::Heartwood });
        app.init_resource::<HeartwoodLipState>().init_resource::<ThresholdShelfSession>().init_resource::<SoftPresence>();
        app.add_systems(Update, sync_heartwood_lip);
        app.update();
        let world = app.world_mut();
        let mut q = world.query_filtered::<&MeshMaterial3d<StandardMaterial>, With<HeartwoodWater>>();
        let h = q.single(world).expect("one pond").0.clone();
        let m = world.resource::<Assets<StandardMaterial>>().get(&h).unwrap();
        assert_eq!((m.base_color, m.alpha_mode), (HEARTWOOD_POND, AlphaMode::Opaque));
    }

    /// Body standing at the existing shelf with the real harvest loop live and
    /// a glowing node in reach, so the Use edge is genuinely contested.
    fn pipe_app(place: PlaceId, x: f32, z: f32) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.insert_resource(HexTravelState { current: place });
        app.insert_resource(SoftPresence {
            position: Vec3::new(x, STAND_HEIGHT, z),
            velocity: Vec3::ZERO,
            grounded: true,
            ..Default::default()
        });
        app.insert_resource(HourSacred {
            session: Default::default(),
            complete: true,
            hour_three_complete: true,
        });
        app.init_resource::<PlayerInput>();
        app.init_resource::<ThresholdShelfSession>();
        app.init_resource::<ButtonInput<KeyCode>>();
        app.init_resource::<FirstSessionGuidance>();
        app.init_resource::<ThrivingMoments>();
        app.init_resource::<AbundanceJourneyEcho>();
        app.init_resource::<SoftRbePool>();
        app.init_resource::<WorldAnswer>();
        app.init_resource::<RbeUiSync>();
        app.init_resource::<SoftPlayerRealm>();
        app.add_message::<GamepadRumbleRequest>();

        let node = app
            .world_mut()
            .spawn(MercyHarvestNode {
                name: "Verdant well",
                climate_id: 2,
                vitality: 1.0,
                harvests: 0,
                pulse: 0.0,
            })
            .id();
        app.insert_resource(NearbyMercyNode {
            entity: Some(node),
            name: Some("Verdant well"),
            distance: 0.5,
            in_range: true,
            nodes_exist: true,
            last_harvested: None,
        });

        app.add_plugins(crate::first_harvest_epiphany::FirstHarvestEpiphanyPlugin);
        // A seated book leaves the practice strip live, and it credits a mercy
        // harvest straight off the E key, so the Use edge is contested twice.
        app.add_plugins(crate::living_practice_loop::LivingPracticeLoopPlugin);
        app.insert_resource(LivingPracticeLoop {
            active: true,
            ..default()
        });
        app.add_systems(PreUpdate, mark_threshold_near);
        app.add_systems(Update, use_threshold_shelf);
        crate::test_env::single_thread(&mut app); // CI-HANG-1: no pool worker runs a system while the lock is held.
        app
    }

    /// One real E: the key edge and the derived `PlayerInput` edge together,
    /// the way `input::sync_player_input` hands them to the frame.
    fn press_use_once(app: &mut App) {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(soft_play_bindings::INTERACT);
        app.world_mut().resource_mut::<PlayerInput>().interact = true;
        app.update();
        app.world_mut().resource_mut::<PlayerInput>().interact = false;
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.release(soft_play_bindings::INTERACT);
        keys.clear();
    }

    fn harvest_voice_spoke(app: &App) -> bool {
        app.world()
            .resource::<ThrivingMoments>()
            .fired
            .contains(&ThrivingKind::FirstMercyHarvest)
    }

    /// Practice harvests counted so far, across any surface it has cleared.
    fn practice_credits(app: &App) -> u32 {
        let practice = app.world().resource::<LivingPracticeLoop>();
        practice.surfaces_cleared * practice.harvests_needed + practice.mercy_harvests_on_surface
    }

    fn spoken_line(app: &App) -> String {
        app.world()
            .resource::<ThresholdShelfSession>()
            .last_line
            .clone()
    }
    /// ENV-GUARD-2 — sets `POWRUSH_USER_DIR` to `dir`; drop restores the prior value, then removes `dir`, also on a panic.
    struct UserDirOverride(Option<String>, std::path::PathBuf);
    impl UserDirOverride { fn set(dir: &std::path::Path) -> Self { let prev = std::env::var(USER_DIR_OVERRIDE_ENV).ok(); std::env::set_var(USER_DIR_OVERRIDE_ENV, dir); Self(prev, dir.to_path_buf()) } }
    impl Drop for UserDirOverride { fn drop(&mut self) { match self.0.take() { Some(v) => std::env::set_var(USER_DIR_OVERRIDE_ENV, v), None => std::env::remove_var(USER_DIR_OVERRIDE_ENV) } let _ = std::fs::remove_dir_all(&self.1); } }

    /// The re-walk fail: the pipe Tend spoke, but Heartwood's climate stayed
    /// 0/0, so the file written on leave was blank and the House bill could
    /// never see the second well. One E must leave restored ink on this room.
    #[test]
    fn one_e_at_the_pipe_inks_the_heartwood_room_climate() {
        let dir = std::env::temp_dir().join(format!(
            "powrush-hw-lip-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let _lock = crate::test_env::lock();
        let _user_dir = UserDirOverride::set(&dir);

        let mut app = pipe_app(
            PlaceId::Heartwood,
            THRESHOLD_SHELF_CENTER[0],
            THRESHOLD_SHELF_CENTER[2],
        );
        use bevy::ecs::schedule::SingleThreadedExecutor;
        app.edit_schedule(bevy::prelude::PreUpdate, |s| {
            s.set_executor(SingleThreadedExecutor::new());
        });
        app.edit_schedule(bevy::prelude::Update, |s| {
            s.set_executor(SingleThreadedExecutor::new());
        });
        crate::test_env::single_thread(&mut app);
        let mut heartwood = shared::hex_travel::heartwood_stub_climate();
        heartwood.hex_id = PlaceId::Heartwood.as_str().into();
        app.insert_resource(LivedHourBind {
            hour: shared::climate_node::LivedHour::new_demo(),
            climate: heartwood,
            standing: shared::hex_travel::heartwood_stub_standing(),
            week: shared::week_audit::WeekAudit::default(),
            last_line: String::new(),
            guidance_hidden: false,
            focus_id: None,
            climate_slab: None,
        });
        app.update();

        let before = app.world().resource::<LivedHourBind>().climate.clone();
        let satchel_before = app.world().resource::<LivedHourBind>().satchel_count();
        assert_eq!(before.restored_count, 0, "Heartwood starts blank");

        press_use_once(&mut app);

        let bind = app.world().resource::<LivedHourBind>();
        assert_eq!(bind.climate.restored_count, 1, "the tend inked this room");
        assert_eq!(bind.climate.tons_moved, 0, "a Tend is still not a haul");
        assert_eq!(bind.climate.hex_id, PlaceId::Heartwood.as_str());
        assert_eq!(
            bind.satchel_count(),
            satchel_before,
            "a Tend is not a Take: no stock moved"
        );

        let written = read_hex_named(PlaceId::Heartwood).expect("Heartwood hex in scratch dir");
        assert_eq!(written.climate.restored_count, 1);
        assert_eq!(written.climate.tons_moved, 0);
        assert!(persist_path(&hex_file_name(PlaceId::Heartwood)).starts_with(&dir));
        assert!(read_hex_named(PlaceId::Sanctuary).is_none() && read_hex_named(PlaceId::Depths).is_none());
    }

    /// One room's numbers must never be stamped into another room's file.
    #[test]
    fn ink_refuses_a_room_whose_climate_is_not_loaded() {
        let mut bind = LivedHourBind {
            hour: shared::climate_node::LivedHour::new_demo(),
            climate: shared::hex_travel::sanctuary_fresh_climate(),
            standing: shared::hex_travel::sanctuary_fresh_standing(),
            week: shared::week_audit::WeekAudit::default(),
            last_line: String::new(),
            guidance_hidden: false,
            focus_id: None,
            climate_slab: None,
        };

        // Standing "on Heartwood" while Sanctuary climate is loaded: refuse.
        ink_room_tend(PlaceId::Heartwood, &mut bind);

        assert_eq!(bind.climate.restored_count, 0);
        assert_eq!(bind.climate.hex_id, PlaceId::Sanctuary.as_str());
    }

    /// The steward walk: face the node, one E, the line leaves Idle.
    #[test]
    fn one_e_at_the_pipe_leaves_idle_and_does_not_take() {
        let _env = crate::test_env::lock(); // POOL-READ-LOCK-1: maybe_welcome_back reads the saved hex.
        let mut app = pipe_app(
            PlaceId::Heartwood,
            THRESHOLD_SHELF_CENTER[0],
            THRESHOLD_SHELF_CENTER[2],
        );
        app.update();

        let looked = spoken_line(&app);
        assert!(looked.contains("Idle"), "look line reads Idle: {looked}");
        assert!(
            app.world()
                .resource::<FirstHarvestEpiphany>()
                .threshold_near,
            "the pipe claims the Use before the harvest tap reads it"
        );

        press_use_once(&mut app);

        let tended = spoken_line(&app);
        assert_ne!(tended, looked, "one E must change the spoken line");
        assert!(
            !tended.contains("Idle"),
            "Idle after one E is a fail: {tended}"
        );
        assert!(tended.contains("Tended"));
        for verb in THRESHOLD_PEACE_VERBS {
            assert!(tended.contains(verb));
        }

        // That E was a Tend: the harvest tap did not swallow it.
        let epiphany = app.world().resource::<FirstHarvestEpiphany>();
        assert_eq!(epiphany.harvests_this_session, 0, "E must not Take");
        assert!(!epiphany.first_harvest_lived);
        assert!(
            !epiphany.pulse_line.contains("Take"),
            "no harvest voice on this E: {}",
            epiphany.pulse_line
        );

        // No harvest voice anywhere on that press — not from the harvest tap,
        // and not from the practice strip listening to the same key.
        assert!(
            !harvest_voice_spoke(&app),
            "the harvest-taken line must not show for a Tend"
        );
        assert_eq!(
            practice_credits(&app),
            0,
            "a Tend at the pipe is not practice harvest credit"
        );

        // Stock did not drop as if Taken.
        let pool = app.world().resource::<SoftRbePool>();
        assert_eq!(pool.harvests, 0, "Tend must not credit a harvest");
        assert_eq!(pool.vitality, 0.0);
        assert!(
            app.world()
                .resource::<NearbyMercyNode>()
                .last_harvested
                .is_none(),
            "no node was harvested"
        );
        assert_eq!(
            app.world().resource::<ThresholdShelfSession>().node.tends,
            1
        );
    }

    /// The harvest voice has more than one mouth: the harvest tap speaks it,
    /// and the practice strip speaks it straight off the E key. Standing at the
    /// pipe and pressing again must not open either of them.
    #[test]
    fn repeated_e_at_the_pipe_never_speaks_the_harvest_voice() {
        let _env = crate::test_env::lock(); // POOL-READ-LOCK-1: maybe_welcome_back reads the saved hex.
        let mut app = pipe_app(
            PlaceId::Heartwood,
            THRESHOLD_SHELF_CENTER[0],
            THRESHOLD_SHELF_CENTER[2],
        );
        app.update();

        for press in 1..=5 {
            press_use_once(&mut app);
            let line = spoken_line(&app);
            assert!(!line.contains("Idle"), "press {press} read Idle: {line}");
            assert!(
                !line.contains("Take") && !line.contains("harvest"),
                "press {press} spoke a Take: {line}"
            );
            assert!(
                !harvest_voice_spoke(&app),
                "press {press} let the harvest-taken line through"
            );
            assert_eq!(
                practice_credits(&app),
                0,
                "press {press} credited a harvest"
            );
            assert_eq!(
                app.world().resource::<SoftRbePool>().harvests,
                0,
                "press {press} moved stock"
            );
            assert_eq!(
                app.world()
                    .resource::<FirstHarvestEpiphany>()
                    .harvests_this_session,
                0,
                "press {press} took"
            );
            assert_eq!(
                app.world().resource::<ThresholdShelfSession>().node.tends,
                press,
                "every press is one Tend"
            );
        }
    }

    /// Away from the pipe the Use is released, so the global Take still lives.
    #[test]
    fn away_from_the_pipe_the_harvest_keeps_the_use() {
        let _env = crate::test_env::lock(); // POOL-READ-LOCK-1: maybe_welcome_back reads the saved hex.
        for (place, x, z) in [
            (
                PlaceId::Sanctuary,
                THRESHOLD_SHELF_CENTER[0],
                THRESHOLD_SHELF_CENTER[2],
            ),
            (
                PlaceId::Heartwood,
                THRESHOLD_SHELF_CENTER[0],
                THRESHOLD_SHELF_CENTER[2] - 9.0,
            ),
        ] {
            let mut app = pipe_app(place, x, z);
            app.update();
            press_use_once(&mut app);
            assert!(
                !app.world()
                    .resource::<FirstHarvestEpiphany>()
                    .threshold_near,
                "{place:?}: the pipe must not claim the Use from here"
            );
            assert!(
                spoken_line(&app).is_empty(),
                "{place:?}: no Threshold speech away from the shelf"
            );
            assert_eq!(
                app.world().resource::<ThresholdShelfSession>().node.tends,
                0
            );
            // Take is still the choice out here — the guard is the only change.
            assert_eq!(
                app.world()
                    .resource::<FirstHarvestEpiphany>()
                    .harvests_this_session,
                1,
                "{place:?}: the global harvest Take still owns this Use"
            );
            assert_eq!(app.world().resource::<SoftRbePool>().harvests, 1);
            assert!(
                harvest_voice_spoke(&app),
                "{place:?}: the harvest voice still belongs to Take out here"
            );
            assert!(
                practice_credits(&app) >= 1,
                "{place:?}: practice credit still rides the ordinary Take"
            );
        }
    }

    #[test]
    fn lip_has_two_capsules_and_no_instance_reaches_lamp() {
        assert!(heartwood_lip_is_valid());
        assert_eq!(
            HEARTWOOD_LIP_INSTANCES
                .iter()
                .filter(|instance| instance.kind == HeartwoodLipKind::WalkwayCapsule)
                .count(),
            2
        );
        assert!(HEARTWOOD_LIP_INSTANCES
            .iter()
            .all(|instance| { !in_heartwood_lamp_disk(instance.center[0], instance.center[2]) }));
    }

    #[test]
    fn water_bath_keeps_book_embassy_and_places_return() {
        let house = hour_three_held_fixture();
        let before = house.clone();
        let mut presence = SoftPresence {
            position: Vec3::new(WATER_POND_CENTER[0], -0.2, WATER_POND_CENTER[1]),
            velocity: Vec3::new(0.0, -4.0, 0.0),
            grounded: false,
            ..Default::default()
        };

        assert!(apply_bath_to_presence(PlaceId::Heartwood, &mut presence));
        assert_eq!(house, before, "bath must not write the house pack");
        assert!(house.hour_three_complete);
        assert!(house.embassy.seated);
        assert!(places_eligible(house.complete, house.hour_three_complete));
        assert_eq!(
            confirm_leave(
                house.complete,
                house.hour_three_complete,
                PlaceId::Heartwood,
                PlaceId::Sanctuary,
            ),
            Ok(PlaceId::Sanctuary)
        );
        assert_eq!(
            [presence.position.x, presence.position.z],
            HEARTWOOD_BATH_RETURN
        );
        assert!(!in_heartwood_lamp_disk(
            presence.position.x,
            presence.position.z
        ));
        assert!(!in_heartwood_water(
            presence.position.x,
            presence.position.z
        ));
    }

    #[test]
    fn sanctuary_never_applies_heartwood_bath() {
        let mut presence = SoftPresence {
            position: Vec3::new(WATER_POND_CENTER[0], STAND_HEIGHT, WATER_POND_CENTER[1]),
            velocity: Vec3::ZERO,
            grounded: true,
            ..Default::default()
        };
        assert!(!apply_bath_to_presence(PlaceId::Sanctuary, &mut presence));
    }

    #[test]
    fn threshold_roof_look_tend_keeps_house_and_places() {
        assert!(threshold_shelf_is_valid());
        assert!(threshold_node_is_valid());
        let house = hour_three_held_fixture();
        let before = house.clone();
        let mut shelf = ThresholdShelfState::default();
        let mut node = ThresholdPeaceNode::default();
        let _ = visit_threshold(&mut shelf, ThresholdVerb::Look, &house);
        let receipt = visit_threshold(&mut shelf, ThresholdVerb::Tend, &house);
        let speech = node.tend();
        assert!(THRESHOLD_PEACE_VERBS
            .iter()
            .all(|verb| speech.contains(verb)));
        assert!(receipt.hour_three_complete);
        assert!(receipt.embassy_seated);
        assert_eq!(house, before);
        assert!(places_eligible(house.complete, house.hour_three_complete));
        assert_eq!(
            confirm_leave(
                house.complete,
                house.hour_three_complete,
                PlaceId::Heartwood,
                PlaceId::Sanctuary,
            ),
            Ok(PlaceId::Sanctuary)
        );
    }
    fn pw_root() -> std::path::PathBuf { std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").canonicalize().unwrap() }
    fn pw_tick(app: &mut App, root: &std::path::Path, n: usize) { for _ in 0..n { crate::test_env::with_bevy_asset_root(root, || { app.update(); bevy::tasks::tick_global_task_pools_on_main_thread(); }); } }
    fn pw_boot(root: &std::path::Path, preset: GraphicsPreset) -> App {
        use bevy::prelude::AssetPlugin;
        let mut app = App::new();
        app.set_error_handler(bevy::ecs::error::ignore).add_plugins((MinimalPlugins, AssetPlugin { file_path: root.join("assets").into_os_string().into_string().unwrap(), watch_for_changes_override: Some(false), use_asset_processor_override: Some(false), ..AssetPlugin::default() }, bevy::image::ImagePlugin::default(), bevy::mesh::MeshPlugin, bevy::gltf::GltfPlugin::default(), bevy::world_serialization::WorldSerializationPlugin)).init_asset::<Image>().init_asset::<Mesh>().init_asset::<StandardMaterial>().insert_resource(crate::local_settings::LocalMeshLodFeel { preset }).insert_resource(crate::living_practice_loop::SoftPlayerRealm { current: Some(0) }).insert_resource(HexTravelState { current: PlaceId::Heartwood }).insert_resource(SoftPresence::default()).insert_resource(PlayerInput::default()).add_plugins((crate::climate_plane::ClimatePlanePlugin, HeartwoodLipPlugin, crate::heartwood_wards::HeartwoodWardsPlugin));
        app.finish(); app.cleanup(); crate::test_env::single_thread(&mut app); app.world_mut().run_schedule(Startup); app
    }
    fn pw_drawn(mesh: &Mesh, tf: &Transform) -> (Vec3, Vec3, Vec3, f32, usize) {
        let pos = mesh.attribute(Mesh::ATTRIBUTE_POSITION).and_then(|a| a.as_float3()).unwrap();
        let nrm = mesh.attribute(Mesh::ATTRIBUTE_NORMAL).and_then(|a| a.as_float3()).unwrap();
        let (mut ix, tris) = match mesh.indices() { Some(bevy::mesh::Indices::U16(i)) => (i.iter().map(|&u| u as usize).collect::<Vec<_>>(), i.len() / 3), Some(bevy::mesh::Indices::U32(i)) => (i.iter().map(|&u| u as usize).collect::<Vec<_>>(), i.len() / 3), None => ((0..pos.len()).collect(), 0) };
        ix.sort_unstable(); ix.dedup();
        let (mut lo, mut hi, mut top_y, mut top_n, mut rad) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN), f32::MIN, Vec3::ZERO, 0_f32);
        for i in ix { let w = tf.transform_point(Vec3::from_array(pos[i])); lo = lo.min(w); hi = hi.max(w); rad = rad.max((w.x - tf.translation.x).hypot(w.z - tf.translation.z)); if w.y > top_y { top_y = w.y; top_n = tf.rotation * Vec3::from_array(nrm[i]); } }
        (lo, hi, top_n, rad, tris)
    }
    #[test]
    fn props_wire_1b_lip_walkways_and_ribs_swap_world_fit() {
        let _g = crate::test_env::lock(); let root = pw_root(); let mut app = pw_boot(&root, GraphicsPreset::Medium); pw_tick(&mut app, &root, 1);
        let ids = |app: &mut App| { let mut q = app.world_mut().query::<(&Name, &Transform, &Mesh3d)>(); q.iter(app.world()).filter(|(n, _, _)| n.as_str().starts_with("HeartwoodWalkway") || n.as_str().starts_with("HeartwoodHangingRib")).map(|(n, t, m)| (n.as_str().to_string(), *t, m.0.id())).collect::<Vec<_>>() };
        let pre = ids(&mut app); assert_eq!(pre.len(), 7, "spawn");
        for _ in 0..900 { pw_tick(&mut app, &root, 1); if ids(&mut app).iter().all(|(_, _, h)| pre.iter().all(|p| p.2 != *h)) { break; } }
        let rows = ids(&mut app); assert!(rows.len() == 7 && rows.iter().all(|(_, _, h)| pre.iter().all(|p| p.2 != *h)), "swap");
        let meshes = app.world().resource::<Assets<Mesh>>();
        let (mut walks, mut ribs) = (Vec::new(), Vec::new());
        for (name, tf, id) in &rows {
            let (lo, hi, top_n, rad, tris) = pw_drawn(meshes.get(*id).unwrap(), tf);
            let idx: usize = name.rsplit_once('_').unwrap().1.parse().unwrap(); let inst = &HEARTWOOD_LIP_INSTANCES[idx];
            let want_r = if name.starts_with("HeartwoodWalkway") { Quat::from_rotation_z(std::f32::consts::FRAC_PI_2) } else { Quat::IDENTITY };
            assert!(tf.rotation.dot(want_r).abs() > 1.0 - 1e-4 && (tf.translation - Vec3::from_array(inst.center)).length() < 1e-4 && (tf.scale - Vec3::ONE).length() < 1e-4 && rad <= inst.footprint_radius + 1e-3, "{name} {rad}");
            if name.starts_with("HeartwoodWalkway") { let size = hi - lo; assert!((size.x - 2.64).abs() < 0.03 && (size.y - 0.64).abs() < 0.03 && (size.z - 0.64).abs() < 0.03 && (lo.y + 0.02).abs() < 0.02 && tris == 96 && top_n.y > 0.9, "{name} {lo} {size} {tris} {top_n}"); walks.push(*id); if walks.len() == 1 { eprintln!("PW1B walkway_base_y={} size={size:?} top_n={top_n:?}", lo.y); } }
            else { let size = hi - lo; let mid = (lo + hi) * 0.5; assert!((size.x - 0.16).abs() < 0.01 && (size.y - 0.16).abs() < 0.01 && (size.z - 3.0).abs() < 0.01 && (mid - Vec3::from_array(inst.center)).length() < 0.01, "{name} {size} {mid}"); ribs.push(*id); eprintln!("PW1B rib {name} y0={} y1={} mid_y={}", lo.y, hi.y, mid.y); }
        }
        assert!(walks.len() == 2 && ribs.len() == 5 && walks.iter().all(|h| *h == walks[0]) && ribs.iter().all(|h| *h == ribs[0])); let (bw, br) = (walks[0], ribs[0]);
        let settle = |app: &mut App, root: &std::path::Path| { let (mut prev, mut same) = (usize::MAX, 0); for _ in 0..40 { pw_tick(app, root, 1); let n = { let w = app.world(); let s = w.resource::<AssetServer>(); w.resource::<Assets<Mesh>>().ids().filter(|id| s.get_path(*id).is_none()).count() }; if n == prev { same += 1; if same >= 4 { return n; } } else { prev = n; same = 0; } } prev }; let n0 = settle(&mut app, &root);
        for _ in 0..3 {
            app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Sanctuary; pw_tick(&mut app, &root, 2);
            app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Heartwood; let mut ok = false;
            for _ in 0..90 { pw_tick(&mut app, &root, 1); let now = ids(&mut app); if now.len() == 7 && now.iter().all(|(_, _, h)| *h == bw || *h == br) { ok = true; break; } }
            assert!(ok, "reentry");
        }
        let pin = app.world().resource::<AssetServer>().load::<Mesh>(bevy::gltf::GltfAssetLabel::Primitive { mesh: 0, primitive: 0 }.from_asset("models/kenney-fantasy-town-kit/pillar-wood.glb")); for _ in 0..900 { pw_tick(&mut app, &root, 1); if app.world().resource::<Assets<Mesh>>().get(&pin).is_some() { break; } }
        { let (w, s) = (app.world(), app.world().resource::<AssetServer>()); assert!(w.resource::<Assets<Mesh>>().get(&pin).is_some() && s.get_path(pin.id()).is_some() && s.get_path(bw).is_none() && s.get_path(br).is_none(), "pin"); }
        assert_eq!(settle(&mut app, &root), n0, "mesh leak");
    }
    #[test]
    fn props_wire_1b_missing_glb_keeps_primitive() {
        let _g = crate::test_env::lock(); let dir = std::env::temp_dir().join(format!("pw1b4_{}", std::process::id())); let _ = std::fs::remove_dir_all(&dir); std::fs::create_dir_all(dir.join("assets")).unwrap();
        let mut app = pw_boot(&dir, GraphicsPreset::Medium); pw_tick(&mut app, &dir, 1);
        let ids = |app: &mut App| { let mut q = app.world_mut().query::<(&Name, &Mesh3d)>(); q.iter(app.world()).filter(|(n, _)| n.as_str().starts_with("HeartwoodWalkway") || n.as_str().starts_with("HeartwoodHangingRib")).map(|(_, m)| m.0.id()).collect::<Vec<_>>() };
        let pre = ids(&mut app); assert_eq!(pre.len(), 7); pw_tick(&mut app, &dir, 8); let now = ids(&mut app); assert_eq!(now, pre);
        let meshes = app.world().resource::<Assets<Mesh>>(); assert!(now.iter().all(|id| meshes.get(*id).is_some()));
        let server = app.world().resource::<AssetServer>();
        for rel in ["models/kenney-nature-kit/log_large.glb", "models/kenney-fantasy-town-kit/pillar-wood.glb", "models/kenney-fantasy-town-kit/pillar-stone.glb"] { assert!(server.get_handle::<Mesh>(bevy::gltf::GltfAssetLabel::Primitive { mesh: 0, primitive: 0 }.from_asset(rel)).is_none() && server.get_handle::<Mesh>(bevy::gltf::GltfAssetLabel::Primitive { mesh: 0, primitive: 1 }.from_asset(rel)).is_none(), "{rel}"); }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// IRW1 — `ink_room_tend` says whether the room's hex file was written: true after a write, false when the guard
    /// refuses the room or the write failed (the failure is logged, not shown to the player).
    #[test]
    fn irw1_ink_room_tend_reports_whether_it_wrote() {
        let tmp = std::env::temp_dir().join(format!("powrush-irw1-{}", std::process::id()));
        let key = shared::user_persist::USER_DIR_OVERRIDE_ENV;
        let _env = crate::test_env::lock();
        let prev = std::env::var(key).ok();
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let bind = || LivedHourBind {
            hour: shared::climate_node::LivedHour::new_demo(),
            climate: shared::hex_travel::heartwood_stub_climate(),
            standing: shared::hex_travel::heartwood_stub_standing(),
            week: shared::week_audit::WeekAudit::default(),
            last_line: String::new(),
            guidance_hidden: false,
            focus_id: None,
            climate_slab: None,
        };
        let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            std::env::set_var(key, tmp.join("ok"));
            let wrote = ink_room_tend(PlaceId::Heartwood, &mut bind());
            let on_disk = shared::hex_travel::read_hex_named(PlaceId::Heartwood).is_some();
            let refused = ink_room_tend(PlaceId::Sanctuary, &mut bind());
            let blocker = tmp.join("blocker");
            std::fs::write(&blocker, b"a file, not a dir").unwrap();
            std::env::set_var(key, blocker.join("sub"));
            let failed = ink_room_tend(PlaceId::Heartwood, &mut bind());
            (wrote, on_disk, refused, failed)
        }));
        match prev { Some(v) => std::env::set_var(key, v), None => std::env::remove_var(key) }
        let _ = std::fs::remove_dir_all(&tmp);
        let (wrote, on_disk, refused, failed) = ran.unwrap();
        assert!(wrote && on_disk, "a good dir writes the room's hex file");
        assert!(!failed, "a dir that cannot be made means no write");
        assert!(!refused, "a room whose climate is not loaded is refused, nothing written");
    }

    /// KNQ1 — a newer-stamped hex file kept by `write_hex_named` reads as kept, not failed; a real write failure does not.
    #[test]
    fn knq1_kept_newer_is_not_a_failed_write() {
        use shared::hex_travel::{hex_file_name, hex_write_kept_newer};
        let tmp = std::env::temp_dir().join(format!("powrush-knq1-{}", std::process::id()));
        let key = shared::user_persist::USER_DIR_OVERRIDE_ENV;
        let _env = crate::test_env::lock();
        let prev = std::env::var(key).ok();
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let file = HexClimateFile::from_parts(PlaceId::Heartwood, shared::hex_travel::heartwood_stub_climate(), shared::hex_travel::heartwood_stub_standing());
        let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            std::env::set_var(key, tmp.join("ok"));
            shared::user_persist::write_named(&hex_file_name(PlaceId::Heartwood), r#"{"standing":{"v":99}}"#).unwrap();
            let kept = write_hex_named(&file).err().map(|e| hex_write_kept_newer(&e));
            let blocker = tmp.join("blocker");
            std::fs::write(&blocker, b"a file, not a dir").unwrap();
            std::env::set_var(key, blocker.join("sub"));
            let failed = write_hex_named(&file).err().map(|e| hex_write_kept_newer(&e));
            (kept, failed)
        }));
        match prev { Some(v) => std::env::set_var(key, v), None => std::env::remove_var(key) }
        let _ = std::fs::remove_dir_all(&tmp);
        let (kept, failed) = ran.unwrap();
        assert_eq!(kept, Some(true), "a newer stamp on disk is kept, not a failure");
        assert_eq!(failed, Some(false), "a dir that cannot be made is a real failure");
        assert!(!hex_write_kept_newer(&std::io::Error::other("newer hex standing stamp on disk; kept")), "the message alone is not the marker");
    }

    fn lt2_bind() -> LivedHourBind {
        LivedHourBind {
            hour: shared::climate_node::LivedHour::new_demo(),
            climate: shared::hex_travel::heartwood_stub_climate(),
            standing: shared::hex_travel::heartwood_stub_standing(),
            week: shared::week_audit::WeekAudit::default(),
            last_line: String::new(),
            guidance_hidden: false,
            focus_id: None,
            climate_slab: None,
        }
    }

    /// LEAD-TESTS-2 (AMEND-139 survivor `I2`). A failed room-ink write logs exactly one `powrush::threshold` warning; a good one logs none.
    #[test]
    fn lt2_ink_room_tend_warns_once_on_failure_and_never_on_success() {
        crate::test_env::failure_logs_once("lt2-ink", "powrush::threshold", true, false, || ink_room_tend(PlaceId::Heartwood, &mut lt2_bind()));
    }

    /// LEAD-TESTS-2 (AMEND-139 survivor `I5`). A newer-stamped hex file on disk is kept, so `ink_room_tend` returns false and
    /// logs nothing; the file is untouched. Without the kept-newer arm the same call would log a write-failure warning.
    #[test]
    fn lt2_ink_room_tend_on_a_kept_newer_file_logs_nothing() {
        let scratch = crate::test_env::UserDirScratch::new("lt2-ink-newer");
        scratch.good();
        let name = shared::hex_travel::hex_file_name(PlaceId::Heartwood);
        let newer = r#"{"standing":{"v":99}}"#;
        shared::user_persist::write_named(&name, newer).unwrap();
        let (kept, warns) = crate::test_env::warn_count("powrush::threshold", || ink_room_tend(PlaceId::Heartwood, &mut lt2_bind()));
        assert_eq!((kept, warns), (false, 0), "kept newer is false and silent");
        assert_eq!(shared::user_persist::read_named(&name).unwrap(), newer, "the newer file was kept, not written over");
        let file = HexClimateFile::from_parts(PlaceId::Heartwood, shared::hex_travel::heartwood_stub_climate(), shared::hex_travel::heartwood_stub_standing());
        assert_eq!(write_hex_named(&file).unwrap_err().to_string(), "newer hex standing stamp on disk; kept", "the kept-newer error still reads as it did before AMEND-139");
    }
}
