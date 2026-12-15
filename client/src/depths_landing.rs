//! U11 + B7 — Depths landing and Peace tend.
//! One disk and one node, only on Depths. Use restores its hex file. No Take. No listen.

use bevy::prelude::*;

use shared::hex_travel::{
    depths_is_market, depths_is_one_turn, depths_mesh_on_sanctuary, write_hex_named,
    HexClimateFile, PlaceId,
};

use crate::first_harvest_epiphany::FirstHarvestEpiphany;
use crate::hex_travel::HexTravelState;
use crate::human_presence::SoftPresence;
use crate::input::PlayerInput;
use crate::lived_hour_bind::LivedHourBind;

const DEPTHS_NODE_CENTER: Vec3 = Vec3::new(0.0, 0.52, 0.0);
const DEPTHS_NODE_RADIUS: f32 = 0.34;
pub(crate) const DEPTHS_USE_RADIUS: f32 = 2.4;

#[derive(Component)]
struct DepthsLanding;

/// DEPTHS-PURPOSE-1 — one of the three dim crystal veins around the landing (index into `VEIN_SPOTS`).
#[derive(Component)]
pub(crate) struct DepthsVein(pub(crate) usize);

/// DEPTHS-PURPOSE-1 — the Deep Lantern's post and its bulb. The bulb brightens by stages with the veins tended.
#[derive(Component)]
pub(crate) struct DepthsLanternBulb;

/// DEPTHS-PURPOSE-1 — where the three veins stand: left, right and far ahead of the landing seat (x, z).
pub(crate) const VEIN_SPOTS: [[f32; 2]; 3] = [[-3.4, -2.6], [3.4, -2.6], [0.0, -5.4]];
/// DEPTHS-PURPOSE-1 — Use reach on a vein, inclusive, on the ground plane.
pub(crate) const VEIN_USE_RADIUS: f32 = 1.9;
const LANTERN_SPOT: [f32; 2] = [0.0, -7.4];
const BULB_HEIGHT: f32 = 3.0;
/// DEPTHS-PURPOSE-1 — the three plain lines, for Sherif's veto. No count, no bar: the lantern shows the progress.
pub const VEIN_HINT_LINE: &str = "E tend the vein · the Deep Lantern brightens";
pub const VEIN_TENDED_LINE: &str = "Vein tended · the Deep Lantern brightens";
pub const LANTERN_LIT_LINE: &str = "The Deep Lantern is lit";
const LINE_SECS: f64 = 4.2;

/// DEPTHS-PURPOSE-1 — one of the three lines above. The clean HUD lets these through, like a Take or a Tend line.
pub fn is_vein_line(line: &str) -> bool { matches!(line, VEIN_HINT_LINE | VEIN_TENDED_LINE | LANTERN_LIT_LINE) }

/// DEPTHS-PURPOSE-1 — session state of the three veins on this visit. Not saved: leaving Depths clears it.
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct DepthsVeins {
    pub tended: [bool; 3],
    /// The untended vein in Use reach this frame. Only writer: `mark_depths_node_near`.
    pub near: Option<usize>,
    pub hinted: bool,
}

impl DepthsVeins {
    pub fn stage(&self) -> usize { self.tended.iter().filter(|t| **t).count() }
    pub fn lit(&self) -> bool { self.stage() == 3 }
}

/// The untended vein nearest the body within `VEIN_USE_RADIUS` (inclusive, ground plane), if any.
pub fn vein_in_reach(tended: &[bool; 3], x: f32, z: f32) -> Option<usize> {
    let body = Vec2::new(x, z);
    (0..3)
        .filter(|i| !tended[*i])
        .map(|i| (i, body.distance(Vec2::from_array(VEIN_SPOTS[i]))))
        .filter(|(_, d)| *d <= VEIN_USE_RADIUS)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, _)| i)
}

/// A vein's colours: dim deep blue until tended, then vivid teal that glows.
pub fn vein_look(tended: bool) -> (Color, LinearRgba) {
    if tended { (Color::srgb(0.10, 0.80, 0.88), LinearRgba::new(0.03, 0.42, 0.55, 1.0)) }
    else { (Color::srgb(0.10, 0.30, 0.62), LinearRgba::new(0.03, 0.10, 0.30, 1.0)) }
}

/// The bulb at `stage` 0..=3: dark indigo, then brighter and brighter teal-white.
pub fn lantern_look(stage: usize) -> (Color, LinearRgba) {
    let t = stage.min(3) as f32 / 3.0;
    let lerp = |a: f32, b: f32| a + (b - a) * t;
    (
        Color::srgb(lerp(0.14, 0.12), lerp(0.16, 0.85), lerp(0.40, 0.98)),
        LinearRgba::new(lerp(0.02, 0.10), lerp(0.05, 1.10), lerp(0.16, 1.40), 1.0),
    )
}

#[derive(Component)]
struct DepthsPeaceNode;

#[derive(Resource, Debug, Default)]
pub struct DepthsPeaceTend {
    pub near: bool,
    pub tends: u32,
    pub last_line: String,
}

pub struct DepthsLandingPlugin;

impl Plugin for DepthsLandingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<DepthsPeaceTend>()
            .init_resource::<DepthsVeins>()
            // Claim Use before the global harvest and practice systems read it.
            .add_systems(PreUpdate, mark_depths_node_near)
            .add_systems(Update, (sync_depths_landing, tend_depths_veins, paint_depths_veins, use_depths_peace_node).chain());
    }
}

#[allow(clippy::too_many_arguments)]
fn sync_depths_landing(
    mut commands: Commands,
    travel: Res<HexTravelState>,
    mut tend: ResMut<DepthsPeaceTend>,
    veins: Option<ResMut<DepthsVeins>>,
    mut presence: ResMut<SoftPresence>,
    existing: Query<Entity, Or<(With<DepthsLanding>, With<DepthsPeaceNode>)>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let here = travel.current == PlaceId::Depths;
    if !here {
        for entity in &existing {
            commands.entity(entity).despawn();
        }
        tend.near = false;
        tend.tends = 0;
        tend.last_line.clear();
        if let Some(mut veins) = veins {
            if *veins != DepthsVeins::default() { *veins = DepthsVeins::default(); } // DEPTHS-PURPOSE-1: a visit starts with dim veins
        }
        return;
    }
    if !existing.is_empty() {
        return;
    }
    // Seat the body on the Peace disk so Use meets the node, not leftover yard harvest.
    presence.position = Vec3::new(0.0, 0.9, 1.1);
    presence.velocity = Vec3::ZERO;
    debug_assert!(depths_is_one_turn());
    debug_assert!(!depths_is_market());
    debug_assert!(!depths_mesh_on_sanctuary());
    commands.spawn((
        (
            Mesh3d(meshes.add(Cylinder::new(1.6, 0.05))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgb(0.12, 0.16, 0.22),
                emissive: LinearRgba::new(0.01, 0.02, 0.03, 1.0),
                perceptual_roughness: 0.9,
                ..default()
            })),
            Transform::from_translation(Vec3::new(0.0, 0.02, 0.0)),
        ),
        DepthsLanding,
        Name::new("DepthsLanding"),
    ));
    commands.spawn((
        (
            Mesh3d(meshes.add(Sphere::new(DEPTHS_NODE_RADIUS))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgb(0.34, 0.70, 0.72),
                emissive: LinearRgba::new(0.05, 0.18, 0.20, 1.0),
                perceptual_roughness: 0.48,
                ..default()
            })),
            Transform::from_translation(DEPTHS_NODE_CENTER),
        ),
        DepthsPeaceNode,
        Name::new("DepthsPeaceNode"),
    ));
    // DEPTHS-PURPOSE-1 — three dim veins and the Deep Lantern. Plain meshes on their own entities: no rig, no body.
    let (vein_base, vein_glow) = vein_look(false);
    let vein_mesh = meshes.add(Cone { radius: 0.34, height: 1.5 });
    for (i, [x, z]) in VEIN_SPOTS.into_iter().enumerate() {
        commands.spawn((
            (
                Mesh3d(vein_mesh.clone()),
                MeshMaterial3d(materials.add(StandardMaterial { base_color: vein_base, emissive: vein_glow, perceptual_roughness: 0.35, ..default() })),
                Transform::from_xyz(x, 0.75, z),
            ),
            DepthsVein(i),
            DepthsLanding,
            Name::new("DepthsVein"),
        ));
    }
    let [lx, lz] = LANTERN_SPOT;
    commands.spawn((
        (
            Mesh3d(meshes.add(Cylinder::new(0.14, BULB_HEIGHT))),
            MeshMaterial3d(materials.add(StandardMaterial { base_color: Color::srgb(0.26, 0.22, 0.62), perceptual_roughness: 0.6, ..default() })),
            Transform::from_xyz(lx, BULB_HEIGHT / 2.0, lz),
        ),
        DepthsLanding,
        Name::new("DepthsLantern"),
    ));
    let (bulb_base, bulb_glow) = lantern_look(0);
    commands.spawn((
        (
            Mesh3d(meshes.add(Sphere::new(0.55))),
            MeshMaterial3d(materials.add(StandardMaterial { base_color: bulb_base, emissive: bulb_glow, perceptual_roughness: 0.3, ..default() })),
            Transform::from_xyz(lx, BULB_HEIGHT + 0.3, lz),
        ),
        DepthsLanternBulb,
        DepthsLanding,
        Name::new("DepthsLanternBulb"),
    ));
}

/// DEPTHS-PURPOSE-1 — E on a dim vein tends it (the same room restore as the Peace node: no Take, no stock, no XP).
/// The lantern brightens by one stage; the third vein lights it.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn tend_depths_veins(
    input: Res<PlayerInput>,
    veins: Option<ResMut<DepthsVeins>>,
    mut bind: Option<ResMut<LivedHourBind>>,
    mut epi: Option<ResMut<FirstHarvestEpiphany>>,
    time: Option<Res<Time>>,
    ctx: (Option<Res<crate::title_screen::LaunchDoor>>, Option<Res<crate::title_screen::HouseLabel>>, Option<Res<crate::licences_screen::LicencesScreen>>, Option<Res<crate::hex_travel::PlacesPlate>>),
) {
    let Some(mut veins) = veins else { return };
    let now = time.as_deref().map_or(0.0, |t| t.elapsed_secs_f64());
    let captured = crate::title_screen::keys_captured(ctx.0.as_deref(), ctx.1.as_deref(), ctx.2.as_deref(), ctx.3.as_deref());
    let mut say = |line: &str| {
        if let Some(epi) = epi.as_deref_mut() { (epi.pulse_line, epi.pulse_until) = (line.to_string(), now + LINE_SECS); }
    };
    let Some(i) = veins.near else { return };
    if !veins.hinted && !captured {
        veins.hinted = true;
        say(VEIN_HINT_LINE);
    }
    if !input.interact || captured {
        return;
    }
    let Some(bind) = bind.as_deref_mut() else { return };
    match restore_depths_hex(bind) {
        Ok(true) => {
            veins.tended[i] = true;
            veins.near = None;
            say(if veins.lit() { LANTERN_LIT_LINE } else { VEIN_TENDED_LINE });
            info!(target: "powrush::depths", "vein {i} tended · lantern stage {}", veins.stage());
        }
        Ok(false) => {}
        Err(error) => warn!(target: "powrush::depths", %error, "Depths vein restore could not write"),
    }
}

/// DEPTHS-PURPOSE-1 — paint the veins and the bulb from the state; only when it changed or something new spawned.
fn paint_depths_veins(
    veins: Option<Res<DepthsVeins>>,
    veins_q: Query<(&DepthsVein, &MeshMaterial3d<StandardMaterial>)>,
    bulb_q: Query<&MeshMaterial3d<StandardMaterial>, With<DepthsLanternBulb>>,
    fresh: Query<Entity, Added<DepthsVein>>,
    materials: Option<ResMut<Assets<StandardMaterial>>>,
) {
    let (Some(veins), Some(mut materials)) = (veins, materials) else { return };
    if !veins.is_changed() && fresh.is_empty() { return; }
    for (vein, mat) in &veins_q {
        let (base, glow) = vein_look(veins.tended[vein.0]);
        if let Some(mut m) = materials.get_mut(&mat.0) { (m.base_color, m.emissive) = (base, glow); }
    }
    let (base, glow) = lantern_look(veins.stage());
    for mat in &bulb_q {
        if let Some(mut m) = materials.get_mut(&mat.0) { (m.base_color, m.emissive) = (base, glow); }
    }
}

fn mark_depths_node_near(
    travel: Res<HexTravelState>,
    presence: Res<SoftPresence>,
    mut tend: ResMut<DepthsPeaceTend>,
    epiphany: Option<ResMut<FirstHarvestEpiphany>>,
    veins: Option<ResMut<DepthsVeins>>,
) {
    let on_depths = travel.current == PlaceId::Depths;
    let body = Vec2::new(presence.position.x, presence.position.z);
    let center = Vec2::new(DEPTHS_NODE_CENTER.x, DEPTHS_NODE_CENTER.z);
    let near = on_depths && body.distance(center) <= DEPTHS_USE_RADIUS;
    tend.near = near;
    if let Some(mut veins) = veins {
        let reach = if on_depths { vein_in_reach(&veins.tended, presence.position.x, presence.position.z) } else { None };
        if veins.near != reach { veins.near = reach; }
    }
    if let Some(mut epiphany) = epiphany {
        // Depths is a Peace landing: Use is never a Take while standing on this hex.
        epiphany.depths_near = on_depths;
    }
}

fn use_depths_peace_node(
    input: Res<PlayerInput>,
    mut tend: ResMut<DepthsPeaceTend>,
    mut bind: Option<ResMut<LivedHourBind>>,
    veins: Option<Res<DepthsVeins>>,
    ctx: (Option<Res<crate::title_screen::LaunchDoor>>, Option<Res<crate::title_screen::HouseLabel>>, Option<Res<crate::licences_screen::LicencesScreen>>, Option<Res<crate::hex_travel::PlacesPlate>>),
) {
    if veins.is_some_and(|v| v.near.is_some()) { return; } // DEPTHS-PURPOSE-1: a dim vein in reach owns this Use
    if !tend.near || !input.interact || crate::title_screen::keys_captured(ctx.0.as_deref(), ctx.1.as_deref(), ctx.2.as_deref(), ctx.3.as_deref()) {
        return;
    }
    let Some(bind) = bind.as_deref_mut() else {
        return;
    };
    match restore_depths_hex(bind) {
        Ok(true) => {
            tend.tends = tend.tends.saturating_add(1);
            tend.last_line = "Depths Peace · teal · wet-stone · restored".into();
            info!(target: "powrush::depths", "{}", tend.last_line);
        }
        Ok(false) => {}
        Err(error) => {
            warn!(target: "powrush::depths", %error, "Depths restore could not write");
        }
    }
}

/// Restore only the loaded Depths climate and immediately write
/// `powrush_hex_depths.json`. The room-tend path moves no tons or satchel stock.
pub fn restore_depths_hex(bind: &mut LivedHourBind) -> std::io::Result<bool> {
    if bind.climate.hex_id != PlaceId::Depths.as_str() {
        return Ok(false);
    }
    bind.room_tend();
    let file =
        HexClimateFile::from_parts(PlaceId::Depths, bind.climate.clone(), bind.standing.clone());
    write_hex_named(&file)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::hex_listen::PowrushNet;
    use shared::hex_protocol::default_client_listens;
    use shared::hex_travel::{hex_file_name, read_hex_named};

    fn depths_bind() -> LivedHourBind {
        LivedHourBind {
            hour: shared::climate_node::LivedHour::new_demo(),
            climate: shared::hex_travel::depths_stub_climate(),
            standing: shared::hex_travel::depths_stub_standing(),
            week: shared::week_audit::WeekAudit::default(),
            last_line: String::new(),
            guidance_hidden: false,
            focus_id: None,
            climate_slab: None,
        }
    }

    /// Holds the shared user-dir lock and restores the previous override on drop.
    struct UserDirEnvHold {
        prev: Option<String>,
        _lock: crate::test_env::UserDirEnvGuard,
    }

    impl UserDirEnvHold {
        fn set(dir: &std::path::Path) -> Self {
            let _lock = crate::test_env::lock();
            let prev = std::env::var(shared::user_persist::USER_DIR_OVERRIDE_ENV).ok();
            std::env::set_var(shared::user_persist::USER_DIR_OVERRIDE_ENV, dir);
            Self { prev, _lock }
        }
    }

    impl Drop for UserDirEnvHold {
        fn drop(&mut self) {
            match &self.prev {
                Some(value) => std::env::set_var(shared::user_persist::USER_DIR_OVERRIDE_ENV, value),
                None => std::env::remove_var(shared::user_persist::USER_DIR_OVERRIDE_ENV),
            }
        }
    }

    #[test]
    fn depths_use_restores_its_hex_file_without_take_or_stock() {
        let dir = std::env::temp_dir().join(format!(
            "powrush-depths-tend-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::create_dir_all(&dir);
        let _hold = UserDirEnvHold::set(&dir);

        let mut app = App::new();
        let bind = depths_bind();
        let satchel_before = bind.satchel_count();
        let tons_before = bind.climate.tons_moved;
        app.insert_resource(bind);
        app.insert_resource(PlayerInput {
            interact: true,
            ..default()
        });
        app.insert_resource(DepthsPeaceTend {
            near: true,
            ..default()
        });
        app.add_systems(Update, use_depths_peace_node);
        // Persist runs on this thread so it can reenter the user-dir lock.
        app.edit_schedule(bevy::prelude::Update, |schedule| {
            schedule.set_executor(bevy::ecs::schedule::SingleThreadedExecutor::new());
        });
        crate::test_env::single_thread(&mut app);

        app.update();

        let bind = app.world().resource::<LivedHourBind>();
        let written = read_hex_named(PlaceId::Depths).expect("Depths hex file");
        assert_eq!(hex_file_name(PlaceId::Depths), "powrush_hex_depths.json");
        assert_eq!(written.hex_id, PlaceId::Depths.as_str());
        assert_eq!(written.climate.hex_id, PlaceId::Depths.as_str());
        assert_eq!(written.climate.restored_count, 1);
        assert_eq!(written.climate.tons_moved, tons_before, "not a haul");
        assert_eq!(bind.satchel_count(), satchel_before, "not a Take");
        let line = &app.world().resource::<DepthsPeaceTend>().last_line;
        assert_eq!(line, "Depths Peace · teal · wet-stone · restored");
        let lower = line.to_lowercase();
        assert!(!lower.contains("threshold"), "no threshold words");
        assert!(!lower.contains("gold"), "no gold words");
        assert!(!lower.contains("market"), "no market words");
        assert!(!lower.contains("xp"), "no xp words");
        assert_eq!(app.world().resource::<DepthsPeaceTend>().tends, 1);
        assert!(!written.standing.declared_lethal, "Depths stays Peace");
        assert!(!depths_is_market());
        assert!(!PowrushNet::Off.title_online_enabled());
        assert!(!default_client_listens());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn depths_restore_refuses_another_loaded_hex() {
        let mut bind = depths_bind();
        bind.climate = shared::hex_travel::sanctuary_fresh_climate();
        bind.standing = shared::hex_travel::sanctuary_fresh_standing();
        let before = bind.climate.clone();

        assert!(!restore_depths_hex(&mut bind).unwrap());
        assert_eq!(bind.climate, before, "hex_id guard held");
    }

    #[test]
    fn depths_hex_blocks_take_even_when_far_from_peace_node() {
        let mut app = App::new();
        app.insert_resource(HexTravelState {
            current: PlaceId::Depths,
        });
        app.insert_resource(SoftPresence {
            position: Vec3::new(20.0, 0.9, 20.0),
            velocity: Vec3::ZERO,
            grounded: true,
            ..Default::default()
        });
        app.init_resource::<DepthsPeaceTend>();
        app.init_resource::<FirstHarvestEpiphany>();
        app.add_systems(PreUpdate, mark_depths_node_near);
        app.update();
        assert!(!app.world().resource::<DepthsPeaceTend>().near);
        assert!(
            app.world()
                .resource::<FirstHarvestEpiphany>()
                .harvest_use_is_claimed(),
            "Peace hex must not harvest Take anywhere on Depths"
        );
    }

    #[test]
    fn depths_node_claims_the_same_species_agnostic_use() {
        let mut app = App::new();
        app.insert_resource(HexTravelState {
            current: PlaceId::Depths,
        });
        app.insert_resource(SoftPresence {
            position: Vec3::new(0.0, 0.9, 0.0),
            velocity: Vec3::ZERO,
            grounded: true,
            ..Default::default()
        });
        app.init_resource::<DepthsPeaceTend>();
        app.init_resource::<FirstHarvestEpiphany>();
        app.add_systems(PreUpdate, mark_depths_node_near);

        app.update();

        assert!(app.world().resource::<DepthsPeaceTend>().near);
        assert!(
            app.world()
                .resource::<FirstHarvestEpiphany>()
                .harvest_use_is_claimed(),
            "Depths Peace owns the ordinary Use edge before harvest"
        );
    }

    /// DEPTHS-USE-EDGE-TESTS-1. One `mark_depths_node_near` frame with the body at `pos` on `place`.
    /// Returns (`near`, `epiphany.depths_near`).
    fn duet1_near(place: PlaceId, pos: Vec3) -> (bool, bool) {
        let mut app = App::new();
        app.insert_resource(HexTravelState { current: place });
        app.insert_resource(SoftPresence { position: pos, velocity: Vec3::ZERO, grounded: true, ..Default::default() });
        app.init_resource::<DepthsPeaceTend>();
        app.init_resource::<FirstHarvestEpiphany>();
        app.add_systems(PreUpdate, mark_depths_node_near);
        app.update();
        (app.world().resource::<DepthsPeaceTend>().near, app.world().resource::<FirstHarvestEpiphany>().depths_near)
    }

    /// DEPTHS-USE-EDGE-TESTS-1. The Use ring is inclusive at `DEPTHS_USE_RADIUS` on the ground
    /// plane; height is not part of it.
    #[test]
    fn duet1_use_ring_is_inclusive_and_flat() {
        let r = DEPTHS_USE_RADIUS;
        assert_eq!(duet1_near(PlaceId::Depths, Vec3::new(r, 0.9, 0.0)), (true, true), "on the ring");
        assert_eq!(duet1_near(PlaceId::Depths, Vec3::new(0.0, 0.9, -r)), (true, true), "on the ring, -z");
        assert_eq!(duet1_near(PlaceId::Depths, Vec3::new(r + 0.01, 0.9, 0.0)), (false, true), "just outside");
        let d = r / 2f32.sqrt() - 0.001;
        assert_eq!(duet1_near(PlaceId::Depths, Vec3::new(d, 0.9, d)), (true, true), "diagonal inside");
        assert_eq!(duet1_near(PlaceId::Depths, Vec3::new(0.0, 50.0, 0.0)), (true, true), "height ignored");
    }

    /// DEPTHS-USE-EDGE-TESTS-1. Off Depths, standing on the node's spot is not near, and the
    /// Peace claim on Use is released.
    #[test]
    fn duet1_off_depths_is_never_near() {
        for place in [PlaceId::Sanctuary, PlaceId::Heartwood] {
            assert_eq!(duet1_near(place, Vec3::new(0.0, 0.9, 0.0)), (false, false), "{place:?}");
        }
    }

    /// DEPTHS-USE-EDGE-TESTS-1. `use_depths_peace_node` writes nothing and counts nothing when
    /// any gate is shut: not near, no Use edge, an open plate capturing keys, or no bind.
    #[test]
    fn duet1_use_gates_write_nothing() {
        let dir = std::env::temp_dir().join(format!("powrush-duet1-{}-{:?}", std::process::id(), std::thread::current().id()));
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::create_dir_all(&dir);
        let _hold = UserDirEnvHold::set(&dir);
        for gate in 0..5 {
            let mut app = App::new();
            if gate != 3 {
                app.insert_resource(depths_bind());
            }
            app.insert_resource(PlayerInput { interact: gate != 1, ..default() });
            app.insert_resource(DepthsPeaceTend { near: gate != 0, ..default() });
            match gate {
                2 => {
                    let mut plate = crate::hex_travel::PlacesPlate::default();
                    plate.open = true;
                    app.insert_resource(plate);
                }
                4 => { app.insert_resource(crate::title_screen::LaunchDoor::Title); }
                _ => {}
            }
            app.add_systems(Update, use_depths_peace_node);
            crate::test_env::single_thread(&mut app);
            app.update();
            let tend = app.world().resource::<DepthsPeaceTend>();
            assert_eq!((tend.tends, tend.last_line.as_str()), (0, ""), "gate {gate}");
            if let Some(bind) = app.world().get_resource::<LivedHourBind>() {
                assert_eq!(bind.climate.restored_count, depths_bind().climate.restored_count, "gate {gate}: no room tend");
            }
            assert!(read_hex_named(PlaceId::Depths).is_none(), "gate {gate}: no Depths file");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// DEPTHS-USE-EDGE-TESTS-1. Leaving Depths clears the tend state: near, the count and the line.
    #[test]
    fn duet1_leaving_depths_clears_the_tend_state() {
        let mut app = App::new();
        app.insert_resource(HexTravelState { current: PlaceId::Sanctuary });
        app.insert_resource(SoftPresence::default());
        app.insert_resource(DepthsPeaceTend { near: true, tends: 3, last_line: "x".into() });
        app.init_resource::<Assets<Mesh>>();
        app.init_resource::<Assets<StandardMaterial>>();
        app.add_systems(Update, sync_depths_landing);
        app.update();
        let tend = app.world().resource::<DepthsPeaceTend>();
        assert_eq!((tend.near, tend.tends, tend.last_line.as_str()), (false, 0, ""));
    }

    // ---- DEPTHS-PURPOSE-1 ----

    fn dp1_body(x: f32, z: f32) -> SoftPresence {
        SoftPresence { position: Vec3::new(x, 0.9, z), velocity: Vec3::ZERO, grounded: true, ..Default::default() }
    }

    /// DEPTHS-PURPOSE-1. The Use ring on a vein is inclusive, flat, skips tended veins and picks the nearest.
    #[test]
    fn dp1_vein_reach_is_inclusive_skips_tended_and_picks_nearest() {
        let none = [false; 3];
        let [x, z] = VEIN_SPOTS[0];
        assert_eq!(vein_in_reach(&none, x + VEIN_USE_RADIUS, z), Some(0), "on the ring");
        assert_eq!(vein_in_reach(&none, x + VEIN_USE_RADIUS + 0.01, z), None, "just outside");
        assert_eq!(vein_in_reach(&[true, false, false], x, z), None, "a tended vein is done");
        assert_eq!(vein_in_reach(&none, 0.0, 0.0), None, "the landing seat reaches no vein");
        for [vx, vz] in VEIN_SPOTS {
            assert!(Vec2::new(vx, vz).length() > DEPTHS_USE_RADIUS + 0.5, "veins stand outside the Peace node's ring");
        }
        let (a, b) = (Vec2::from_array(VEIN_SPOTS[0]), Vec2::from_array(VEIN_SPOTS[2]));
        assert!(a.distance(b) > VEIN_USE_RADIUS * 2.0, "no spot reaches two veins at once");
        assert_eq!(vein_in_reach(&none, x + 0.5, z), Some(0));
        let mid = Vec2::new(VEIN_SPOTS[1][0] - 0.2, VEIN_SPOTS[1][1]);
        assert_eq!(vein_in_reach(&none, mid.x, mid.y), Some(1));
    }

    /// DEPTHS-PURPOSE-1. Every colour the card adds is vivid blue-teal: never red-led (no brown or beige), never green-led
    /// (no leaf), and the lantern gets brighter with every stage.
    #[test]
    fn dp1_looks_are_vivid_and_the_lantern_climbs() {
        let mut colours = vec![vein_look(false).0, vein_look(true).0, Color::srgb(0.26, 0.22, 0.62)];
        colours.extend((0..=3).map(|s| lantern_look(s).0));
        for c in &colours {
            let c = c.to_srgba();
            assert!(c.blue >= c.red + 0.15, "blue leads red: {c:?}");
            assert!(c.red <= 0.60, "no warm, no beige: {c:?}");
            assert!(c.blue >= c.green * 0.9 || c.green > c.red + 0.3 && c.blue > 0.85, "no leaf green: {c:?}");
        }
        let glow = |s: usize| { let g = lantern_look(s).1; g.red + g.green + g.blue };
        assert!(glow(0) < glow(1) && glow(1) < glow(2) && glow(2) < glow(3), "stages brighten");
        let v = |t: bool| { let g = vein_look(t).1; g.red + g.green + g.blue };
        assert!(v(true) > v(false) * 2.0, "a tended vein glows");
        assert_eq!(lantern_look(9).1, lantern_look(3).1, "past three stays at three");
    }

    /// DEPTHS-PURPOSE-1. The three new lines: plain, no count or bar, no money, XP, take or tracker words.
    #[test]
    fn dp1_lines_are_quiet() {
        for line in [VEIN_HINT_LINE, VEIN_TENDED_LINE, LANTERN_LIT_LINE] {
            let l = line.to_lowercase();
            assert!(!l.chars().any(|c| c.is_ascii_digit()), "{line}: no number");
            for bad in ["gold", "market", "xp", "threshold", "take", "stock", "score", "/", "%", " of ", "quest", "progress", "peace"] {
                assert!(!l.contains(bad), "{line}: {bad}");
            }
            assert!(line.chars().count() <= 48, "{line}: short");
        }
    }

    /// DEPTHS-PURPOSE-1 helper: one app with the Depths bind, the body at (x, z), Use pressed (or not).
    fn dp1_app(x: f32, z: f32, interact: bool) -> App {
        let mut app = App::new();
        app.insert_resource(HexTravelState { current: PlaceId::Depths });
        app.insert_resource(dp1_body(x, z));
        app.insert_resource(depths_bind());
        app.insert_resource(PlayerInput { interact, ..default() });
        app.init_resource::<DepthsPeaceTend>();
        app.init_resource::<DepthsVeins>();
        app.init_resource::<FirstHarvestEpiphany>();
        app.add_systems(PreUpdate, mark_depths_node_near);
        app.add_systems(Update, (tend_depths_veins, use_depths_peace_node).chain());
        crate::test_env::single_thread(&mut app);
        app
    }

    /// DEPTHS-PURPOSE-1. The clean HUD shows these three lines (they are the only feedback) and nothing else new.
    #[test]
    fn dp1_clean_hud_lets_the_three_lines_through() {
        for line in [VEIN_HINT_LINE, VEIN_TENDED_LINE, LANTERN_LIT_LINE] {
            assert!(is_vein_line(line) && crate::hud_presets::pulse_passes_clean_hide(line), "{line}");
        }
        assert!(!is_vein_line("Vein tended") && !crate::hud_presets::pulse_passes_clean_hide("Vein tended"));
        assert!(!crate::hud_presets::pulse_passes_clean_hide(""));
    }

    /// DEPTHS-PURPOSE-1 + YARD-REGROWTH-1. Both cards widen the one clean-hide list; neither may drop the other's lines. The three yard
    /// sapling lines and the three vein lines all pass, each family claims only its own words, and the older take/tend, lunge and find lines still pass.
    #[test]
    fn dp1_yr_clean_hide_passes_yard_and_vein_lines_and_keeps_the_older_ones() {
        use crate::yard_regrowth::{pulse_line_is_sapling, GROWN_LINE, HINT_LINE, TENDED_LINE};
        let yard = [HINT_LINE, TENDED_LINE, GROWN_LINE];
        let vein = [VEIN_HINT_LINE, VEIN_TENDED_LINE, LANTERN_LIT_LINE];
        for l in yard { assert!(pulse_line_is_sapling(l) && !is_vein_line(l) && crate::hud_presets::pulse_passes_clean_hide(l), "yard line {l}"); }
        for l in vein { assert!(is_vein_line(l) && !pulse_line_is_sapling(l) && crate::hud_presets::pulse_passes_clean_hide(l), "vein line {l}"); }
        assert!(crate::hud_presets::pulse_passes_clean_hide(crate::combat_core::LUNGE_TELL_TEXT) && crate::hud_presets::pulse_passes_clean_hide(crate::droid::DROID_TELL_TEXT), "older tells still pass");
        assert!(crate::hud_presets::pulse_passes_clean_hide(&crate::loot_drops::find_toast(&shared::temper::NAMED_FINDS[0])), "a find line still passes");
        for l in ["E tend the sapling", "Vein tended", "Your tree has grown", "The Deep Lantern", "Hit Heartwood Prowler 8"] { assert!(!crate::hud_presets::pulse_passes_clean_hide(l), "near miss {l} stays hidden"); }
    }

    /// DEPTHS-PURPOSE-1. Use on a dim vein tends it: the room restore (same as the node), the lantern gains a stage, one line,
    /// no Take, and the Peace node does not also fire. The third vein lights the lantern with its own line.
    #[test]
    fn dp1_tending_three_veins_lights_the_lantern() {
        let dir = std::env::temp_dir().join(format!("powrush-dp1-{}-{:?}", std::process::id(), std::thread::current().id()));
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::create_dir_all(&dir);
        let _hold = UserDirEnvHold::set(&dir);
        let start = depths_bind().climate.restored_count;
        let mut app = dp1_app(VEIN_SPOTS[0][0], VEIN_SPOTS[0][1], true);
        app.update();
        {
            let v = app.world().resource::<DepthsVeins>();
            assert_eq!((v.tended, v.stage(), v.lit()), ([true, false, false], 1, false));
            assert_eq!(app.world().resource::<FirstHarvestEpiphany>().pulse_line, VEIN_TENDED_LINE);
            assert_eq!(app.world().resource::<LivedHourBind>().climate.restored_count, start + 1, "one room restore");
            assert_eq!(app.world().resource::<DepthsPeaceTend>().tends, 0, "the node did not also fire");
            assert!(read_hex_named(PlaceId::Depths).is_some(), "the Depths hex file was written");
        }
        for (i, [x, z]) in VEIN_SPOTS.into_iter().enumerate().skip(1) {
            app.insert_resource(dp1_body(x, z));
            app.update(); // mark: the vein is in reach
            app.update(); // tend
            let v = app.world().resource::<DepthsVeins>();
            assert!(v.tended[i], "vein {i}");
            assert_eq!(v.lit(), i == 2, "vein {i}: only the third vein lights the lantern");
            let want = if i == 2 { LANTERN_LIT_LINE } else { VEIN_TENDED_LINE };
            assert_eq!(app.world().resource::<FirstHarvestEpiphany>().pulse_line, want, "vein {i} line");
        }
        let v = app.world().resource::<DepthsVeins>();
        assert!(v.lit() && v.stage() == 3);
        assert_eq!(app.world().resource::<FirstHarvestEpiphany>().pulse_line, LANTERN_LIT_LINE);
        assert_eq!(app.world().resource::<LivedHourBind>().climate.restored_count, start + 3);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// DEPTHS-PURPOSE-1. A tended vein is not tended twice; nothing happens without Use, away from a vein, with keys captured,
    /// off Depths, or with no bind; Peace stays non-lethal and nothing is taken.
    #[test]
    fn dp1_gates_and_peace_hold() {
        let dir = std::env::temp_dir().join(format!("powrush-dp1g-{}-{:?}", std::process::id(), std::thread::current().id()));
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::create_dir_all(&dir);
        let _hold = UserDirEnvHold::set(&dir);
        let [x, z] = VEIN_SPOTS[1];
        for gate in 0..4 {
            let mut app = dp1_app(if gate == 1 { 0.0 } else { x }, if gate == 1 { 0.0 } else { z }, gate != 0);
            match gate {
                2 => { let mut plate = crate::hex_travel::PlacesPlate::default(); plate.open = true; app.insert_resource(plate); }
                3 => { app.insert_resource(HexTravelState { current: PlaceId::Sanctuary }); }
                _ => {}
            }
            app.update();
            let v = app.world().resource::<DepthsVeins>();
            assert_eq!(v.stage(), 0, "gate {gate}: no vein tended");
            let restored = app.world().resource::<LivedHourBind>().climate.restored_count;
            let want = depths_bind().climate.restored_count + (gate == 1) as u32; // away from every vein, the Peace node owns the seat's Use
            assert_eq!(restored, want, "gate {gate}");
        }
        // Tended twice: the second Use at the same spot does nothing more.
        let mut app = dp1_app(x, z, true);
        app.update();
        let after_one = app.world().resource::<LivedHourBind>().climate.restored_count;
        app.update();
        assert_eq!(app.world().resource::<DepthsVeins>().stage(), 1);
        assert_eq!(app.world().resource::<LivedHourBind>().climate.restored_count, after_one, "a tended vein does nothing more");
        assert!(!read_hex_named(PlaceId::Depths).expect("written").standing.declared_lethal, "Peace stays non-lethal");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// DEPTHS-PURPOSE-1. A dim vein in reach owns the Use: with the Peace node also near, the node does nothing; with no vein in
    /// reach the same press restores at the node (so the yield is the vein's doing).
    #[test]
    fn dp1_a_vein_in_reach_owns_the_use() {
        let dir = std::env::temp_dir().join(format!("powrush-dp1o-{}-{:?}", std::process::id(), std::thread::current().id()));
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::create_dir_all(&dir);
        let _hold = UserDirEnvHold::set(&dir);
        let start = depths_bind().climate.restored_count;
        for (near, want_restores) in [(Some(0usize), 0u32), (None, 1)] {
            let mut app = App::new();
            app.insert_resource(depths_bind());
            app.insert_resource(PlayerInput { interact: true, ..default() });
            app.insert_resource(DepthsPeaceTend { near: true, ..default() });
            app.insert_resource(DepthsVeins { near, ..default() });
            app.add_systems(Update, use_depths_peace_node);
            crate::test_env::single_thread(&mut app);
            app.update();
            assert_eq!(app.world().resource::<LivedHourBind>().climate.restored_count, start + want_restores, "near {near:?}");
            assert_eq!(app.world().resource::<DepthsPeaceTend>().tends, want_restores, "near {near:?}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// DEPTHS-PURPOSE-1. Standing near a dim vein says the hint once per visit, and only the hint.
    #[test]
    fn dp1_hint_is_said_once() {
        let dir = std::env::temp_dir().join(format!("powrush-dp1h-{}-{:?}", std::process::id(), std::thread::current().id()));
        let _ = std::fs::create_dir_all(&dir);
        let _hold = UserDirEnvHold::set(&dir);
        let mut app = dp1_app(VEIN_SPOTS[2][0], VEIN_SPOTS[2][1], false);
        app.update();
        assert_eq!(app.world().resource::<FirstHarvestEpiphany>().pulse_line, VEIN_HINT_LINE);
        assert!(app.world().resource::<DepthsVeins>().hinted);
        app.world_mut().resource_mut::<FirstHarvestEpiphany>().pulse_line.clear();
        app.update();
        assert_eq!(app.world().resource::<FirstHarvestEpiphany>().pulse_line, "", "not said again");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// DEPTHS-PURPOSE-1. On Depths the landing grows three veins, the lantern post and bulb; the bulb and veins repaint with the
    /// state; leaving Depths removes them all and resets the veins.
    #[test]
    fn dp1_props_spawn_repaint_and_clear() {
        let mut app = App::new();
        app.insert_resource(HexTravelState { current: PlaceId::Depths });
        app.insert_resource(SoftPresence::default());
        app.init_resource::<DepthsPeaceTend>();
        app.init_resource::<DepthsVeins>();
        app.init_resource::<Assets<Mesh>>();
        app.init_resource::<Assets<StandardMaterial>>();
        app.add_systems(Update, (sync_depths_landing, paint_depths_veins).chain());
        app.update();
        let count = |app: &mut App| {
            let w = app.world_mut();
            (w.query::<&DepthsVein>().iter(w).count(), w.query::<&DepthsLanternBulb>().iter(w).count(), w.query::<&DepthsLanding>().iter(w).count())
        };
        assert_eq!(count(&mut app), (3, 1, 6), "landing + 3 veins + post + bulb");
        let bulb_glow = |app: &mut App| {
            let w = app.world_mut();
            let h = w.query_filtered::<&MeshMaterial3d<StandardMaterial>, With<DepthsLanternBulb>>().single(w).unwrap().0.clone();
            let g = w.resource::<Assets<StandardMaterial>>().get(&h).unwrap().emissive;
            g.red + g.green + g.blue
        };
        let dark = bulb_glow(&mut app);
        app.world_mut().resource_mut::<DepthsVeins>().tended = [true, true, false];
        app.update();
        let mid = bulb_glow(&mut app);
        app.world_mut().resource_mut::<DepthsVeins>().tended = [true, true, true];
        app.update();
        let lit = bulb_glow(&mut app);
        assert!(dark < mid && mid < lit, "{dark} {mid} {lit}");
        {
            let w = app.world_mut();
            let mut q = w.query::<(&DepthsVein, &MeshMaterial3d<StandardMaterial>)>();
            let h = q.iter(w).next().unwrap().1 .0.clone();
            assert_eq!(w.resource::<Assets<StandardMaterial>>().get(&h).unwrap().base_color, vein_look(true).0, "a tended vein is repainted");
        }
        app.insert_resource(HexTravelState { current: PlaceId::Sanctuary });
        app.update();
        assert_eq!(count(&mut app), (0, 0, 0), "all gone off Depths");
        assert_eq!(*app.world().resource::<DepthsVeins>(), DepthsVeins::default(), "veins reset");
    }


    /// DEPTHS-PURPOSE-1 RIG TEST. The veins, lantern post and bulb are their own entities: none hangs from a rig, no rig child carries
    /// their markers, and no rig material (player, Mira, Ko, Ren, their glb materials) sits in the hue of any colour the card adds
    /// (vein dim/tended, lantern post, bulb stages 0..3) at the ss1 hue tolerance (0.03 on the normalised linear colour). The leaf and
    /// bark hues stay out of the card too: none of its colours is leaf green or bark brown.
    #[test]
    fn dp1_no_rig_wears_a_vein_or_lantern_colour() {
        use crate::human_presence::{HumanPresence, HumanPresencePlugin};
        use crate::local_human_sim::LocalHumanSimPlugin;
        use crate::sky_backdrop::SkyBackdropPlugin;
        use crate::living_ecology::LivingEcologyPlugin;
        use bevy::ecs::system::RunSystemOnce;
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_resource::<crate::climate_plane::AmbientcgTexCache>()
            .init_asset::<Image>()
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_asset::<crate::painterly_shader::PainterlyMaterial>()
            .add_plugins((LivingEcologyPlugin, SkyBackdropPlugin, HumanPresencePlugin, LocalHumanSimPlugin));
        app.finish();
        app.cleanup();
        app.world_mut().run_schedule(Startup);
        let world = app.world_mut();
        world.insert_resource(HexTravelState { current: PlaceId::Depths });
        world.init_resource::<DepthsPeaceTend>();
        world.init_resource::<DepthsVeins>();
        world.run_system_once(sync_depths_landing).expect("sync_depths_landing ran");
        let mut props = world.query_filtered::<Entity, Or<(With<DepthsVein>, With<DepthsLanternBulb>)>>();
        let props: Vec<Entity> = props.iter(world).collect();
        assert_eq!(props.len(), 4, "three veins and the bulb");
        for p in &props {
            assert!(world.get::<ChildOf>(*p).is_none(), "a prop is parented to nothing");
            assert!(world.get::<HumanPresence>(*p).is_none());
        }
        let mut roots: Vec<(String, Entity)> = Vec::new();
        let mut player = world.query_filtered::<Entity, With<HumanPresence>>();
        roots.extend(player.iter(world).map(|e| ("player".to_string(), e)));
        let mut named = world.query::<(Entity, &Name)>();
        for (e, n) in named.iter(world) {
            if ["Mira", "Ko", "Ren"].contains(&n.as_str()) { roots.push((n.as_str().to_string(), e)); }
        }
        for who in ["player", "Mira", "Ko", "Ren"] { assert!(roots.iter().any(|(n, _)| n == who), "{who} spawned"); }
        let hue = |c: LinearRgba| { let m = c.red.max(c.green).max(c.blue).max(1e-6); [c.red / m, c.green / m, c.blue / m] };
        let mut watched: Vec<Color> = vec![vein_look(false).0, vein_look(true).0, Color::srgb(0.26, 0.22, 0.62)];
        watched.extend((0..=3).map(|s| lantern_look(s).0));
        let watched_hues: Vec<[f32; 3]> = watched.iter().map(|c| hue(c.to_linear())).collect();
        let near = |c: Color| {
            let l = c.to_linear();
            let h = hue(l);
            l.red.max(l.green).max(l.blue) > 0.02 && watched_hues.iter().any(|t| h.iter().zip(t).all(|(a, b)| (a - b).abs() < 0.03))
        };
        let leaf = Color::srgb(0.36, 0.84, 0.30);
        let bark = Color::srgb(0.46, 0.34, 0.22);
        assert!(near(Color::srgb(0.10, 0.80, 0.88)) && !near(Color::srgb(0.2, 0.9, 0.3)), "the check flags a vein colour and passes green");
        assert!(!near(leaf) && !near(bark), "the card's colours are neither leaf nor bark");
        // The check is not empty: the props really wear watched colours.
        let mut prop_mats = 0;
        for p in &props {
            let mat = world.get::<MeshMaterial3d<StandardMaterial>>(*p).expect("prop material");
            let c = world.resource::<Assets<StandardMaterial>>().get(&mat.0).expect("material").base_color;
            assert!(near(c), "prop colour {:?} is watched", c.to_srgba());
            prop_mats += 1;
        }
        assert_eq!(prop_mats, 4);
        let prop_set: std::collections::HashSet<Entity> = props.iter().copied().collect();
        let mut checked = 0u32;
        let mut stack: Vec<(String, Entity)> = roots.clone();
        let mut seen = std::collections::HashSet::new();
        while let Some((who, e)) = stack.pop() {
            if !seen.insert(e) { continue; }
            assert!(!prop_set.contains(&e), "{who}: a prop is inside this rig");
            assert!(world.get::<DepthsVein>(e).is_none() && world.get::<DepthsLanternBulb>(e).is_none(), "{who}: a rig child carries a Depths prop marker");
            if let Some(children) = world.get::<Children>(e) { stack.extend(children.iter().map(|c| (who.clone(), c))); }
            if let Some(mat) = world.get::<MeshMaterial3d<StandardMaterial>>(e) {
                let c = world.resource::<Assets<StandardMaterial>>().get(&mat.0).expect("material").base_color;
                assert!(!near(c), "{who} material {:?} is in a Depths prop hue", c.to_srgba());
                checked += 1;
            }
            if let Some(mat) = world.get::<MeshMaterial3d<crate::painterly_shader::PainterlyMaterial>>(e) {
                let c = world.resource::<Assets<crate::painterly_shader::PainterlyMaterial>>().get(&mat.0).expect("painted").base.base_color;
                assert!(!near(c), "{who} painted material {:?} is in a Depths prop hue", c.to_srgba());
                checked += 1;
            }
        }
        assert!(checked >= 4, "rig materials reached: {checked}");
        let dir = std::path::PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("../assets/models/quaternius-modular-men");
        let mut glb_materials = 0;
        for who in ["mira", "ko", "ren"] {
            let bytes = std::fs::read(dir.join(format!("{who}-traveler.glb"))).expect("traveler glb on disk");
            let len = u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]) as usize;
            let json: serde_json::Value = serde_json::from_slice(&bytes[20..20 + len]).expect("glb json chunk");
            for m in json["materials"].as_array().expect("glb materials") {
                let f = &m["pbrMetallicRoughness"]["baseColorFactor"];
                let f = if f.is_array() { [f[0].as_f64().unwrap(), f[1].as_f64().unwrap(), f[2].as_f64().unwrap()] } else { [1.0; 3] };
                let c = Color::linear_rgb(f[0] as f32, f[1] as f32, f[2] as f32);
                assert!(!near(c), "{who} glb material {} {f:?} is in a Depths prop hue", m["name"].as_str().unwrap_or(""));
                glb_materials += 1;
            }
        }
        assert!(glb_materials >= 20, "glb materials checked: {glb_materials}");
    }
}
