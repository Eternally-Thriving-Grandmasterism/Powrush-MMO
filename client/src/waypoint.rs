//! WAYPOINT-1 (gameplay-audit-1 card 2). One quiet pillar in the world marks where the guidance card is sending the player.
//! It is the card's soft cue made visible: it appears only while the guidance card is up and it survives H (GOALS-ALWAYS-1: the pillar follows the
//! goal, not the card's decoration), and it never carries text, a counter or a second tracker. It reads the guidance, the Mercy nodes, the owned tree, the settings and the
//! Place, and writes none of them. Look only: no verb, no state, no save, no sound.
//! What it points at: the nearest untended glow while the card says walk / walk to a glow / tend the glow, and the owned tree while the
//! card's own gather line is up. Every other step names a key or a plate, not a place, so it shows nothing.
//! Look rules (ART_BIBLE): the glow stays the Use target, so the pillar is a thin unlit column with no light and no bloom, tall where the
//! loot pillar is short; its colour follows the Place accent (Sanctuary gold, Heartwood orchid, never a second warm colour next to the amber
//! lamp; Depths teal); the shape, not the colour, carries the meaning. Reduced motion holds it still. Comfort Low and Mobile draw one segment.
use bevy::prelude::*;
use shared::hex_travel::PlaceId;
use shared::local_settings::GraphicsPreset;
use crate::first_session_guidance::{loop_cue, FirstSessionGuidance, GuidanceObjective, LOOP_GATHER_CUE};
use crate::hex_travel::HexTravelState;
use crate::human_presence::SoftPresence;
use crate::living_practice_loop::SoftPlayerRealm;
use crate::local_settings::LocalSettingsState;
use crate::mercy_harvest_nodes::{MercyHarvestNode, NearbyMercyNode};
use crate::title_screen::LaunchDoor;
use crate::wood_expedition::{OwnedTree, WoodView};

/// COUNCIL CHOICE: the pillar's total height (m), its radius, and the ground ring (inner, outer radius).
/// WORLD-ART-HERO-1: compact floating runestone beacon height (replaces the 15m untextured shaft).
pub const PILLAR_HEIGHT: f32 = 2.6;
pub const PILLAR_RADIUS: f32 = 0.14;
pub const RING_INNER: f32 = 0.8;
pub const RING_OUTER: f32 = 1.15;
/// COUNCIL CHOICE: the pillar goes quiet once the player stands this close (m, flat), so it never fills the screen at the goal.
pub const ARRIVE_RADIUS: f32 = 2.5;
/// COUNCIL CHOICE: peak alphas (ring; pillar segments bottom to top on Medium and High; the single segment on Low and Mobile).
pub const RING_ALPHA: f32 = 0.55;
pub const SEGMENT_ALPHAS: [f32; 3] = [0.5, 0.32, 0.16];
pub const LOW_ALPHA: f32 = 0.34;
/// COUNCIL CHOICE: seconds to fade in when it appears or moves; one slow breath every PULSE_SECS dipping by at most PULSE_DEPTH.
pub const FADE_IN: f32 = 0.4;
pub const PULSE_SECS: f32 = 3.2;
pub const PULSE_DEPTH: f32 = 0.18;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaypointKind { Glow, Tree, Chain, Spot }

/// Everything the choice of target reads, gathered by the system and passed by value so the rule is one plain function.
#[derive(Debug, Clone)]
pub struct WaypointInputs {
    pub in_yard: bool,
    /// The guidance card is up (active and not dismissed by the book end). H does not take it away.
    pub card_up: bool,
    pub objective: GuidanceObjective,
    /// The card's own tree line ("Your tree is ready · chop it for wood") is showing.
    pub gather_cue: bool,
    pub player: Vec3,
    /// Every Mercy node: where it is and whether it has been tended.
    pub nodes: Vec<(Vec3, bool)>,
    pub tree: Option<Vec3>,
    /// A node is already within Use reach.
    pub node_in_range: bool,
    /// HOMELAND-PILOT-1: where the homeland chain's next step is (the beacon or the gate), when the card is not dismissed. H does not take it away.
    pub chain: Option<Vec3>,
    /// GOALS-ALWAYS-1: where the Ledger, plant or Embassy-lamp step happens in the world, when that step has a place. None today (see the update system).
    pub spot: Option<Vec3>,
}

fn flat(a: Vec3, b: Vec3) -> f32 { Vec2::new(a.x - b.x, a.z - b.z).length() }

/// The one place the pillar stands, or None. The card decides: no card, no pillar.
pub fn waypoint_target(i: &WaypointInputs) -> Option<(WaypointKind, Vec3)> {
    if !i.in_yard { return None; }
    if let Some(card) = card_target(i) { return Some(card); }
    // HOMELAND-PILOT-1: once the card names no glow or tree, the pillar stands at the homeland chain's next place, until you are in reach of it.
    let at = i.chain?;
    (!i.gather_cue && !i.node_in_range && flat(i.player, at) > crate::homeland::SPOT_REACH).then_some((WaypointKind::Chain, at))
}

fn card_target(i: &WaypointInputs) -> Option<(WaypointKind, Vec3)> {
    if !i.card_up { return None; }
    if i.gather_cue {
        let tree = i.tree?;
        return (flat(i.player, tree) > ARRIVE_RADIUS).then_some((WaypointKind::Tree, tree));
    }
    // GOALS-ALWAYS-1: the Ledger, plant and Embassy-lamp steps point at their place when they have one.
    if matches!(i.objective, GuidanceObjective::OpenLedger | GuidanceObjective::BindEscort | GuidanceObjective::PlantHouse | GuidanceObjective::PlantFabricator | GuidanceObjective::EmbassySeat) {
        return i.spot.filter(|p| flat(i.player, *p) > ARRIVE_RADIUS).map(|p| (WaypointKind::Spot, p));
    }
    // Exhaustive on purpose: a new guidance step has to say whether it names a place.
    let names_a_glow = match i.objective {
        GuidanceObjective::MoveAround | GuidanceObjective::ApproachGlowingNode | GuidanceObjective::HarvestWithInteract => true,
        GuidanceObjective::OpenInventory | GuidanceObjective::ShareAbundance | GuidanceObjective::StepCharter | GuidanceObjective::PlantHouse
        | GuidanceObjective::OpenLedger | GuidanceObjective::BindEscort | GuidanceObjective::HourTwoHeld | GuidanceObjective::PlantFabricator
        | GuidanceObjective::EmbassySeat | GuidanceObjective::HourThreeHeld | GuidanceObjective::FeelFirstEpiphany
        | GuidanceObjective::MeetCouncilWhisper | GuidanceObjective::FreeExploration => false,
    };
    if !names_a_glow || i.node_in_range { return None; }
    i.nodes.iter().filter(|(_, tended)| !*tended).map(|(p, _)| *p)
        .min_by(|a, b| flat(i.player, *a).total_cmp(&flat(i.player, *b)))
        .filter(|p| flat(i.player, *p) > ARRIVE_RADIUS)
        .map(|p| (WaypointKind::Glow, p))
}

/// The pillar's colour for a Place (sRGB). Sanctuary gold; Heartwood orchid, because the amber lamp is Heartwood's only warm colour; Depths teal.
pub fn waypoint_rgb(place: PlaceId) -> [f32; 3] {
    match place {
        PlaceId::Sanctuary => [1.0, 0.80, 0.16],
        PlaceId::Heartwood => [0.82, 0.66, 1.0],
        PlaceId::Depths => [0.25, 0.95, 0.85],
        PlaceId::TheWell => [0.35, 0.92, 0.95],
        PlaceId::Taun => [0.55, 0.85, 1.0],
        PlaceId::BroodSpire => [0.95, 0.42, 0.30],
        PlaceId::StalactiteCity => [0.96, 0.68, 0.28],
    }
}

/// How many pillar segments a preset draws: Low and Mobile one, the rest three.
pub fn segments_for(preset: GraphicsPreset) -> usize {
    match preset { GraphicsPreset::Mobile | GraphicsPreset::Low => 1, _ => 3 }
}

/// 0..=1 brightness: in over FADE_IN, then one slow breath. Reduced motion is full and still from the first frame.
pub fn waypoint_level(age: f32, reduced_motion: bool) -> f32 {
    if reduced_motion { return 1.0; }
    let inn = (age / FADE_IN).clamp(0.0, 1.0);
    inn * (1.0 - PULSE_DEPTH * 0.5 * (1.0 - (std::f32::consts::TAU * age / PULSE_SECS).cos()))
}

/// The chosen target for this frame, written by [update_waypoint_cue], read by [draw_waypoint].
#[derive(Resource, Debug, Default, Clone, PartialEq)]
pub struct WaypointCue { pub target: Option<(WaypointKind, Vec3)> }

/// The pillar's root, standing on the ground at the target.
#[derive(Component, Debug)]
pub struct Waypoint { pub place: PlaceId, pub preset: GraphicsPreset, pub age: f32, pub at: Vec3 }
/// One drawn piece; `peak` is its alpha at level 1.
#[derive(Component, Debug)]
pub struct WaypointPart { pub peak: f32 }

pub struct WaypointPlugin;
impl Plugin for WaypointPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WaypointCue>().add_systems(Update, (update_waypoint_cue, draw_waypoint).chain());
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update_waypoint_cue(
    mut cue: ResMut<WaypointCue>,
    guidance: Option<Res<FirstSessionGuidance>>,
    door: Option<Res<LaunchDoor>>,
    nearby: Option<Res<NearbyMercyNode>>,
    presence: Option<Res<SoftPresence>>,
    travel: Option<Res<HexTravelState>>,
    realm: Option<Res<SoftPlayerRealm>>,
    loop_state: (
        Option<Res<WoodView>>,
        Option<Res<crate::fabricator::FabricatorYard>>,
        Option<Res<crate::vertical_factory::FactoryYard>>,
        Option<Res<crate::hour_sacred::HourSacred>>,
    ),
    nodes: Query<(&Transform, &MercyHarvestNode)>,
    tree: Query<&Transform, With<OwnedTree>>,
    chain: Option<Res<crate::homeland::HomelandChain>>,
) {
    let next = (|| {
        let g = guidance.as_deref()?;
        let place = travel.as_ref().map(|t| t.current);
        let realm_id = realm.as_ref().and_then(|r| r.current);
        let gather = loop_cue(g, loop_state.0.as_deref(), loop_state.1.as_deref(), loop_state.2.as_deref(), loop_state.3.as_deref(), place, realm_id) == Some(LOOP_GATHER_CUE);
        let inputs = WaypointInputs {
            in_yard: door.as_deref().copied() == Some(LaunchDoor::InYard),
            // GOALS-ALWAYS-1: the pillar follows the goal, not the card's decoration, so H (guidance_hidden) no longer takes it away.
            card_up: g.active && !g.dismissed,
            objective: g.objective.clone(),
            gather_cue: gather,
            player: presence.as_ref().map_or(Vec3::ZERO, |p| p.position),
            nodes: nodes.iter().map(|(t, n)| (t.translation, n.harvests > 0)).collect(),
            tree: tree.iter().next().map(|t| t.translation),
            node_in_range: nearby.as_deref().is_some_and(|n| n.in_range),
            chain: if g.dismissed { None } else { chain.as_deref().and_then(|c| crate::homeland::chain_target(c.step, c.shown)) },
            // None: the Ledger is a plate, the House stake is planted where you stand and the Embassy lamp is a slab, so none has a world position yet.
            spot: None,
        };
        waypoint_target(&inputs)
    })();
    if cue.target != next { cue.target = next; }
}

fn pillar_material(rgb: [f32; 3]) -> StandardMaterial {
    StandardMaterial { base_color: Color::srgba(rgb[0], rgb[1], rgb[2], 0.0), unlit: true, alpha_mode: AlphaMode::Blend, cull_mode: None, ..default() }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn draw_waypoint(
    mut commands: Commands,
    cue: Res<WaypointCue>,
    time: Res<Time>,
    travel: Option<Res<HexTravelState>>,
    settings: Option<Res<LocalSettingsState>>,
    mut roots: Query<(Entity, &mut Waypoint, &mut Transform, &Children)>,
    parts: Query<(&WaypointPart, &MeshMaterial3d<StandardMaterial>)>,
    meshes: Option<ResMut<Assets<Mesh>>>,
    materials: Option<ResMut<Assets<StandardMaterial>>>,
) {
    let place = travel.as_ref().map_or(PlaceId::Sanctuary, |t| t.current);
    let preset = settings.as_ref().map_or(GraphicsPreset::Medium, |s| s.inner.graphics_preset);
    let reduced = settings.as_ref().is_some_and(|s| s.inner.reduced_motion);
    let (mut meshes, mut materials) = (meshes, materials);
    let Some((_, at)) = cue.target else {
        for (e, ..) in &roots { commands.entity(e).despawn(); }
        return;
    };
    let ground = Vec3::new(at.x, crate::vegetation::seated_ground(at.x, at.z), at.z);
    let mut live = false;
    for (e, mut wp, mut t, kids) in &mut roots {
        if wp.place != place || wp.preset != preset || live { commands.entity(e).despawn(); continue; }
        live = true;
        if wp.at.distance(ground) > 0.01 { wp.at = ground; wp.age = 0.0; t.translation = ground; }
        wp.age += time.delta_secs();
        let level = waypoint_level(wp.age, reduced);
        let Some(mats) = materials.as_mut() else { continue };
        for kid in kids.iter() {
            let Ok((part, handle)) = parts.get(kid) else { continue };
            if let Some(mut m) = mats.get_mut(&handle.0) { m.base_color = m.base_color.with_alpha(part.peak * level); }
        }
    }
    if live { return; }
    let rgb = waypoint_rgb(place);
    let segs = segments_for(preset);
    let mut root = commands.spawn((Name::new("Waypoint"), Waypoint { place, preset, age: 0.0, at: ground }, Transform::from_translation(ground), Visibility::default()));
    root.with_children(|c| {
        let mut part = |peak: f32, mesh: Mesh, at: Transform| {
            let mut e = c.spawn((WaypointPart { peak }, at, Visibility::default()));
            if let (Some(ms), Some(mats)) = (meshes.as_mut(), materials.as_mut()) { e.insert((Mesh3d(ms.add(mesh)), MeshMaterial3d(mats.add(pillar_material(rgb))))); }
        };
        part(RING_ALPHA, Annulus::new(RING_INNER, RING_OUTER).mesh().resolution(if segs == 1 { 16 } else { 32 }).build(), Transform::from_xyz(0.0, 0.06, 0.0).with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)));
        // WORLD-ART-HERO-1: cohesive floating Powrush runestone beacon (zero tall untextured cylinder shaft).
        let crystal = crate::prop_shapes::faceted_gem_mesh(0.22, 0.34);
        if segs == 1 {
            part(LOW_ALPHA, crystal, Transform::from_xyz(0.0, 1.85, 0.0));
        } else {
            part(
                SEGMENT_ALPHAS[0],
                crate::prop_shapes::octagonal_ring_mesh(0.30, 0.37, 0.045),
                Transform::from_xyz(0.0, 1.38, 0.0).with_rotation(Quat::from_rotation_x(0.18)),
            );
            part(SEGMENT_ALPHAS[1], crystal, Transform::from_xyz(0.0, 1.88, 0.0));
            part(
                SEGMENT_ALPHAS[2],
                crate::prop_shapes::octagonal_ring_mesh(0.24, 0.30, 0.04),
                Transform::from_xyz(0.0, 2.34, 0.0).with_rotation(Quat::from_rotation_z(-0.16)),
            );
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::local_settings::LocalSettings;

    const ALL: [GuidanceObjective; 16] = [
        GuidanceObjective::MoveAround, GuidanceObjective::ApproachGlowingNode, GuidanceObjective::HarvestWithInteract, GuidanceObjective::OpenInventory,
        GuidanceObjective::ShareAbundance, GuidanceObjective::StepCharter, GuidanceObjective::PlantHouse, GuidanceObjective::OpenLedger,
        GuidanceObjective::BindEscort, GuidanceObjective::HourTwoHeld, GuidanceObjective::PlantFabricator, GuidanceObjective::EmbassySeat,
        GuidanceObjective::HourThreeHeld, GuidanceObjective::FeelFirstEpiphany, GuidanceObjective::MeetCouncilWhisper, GuidanceObjective::FreeExploration,
    ];
    fn inputs(objective: GuidanceObjective) -> WaypointInputs {
        WaypointInputs {
            in_yard: true, card_up: true, objective, gather_cue: false, player: Vec3::new(0.0, 0.9, 0.0),
            nodes: vec![(Vec3::new(3.6, 0.55, 0.0), false), (Vec3::new(-2.4, 0.55, 3.1), false), (Vec3::new(1.2, 0.55, -3.4), false)],
            tree: Some(Vec3::new(14.0, 0.0, 9.0)), node_in_range: false, chain: None, spot: None,
        }
    }
    fn settings(preset: GraphicsPreset, reduced: bool) -> LocalSettingsState {
        LocalSettingsState { inner: LocalSettings { graphics_preset: preset, reduced_motion: reduced, ..Default::default() }, dirty: false }
    }
    fn app_with(place: PlaceId, objective: GuidanceObjective, nodes: &[(Vec3, u32)], st: LocalSettingsState) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default())).init_asset::<Mesh>().init_asset::<StandardMaterial>()
            .insert_resource(FirstSessionGuidance { objective, ..default() })
            .insert_resource(LaunchDoor::InYard)
            .insert_resource(SoftPresence::default())
            .insert_resource(HexTravelState { current: place })
            .insert_resource(st)
            .add_plugins(WaypointPlugin);
        for (at, harvests) in nodes {
            app.world_mut().spawn((MercyHarvestNode { name: "glow", climate_id: 0, vitality: 1.0, harvests: *harvests, pulse: 0.0 }, Transform::from_translation(*at)));
        }
        crate::test_env::single_thread(&mut app);
        app.world_mut().resource_mut::<bevy::time::Time<bevy::time::Virtual>>().set_max_delta(std::time::Duration::from_secs(30));
        app
    }
    fn tick(app: &mut App, dt: f32) { app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f32(dt))); app.update(); }
    fn roots(app: &mut App) -> Vec<Vec3> { app.world_mut().query::<(&Waypoint, &Transform)>().iter(app.world()).map(|(_, t)| t.translation).collect() }
    fn parts(app: &mut App) -> usize { app.world_mut().query::<&WaypointPart>().iter(app.world()).count() }
    fn alphas(app: &mut App) -> Vec<f32> {
        let mut q = app.world_mut().query::<(&WaypointPart, &MeshMaterial3d<StandardMaterial>)>();
        let hs: Vec<Handle<StandardMaterial>> = q.iter(app.world()).map(|(_, h)| h.0.clone()).collect();
        let mats = app.world().resource::<Assets<StandardMaterial>>();
        hs.iter().map(|h| mats.get(h).unwrap().base_color.alpha()).collect()
    }
    fn near(a: Vec3, b: Vec3) -> bool { (a.x - b.x).abs() < 1e-3 && (a.z - b.z).abs() < 1e-3 }

    /// WP1 — the card decides: walk, walk to a glow and tend the glow point at the nearest untended glow; every other step names a key or a plate and shows nothing.
    #[test]
    fn wp1_only_the_glow_steps_name_a_place() {
        for o in ALL {
            let got = waypoint_target(&inputs(o.clone()));
            let glow_step = matches!(o, GuidanceObjective::MoveAround | GuidanceObjective::ApproachGlowingNode | GuidanceObjective::HarvestWithInteract);
            assert_eq!(got.is_some(), glow_step, "{o:?}");
            if glow_step { assert_eq!(got, Some((WaypointKind::Glow, Vec3::new(3.6, 0.55, 0.0)))); }
        }
    }

    /// WP2 — no card, no pillar: dismissed (H), a hidden card, a closed door or a node already in reach each take it away.
    #[test]
    fn wp2_the_pillar_follows_the_card() {
        let base = inputs(GuidanceObjective::ApproachGlowingNode);
        assert!(waypoint_target(&base).is_some());
        assert!(waypoint_target(&WaypointInputs { card_up: false, ..base.clone() }).is_none(), "no card up, no pillar");
        assert!(waypoint_target(&WaypointInputs { in_yard: false, ..base.clone() }).is_none(), "title / naming doors");
        assert!(waypoint_target(&WaypointInputs { node_in_range: true, ..base.clone() }).is_none(), "in reach the card hides too");
        assert!(waypoint_target(&WaypointInputs { nodes: vec![], ..base.clone() }).is_none(), "nothing to point at");
        assert!(waypoint_target(&WaypointInputs { player: Vec3::new(3.6, 0.9, 0.5), nodes: vec![(Vec3::new(3.6, 0.55, 0.0), false)], ..base }).is_none(), "standing on it");
    }

    /// WP3 — the pillar moves to the next goal when a step completes: the tended glow is skipped, the next nearest untended one is chosen.
    #[test]
    fn wp3_moves_to_the_next_goal() {
        let mut i = inputs(GuidanceObjective::HarvestWithInteract);
        assert_eq!(waypoint_target(&i).unwrap().1, Vec3::new(3.6, 0.55, 0.0));
        i.nodes[0].1 = true;
        let second = waypoint_target(&i).unwrap().1;
        assert_ne!(second, Vec3::new(3.6, 0.55, 0.0));
        i.nodes[1].1 = true; i.nodes[2].1 = true;
        assert!(waypoint_target(&i).is_none(), "all tended: nothing left to point at");
    }

    /// WP4 — the card's own tree line wins over the glow and points at the owned tree; far from it only.
    #[test]
    fn wp4_the_tree_line_points_at_the_tree() {
        let mut i = inputs(GuidanceObjective::OpenInventory);
        i.gather_cue = true;
        assert_eq!(waypoint_target(&i), Some((WaypointKind::Tree, Vec3::new(14.0, 0.0, 9.0))));
        i.objective = GuidanceObjective::HarvestWithInteract;
        assert_eq!(waypoint_target(&i).unwrap().0, WaypointKind::Tree, "the tree line is the card's later line");
        i.player = Vec3::new(13.0, 0.9, 9.0);
        assert!(waypoint_target(&i).is_none(), "arrived");
        i.tree = None;
        assert!(waypoint_target(&i).is_none(), "no tree, no pillar");
    }

    /// WP13 — HOMELAND-PILOT-1: with no glow to name, the pillar stands at the chain's next place (beacon, then gate, then beacon); a glow step still wins;
    /// in reach, in a node's reach, on the tree line or outside the yard it is gone.
    #[test]
    fn wp13_the_pillar_points_at_the_homeland_chain_when_the_card_names_no_glow() {
        let beacon = Vec3::new(crate::homeland::BEACON_SPOT[0], 0.0, crate::homeland::BEACON_SPOT[1]);
        let base = WaypointInputs { chain: Some(beacon), ..inputs(GuidanceObjective::FreeExploration) };
        assert_eq!(waypoint_target(&base), Some((WaypointKind::Chain, beacon)));
        assert_eq!(waypoint_target(&WaypointInputs { card_up: false, ..base.clone() }), Some((WaypointKind::Chain, beacon)), "the chain pillar outlives the first-hours card");
        assert_eq!(waypoint_target(&WaypointInputs { objective: GuidanceObjective::MoveAround, chain: Some(beacon), ..base.clone() }).unwrap().0, WaypointKind::Glow, "a glow step wins");
        assert!(waypoint_target(&WaypointInputs { player: beacon + Vec3::new(2.0, 0.9, 0.0), ..base.clone() }).is_none(), "in reach of the beacon");
        assert!(waypoint_target(&WaypointInputs { player: beacon + Vec3::new(3.0, 0.9, 0.0), ..base.clone() }).is_some(), "just outside reach");
        assert!(waypoint_target(&WaypointInputs { node_in_range: true, ..base.clone() }).is_none(), "a node in reach keeps the card's prompt");
        assert!(waypoint_target(&WaypointInputs { gather_cue: true, tree: None, ..base.clone() }).is_none(), "the tree line cue is not talked over");
        assert!(waypoint_target(&WaypointInputs { in_yard: false, ..base.clone() }).is_none());
        assert!(waypoint_target(&WaypointInputs { chain: None, ..base }).is_none(), "no chain place, no pillar");
    }

    /// WP14 — HOMELAND-PILOT-1 wiring: in a real app the pillar follows the chain step and goes with H, with the dress hidden or at the Prowler step.
    #[test]
    fn wp14_the_real_pillar_follows_the_homeland_chain_step() {
        use crate::homeland::{chain_target, HomelandChain, ReachStep};
        let mut app = app_with(PlaceId::Sanctuary, GuidanceObjective::FreeExploration, &[], settings(GraphicsPreset::Medium, false));
        let cue = |app: &mut App, step: ReachStep, shown: bool| { app.insert_resource(HomelandChain { step, shown, raised_at: None }); tick(app, 0.1); tick(app, 0.1); app.world().resource::<WaypointCue>().target };
        for step in [ReachStep::Muster, ReachStep::Road, ReachStep::Report] {
            assert_eq!(cue(&mut app, step, true), chain_target(step, true).map(|p| (WaypointKind::Chain, p)), "{step:?}");
        }
        assert_ne!(chain_target(ReachStep::Muster, true), chain_target(ReachStep::Road, true), "the beacon and the gate are different places");
        assert_eq!(cue(&mut app, ReachStep::Prowler, true), None, "the fight is in Heartwood");
        assert_eq!(cue(&mut app, ReachStep::Done, true), None);
        assert_eq!(cue(&mut app, ReachStep::Muster, false), None, "another people has no homeland pillar");
        assert_eq!(roots(&mut app).len(), 0);
        assert!(cue(&mut app, ReachStep::Muster, true).is_some() && roots(&mut app).len() == 1, "one pillar stands");
        app.world_mut().resource_mut::<FirstSessionGuidance>().dismissed = true;
        tick(&mut app, 0.1); tick(&mut app, 0.1);
        assert_eq!(app.world().resource::<WaypointCue>().target, None, "a dismissed card (the book end) takes the pillar away");
    }

    /// WP5 — colours: Sanctuary is a vivid gold, no brown or beige in any Place, Heartwood stays off the warm side beside the amber lamp, three different colours.
    #[test]
    fn wp5_place_colours() {
        let [r, g, b] = waypoint_rgb(PlaceId::Sanctuary);
        assert!(r >= 0.95 && (0.7..=0.9).contains(&g) && b <= 0.25, "vivid gold");
        let [hr, _, hb] = waypoint_rgb(PlaceId::Heartwood);
        assert!(hb > hr, "cool, not a second warm colour next to the lamp");
        for p in [PlaceId::Sanctuary, PlaceId::Heartwood, PlaceId::Depths] {
            let c = waypoint_rgb(p);
            assert!(c.iter().cloned().fold(0.0, f32::max) >= 0.95, "bright, never muddy");
        }
        let all = [PlaceId::Sanctuary, PlaceId::Heartwood, PlaceId::Depths].map(waypoint_rgb);
        assert!(all[0] != all[1] && all[1] != all[2] && all[0] != all[2]);
    }

    /// WP6 — Comfort presets: Medium and High draw a ring and three segments; Low and Mobile a ring and one; the pillar is as tall as PILLAR_HEIGHT on every preset.
    #[test]
    fn wp6_presets_draw_what_they_can_afford() {
        assert_eq!([GraphicsPreset::Mobile, GraphicsPreset::Low, GraphicsPreset::Medium, GraphicsPreset::High, GraphicsPreset::Ultra].map(segments_for), [1, 1, 3, 3, 3]);
        for (preset, want) in [(GraphicsPreset::Low, 2), (GraphicsPreset::Medium, 4), (GraphicsPreset::High, 4)] {
            let mut app = app_with(PlaceId::Sanctuary, GuidanceObjective::MoveAround, &[(Vec3::new(3.6, 0.55, 0.0), 0)], settings(preset, false));
            tick(&mut app, 0.1); tick(&mut app, 0.1);
            assert_eq!(roots(&mut app).len(), 1, "{preset:?}: exactly one pillar");
            assert_eq!(parts(&mut app), want, "{preset:?}");
        }
        let mut app = app_with(PlaceId::Sanctuary, GuidanceObjective::MoveAround, &[(Vec3::new(3.6, 0.55, 0.0), 0)], settings(GraphicsPreset::Medium, false));
        tick(&mut app, 0.1); tick(&mut app, 0.1);
        assert_eq!(parts(&mut app), 4);
        app.world_mut().resource_mut::<LocalSettingsState>().inner.graphics_preset = GraphicsPreset::Low;
        tick(&mut app, 0.1); tick(&mut app, 0.1);
        assert_eq!((roots(&mut app).len(), parts(&mut app)), (1, 2), "a live preset change redraws at the new cost");
    }

    /// WP7 — it stands on the ground at the glow, shows from spawn, and leaves with the card (H) and returns with it.
    #[test]
    fn wp7_stands_at_the_glow_and_leaves_with_h() {
        let glow = Vec3::new(3.6, 0.55, 0.0);
        let mut app = app_with(PlaceId::Sanctuary, GuidanceObjective::MoveAround, &[(glow, 0), (Vec3::new(-2.4, 0.55, 3.1), 0)], settings(GraphicsPreset::Medium, false));
        tick(&mut app, 0.1); tick(&mut app, 0.1);
        let r = roots(&mut app);
        assert!(r.len() == 1 && near(r[0], glow), "{r:?}");
        app.world_mut().resource_mut::<FirstSessionGuidance>().dismissed = true;
        tick(&mut app, 0.1);
        assert!(roots(&mut app).is_empty() && parts(&mut app) == 0, "a dismissed card (the book end) takes it away with the card");
        app.world_mut().resource_mut::<FirstSessionGuidance>().dismissed = false;
        tick(&mut app, 0.1); tick(&mut app, 0.1);
        assert_eq!(roots(&mut app).len(), 1, "the card is back, so is the pillar");
    }

    /// GA3 — GOALS-ALWAYS-1: the pillar follows the goal, not the card's decoration. A real H (hide) and a second H leave it standing; it leaves only with a
    /// dismissed card and comes back with it. The Ledger, plant and Embassy-lamp steps point at their place when they have one, and show nothing when they do not.
    #[test]
    fn ga3_the_pillar_survives_h_and_the_goal_steps_get_a_place() {
        use crate::first_session_guidance::handle_guidance_dismiss_input;
        let glow = Vec3::new(3.6, 0.55, 0.0);
        let mut app = app_with(PlaceId::Sanctuary, GuidanceObjective::MoveAround, &[(glow, 0)], settings(GraphicsPreset::Medium, false));
        app.insert_resource(ButtonInput::<KeyCode>::default()).add_systems(Update, handle_guidance_dismiss_input)
            .insert_resource(crate::lived_hour_bind::LivedHourBind { hour: shared::climate_node::LivedHour::new_demo(), climate: Default::default(), standing: Default::default(), week: Default::default(), last_line: String::new(), guidance_hidden: false, focus_id: None, climate_slab: None });
        let tap_h = |app: &mut App| { { let mut k = app.world_mut().resource_mut::<ButtonInput<KeyCode>>(); k.release(KeyCode::KeyH); k.clear(); k.press(KeyCode::KeyH); } tick(app, 0.1); app.world_mut().resource_mut::<ButtonInput<KeyCode>>().clear(); tick(app, 0.1); };
        tick(&mut app, 0.1); tick(&mut app, 0.1);
        assert!(near(roots(&mut app)[0], glow));
        tap_h(&mut app);
        assert!(app.world().resource::<crate::lived_hour_bind::LivedHourBind>().guidance_hidden, "H is down");
        let r = roots(&mut app);
        assert!(r.len() == 1 && near(r[0], glow), "H leaves the pillar standing: {r:?}");
        tap_h(&mut app);
        assert!(!app.world().resource::<crate::lived_hour_bind::LivedHourBind>().guidance_hidden && roots(&mut app).len() == 1, "a second H changes nothing");
        app.world_mut().resource_mut::<FirstSessionGuidance>().dismissed = true;
        tick(&mut app, 0.1);
        assert!(roots(&mut app).is_empty(), "no card, no pillar");
        app.world_mut().resource_mut::<FirstSessionGuidance>().dismissed = false;
        tick(&mut app, 0.1); tick(&mut app, 0.1);
        assert_eq!(roots(&mut app).len(), 1, "the card is back, so is the pillar");
        let spot = Vec3::new(8.0, 0.0, -5.0);
        for o in [GuidanceObjective::OpenLedger, GuidanceObjective::BindEscort, GuidanceObjective::PlantHouse, GuidanceObjective::PlantFabricator, GuidanceObjective::EmbassySeat] {
            let i = WaypointInputs { spot: Some(spot), ..inputs(o.clone()) };
            assert_eq!(waypoint_target(&i), Some((WaypointKind::Spot, spot)), "{o:?} points at its place");
            assert!(waypoint_target(&WaypointInputs { spot: None, ..i.clone() }).is_none(), "{o:?}: no place, no pillar");
            assert!(waypoint_target(&WaypointInputs { player: spot, ..i }).is_none(), "{o:?}: standing on it");
        }
        assert_eq!(waypoint_target(&WaypointInputs { spot: Some(spot), ..inputs(GuidanceObjective::MoveAround) }).unwrap().0, WaypointKind::Glow, "a glow step still points at the glow");
    }

    /// WP8 — tending the glow moves the one pillar to the next glow; it is never two pillars.
    #[test]
    fn wp8_one_pillar_follows_the_step() {
        let a = Vec3::new(3.6, 0.55, 0.0);
        let b = Vec3::new(-2.4, 0.55, 3.1);
        let mut app = app_with(PlaceId::Sanctuary, GuidanceObjective::HarvestWithInteract, &[(a, 0), (b, 0)], settings(GraphicsPreset::Medium, false));
        tick(&mut app, 0.1); tick(&mut app, 0.1);
        assert!(near(roots(&mut app)[0], a));
        let mut q = app.world_mut().query::<(&mut MercyHarvestNode, &Transform)>();
        for (mut n, t) in q.iter_mut(app.world_mut()) { if near(t.translation, a) { n.harvests = 1; } }
        tick(&mut app, 0.1); tick(&mut app, 0.1);
        let r = roots(&mut app);
        assert!(r.len() == 1 && near(r[0], b), "{r:?}");
    }

    /// WP9 — the Place accent is what is drawn; leaving the Place redraws it.
    #[test]
    fn wp9_the_place_sets_the_colour() {
        let mut app = app_with(PlaceId::Sanctuary, GuidanceObjective::MoveAround, &[(Vec3::new(3.6, 0.55, 0.0), 0)], settings(GraphicsPreset::Low, false));
        tick(&mut app, 0.1); tick(&mut app, 0.1);
        let colour = |app: &mut App| {
            let mut q = app.world_mut().query::<&MeshMaterial3d<StandardMaterial>>();
            let h = q.iter(app.world()).next().unwrap().0.clone();
            let c = app.world().resource::<Assets<StandardMaterial>>().get(&h).unwrap().base_color.to_srgba();
            [c.red, c.green, c.blue]
        };
        assert_eq!(colour(&mut app), waypoint_rgb(PlaceId::Sanctuary));
        app.world_mut().resource_mut::<HexTravelState>().current = PlaceId::Heartwood;
        tick(&mut app, 0.1); tick(&mut app, 0.1);
        assert_eq!(colour(&mut app), waypoint_rgb(PlaceId::Heartwood));
    }

    /// WP10 — motion: it fades in and breathes; reduced motion is full and still from the first frame.
    #[test]
    fn wp10_reduced_motion_holds_it_still() {
        assert!(waypoint_level(0.0, false) < 0.01 && waypoint_level(0.2, false) < waypoint_level(FADE_IN, false) + 1e-4);
        let lows: Vec<f32> = (0..32).map(|i| waypoint_level(1.0 + i as f32 * 0.1, false)).collect();
        assert!(lows.iter().cloned().fold(1.0, f32::min) < 1.0 - PULSE_DEPTH * 0.5, "it breathes");
        assert!((0..32).all(|i| waypoint_level(i as f32 * 0.1, true) == 1.0));
        let draw = |reduced: bool| {
            let mut app = app_with(PlaceId::Sanctuary, GuidanceObjective::MoveAround, &[(Vec3::new(3.6, 0.55, 0.0), 0)], settings(GraphicsPreset::Medium, reduced));
            tick(&mut app, 0.1); tick(&mut app, 0.1);
            let first = alphas(&mut app);
            let mut seen = vec![first.clone()];
            for _ in 0..16 { tick(&mut app, 0.1); seen.push(alphas(&mut app)); }
            (first, seen)
        };
        let (still, seen) = draw(true);
        assert!(seen.iter().all(|a| *a == still), "reduced motion: alpha never moves");
        assert!(still.iter().all(|a| *a > 0.1), "and it is visible at once");
        let (_, seen) = draw(false);
        assert!(seen.iter().any(|a| *a != seen[seen.len() - 1]), "otherwise it moves");
    }

    /// WP11 — the real guidance state drives it: the owned-tree line (the real loop_cue) sends the pillar to the tree.
    #[test]
    fn wp11_the_real_tree_line_sends_it_to_the_tree() {
        let tree = Vec3::new(14.0, 0.0, 9.0);
        let mut app = app_with(PlaceId::Sanctuary, GuidanceObjective::OpenInventory, &[(Vec3::new(3.6, 0.55, 0.0), 0)], settings(GraphicsPreset::Medium, false));
        app.insert_resource(WoodView { unit: 0, standing: true });
        app.world_mut().spawn((OwnedTree, Transform::from_translation(tree)));
        tick(&mut app, 0.1); tick(&mut app, 0.1);
        let r = roots(&mut app);
        assert!(r.len() == 1 && near(r[0], tree), "{r:?}");
        app.world_mut().resource_mut::<FirstSessionGuidance>().dismissed = true;
        tick(&mut app, 0.1);
        assert!(roots(&mut app).is_empty());
    }

    /// WAH1-4 — waypoint beacon is compact (<= 3.0m) with sculpted meshes, never a tall untextured shaft.
    #[test]
    fn wah1_waypoint_replaces_tall_shaft_with_floating_runestone_beacon() {
        assert!(PILLAR_HEIGHT <= 3.0, "beacon must stay compact, not a sky-piercing shaft");
        let src = include_str!("waypoint.rs");
        let prod = src.split("#[cfg(test)]").next().unwrap_or(src);
        assert!(!prod.contains("Cylinder::new("), "waypoint must not build a tall cylinder shaft");
        assert!(prod.contains("faceted_gem_mesh("), "waypoint uses sculpted runestone gem");
    }

    /// WP12 — registered once in lib.rs; look only: it spawns no text, no UI node and writes no guidance, settings or save.
    #[test]
    fn wp12_registered_once_and_look_only() {
        assert_eq!(include_str!("lib.rs").matches("waypoint::WaypointPlugin").count(), 1);
        let body = include_str!("waypoint.rs").split("#[cfg(test)]").next().unwrap();
        for banned in ["Text::new", "Node {", "ResMut<FirstSessionGuidance>", "ResMut<LocalSettingsState>", "user_persist", "AudioPlayer"] {
            assert!(!body.contains(banned), "{banned}");
        }
    }
}

