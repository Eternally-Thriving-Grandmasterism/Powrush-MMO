/*!
 * Human Presence — v22.12.0
 *
 * Ground, jump, mount, breath, carry.
 * Feel-move: FixedUpdate @ 60 Hz, accel toward wish, stop-on-release (no ice-skate).
 *
 * H-2026-09-11-B (PERSON_READ_SPEC §4): the body is a stacked-capsule person
 * instead of one capsule, and the stance shows what the sim already holds —
 * idle stand, stride, reach-to-glow on the existing Peace **E**, heavy / winded
 * carry. Presentation only: no new verb, no sim write, no HUD surface, so the
 * read survives the **H** hush and the climate slab keeps Place · well mood.
 * Asset budget: capsule / sphere primitives plus the one Sanctuary warm-gold
 * accent at the hand. No mesh, no anim pack, no new texture.
 *
 * H-2026-09-11-E3 (NPC_SCHEDULE_SPEC): local person-read rhymes with LivingDay
 * schedule posts, sacred-five work intent, and Place·mood greet. The local
 * stacked-capsule stays presentation — not an NPC roster. Hour finishes with
 * zero scheduled persons. No mesh dump, no second HUD.
 *
 * H-2026-09-16-MESH-PERSONA-HANDS: Comfort L/M/H [`MeshLodPlan`] drives
 * [`procedural_detail_scale`] on the lived stacked-capsule. Low stays
 * primitives / capsule-readable. High may gate `persona_commit_dress_active`
 * only when an authored glb is already present — no `.glb` dump. face ≠ class.
 * Practices after House. No race lobby. No second HUD.
 * Cite [`docs/MESH_PERSONA_COURT.md`] · [`docs/ASSET_BUDGET_COURT.md`] @ `5eff19c`.
 *
 * CARD L3 PEOPLE-DOOR-LAND — reuse spawn_human_presence. Wake maps
 * PeopleLanding onto existing Place boot / Threshold shelf transform.
 * Do not rewrite the stacked-capsule mesh. 0 meshes.
 *
 * CARD L7 ARRIVAL-BEAT — People-door land plays one short beat from
 * existing fog / camera / SoftPresence. Keyed by PeopleLanding, not a
 * new hex. Ambrosian = lift on Sanctuary disk (FORK A). mothership-over-Earth
 * PRESENTATION; no hull mesh. 0 meshes.
 *
 * CARD F5 WRONG-DOOR-BOUNCE — unsealed light may take a People-door and
 * feel that existing L7 beat. Decline / wrong door seats the garden wake
 * (Sanctuary yard helper) and disarms the beat. No L7 fog / camera WRITE.
 * No fifth Place · no Title race lobby.
 *
 * CARD OPT-REDUCED-MOTION-PULSE — camera punch and the hand-accent kick
 * follow `camera_punch_scale`. Reduced motion (Comfort Low sets the flag)
 * holds that punch at rest. No new verb. No second HUD.
 *
 * CARD OPT-PUNCH-LOW — Graphics Low multiplies camera punch amplitude by a
 * modest cap. Medium and High stay full. A punch scale of 0 (reduced motion)
 * stays 0: reduced motion wins over the Low cap. No Ultra. No rumble rewrite.
 *
 * CARD CAM-MOUSE-ORBIT-1 — hold the right mouse button to orbit the follow
 * camera (yaw, pitch, distance). The scroll wheel zooms inside a clamp.
 * CAMERA-CO-1 moved the defaults to CO_PITCH / CO_DIST. No orbit on the title screen or while
 * settings are open (same gate as STILL-BEFORE-YARD-1). Camera collision
 * stays deferred.
 *
 * CARD CAM-FEEL-PASS-1 — orbit yaw and pitch read `LocalLookFeel`. Sensitivity
 * scales both axes and invert-Y flips pitch. Saved defaults (sensitivity 1,
 * invert off) match the raw per-pixel rates. The follow lerp is
 * `1 - (1 - 0.12)^(dt * 60)`, the old 0.12 weight at 60 fps.
 *
 * CARD CAM-MOUSELOOK-1A — optional mouse-look (default off) orbits while the
 * cursor is grabbed, without holding the right button. Grab is `Locked`
 * (`bevy_winit` falls back to `Confined`) and the cursor is hidden, only when
 * mouse-look is on, the door is InYard, settings are closed, HUD edit is off,
 * and the primary window is focused. Every other frame releases (`None`,
 * visible). The following eligible frame grabs again. mouse_look off leaves
 * the RMB orbit and the cursor untouched.
 *
 * CARD CAM-RAW (PLAYTEST-CAM-1) — `raw_look` (default off) gives 1:1 look:
 * `follow_camera` uses a lerp weight of 1 instead of the follow-lerp
 * smoothing, so the camera lands on the orbit target the same frame. Orbit
 * input is already raw per-pixel and is not changed. The pitch clamp stays.
 * Pinned by `look_follow_t_raw_skips_smoothing`.
 *
 * CARD CAM-COLLIDE-1 — after `follow_camera`, one mesh ray from the follow
 * pivot toward the camera. A closer hit snaps the camera to hit − margin,
 * never under the floor, so the lens does not sit inside a wall. No hit
 * leaves that frame's translation. Easing back out is `follow_camera`'s
 * frame-rate independent lerp (`1 - (1 - 0.12)^(dt * 60)`). Orbit, mouse
 * look, and the glance are not written. Runs only InYard.
 *
 * CARD PAD-LOOK-STICK-1 — the first gamepad's right stick orbits yaw and pitch
 * while that same yard gate is open. Per-axis 0.18 deadzone, rescaled to 0..1.
 * Full deflection is 2.5 rad/s yaw and 1.875 rad/s pitch, times look
 * sensitivity and dt, through `apply_delta` (stick-up looks up). Invert-Y
 * flips pitch only. The mouse block is unchanged. No new setting.
 *
 * CARD MOVE-STRAFE-DEFAULT-1 — Modern (default) rotates WASD, pad, and touch
 * by the follow-orbit yaw. W goes along the camera's forward, A/D strafe,
 * and the body faces that forward while moving. Classic keeps W/S on the
 * body's facing and turns with keyboard A/D; the orbit yaw follows the body.
 * Pad and touch stay camera-relative in both presets.
 *
 * CARD CONTROLS-PRESETS-UI-1 — `ControlPreset` follows LocalSettings
 * `control_preset` at boot and whenever that field changes. Movement
 * logic is unchanged. Missing or unknown stays Modern.
 *
 * CARD KEY-REBIND-1 — `keyboard_axes` reads forward, back, left, and right
 * from the saved Peace key map. Arrow keys stay a fallback only when that
 * arrow is not bound to an action, so one key does not drive two actions.
 * Classic turning uses the mapped left and right keys. Default bindings
 * move as they do today.
 *
 * Contact: info@Rathor.ai | Yoi ⚡
 */

use std::collections::HashSet;
use std::f32::consts::{FRAC_1_SQRT_2, FRAC_PI_2, PI};
use std::time::Duration;

use bevy::ecs::system::SystemParam;
use bevy::input::mouse::{
    AccumulatedMouseMotion, AccumulatedMouseScroll, MouseScrollPixelsPerLine, MouseScrollUnit,
};
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};

use crate::companion_bond::CompanionBond;
use crate::vegetation::{CamTrunk, TrunkFadeCache};
use crate::hour_sacred::PeopleLanding;
use crate::input::PlayerInput;
use crate::title_screen::{HouseLabel, LaunchDoor};
use crate::harvest_feel::SoftRbePool;
use crate::living_body::{BodyTell, LivingBody};
use crate::living_day::{
    greet_by_place_mood, preferred_work, schedule_copy_is_honest, still_frame_line, DayPeriod,
    PreferredWork, SacredVerb, SchedulePlace, WellMood,
};
use crate::local_settings::{
    LocalFeedbackFeel, LocalLookFeel, LocalMeshLodFeel, LocalSettingsState,
};
use shared::local_settings::{GraphicsPreset, LocalSettings, PeaceKey};

/// H-2026-09-16-MESH-PERSONA-HANDS — Comfort MeshLodPlan (PATHS-only compile).
#[path = "gltf_integration.rs"]
mod mesh_lod;
use crate::mercy_harvest_nodes::{MercyHarvestNode, HARVEST_REACH};
use crate::soft_play_bindings;

const STAND: f32 = 0.90;
/// CAM-MOVE-POLISH-1 — the root rides at hip height; feet are this far below the root.
pub(crate) const STAND_HEIGHT: f32 = STAND;
const WALK: f32 = 3.4;
const SPRINT: f32 = 5.4;
#[cfg(test)]
const GRAVITY: f32 = 18.0;
#[cfg(test)]
const JUMP: f32 = 6.62;
/// CARD JUMP-BUFFER-1 — airborne jump press window in seconds (tunable; council-set, Sherif may veto).
pub const JUMP_BUFFER_SECS: f32 = 0.12;
/// CARD JUMP-LAND-RECOVERY-1 — jump lock after an airborne STAND clamp. Nine fixed
/// 1/60 ticks hold a fresh press; the first allowed (tenth) fires it once. Movement is not locked.
#[cfg(test)]
const LANDING_RECOVERY_SECS: f32 = 0.15;
/// The Ambrosian lift's base offset, back and up (the play view's default before CAMERA-CO-1).
const CAM_BACK: f32 = 6.4;
const CAM_UP: f32 = 2.35;
/// CAMERA-CO-1 — the default play view looks down at 50 degrees, a raised three-quarter view like Conquer Online's
/// (Sherif, t3134u), so a foe at the stand-off in front of the hero shows above the hero's head, not behind it.
const CO_PITCH: f32 = 50.0_f32.to_radians();
/// CAMERA-CO-1 — the default distance from the follow pivot, near the wheel-out view REVIEW-3 judged CO-like (still 18).
const CO_DIST: f32 = 7.8;
/// Radians of yaw per mouse pixel while the right button is held.
const ORBIT_YAW_PER_PX: f32 = 0.004;
/// Radians of pitch per mouse pixel while the right button is held.
const ORBIT_PITCH_PER_PX: f32 = 0.003;
/// CARD PAD-LOOK-STICK-1 — full right-stick deflection, radians per second.
/// Pitch keeps the mouse ratio `ORBIT_PITCH_PER_PX / ORBIT_YAW_PER_PX`.
const STICK_LOOK_YAW_RATE: f32 = 2.5;
const STICK_LOOK_PITCH_RATE: f32 = 1.875;
/// Distance change per scroll line. Wheel up (positive y) zooms in.
const ORBIT_DIST_PER_LINE: f32 = 0.85;
/// Matches Bevy's `MouseScrollPixelsPerLine` default when that resource is absent.
const ORBIT_PIXELS_PER_LINE: f32 = 100.0;
const CAM_DIST_MIN: f32 = 2.2;
const CAM_DIST_MAX: f32 = 16.0;
/// Above horizontal, so the camera stays over the ground at every allowed distance.
const CAM_PITCH_MIN: f32 = 0.05;
/// Short of vertical, so `look_at` cannot flip over the pole.
const CAM_PITCH_MAX: f32 = FRAC_PI_2 - 0.08;
/// Follow smoothing at 60 fps. Other rates use `1 - (1 - this)^(dt * 60)`.
const FOLLOW_LERP_AT_60: f32 = 0.12;
/// CARD CAM-COLLIDE-1 — gap kept between a wall hit and the pulled camera.
const CAM_WALL_MARGIN: f32 = 0.3;
/// CARD CAM-COLLIDE-1 — closest the wall pull may place the camera to the pivot.
const CAM_WALL_FLOOR: f32 = 0.6;
pub(crate) use crate::collide::PLAYER_TRUNK_RADIUS;
/// Horizontal accel toward wish speed (units/s²).
pub const MOVE_ACCEL: f32 = 28.0;
/// Horizontal decel when wish is released — stop-on-release, no ice-skate.
pub const MOVE_DECEL: f32 = 48.0;

// --- Person rig ----------------------------------------------------------
// Local frame: the root entity rides at STAND (hip height). Rig front is +Z,
// matching the yaw `sync_body` already writes from the movement direction.
// A positive rotation about X bows forward, so a hanging arm reaches forward
// on a *negative* shoulder pitch.
const HIP_R: f32 = 0.17;
const HIP_LEN: f32 = 0.12;
const WAIST_Y: f32 = -0.05;
const TORSO_R: f32 = 0.205;
const TORSO_LEN: f32 = 0.38;
const TORSO_Y: f32 = 0.33;
const HEAD_R: f32 = 0.15;
const HEAD_Y: f32 = 0.74;
const BROW_R: f32 = 0.055;
const SHOULDER_X: f32 = 0.235;
const SHOULDER_Y: f32 = 0.60;
const ARM_R: f32 = 0.068;
const ARM_LEN: f32 = 0.40;
const ARM_Y: f32 = -0.27;
const HAND_Y: f32 = -0.545;
const LEG_R: f32 = 0.10;
const LEG_LEN: f32 = 0.48;
const LEG_Y: f32 = -0.34;
const HIP_PIVOT_X: f32 = 0.115;
const HIP_PIVOT_Y: f32 = -0.20;
const ACCENT_R: f32 = 0.055;

/// The capsule body's first colour (Low lane, and before the first lineage paint): the Human lineage tint. One material family for every part.
pub(crate) const BODY_EARTH: Color = Color::srgb(0.14, 0.34, 0.80); // PLAYER-BODY-1: the Human lineage tint (was olive-grey 0.20, 0.26, 0.24)
/// The one Sanctuary accent (ART_BIBLE HANDS lane) — warm gold at the hand.
const SANCTUARY_GOLD: Color = Color::srgb(0.86, 0.66, 0.29);

/// Shoulder swing of the attending arm at a full Use read (radians forward).
pub const REACH_PITCH: f32 = 1.22;
/// Waist bow toward the glow at a full Use read (radians).
pub const REACH_LEAN: f32 = 0.21;
/// Arm swing at full sprint (radians).
pub const STRIDE_PITCH: f32 = 0.52;
/// Leg swing at full sprint (radians).
pub const STRIDE_HIP: f32 = 0.46;
/// The Use read holds this long (seconds) after the tap so a still frame
/// still names Peace E — the tip is support, never the only proof.
pub const ATTEND_LINGER: f32 = 0.55;
/// Horizontal speed (m/s) above which the stance reads as a stride.
pub const STRIDE_SPEED: f32 = 0.35;

#[derive(Component)]
pub struct HumanPresence;

/// Medium/High authored UAL1 body root — no PersonPart children, so pose_person is empty.
#[derive(Component)]
pub(crate) struct AuthoredBodyRoot;

/// Child that holds the UAL1 `WorldAssetRoot` scene (Bevy 0.20 SceneRoot rename).
#[derive(Component)]
struct AuthoredBodyScene;

/// PLAYER-BODY-1 — the root of the player when it wears the licensed Quaternius skinned rig (Medium/High, file on disk).
/// Like [`AuthoredBodyRoot`] it carries no PersonPart children and no Mesh3d.
#[derive(Component)]
pub(crate) struct TravelerBodyRoot;

/// PLAYER-BODY-1 — the scene child of a [`TravelerBodyRoot`]; the stance lean is written on it.
#[derive(Component)]
struct TravelerBodyScene;

/// PLAYER-BODY-1 — the Walk clip is bound to the rig's AnimationPlayer.
#[derive(Component)]
struct TravelerBodyWalkReady;

/// PLAYER-BODY-1 — the loading handle of the player rig's glTF (its one named clip).
#[derive(Resource)]
struct TravelerBodyGltf(Handle<Gltf>);

/// PLAYER-BODY-1 — the licensed rig (CC0, assets/asset-licenses.csv): the casual outfit. Same family as the townsfolk.
pub const PLAYER_BODY_GLB: &str = "models/quaternius-modular-men/ko-traveler.glb";
const PLAYER_BODY_WALK: &str = "CharacterArmature|Walk";
/// Ground speed (m/s) the Walk clip covers at rate 1.0 (the townsfolk's pacing constant).
const PLAYER_WALK_CLIP_SPEED: f32 = 1.35;
/// Seconds into the Walk clip where the feet pass together: the idle stand.
const PLAYER_IDLE_AT: f32 = 0.333;
/// Below this ground speed the rig stands.
const PLAYER_IDLE_SPEED: f32 = 0.15;
/// A sprint plays the Walk clip faster, never past this rate (there is no run clip in the licensed subset).
const PLAYER_RATE_MAX: f32 = 2.2;
/// Whole-figure lean per radian of the capsule waist pitch (reach and bow tells keep reading on the rig).
const PLAYER_LEAN_PER_WAIST: f32 = 0.7;

/// PLAYER-BODY-1 — which lane the player spawns in. The rig wears when the file is really on disk, the glTF plugin is loaded and
/// the private UAL1 body is not already the lane. PLACEHOLDER-SWEEP-1: at every preset, Low and Mobile too (Sherif: no capsule
/// people); the capsule stack is only the no-file fallback.
pub fn traveler_body_lane(glb_on_disk: bool, gltf_loaded: bool, ual1_lane: bool) -> bool {
    !ual1_lane && gltf_loaded && glb_on_disk
}

/// PLACEHOLDER-SWEEP-1 — Low's cheaper body: on a primitives-only plan (Low and Mobile) the rig casts no shadow.
pub fn rig_casts_shadow(plan: &mesh_lod::MeshLodPlan) -> bool {
    !plan.primitives_only
}

/// PLACEHOLDER-SWEEP-1 — keeps the rig's meshes in step with [rig_casts_shadow] for the live preset (the scene's meshes arrive late).
fn rig_shadow_for_preset(
    mut commands: Commands,
    feel: Option<Res<LocalMeshLodFeel>>,
    roots: Query<Entity, With<TravelerBodyRoot>>,
    children: Query<&Children>,
    meshes: Query<Has<bevy::light::NotShadowCaster>, With<Mesh3d>>,
) {
    let preset = feel.map_or(GraphicsPreset::Medium, |f| f.preset);
    let cast = rig_casts_shadow(&mesh_lod::plan_for_preset(preset));
    for root in &roots {
        for e in children.iter_descendants(root) {
            match meshes.get(e) {
                Ok(false) if !cast => { commands.entity(e).insert(bevy::light::NotShadowCaster); }
                Ok(true) if cast => { commands.entity(e).remove::<bevy::light::NotShadowCaster>(); }
                _ => {}
            }
        }
    }
}

/// PLAYER-BODY-1 — Walk clip rate for a ground speed: 0 (stand) under [`PLAYER_IDLE_SPEED`], else speed over the clip's own pace.
pub fn body_walk_rate(speed: f32) -> f32 {
    if speed < PLAYER_IDLE_SPEED { 0.0 } else { (speed / PLAYER_WALK_CLIP_SPEED).clamp(0.5, PLAYER_RATE_MAX) }
}

/// PLAYER-BODY-1 — whole-figure lean from the existing stance pure functions.
pub fn body_lean(attend: f32, tell: BodyTell, speed: f32) -> f32 {
    waist_pitch(attend, bow_tell(tell, speed)) * PLAYER_LEAN_PER_WAIST
}

/// Pending UAL1 glTF handle while named clips are still loading.
#[derive(Resource)]
struct Ual1GltfHandle(Handle<Gltf>);

/// AnimationGraph + the nine RA4 clip node indices for the authored body.
#[derive(Resource)]
struct Ual1Anim {
    graph: Handle<AnimationGraph>,
    nodes: [AnimationNodeIndex; 9],
}

/// Clip indices into [`Ual1Anim::nodes`] — order matches RA4 names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ual1Clip {
    IdleLoop = 0,
    WalkLoop = 1,
    JogFwdLoop = 2,
    SprintLoop = 3,
    JumpStart = 4,
    JumpLoop = 5,
    JumpLand = 6,
    CrouchIdleLoop = 7,
    #[allow(dead_code)]
    CrouchFwdLoop = 8,
}

/// Rig joints the pose systems drive. `f32` is the side: -1 left, +1 right.
#[derive(Component, Clone, Copy, Debug)]
enum PersonPart {
    Waist,
    Head,
    Shoulder(f32),
    Hip(f32),
}

/// The single warm-gold accent at the reaching hand.
#[derive(Component)]
struct PersonAccent;

/// Child mesh whose local scale follows Comfort [`mesh_lod::procedural_detail_scale`] by its law:
/// capsules keep length and thin or fill (Girth), spheres scale whole. Joints stay unscaled.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum PersonLodMesh {
    Girth,
    Whole,
}

/// What the still frame must name about Peace **E**.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stance {
    /// Standing still, unladen.
    Idle,
    /// Walking or sprinting.
    Stride,
    /// Attending the glow on the existing Use.
    Reach,
    /// Carrying a full pool.
    Heavy,
    /// Out of breath.
    Winded,
}

/// Use read for the body: the same `PlayerInput.interact` Peace hook, latched
/// long enough to be seen, plus the glow it belongs to.
#[derive(Resource, Debug, Default)]
pub struct PersonAttend {
    /// 0..1 — 1 on the Use edge and while Use is held, decaying after.
    pub level: f32,
    /// Nearest glow worth attending, when the yard has one.
    pub toward: Option<Vec3>,
    /// 0..1 nearness to that glow (1 inside arm's reach).
    pub near_glow: f32,
}

/// Walk and breath clocks for the pose. Presentation only.
#[derive(Resource, Debug, Default)]
struct PersonRhythm {
    stride: f32,
    breath: f32,
}

/// World-metre heights of the rig landmarks while standing.
#[derive(Clone, Copy, Debug)]
pub struct Silhouette {
    pub feet: f32,
    pub legs_top: f32,
    pub hips: (f32, f32),
    pub torso: (f32, f32),
    pub head: (f32, f32),
}

/// Where the stacked person sits at STAND — head over torso over stance mass.
pub fn silhouette() -> Silhouette {
    let half_leg = LEG_LEN * 0.5 + LEG_R;
    let half_torso = TORSO_LEN * 0.5 + TORSO_R;
    let half_hip = HIP_LEN * 0.5 + HIP_R;
    let leg_center = STAND + HIP_PIVOT_Y + LEG_Y;
    let torso_center = STAND + WAIST_Y + TORSO_Y;
    let head_center = STAND + WAIST_Y + HEAD_Y;
    Silhouette {
        feet: leg_center - half_leg,
        legs_top: leg_center + half_leg,
        hips: (STAND - half_hip, STAND + half_hip),
        torso: (torso_center - half_torso, torso_center + half_torso),
        head: (head_center - HEAD_R, head_center + HEAD_R),
    }
}

/// LOOK-SILHOUETTE-1 — two test/capture-only body masses (docs/VISUAL_TARGET.md:258:
/// a broad bulky armored figure against a tall caped caster). Data only.
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BodyMass {
    Plate,
    Caster,
}

/// Half-width multiplier on the default shoulder half-span for the wide plate mass.
#[cfg(test)]
pub(crate) const PLATE_WIDTH_MUL: f32 = 1.45;
/// Height multiplier on the default standing height for the plate mass.
#[cfg(test)]
pub(crate) const PLATE_HEIGHT_MUL: f32 = 0.95;
/// Half-width multiplier on the default shoulder half-span for the tall caster mass.
#[cfg(test)]
pub(crate) const CASTER_WIDTH_MUL: f32 = 0.85;
/// Height multiplier on the default standing height for the caster mass.
#[cfg(test)]
pub(crate) const CASTER_HEIGHT_MUL: f32 = 1.12;
/// Plate (half-width / height) must exceed caster (half-width / height) by at least this.
#[cfg(test)]
pub(crate) const MASS_WH_RATIO_MIN: f32 = 1.8;

/// (half-width, height) in metres for a mass at a uniform detail scale. Base
/// half-width is the default shoulder half-span; base height is feet to head top.
#[cfg(test)]
pub(crate) fn mass_silhouette(mass: BodyMass, scale: f32) -> (f32, f32) {
    let s = silhouette();
    let (w_mul, h_mul) = match mass {
        BodyMass::Plate => (PLATE_WIDTH_MUL, PLATE_HEIGHT_MUL),
        BodyMass::Caster => (CASTER_WIDTH_MUL, CASTER_HEIGHT_MUL),
    };
    (
        (SHOULDER_X + ARM_R) * w_mul * scale,
        (s.head.1 - s.feet) * h_mul * scale,
    )
}

/// CARD VP-CHAR-1 — character dress/material response per preset so the
/// person sits in the shipped golden-hour grade (VP-LIGHT-1 / VP-GRADE-1)
/// instead of reading flat. Material only: no rig, anim, VFX, light or bloom.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CharacterMaterialPlan {
    /// Cloth/body (also the skin-tone head — one family so lineage tint holds).
    pub cloth_roughness: f32,
    /// Cloth Fresnel reflectance: low so the grade's warm key wraps softly.
    pub cloth_reflectance: f32,
    /// Accent (hand gold) metal response.
    pub accent_metallic: f32,
    pub accent_roughness: f32,
}

/// Low/Medium stay cheap and readable: non-metal accent so the Use/Mute
/// emissive read is never darkened. High/Ultra carry a real metal accent.
pub const fn character_material_plan(preset: GraphicsPreset) -> CharacterMaterialPlan {
    match preset {
        GraphicsPreset::Mobile | GraphicsPreset::Low | GraphicsPreset::Medium => {
            CharacterMaterialPlan {
                cloth_roughness: 0.86,
                cloth_reflectance: 0.30,
                accent_metallic: 0.0,
                accent_roughness: 0.42,
            }
        }
        GraphicsPreset::High | GraphicsPreset::Ultra => CharacterMaterialPlan {
            cloth_roughness: 0.82,
            cloth_reflectance: 0.35,
            accent_metallic: 0.65,
            accent_roughness: 0.30,
        },
    }
}

/// Comfort MeshLodPlan → lived stacked-capsule detail scale.
pub fn presence_lod_scale(preset: GraphicsPreset) -> f32 {
    mesh_lod::lived_presence_detail_scale(&mesh_lod::plan_for_preset(preset))
}

/// High PersonaCommit dress only when the plan asks and `asset_present`.
/// Never dumps a `.glb`. Low never dresses.
pub fn presence_dress_active(preset: GraphicsPreset, asset_present: bool) -> bool {
    mesh_lod::persona_commit_dress_active(&mesh_lod::plan_for_preset(preset), asset_present)
}

/// Comfort Low's no-file fallback stack stays primitives / capsule-readable (joints unscaled); with the rig on disk Low wears the rig.
pub fn presence_low_stays_capsule_readable() -> bool {
    let plan = mesh_lod::plan_for_preset(GraphicsPreset::Low);
    let scale = mesh_lod::lived_presence_detail_scale(&plan);
    plan.primitives_only
        && !plan.persona_commit_dress
        && !mesh_lod::persona_commit_dress_active(&plan, true)
        && presence_still_capsule_readable(scale)
}

/// Standing stack law is Medium joints; part scale thins/fills, does not drop feet.
pub fn presence_still_capsule_readable(scale: f32) -> bool {
    let s = silhouette();
    scale > 0.5
        && scale <= 1.15 + f32::EPSILON
        && s.feet.abs() < 0.06
        && s.head.1 - s.feet > 1.6
        && s.head.0 < s.torso.1
        && s.torso.0 < s.hips.1
        && HEAD_R < TORSO_R
        && presence_joint_overlaps(scale).iter().all(|g| *g >= -JOINT_EPS)
}

/// face ≠ class — presence never picks a class from a face / people label.
pub fn presence_face_picks_class() -> bool {
    !mesh_lod::face_is_not_class()
}

/// Practices after House — never grey Peace E / I / H / R.
pub fn presence_practices_gate_peace() -> bool {
    !mesh_lod::practices_after_house()
}

/// No Title race lobby from this body.
pub fn presence_opens_race_lobby() -> bool {
    !mesh_lod::race_lobby_closed()
}

fn lod_mesh_tf(x: f32, y: f32, z: f32, scale: f32) -> Transform {
    Transform::from_xyz(x, y, z).with_scale(Vec3::splat(scale))
}

/// LOD-LIMBS-1 girth law: a capsule keeps its length and thins or fills (x/z by s, y kept).
fn girth_scale(scale: f32) -> Vec3 {
    Vec3::new(scale, 1.0, scale)
}

/// The shoulder pivot follows the torso girth, so the arm stays on the body.
fn shoulder_x(scale: f32) -> f32 {
    SHOULDER_X * girth_scale(scale).x
}

fn lod_scale(law: PersonLodMesh, scale: f32) -> Vec3 {
    match law {
        PersonLodMesh::Girth => girth_scale(scale),
        PersonLodMesh::Whole => Vec3::splat(scale),
    }
}

fn girth_mesh_tf(x: f32, y: f32, z: f32, scale: f32) -> Transform {
    Transform::from_xyz(x, y, z).with_scale(girth_scale(scale))
}

/// Widest rest-pose gap a joint may show (the Medium shoulder's designed 2 mm sits inside it).
const JOINT_EPS: f32 = 0.005;

/// LOD-LIMBS-1: signed rest-pose overlaps in metres (+ touching, - gap) at a Comfort scale:
/// [hips/torso, neck, shoulder, arm/torso lateral, wrist, hip/leg]. Capsules girth, spheres whole.
fn presence_joint_overlaps(scale: f32) -> [f32; 6] {
    let g = girth_scale(scale);
    let hips_half = HIP_LEN * 0.5 + HIP_R;
    let torso_half = (TORSO_LEN * 0.5 + TORSO_R) * g.y;
    let arm_half = (ARM_LEN * 0.5 + ARM_R) * g.y;
    let cap_dy = (SHOULDER_Y + ARM_Y + arm_half - TORSO_Y - TORSO_LEN * 0.5 * g.y).max(0.0);
    let torso_r = TORSO_R * g.x * (1.0 - (cap_dy / (TORSO_R * g.y)).powi(2)).max(0.0).sqrt();
    [
        hips_half - (WAIST_Y + TORSO_Y - torso_half),
        WAIST_Y + TORSO_Y + torso_half - (WAIST_Y + HEAD_Y - HEAD_R * scale),
        ARM_Y + arm_half,
        torso_r - (shoulder_x(scale) - ARM_R * g.x),
        HAND_Y + ACCENT_R * scale - (ARM_Y - arm_half),
        HIP_PIVOT_Y + LEG_Y + (LEG_LEN * 0.5 + LEG_R) * g.y + hips_half,
    ]
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Name the stance a still frame should read. Use wins: the verb is the point.
pub fn stance_read(speed: f32, attend: f32, tell: BodyTell) -> Stance {
    if attend > 0.12 {
        return Stance::Reach;
    }
    match tell {
        BodyTell::Winded => Stance::Winded,
        BodyTell::Heavy => Stance::Heavy,
        BodyTell::Easy if speed > STRIDE_SPEED => Stance::Stride,
        BodyTell::Easy => Stance::Idle,
    }
}

/// Waist bow: the reach folds the chest toward the glow, the load folds it down.
pub fn waist_pitch(attend: f32, tell: BodyTell) -> f32 {
    REACH_LEAN * ease(attend) + tell.waist_load()
}

/// Head tilt: eyes go to the glow on Use, chin drops under load.
pub fn head_pitch(attend: f32, tell: BodyTell) -> f32 {
    0.26 * ease(attend) + tell.waist_load() * 0.35
}

/// Knee give (metres the waist drops) from the reach and the load.
pub fn crouch_drop(attend: f32, tell: BodyTell) -> f32 {
    0.03 * ease(attend) + tell.knee_give()
}

/// Winded bows and gives at the knee only when still; moving reads Easy.
pub fn bow_tell(tell: BodyTell, speed: f32) -> BodyTell {
    if tell == BodyTell::Winded && speed > f32::EPSILON { BodyTell::Easy } else { tell }
}

/// Shoulder pitch for one arm. Negative swings the hand forward to the glow.
pub fn shoulder_pitch(side: f32, speed: f32, phase: f32, attend: f32) -> f32 {
    let a = ease(attend);
    let offset = if side > 0.0 { 0.0 } else { PI };
    let swing = STRIDE_PITCH * (speed / SPRINT).clamp(0.0, 1.0) * (phase + offset).sin();
    // The right arm leads the reach; the left trails so the pose is not a shrug.
    let reach = if side > 0.0 {
        -REACH_PITCH
    } else {
        -REACH_PITCH * 0.38
    };
    reach * a + swing * (1.0 - a)
}

/// Hip pitch for one leg — opposite the same-side arm, planted while attending.
pub fn hip_pitch(side: f32, speed: f32, phase: f32, attend: f32) -> f32 {
    let offset = if side > 0.0 { PI } else { 0.0 };
    let swing = STRIDE_HIP * (speed / SPRINT).clamp(0.0, 1.0) * (phase + offset).sin();
    swing * (1.0 - ease(attend))
}

/// Hold the Use read through the linger so a still frame catches the verb.
pub fn attend_level(current: f32, fired: bool, held: bool, dt: f32) -> f32 {
    if fired || held {
        return 1.0;
    }
    (current - dt / ATTEND_LINGER).max(0.0)
}

/// 1 inside arm's reach of a glow, fading to 0 one reach further out.
pub fn glow_proximity(distance: f32) -> f32 {
    if distance <= HARVEST_REACH {
        return 1.0;
    }
    (1.0 - (distance - HARVEST_REACH) / HARVEST_REACH).clamp(0.0, 1.0)
}

/// Warm-gold hand accent: brightest attending a glow, never a second biome.
pub fn accent_glow(attend: f32, near_glow: f32, kick: f32) -> f32 {
    let reach = ease(attend) * (0.45 + 0.55 * near_glow.clamp(0.0, 1.0));
    (0.25 + 0.85 * reach + kick.clamp(0.0, 1.0) * 0.35).clamp(0.25, 1.6)
}

/// CARD OPT-PUNCH-LOW — Graphics Low ceiling on camera punch amplitude.
/// Modest. Medium and High leave the scale unchanged. No Ultra.
const GRAPHICS_LOW_PUNCH_AMPLITUDE: f32 = 0.45;

/// CARD OPT-REDUCED-MOTION-PULSE — harvest kick times `camera_punch_scale`.
/// Reduced motion (and Comfort Low) pass scale 0, so the punch is rest.
pub fn scaled_presence_punch(kick: f32, punch_scale: f32) -> f32 {
    let kick = if kick.is_finite() { kick.max(0.0) } else { 0.0 };
    let scale = if punch_scale.is_finite() {
        punch_scale.clamp(0.0, 1.0)
    } else {
        0.0
    };
    kick * scale
}

/// CARD OPT-PUNCH-LOW — Graphics Low multiplies an already-scaled punch.
/// Scale 0 stays 0, so reduced motion wins over this cap.
pub fn punch_scale_for_graphics(punch_scale: f32, preset: GraphicsPreset) -> f32 {
    let scale = if punch_scale.is_finite() {
        punch_scale.clamp(0.0, 1.0)
    } else {
        0.0
    };
    if scale == 0.0 {
        return 0.0;
    }
    match preset {
        GraphicsPreset::Mobile | GraphicsPreset::Low => scale * GRAPHICS_LOW_PUNCH_AMPLITUDE,
        GraphicsPreset::Medium | GraphicsPreset::High | GraphicsPreset::Ultra => scale,
    }
}

/// Camera nudge from a harvest punch. Y lifts, Z pulls in. Scale 0 is static.
pub fn presence_punch_camera_delta(kick: f32, punch_scale: f32) -> Vec3 {
    let punch = scaled_presence_punch(kick, punch_scale);
    Vec3::new(0.0, punch * 0.22, -punch * 0.35)
}

/// Look-at lift that rides the same punch. Scale 0 stays on the rest aim.
pub fn presence_punch_look_lift(kick: f32, punch_scale: f32) -> f32 {
    scaled_presence_punch(kick, punch_scale) * 0.08
}

/// Yaw that points the rig front (+Z) at a target on the walk plane.
pub fn yaw_toward(from: Vec3, to: Vec3) -> Option<f32> {
    let flat = Vec3::new(to.x - from.x, 0.0, to.z - from.z);
    if flat.length_squared() < 0.01 {
        return None;
    }
    let dir = flat.normalize();
    Some(dir.x.atan2(dir.z))
}

#[derive(Resource, Debug)]
pub struct SoftPresence {
    pub position: Vec3,
    pub velocity: Vec3,
    pub grounded: bool,
    /// PLAYTEST-STRAFE-FIX-1 — `position` at the start of the last fixed tick.
    pub prev_tick: Option<Vec3>,
    /// PLAYTEST-STRAFE-FIX-1 — `position` at the end of the last fixed tick.
    pub curr_tick: Option<Vec3>,
}

impl SoftPresence {
    /// PLAYTEST-STRAFE-FIX-1 — render-side interpolated position.
    ///
    /// `prev_tick.lerp(curr_tick, overstep)`. Falls back to the raw
    /// `position` before the first tick or when something outside
    /// locomotion moved it (teleport / bath / landing), so no stale lerp.
    pub fn render_position(&self, overstep: f32) -> Vec3 {
        match (self.prev_tick, self.curr_tick) {
            (Some(prev), Some(curr)) if curr == self.position => {
                prev.lerp(curr, overstep.clamp(0.0, 1.0))
            }
            _ => self.position,
        }
    }
}

impl Default for SoftPresence {
    fn default() -> Self {
        Self {
            position: Vec3::new(0.0, STAND, 0.0),
            velocity: Vec3::ZERO,
            grounded: true,
            prev_tick: None,
            curr_tick: None,
        }
    }
}

/// CARD L7 — existing Sanctuary yard helper. Human camera eases DOWN onto this.
pub fn sanctuary_yard_wake() -> Vec3 {
    Vec3::new(0.0, STAND, 0.0)
}

/// Ambrosian well-from-above lift on the same Sanctuary disk (FORK A).
/// mothership-over-Earth PRESENTATION; no hull mesh. Above a Peace jump apex
/// so a short look-down beat can read without a new PlaceId.
pub const AMBROSIAN_WELL_LIFT: f32 = 3.4;

/// Y above the yard helper that still reads as the Ambrosian lift (not a jump).
pub const AMBROSIAN_LIFT_DETECT: f32 = 2.0;

/// CARD L7 — camera ease keyed by PeopleLanding. No new Camera3d.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArrivalCameraEase {
    /// Human / SanctuaryYard — ease DOWN onto the existing Sanctuary wake.
    Down,
    /// Ambrosian — ease UP, look-down on the same yard/well. No hull mesh.
    Up,
    /// Quellorian shelf is the culture — no extra lift.
    None,
}

/// CARD L3 / L7 — People-door wake. Reuse spawn_human_presence mesh.
/// Named shelf transform when present; else Place boot (Sanctuary / apply_place origin).
/// Ambrosian: SAME PlaceId::Sanctuary as Human; wake Y is the well-from-above lift
/// (FORK A — mothership-over-Earth PRESENTATION; no hull mesh). Not a planet hex.
pub fn people_landing_wake(landing: PeopleLanding) -> Vec3 {
    match landing {
        PeopleLanding::Threshold => {
            // Shelf is the culture — no extra lift.
            Vec3::from_array(shared::threshold_shelf::THRESHOLD_SHELF_CENTER)
        }
        PeopleLanding::SanctuaryYard => sanctuary_yard_wake(),
        PeopleLanding::SanctuaryWellFromAbove => {
            sanctuary_yard_wake() + Vec3::Y * AMBROSIAN_WELL_LIFT
        }
        PeopleLanding::Heartwood | PeopleLanding::DepthsTealWayHome => sanctuary_yard_wake(),
    }
}

/// SoftPresence.y still reads as the Ambrosian Sanctuary lift (short beat).
pub fn presence_reads_ambrosian_lift(position: Vec3) -> bool {
    position.y > sanctuary_yard_wake().y + AMBROSIAN_LIFT_DETECT
}

/// CARD L7 — one arrival-beat camera ease. Quellorian stays None (shelf height).
pub fn arrival_camera_ease(landing: PeopleLanding) -> ArrivalCameraEase {
    match landing {
        PeopleLanding::SanctuaryYard => ArrivalCameraEase::Down,
        PeopleLanding::SanctuaryWellFromAbove => ArrivalCameraEase::Up,
        PeopleLanding::Threshold => ArrivalCameraEase::None,
        PeopleLanding::Heartwood | PeopleLanding::DepthsTealWayHome => ArrivalCameraEase::Down,
    }
}

/// CARD L7 — skip House / no land → no beat flag. Land → one beat, no new mesh.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct ArrivalBeat {
    pub armed: bool,
    pub landing: Option<PeopleLanding>,
}

/// Beat flag after apply_people_landing. Skip House keeps this unarmed.
pub fn arrival_beat_after_land(landing: Option<PeopleLanding>) -> ArrivalBeat {
    match landing {
        Some(land) => ArrivalBeat {
            armed: true,
            landing: Some(land),
        },
        None => ArrivalBeat::default(),
    }
}

/// Run the presentation beat (camera / fog tokens already in ClimatePlanePlugin).
/// 0 meshes. Garden title light yields — lived Place is the level.
pub fn run_arrival_beat(landing: PeopleLanding) -> ArrivalBeat {
    let _ease = arrival_camera_ease(landing);
    arrival_beat_after_land(Some(landing))
}

/// Seat SoftPresence at the People-door wake. Mesh spawn stays spawn_human_presence.
/// Ambrosian sits the lift Y so existing follow_camera / FogSettings can play the beat.
pub fn wake_people_landing(presence: &mut SoftPresence, landing: PeopleLanding) {
    presence.position = people_landing_wake(landing);
    presence.velocity = Vec3::ZERO;
    presence.grounded = !presence_reads_ambrosian_lift(presence.position);
}

/// CARD F5 — garden bounce wake. Existing Sanctuary yard helper. Not an L7 land.
pub fn garden_bounce_wake() -> Vec3 {
    sanctuary_yard_wake()
}

/// CARD F5 — decline / wrong door seats the garden wake. Drops Ambrosian lift.
/// Does not run [`run_arrival_beat`].
pub fn wake_garden_bounce(presence: &mut SoftPresence) {
    presence.position = garden_bounce_wake();
    presence.velocity = Vec3::ZERO;
    presence.grounded = true;
}

/// CARD F5 — bounce does not arm the L7 arrival beat.
pub fn wrong_door_bounce_disarms_arrival_beat() -> ArrivalBeat {
    arrival_beat_after_land(None)
}

/// Latch jump from Update input so FixedUpdate never multi-fires or misses the edge.
#[derive(Resource, Debug, Default)]
struct JumpLatch {
    pending: bool,
    /// CARD JUMP-BUFFER-1 — seconds left on an airborne press; decrement on airborne ticks only.
    buffer: f32,
    /// Set by a grounded STAND clamp in `apply_locomotion`; read and cleared every tick.
    /// An airborne landing clears it so the old buffer cannot hop.
    clamp_landed: bool,
}

/// CARD JUMP-LAND-RECOVERY-1 — one fixed clock inside `apply_locomotion`.
/// Default `remaining` is 0. Not a `SoftPresence` field and not its own schedule.
#[derive(Resource, Debug, Default)]
struct LandingRecovery {
    remaining: f32,
}

pub struct HumanPresencePlugin;

impl Plugin for HumanPresencePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SoftPresence>()
            .init_resource::<JumpLatch>()
            .init_resource::<LandingRecovery>()
            .init_resource::<PersonAttend>()
            .init_resource::<PersonRhythm>()
            .init_resource::<FollowOrbit>()
            .init_resource::<CameraMode>()
            .init_resource::<CloseUpOffer>()
            .init_resource::<ControlPreset>()
            .init_resource::<BodyFacing>()
            .init_resource::<MoveKeySnapshot>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<AccumulatedMouseMotion>()
            .init_resource::<AccumulatedMouseScroll>()
            .add_systems(
                PreUpdate,
                snapshot_move_keys
                    .after(bevy::input::InputSystems)
                    .before(crate::input::PeaceRemapSet),
            )
            .add_systems(Startup, (spawn_human_presence, seed_control_preset_from_settings))
            .add_systems(
                Update,
                (
                    (
                        apply_presence_mesh_lod,
                        arm_jump_latch,
                        latch_use_attend,
                        sync_control_preset_from_settings,
                        crate::cam_move_polish::undo_body_footing.before(sync_body), // CAM-MOVE-POLISH-1
                        sync_body.before(crate::combat_core::combat_fire), // STRIKE-FACING-1: the strike reads this frame's body yaw
                        pose_person,
                        sync_mouse_look_grab,
                        follow_camera,
                    )
                        .chain(),
                    pull_camera_from_walls.after(follow_camera),
                    toggle_close_up.before(follow_camera).before(crate::first_harvest_epiphany::update_world_care_prompt),
                    (
                        setup_ual1_animation_graph,
                        attach_ual1_animation_player,
                        pick_ual1_clip,
                    ),
                    (attach_traveler_body_walk, pace_traveler_body, pose_traveler_body.after(pose_person), rig_shadow_for_preset),
                ),
            )
            .add_systems(FixedUpdate, apply_locomotion);
        // LEDGE-ESCAPE-1 — backstop rescue, right after locomotion on the same fixed clock.
        app.init_resource::<LedgeRescue>()
            .add_systems(FixedUpdate, ledge_rescue.after(apply_locomotion));
        app.add_plugins(crate::ledge_ramps::LedgeRampsPlugin);
    }
}

pub(crate) fn spawn_human_presence(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    asset_server: Res<AssetServer>,
    existing: Query<Entity, With<HumanPresence>>,
    feel: Option<Res<LocalMeshLodFeel>>,
    gltfs: Option<Res<Assets<Gltf>>>,
) {
    if existing.iter().next().is_some() {
        return;
    }
    let preset = feel.map(|f| f.preset).unwrap_or(GraphicsPreset::Medium);
    let plan = mesh_lod::plan_for_preset(preset);
    let scale = mesh_lod::lived_presence_detail_scale(&plan);
    let _dress = mesh_lod::persona_commit_dress_active(
        &plan,
        mesh_lod::optional_authored_glb_present(),
    );
    // Medium/High + private UAL1 pack: authored skinned body. Low / no-file keep
    // today's primitives below byte-for-byte. Lane is chosen once at Startup.
    if mesh_lod::use_optional_glb(&plan, mesh_lod::optional_ual1_standard_glb_present()) {
        spawn_authored_ual1_presence(&mut commands, &asset_server);
        return;
    }
    // PLAYER-BODY-1 / PLACEHOLDER-SWEEP-1: with the licensed rig on disk every preset wears it; the capsules below are the no-file fallback.
    if traveler_body_lane(
        crate::title_screen::gltf_integration::asset_file_present(PLAYER_BODY_GLB),
        gltfs.is_some(),
        false,
    ) {
        spawn_traveler_body(&mut commands, &asset_server);
        return;
    }
    // One material family for every part, so the lineage tint still paints the
    // whole person from the root handle.
    let mat_plan = character_material_plan(preset);
    let earth = materials.add(StandardMaterial {
        base_color: BODY_EARTH,
        perceptual_roughness: mat_plan.cloth_roughness,
        reflectance: mat_plan.cloth_reflectance,
        ..default()
    });
    let accent = materials.add(StandardMaterial {
        base_color: SANCTUARY_GOLD,
        emissive: LinearRgba::from(SANCTUARY_GOLD) * 0.25,
        perceptual_roughness: mat_plan.accent_roughness,
        metallic: mat_plan.accent_metallic,
        ..default()
    });
    let hips = meshes.add(Capsule3d::new(HIP_R, HIP_LEN));
    let torso = meshes.add(Capsule3d::new(TORSO_R, TORSO_LEN));
    let head = meshes.add(Sphere::new(HEAD_R));
    let brow = meshes.add(Sphere::new(BROW_R));
    let arm = meshes.add(Capsule3d::new(ARM_R, ARM_LEN));
    let leg = meshes.add(Capsule3d::new(LEG_R, LEG_LEN));
    let hand = meshes.add(Sphere::new(ACCENT_R));

    commands
        .spawn((
            (
                Mesh3d(hips),
                MeshMaterial3d(earth.clone()),
                Transform::from_xyz(0.0, STAND, 0.0),
            ),
            HumanPresence,
            Name::new("HumanPresence"),
        ))
        .with_children(|root| {
            root.spawn((
                (
                    Transform::from_xyz(0.0, WAIST_Y, 0.0),
                    Visibility::default(),
                ),
                PersonPart::Waist,
                Name::new("PersonWaist"),
            ))
            .with_children(|waist| {
                waist.spawn((
                    (
                        Mesh3d(torso),
                        MeshMaterial3d(earth.clone()),
                        girth_mesh_tf(0.0, TORSO_Y, 0.0, scale),
                    ),
                    PersonLodMesh::Girth,
                ));
                waist
                    .spawn((
                        (
                            Mesh3d(head),
                            MeshMaterial3d(earth.clone()),
                            lod_mesh_tf(0.0, HEAD_Y, 0.0, scale),
                        ),
                        PersonPart::Head,
                        PersonLodMesh::Whole,
                        Name::new("PersonHead"),
                    ))
                    .with_children(|face| {
                        // Brow nub: which way the person looks reads in a still.
                        // face ≠ class — look direction only, never a race lobby.
                        // No LOD marker: the brow inherits the head's scale once.
                        face.spawn((
                            Mesh3d(brow),
                            MeshMaterial3d(earth.clone()),
                            Transform::from_xyz(0.0, 0.01, HEAD_R * 0.86),
                        ));
                    });
                for side in [-1.0f32, 1.0] {
                    waist
                        .spawn((
                            (
                                Transform::from_xyz(side * shoulder_x(scale), SHOULDER_Y, 0.0),
                                Visibility::default(),
                            ),
                            PersonPart::Shoulder(side),
                            Name::new("PersonShoulder"),
                        ))
                        .with_children(|limb| {
                            limb.spawn((
                                (
                                    Mesh3d(arm.clone()),
                                    MeshMaterial3d(earth.clone()),
                                    girth_mesh_tf(0.0, ARM_Y, 0.0, scale),
                                ),
                                PersonLodMesh::Girth,
                            ));
                            if side > 0.0 {
                                limb.spawn((
                                    (
                                        Mesh3d(hand.clone()),
                                        MeshMaterial3d(accent.clone()),
                                        lod_mesh_tf(0.0, HAND_Y, 0.0, scale),
                                    ),
                                    PersonAccent,
                                    PersonLodMesh::Whole,
                                    Name::new("PersonAccent"),
                                ));
                            }
                        });
                }
            });
            for side in [-1.0f32, 1.0] {
                root.spawn((
                    (
                        Transform::from_xyz(side * HIP_PIVOT_X, HIP_PIVOT_Y, 0.0),
                        Visibility::default(),
                    ),
                    PersonPart::Hip(side),
                    Name::new("PersonHip"),
                ))
                .with_children(|limb| {
                    limb.spawn((
                        (
                            Mesh3d(leg.clone()),
                            MeshMaterial3d(earth.clone()),
                            girth_mesh_tf(0.0, LEG_Y, 0.0, scale),
                        ),
                        PersonLodMesh::Girth,
                    ));
                });
            }
        });
    info!(
        target: "powrush::presence",
        "standing person on the climate plane — head, torso, stance mass"
    );
}

/// Apply Comfort MeshLodPlan scale when Esc Graphics changes. Lengths stay; shoulder x follows girth.
fn apply_presence_mesh_lod(
    feel: Option<Res<LocalMeshLodFeel>>,
    mut meshes: Query<(&mut Transform, &PersonLodMesh)>,
    mut joints: Query<(&PersonPart, &mut Transform), Without<PersonLodMesh>>,
) {
    let Some(feel) = feel else {
        return;
    };
    if !feel.is_changed() {
        return;
    }
    let plan = mesh_lod::plan_for_preset(feel.preset);
    let scale = mesh_lod::lived_presence_detail_scale(&plan);
    let _dress = mesh_lod::persona_commit_dress_active(
        &plan,
        mesh_lod::optional_authored_glb_present(),
    );
    for (mut tf, law) in &mut meshes {
        tf.scale = lod_scale(*law, scale);
    }
    for (part, mut tf) in &mut joints {
        if let PersonPart::Shoulder(side) = *part {
            tf.translation.x = side * shoulder_x(scale);
        }
    }
}

fn preset_from_settings(settings: &LocalSettings) -> ControlPreset {
    if settings.control_preset_is_classic() {
        ControlPreset::Classic
    } else {
        ControlPreset::Modern
    }
}

fn seed_control_preset_from_settings(
    settings: Option<Res<LocalSettingsState>>,
    mut preset: ResMut<ControlPreset>,
) {
    let Some(settings) = settings else {
        return;
    };
    *preset = preset_from_settings(&settings.inner);
}

fn sync_control_preset_from_settings(
    settings: Option<Res<LocalSettingsState>>,
    mut preset: ResMut<ControlPreset>,
) {
    let Some(settings) = settings else {
        return;
    };
    if !settings.is_changed() {
        return;
    }
    let next = preset_from_settings(&settings.inner);
    if *preset != next {
        *preset = next;
    }
}

fn arm_jump_latch(input: Res<PlayerInput>, mut latch: ResMut<JumpLatch>) {
    if input.jump {
        latch.pending = true;
    }
}

/// CARD CONTROLS-PRESETS-UI-1 — follows `LocalSettings.control_preset`.
/// Modern is the serde default, so an old settings file stays Modern.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ControlPreset {
    /// Camera-relative move. While moving, the body faces the camera forward.
    #[default]
    Modern,
    /// W/S along the body's facing. Keyboard A/D turns. Pad and touch do not.
    Classic,
}

/// Radians per second for Classic keyboard A/D.
/// A (and Left) increases body yaw — a left turn when the rig front is +Z.
const CLASSIC_TURN_RATE: f32 = 2.5;

/// Body heading for Classic, and the Modern facing stored while moving.
#[derive(Resource, Debug, Clone, Copy)]
struct BodyFacing {
    yaw: f32,
    /// Classic A/D is held, so a still body still shows the turn.
    turning: bool,
}

impl Default for BodyFacing {
    fn default() -> Self {
        Self {
            // Rig front (+Z) along the default camera forward (-Z).
            yaw: PI,
            turning: false,
        }
    }
}

fn wrap_pi(yaw: f32) -> f32 {
    let tau = PI * 2.0;
    let mut y = (yaw + PI) % tau;
    if y < 0.0 {
        y += tau;
    }
    y - PI
}

/// Physical keys copied before `input.rs` writes them onto the canon WASD keys.
///
/// A custom binding clears its source key. This snapshot is that source, so
/// movement still sees the saved map. Uncaptured (lib tests, first frame
/// before PreUpdate) falls through to `ButtonInput`.
#[derive(Resource, Default)]
struct MoveKeySnapshot {
    pressed: HashSet<KeyCode>,
    captured: bool,
}

fn snapshot_move_keys(
    keyboard: Option<Res<ButtonInput<KeyCode>>>,
    mut snap: ResMut<MoveKeySnapshot>,
) {
    let Some(keyboard) = keyboard else {
        snap.captured = false;
        snap.pressed.clear();
        return;
    };
    snap.pressed.clear();
    snap.pressed.extend(keyboard.get_pressed().copied());
    snap.captured = true;
}

fn move_key_held(
    code: KeyCode,
    snap: Option<&MoveKeySnapshot>,
    keyboard: Option<&ButtonInput<KeyCode>>,
) -> bool {
    if let Some(snap) = snap.filter(|snap| snap.captured) {
        return snap.pressed.contains(&code);
    }
    keyboard.is_some_and(|keyboard| keyboard.pressed(code))
}

/// True when `arrow` is already the saved key for any Peace action.
fn peace_arrow_is_bound(settings: &LocalSettings, arrow: PeaceKey) -> bool {
    settings.key_move_up == arrow
        || settings.key_move_down == arrow
        || settings.key_move_left == arrow
        || settings.key_move_right == arrow
        || settings.key_jump == arrow
        || settings.key_sprint == arrow
        || settings.key_use == arrow
        || settings.key_satchel == arrow
        || settings.key_hide == arrow
        || settings.key_allocate == arrow
}

fn axis_held(
    held: &impl Fn(KeyCode) -> bool,
    settings: &LocalSettings,
    bound: PeaceKey,
    arrow: PeaceKey,
) -> bool {
    if held(soft_play_bindings::peace_key_code(bound)) {
        return true;
    }
    // Arrow fallback only when that arrow is not already bound.
    if bound != arrow && !peace_arrow_is_bound(settings, arrow) {
        return held(soft_play_bindings::peace_key_code(arrow));
    }
    false
}

/// Forward, back, left, and right from the saved Peace map.
///
/// Missing settings use the Peace defaults, so W A S D and the four arrows
/// match the pre-rebind axes. An arrow bound to another action does not also
/// move. Classic A/D turning reads the same left and right axes.
fn keyboard_axes(held: impl Fn(KeyCode) -> bool, settings: Option<&LocalSettings>) -> Vec2 {
    let defaults = LocalSettings::default();
    let settings = settings.unwrap_or(&defaults);
    let mut axes = Vec2::ZERO;
    if axis_held(&held, settings, settings.key_move_up, PeaceKey::ArrowUp) {
        axes.y += 1.0;
    }
    if axis_held(&held, settings, settings.key_move_down, PeaceKey::ArrowDown) {
        axes.y -= 1.0;
    }
    if axis_held(&held, settings, settings.key_move_left, PeaceKey::ArrowLeft) {
        axes.x -= 1.0;
    }
    if axis_held(
        &held,
        settings,
        settings.key_move_right,
        PeaceKey::ArrowRight,
    ) {
        axes.x += 1.0;
    }
    axes
}

/// Pad, touch, and scripted sticks all land in `PlayerInput.movement`.
/// With WASD held, what remains after the key vector is the stick.
fn stick_axes(movement: Vec2, keys: Vec2) -> Vec2 {
    if keys.length_squared() < 1e-8 {
        return movement;
    }
    if movement.length_squared() < 1e-8 {
        return Vec2::ZERO;
    }
    let keys = if keys.length_squared() > 1.0 {
        keys.normalize()
    } else {
        keys
    };
    let extra = movement - keys;
    if extra.length_squared() < 1e-4 {
        Vec2::ZERO
    } else {
        extra
    }
}

fn clamp_planar(wish: Vec3) -> Vec3 {
    if wish.length_squared() > 1.0 {
        wish.normalize()
    } else {
        wish
    }
}

/// Local stick: +x right, +y forward. Yaw 0 keeps today's world frame (W is -Z).
fn camera_relative_wish(movement: Vec2, yaw: f32) -> Vec3 {
    let wish = clamp_planar(Vec3::new(movement.x, 0.0, -movement.y));
    Quat::from_rotation_y(yaw) * wish
}

fn body_forward(yaw: f32) -> Vec3 {
    Quat::from_rotation_y(yaw) * Vec3::Z
}

/// Rig yaw that points +Z along the camera's horizontal forward.
fn camera_forward_yaw(orbit_yaw: f32) -> f32 {
    wrap_pi(orbit_yaw + PI)
}

fn strafe_wish(
    preset: ControlPreset,
    movement: Vec2,
    keys: Vec2,
    orbit_yaw: f32,
    facing_yaw: f32,
) -> Vec3 {
    match preset {
        ControlPreset::Modern => {
            let axes = if movement.length_squared() > 1e-8 {
                movement
            } else {
                keys
            };
            camera_relative_wish(axes, orbit_yaw)
        }
        ControlPreset::Classic => {
            let stick = stick_axes(movement, keys);
            if keys.length_squared() < 1e-8 {
                camera_relative_wish(stick, orbit_yaw)
            } else {
                let mut wish = Vec3::ZERO;
                if keys.y != 0.0 {
                    wish += body_forward(facing_yaw) * keys.y;
                }
                if stick.length_squared() > 1e-8 {
                    wish += camera_relative_wish(stick, orbit_yaw);
                }
                clamp_planar(wish)
            }
        }
    }
}

/// Approach horizontal velocity. Held wish: opposing motion drops on the tick, sideways
/// motion brakes at `decel`, motion along the wish ramps at `accel`. Release: decel to zero.
pub fn approach_horizontal(current: Vec2, wish: Vec2, accel: f32, decel: f32, dt: f32) -> Vec2 {
    let out = shared::sim_step::approach_horizontal(
        [current.x, current.y],
        [wish.x, wish.y],
        accel,
        decel,
        dt,
    );
    Vec2::new(out[0], out[1])
}

fn apply_locomotion(
    input: Res<PlayerInput>,
    time: Res<Time<Fixed>>,
    bond: Option<Res<CompanionBond>>,
    body: Option<Res<LivingBody>>,
    door: Option<Res<LaunchDoor>>,
    house: Option<Res<HouseLabel>>,
    preset: Option<Res<ControlPreset>>,
    mut orbit: Option<ResMut<FollowOrbit>>,
    mut facing: Option<ResMut<BodyFacing>>,
    keyboard: Option<Res<ButtonInput<KeyCode>>>,
    move_keys: Option<Res<MoveKeySnapshot>>,
    settings: Option<Res<LocalSettingsState>>,
    mut latch: ResMut<JumpLatch>,
    mut landing: ResMut<LandingRecovery>,
    mut presence: ResMut<SoftPresence>,
    trees: (
        Option<Res<crate::living_practice_loop::SoftPlayerRealm>>,
        Option<Res<crate::vegetation::FieldTrunks>>,
        Option<Res<crate::wood_expedition::WoodHub>>,
        Option<Res<crate::hex_travel::HexTravelState>>,
        Option<Res<crate::homeland::HomelandSolids>>,
    ),
) {
    // SIM-SHARED-1: offline keeps 60 Hz FixedUpdate dt; movement integration and
    // ground/bounds clamps delegate to shared::sim_step.
    let dt = time.delta_secs();
    let sprint_ok = body.as_ref().map(|b| b.can_sprint()).unwrap_or(true);
    let carry_mul = body.as_ref().map(|b| b.carry_mul()).unwrap_or(1.0);
    let mounted = bond.map(|b| b.mounted).unwrap_or(false);
    let yard_step = match (door.as_deref(), house.as_deref()) {
        (Some(door), Some(label)) => *door == LaunchDoor::InYard && !label.settings_open,
        _ => true,
    };
    let mut wish_dir_xz = [0.0, 0.0];
    if yard_step {
        // CARD MOVE-STRAFE-DEFAULT-1 -- yaw 0 keeps today's wish (x, 0, -y).
        let preset_now = preset.as_deref().copied().unwrap_or_default();
        let orbit_yaw = orbit.as_deref().map(|o| o.yaw).unwrap_or(0.0);
        let keys = keyboard_axes(
            |code| move_key_held(code, move_keys.as_deref(), keyboard.as_deref()),
            settings.as_deref().map(|state| &state.inner),
        );
        let facing_yaw = facing.as_deref().map(|f| f.yaw).unwrap_or(PI);
        let wish = strafe_wish(preset_now, input.movement, keys, orbit_yaw, facing_yaw);
        if preset_now == ControlPreset::Classic && keys.x != 0.0 {
            if let Some(facing) = facing.as_deref_mut() {
                // A is -1. Subtracting that increases yaw: a left turn.
                facing.yaw = wrap_pi(facing.yaw - keys.x * CLASSIC_TURN_RATE * dt);
                facing.turning = true;
                let followed = wrap_pi(facing.yaw + PI);
                if let Some(orbit) = orbit.as_deref_mut() {
                    orbit.yaw = followed;
                }
            }
        } else if let Some(facing) = facing.as_deref_mut() {
            facing.turning = false;
            if preset_now == ControlPreset::Modern && wish.length_squared() > 1e-8 {
                facing.yaw = camera_forward_yaw(orbit_yaw);
            }
        }
        wish_dir_xz = [wish.x, wish.z];
    } else if let Some(facing) = facing.as_deref_mut() {
        facing.turning = false;
    }

    let mut body_state = shared::sim_step::MoveBodyState {
        position: [presence.position.x, presence.position.y, presence.position.z],
        velocity: [presence.velocity.x, presence.velocity.y, presence.velocity.z],
        grounded: presence.grounded,
        prev_tick: presence.prev_tick.map(|v| [v.x, v.y, v.z]),
        curr_tick: presence.curr_tick.map(|v| [v.x, v.y, v.z]),
        jump_pending: latch.pending,
        jump_buffer: latch.buffer,
        clamp_landed: latch.clamp_landed,
        landing_remaining: landing.remaining,
    };
    let move_input = shared::sim_step::MoveStepInput {
        wish_dir_xz,
        yard_step,
        sprint_pressed: input.sprint,
        can_sprint: sprint_ok,
        carry_mul,
        mounted,
    };
    let step_out = shared::sim_step::step_move_integrate(&mut body_state, &move_input, dt);
    presence.position = Vec3::from_array(body_state.position);
    presence.velocity = Vec3::from_array(body_state.velocity);

    // CARD PT-COLLIDE-1 -- trunks and yard rocks push out on x/z, only for the set shown in this realm.
    use crate::living_ecology::{yard_rocks_shown, yard_trees_shown, YARD_ROCK_SPOTS, YARD_TREE_SPOTS, YARD_TRUNK_R};
    let realm = trees.0.as_ref().and_then(|realm| realm.current);
    let yard = yard_trees_shown(realm).then_some(YARD_TREE_SPOTS).into_iter().flatten().map(|spot| (spot.xz(), YARD_TRUNK_R));
    let field = trees.1.iter().flat_map(|f| f.0.iter().copied());
    let owned = crate::wood_expedition::owned_blocker(trees.2.as_deref(), trees.3.as_ref().map(|state| state.current), realm);
    let feet = silhouette().feet;
    let mut vel = presence.velocity;
    crate::collide::push_out_clear(&mut presence.position, &mut vel, yard);
    // CARD ROCK-SHAPE-1 -- yard rocks push as their yawed mesh ellipse, only while the feet are under the rock top.
    for spot in yard_rocks_shown(realm).then_some(YARD_ROCK_SPOTS).into_iter().flatten() {
        crate::collide::push_out_of_rock(&mut presence.position, &mut vel, spot, STAND, feet);
    }
    crate::collide::push_out_clear(&mut presence.position, &mut vel, field.chain(owned).chain(crate::collide::prop_solids(trees.3.as_ref().map(|s| s.current), realm)).chain(trees.4.iter().flat_map(|h| h.0.iter().copied())));
    if crate::water::water_shown(realm) { push_out_of_moat(&mut presence.position, &mut vel); }
    let plan = crate::terrain::live_plan(settings.as_deref());
    push_out_of_riser_lips(&mut presence.position, &mut vel, plan, realm, step_out.pre_y);
    // LEDGE-ESCAPE-1 — a ramp side is solid where its tread stands more than one
    // step above the shelf: a body on shelf 1 cannot walk in sideways and be lifted.
    let ramp_prev = presence.prev_tick;
    push_out_of_ramp_sides(&mut presence.position, &mut vel, ramp_prev, realm);
    body_state.position = [presence.position.x, presence.position.y, presence.position.z];
    body_state.velocity = [vel.x, vel.y, vel.z];

    let circular_plate = crate::terrain::terrace_shown(realm);
    let plate_bound = if circular_plate {
        crate::terrain::SHELF_OUTER[crate::terrain::SHELF_COUNT - 1] - PLAYER_TRUNK_RADIUS
    } else {
        crate::terrain::PLAY_HALF - PLAYER_TRUNK_RADIUS
    };
    shared::sim_step::step_move_ground_and_bounds(
        &mut body_state,
        &step_out,
        plate_bound,
        circular_plate,
        |x, z| crate::terrain::walk_ground_offset(x, z, plan, realm),
        dt,
    );

    presence.position = Vec3::from_array(body_state.position);
    presence.velocity = Vec3::from_array(body_state.velocity);
    presence.grounded = body_state.grounded;
    presence.prev_tick = body_state.prev_tick.map(Vec3::from_array);
    presence.curr_tick = body_state.curr_tick.map(Vec3::from_array);
    latch.pending = body_state.jump_pending;
    latch.buffer = body_state.jump_buffer;
    latch.clamp_landed = body_state.clamp_landed;
    landing.remaining = body_state.landing_remaining;
}

pub(crate) use crate::collide::push_out_of_trunks;

/// CARD TERRAIN-GROUND-1 — keep the body out of the Sanctuary moat annulus until WATER-FEEL-1.
fn push_out_of_moat(pos: &mut Vec3, vel: &mut Vec3) {
    use crate::water::{BATH_INNER, BATH_OUTER};
    let xz = pos.xz();
    let r = xz.length();
    let (inner, outer) = (BATH_INNER - PLAYER_TRUNK_RADIUS, BATH_OUTER + PLAYER_TRUNK_RADIUS);
    if r <= inner || r >= outer {
        return;
    }
    let dir = xz.try_normalize().unwrap_or(Vec2::X);
    let push_r = if (r - inner).abs() <= (outer - r).abs() {
        inner
    } else {
        outer
    };
    let out = dir * push_r;
    (pos.x, pos.z) = (out.x, out.y);
    let n = (xz - out).try_normalize().unwrap_or(Vec2::ZERO);
    let into = vel.x * n.x + vel.z * n.y;
    if into > 0.0 {
        vel.x -= into * n.x;
        vel.z -= into * n.y;
    }
}

/// CARD TERRAIN-GROUND-1 — height-aware riser lips at each shelf outer. Outward falls are free; inward needs tread feet.
/// GROUND-SNAP-5 — feet are read from before this tick's fall (`pre_y`), so gravity sag never shoves a body on the tread.
fn push_out_of_riser_lips(pos: &mut Vec3, vel: &mut Vec3, plan: crate::terrain::TerrainPlan, realm: Option<u8>, pre_y: f32) {
    let feet = pos.y.max(pre_y) - STAND + silhouette().feet;
    let xz = pos.xz();
    let r = xz.length();
    if r < 1e-4 || !crate::terrain::terrace_shown(realm) {
        return;
    }
    let dir = xz / r;
    for lip in 1..crate::terrain::SHELF_COUNT {
        let lip_r = crate::terrain::rim_radius(pos.x, pos.z, lip - 1, plan);
        let reach = lip_r + PLAYER_TRUNK_RADIUS;
        if (r - lip_r).abs() > PLAYER_TRUNK_RADIUS + 0.05 {
            continue;
        }
        let clear =
            crate::terrain::SHELF_Y[lip - 1] - crate::terrain::PLAY_FLOOR_Y + silhouette().feet;
        if feet + 1e-4 >= clear {
            continue;
        }
        // LEDGE-ESCAPE-1 — the court lip opens only inside a ramp stair.
        if lip == 1 && crate::terrain::in_court_ramp_mouth(pos.x, pos.z) {
            continue;
        }
        if r + 1e-4 >= reach {
            continue;
        }
        let out = dir * reach;
        (pos.x, pos.z) = (out.x, out.y);
        let center = Vec2::new(-dir.x, -dir.y);
        let into = vel.x * center.x + vel.z * center.y;
        if into > 0.0 {
            vel.x -= into * center.x;
            vel.z -= into * center.y;
        }
    }
}

/// LEDGE-ESCAPE-1 — keep a shelf-1 body from entering a ramp through its side
/// where the tread there is more than [`crate::terrain::COURT_RAMP_SIDE_STEP`] above
/// shelf 1. Entry from the foot, from the court, or along the stair stays open.
fn push_out_of_ramp_sides(pos: &mut Vec3, vel: &mut Vec3, prev: Option<Vec3>, realm: Option<u8>) {
    use crate::terrain::*;
    if !terrace_shown(realm) {
        return;
    }
    let Some(i) = court_ramp_at(pos.x, pos.z) else { return };
    let Some(k) = court_ramp_step(i, pos.x, pos.z) else { return };
    let rise = court_riser_height() / COURT_RAMP_STEPS as f32;
    if rise * (k + 1) as f32 <= COURT_RAMP_SIDE_STEP {
        return;
    }
    let Some(prev) = prev else { return };
    let (_, prev_across) = court_ramp_frame(i, prev.x, prev.z);
    if court_ramp_at(prev.x, prev.z) == Some(i) || prev_across.abs() <= COURT_RAMP_HALF_WIDTH {
        return;
    }
    let (along, _) = court_ramp_frame(i, pos.x, pos.z);
    let side = if prev_across < 0.0 { -1.0 } else { 1.0 };
    let across = side * (COURT_RAMP_HALF_WIDTH + PLAYER_TRUNK_RADIUS);
    let a = COURT_RAMP_ANGLES[i];
    let (c, sn) = (a.cos(), a.sin());
    let (nx, nz) = (along * c - across * sn, along * sn + across * c);
    let n = Vec2::new(nx - pos.x, nz - pos.z).normalize_or_zero();
    (pos.x, pos.z) = (nx, nz);
    let into = vel.x * n.x + vel.z * n.y;
    if into < 0.0 {
        vel.x -= into * n.x;
        vel.z -= into * n.y;
    }
}

/// LEDGE-ESCAPE-1 — backstop rescue from the shelf-1 ring between the court
/// riser and the moat. Fixed 60 Hz ticks only: no wall clock, no `sim_rng`,
/// nothing saved.
#[derive(Resource, Debug, Clone, Copy, Default)]
pub struct LedgeRescue {
    /// Consecutive eligible ticks with held input and no progress.
    pub stuck_ticks: u32,
    /// Smallest radius reached since the count began.
    pub best_r: f32,
    /// Last angle, signed travel along the ring, and the extent of that travel.
    pub ring_angle: f32,
    pub ring_travel: f32,
    pub ring_min: f32,
    pub ring_max: f32,
    /// Rescues so far this session (tests read it).
    pub rescues: u32,
}

/// About 1.5 s at 60 Hz.
pub const LEDGE_RESCUE_TICKS: u32 = 90;
/// Inward radial progress that resets the stuck count, metres.
pub const LEDGE_PROGRESS_M: f32 = 0.05;
/// Where the rescue sets the body down: this far inside the court rim.
pub const LEDGE_COURT_INSET: f32 = 1.0;
/// A live foe this close means mid-fight (combat_bars NAME_RANGE).
pub const LEDGE_FIGHT_RANGE: f32 = crate::foe_plate::NAME_RANGE;

/// One rescue tick. Returns true when the body was moved onto the court.
pub fn ledge_rescue_step(
    rescue: &mut LedgeRescue,
    presence: &mut SoftPresence,
    facing_yaw: Option<&mut f32>,
    held: bool,
    realm: Option<u8>,
    mid_fight: bool,
    plan: crate::terrain::TerrainPlan,
) -> bool {
    use crate::terrain::{on_court_ramp, rim_radius, terrace_shown};
    let (x, z) = (presence.position.x, presence.position.z);
    let r = presence.position.xz().length();
    let inner = crate::water::BATH_INNER - PLAYER_TRUNK_RADIUS;
    // Outside the drawn court rim (its chords sit inside the 42 m circle on
    // coarse presets) and short of the moat edge, standing on shelf 1.
    let shelf_hip = STAND + crate::terrain::SHELF_Y[1] - crate::terrain::PLAY_FLOOR_Y;
    let in_ring = r > rim_radius(x, z, 0, plan) && r < inner && (presence.position.y - shelf_hip).abs() < 0.05;
    let eligible = terrace_shown(realm)
        && in_ring
        && presence.grounded
        && held
        && !mid_fight
        && !on_court_ramp(presence.position.x, presence.position.z);
    let angle = z.atan2(x);
    if !eligible {
        rescue.stuck_ticks = 0;
        rescue.best_r = r;
        return false;
    }
    if rescue.stuck_ticks == 0 {
        rescue.best_r = r;
        rescue.ring_angle = angle;
        rescue.ring_travel = 0.0;
        rescue.ring_min = 0.0;
        rescue.ring_max = 0.0;
        rescue.stuck_ticks = 1;
        return false;
    }
    let delta = angle - rescue.ring_angle;
    rescue.ring_angle = angle;
    rescue.ring_travel += delta.sin().atan2(delta.cos()) * crate::terrain::COURT_RADIUS;
    let inward = r < rescue.best_r - LEDGE_PROGRESS_M;
    let mut along_ring = false;
    if rescue.ring_travel > rescue.ring_max + LEDGE_PROGRESS_M {
        rescue.ring_max = rescue.ring_travel;
        along_ring = true;
    }
    if rescue.ring_travel < rescue.ring_min - LEDGE_PROGRESS_M {
        rescue.ring_min = rescue.ring_travel;
        along_ring = true;
    }
    if inward {
        rescue.best_r = r;
    }
    if inward || along_ring {
        rescue.stuck_ticks = 1;
        return false;
    }
    rescue.stuck_ticks += 1;
    if rescue.stuck_ticks < LEDGE_RESCUE_TICKS {
        return false;
    }
    let dir = presence.position.xz() / r;
    let at = dir * (rim_radius(x, z, 0, plan) - LEDGE_COURT_INSET);
    presence.position.x = at.x;
    presence.position.z = at.y;
    presence.position.y = STAND;
    presence.velocity = Vec3::ZERO;
    presence.grounded = true;
    presence.prev_tick = Some(presence.position);
    presence.curr_tick = Some(presence.position);
    if let Some(yaw) = facing_yaw {
        // Face the court centre (inward).
        *yaw = (-dir.x).atan2(-dir.y);
    }
    rescue.stuck_ticks = 0;
    rescue.rescues += 1;
    true
}

#[allow(clippy::too_many_arguments)] // LEDGE-ESCAPE-1: reads input, body, facing, realm, preset, combat and foes
fn ledge_rescue(
    input: Res<PlayerInput>,
    mut rescue: ResMut<LedgeRescue>,
    mut presence: ResMut<SoftPresence>,
    mut facing: Option<ResMut<BodyFacing>>,
    realm: Option<Res<crate::living_practice_loop::SoftPlayerRealm>>,
    settings: Option<Res<LocalSettingsState>>,
    combat: Option<Res<crate::combat_core::CombatState>>,
    foes: Query<&GlobalTransform, With<crate::combat_core::Predator>>,
) {
    let realm = realm.as_ref().and_then(|r| r.current);
    let p = presence.position;
    let mid_fight = combat.as_ref().is_some_and(|c| c.predator_taken < crate::combat_core::HEALTH)
        && foes.iter().any(|f| {
            let t = f.translation();
            Vec2::new(t.x - p.x, t.z - p.z).length() <= LEDGE_FIGHT_RANGE
        });
    let held = input.movement.length_squared() > 1e-6;
    let yaw = facing.as_deref_mut().map(|f| &mut f.yaw);
    let plan = crate::terrain::live_plan(settings.as_deref());
    ledge_rescue_step(&mut rescue, &mut presence, yaw, held, realm, mid_fight, plan);
}

/// Latch the existing Peace **E** into a Use read the body can show.
///
/// Reads `PlayerInput.interact` (the same edge `feel_move` folds the ≤120 ms
/// buffer into) and the held canonical Use key so hold-E tend keeps reaching.
/// Writes nothing but presentation state.
fn latch_use_attend(
    time: Res<Time>,
    input: Res<PlayerInput>,
    keyboard: Res<ButtonInput<KeyCode>>,
    presence: Res<SoftPresence>,
    nodes: Query<&Transform, With<MercyHarvestNode>>,
    mut attend: ResMut<PersonAttend>,
) {
    let mut nearest: Option<(Vec3, f32)> = None;
    for tf in &nodes {
        let d = tf.translation.distance(presence.position);
        if nearest.map(|(_, best)| d < best).unwrap_or(true) {
            nearest = Some((tf.translation, d));
        }
    }
    let held = keyboard.pressed(soft_play_bindings::INTERACT);
    attend.level = attend_level(attend.level, input.interact, held, time.delta_secs());
    attend.near_glow = nearest.map(|(_, d)| glow_proximity(d)).unwrap_or(0.0);
    attend.toward = if attend.level > 0.0 {
        nearest.map(|(pos, _)| pos)
    } else {
        None
    };
}

fn sync_body(
    presence: Res<SoftPresence>,
    attend: Res<PersonAttend>,
    preset: Option<Res<ControlPreset>>,
    orbit: Option<Res<FollowOrbit>>,
    facing: Option<Res<BodyFacing>>,
    fixed: Option<Res<Time<Fixed>>>,
    mut q: Query<&mut Transform, With<HumanPresence>>,
) {
    let preset = preset.as_deref().copied().unwrap_or_default();
    let overstep = fixed.map(|t| t.overstep_fraction()).unwrap_or(1.0);
    let render_pos = presence.render_position(overstep);
    for mut tf in &mut q {
        tf.translation = render_pos;
        let horiz = Vec3::new(presence.velocity.x, 0.0, presence.velocity.z);
        if horiz.length_squared() > 0.04 {
            let yaw = match preset {
                // True strafe: face the camera forward, not the A/D direction.
                ControlPreset::Modern => {
                    camera_forward_yaw(orbit.as_deref().map(|o| o.yaw).unwrap_or(0.0))
                }
                ControlPreset::Classic => facing.as_deref().map(|f| f.yaw).unwrap_or_else(|| {
                    let dir = horiz.normalize();
                    dir.x.atan2(dir.z)
                }),
            };
            tf.rotation = Quat::from_rotation_y(yaw);
        } else if facing.as_deref().is_some_and(|f| f.turning) {
            if let Some(facing) = facing.as_deref() {
                tf.rotation = Quat::from_rotation_y(facing.yaw);
            }
        } else if let Some(target) = attend.toward {
            // Standing Use: turn to the glow so the reach points at it.
            if let Some(yaw) = yaw_toward(presence.position, target) {
                tf.rotation = tf.rotation.slerp(Quat::from_rotation_y(yaw), 0.22);
            }
        }
    }
}

/// Dress the stacked person with the stance the sim already holds.
fn pose_person(
    time: Res<Time>,
    presence: Res<SoftPresence>,
    body: Option<Res<LivingBody>>,
    pool: Option<Res<SoftRbePool>>,
    feedback: Res<LocalFeedbackFeel>,
    attend: Res<PersonAttend>,
    mut rhythm: ResMut<PersonRhythm>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut parts: Query<(&PersonPart, &mut Transform)>,
    accents: Query<&MeshMaterial3d<StandardMaterial>, With<PersonAccent>>,
) {
    let dt = time.delta_secs();
    let speed = Vec2::new(presence.velocity.x, presence.velocity.z).length();
    let tell = body.as_ref().map(|b| b.tell()).unwrap_or_default();
    let breath_rise = body.as_ref().map(|b| b.breath_rise()).unwrap_or(0.012);
    let breath_rate = body.as_ref().map(|b| b.breath_rate()).unwrap_or(0.95);
    let kick = scaled_presence_punch(
        pool.map(|p| p.kick).unwrap_or(0.0),
        feedback.camera_punch_scale,
    );

    rhythm.stride = (rhythm.stride + dt * speed * 2.2) % (PI * 2.0);
    rhythm.breath = (rhythm.breath + dt * breath_rate * PI * 2.0) % (PI * 2.0);
    let a = attend.level;

    for (part, mut tf) in &mut parts {
        match *part {
            PersonPart::Waist => {
                tf.rotation = Quat::from_rotation_x(waist_pitch(a, bow_tell(tell, speed)));
                tf.translation.y = WAIST_Y - crouch_drop(a, bow_tell(tell, speed));
            }
            PersonPart::Head => {
                tf.rotation = Quat::from_rotation_x(head_pitch(a, tell));
                tf.translation.y = HEAD_Y + rhythm.breath.sin() * breath_rise;
            }
            PersonPart::Shoulder(side) => {
                tf.rotation = Quat::from_rotation_x(shoulder_pitch(
                    side,
                    speed,
                    rhythm.stride,
                    a,
                )) * Quat::from_rotation_z(side * tell.arm_flare());
            }
            PersonPart::Hip(side) => {
                tf.rotation = Quat::from_rotation_x(hip_pitch(side, speed, rhythm.stride, a));
            }
        }
    }

    let glow = accent_glow(a, attend.near_glow, kick);
    for handle in &accents {
        if let Some(mut mat) = materials.get_mut(handle) {
            mat.emissive = LinearRgba::from(SANCTUARY_GOLD) * glow;
        }
    }
}

const UAL1_ASSET: &str =
    "private/animations/quaternius-ual-1/Unreal-Godot/UAL1_Standard.glb";

const UAL1_CLIP_NAMES: [&str; 9] = [
    "Idle_Loop",
    "Walk_Loop",
    "Jog_Fwd_Loop",
    "Sprint_Loop",
    "Jump_Start",
    "Jump_Loop",
    "Jump_Land",
    "Crouch_Idle_Loop",
    "Crouch_Fwd_Loop",
];

/// Spawn the UAL1 skinned body as a `WorldAssetRoot` child of HumanPresence.
/// Bevy 0.20 renamed SceneRoot → WorldAssetRoot; Scene(0) of the same glb.
fn spawn_authored_ual1_presence(commands: &mut Commands, asset_server: &AssetServer) {
    let gltf_handle: Handle<Gltf> = asset_server.load(UAL1_ASSET);
    commands.insert_resource(Ual1GltfHandle(gltf_handle));
    commands
        .spawn((
            Transform::from_xyz(0.0, STAND, 0.0),
            Visibility::default(),
            HumanPresence,
            AuthoredBodyRoot,
            Name::new("HumanPresence"),
        ))
        .with_children(|root| {
            // Feet sit at model origin; SoftPresence y is hip height (STAND).
            root.spawn((
                WorldAssetRoot(
                    asset_server.load(GltfAssetLabel::Scene(0).from_asset(UAL1_ASSET)),
                ),
                Transform::from_xyz(0.0, -STAND, 0.0),
                Visibility::default(),
                AuthoredBodyScene,
                Name::new("Ual1BodyScene"),
            ));
        });
    info!(
        target: "powrush::presence",
        "authored UAL1 body on the climate plane — primitives lane skipped"
    );
}

/// PLAYER-BODY-1 — the player as the licensed skinned rig. Feet sit at the scene origin; SoftPresence y is hip height (STAND).
fn spawn_traveler_body(commands: &mut Commands, asset_server: &AssetServer) {
    commands.insert_resource(TravelerBodyGltf(asset_server.load(PLAYER_BODY_GLB)));
    commands
        .spawn((
            Transform::from_xyz(0.0, STAND, 0.0),
            Visibility::default(),
            HumanPresence,
            TravelerBodyRoot,
            Name::new("HumanPresence"),
        ))
        .with_children(|root| {
            root.spawn((
                WorldAssetRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset(PLAYER_BODY_GLB))),
                Transform::from_xyz(0.0, -STAND, 0.0),
                Visibility::default(),
                TravelerBodyScene,
                Name::new("PlayerBodyScene"),
            ));
        });
    info!(target: "powrush::presence", "player wears the licensed Quaternius rig — primitives lane skipped");
}

/// PLAYER-BODY-1 — bind the Walk clip to the rig's AnimationPlayer once the glTF and its scene are in.
fn attach_traveler_body_walk(
    mut commands: Commands,
    handle: Option<Res<TravelerBodyGltf>>,
    gltfs: Res<Assets<Gltf>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    pending: Query<Entity, (With<TravelerBodyRoot>, Without<TravelerBodyWalkReady>)>,
    children: Query<&Children>,
    mut players: Query<(Entity, &mut AnimationPlayer), Without<AnimationGraphHandle>>,
) {
    let Some(handle) = handle else { return };
    let Some(gltf) = gltfs.get(&handle.0) else { return };
    let Some(walk) = gltf.named_animations.get(PLAYER_BODY_WALK) else { return };
    for root in &pending {
        let mut graph_handle = None;
        for desc in children.iter_descendants(root) {
            let Ok((entity, mut player)) = players.get_mut(desc) else { continue };
            let gh = graph_handle.get_or_insert_with(|| {
                let (graph, nodes) = AnimationGraph::from_clips([walk.clone()]);
                (graphs.add(graph), nodes[0])
            });
            let mut transitions = AnimationTransitions::new();
            transitions.play(&mut player, gh.1, Duration::ZERO).repeat();
            commands.entity(entity).insert((AnimationGraphHandle(gh.0.clone()), transitions));
        }
        if graph_handle.is_some() {
            commands.entity(root).insert(TravelerBodyWalkReady);
        }
    }
}

/// PLAYER-BODY-1 — the clip follows the real ground speed; at rest the rig holds the standing frame.
fn pace_traveler_body(
    presence: Res<SoftPresence>,
    roots: Query<Entity, (With<TravelerBodyRoot>, With<TravelerBodyWalkReady>)>,
    children: Query<&Children>,
    mut players: Query<(&AnimationTransitions, &mut AnimationPlayer)>,
    mut stood: Local<bool>,
) {
    let speed = Vec2::new(presence.velocity.x, presence.velocity.z).length();
    let rate = body_walk_rate(speed);
    let standing = rate == 0.0;
    for root in &roots {
        for desc in children.iter_descendants(root) {
            let Ok((transitions, mut player)) = players.get_mut(desc) else { continue };
            let Some(active) = transitions.get_main_animation().and_then(|n| player.animation_mut(n)) else { continue };
            if standing {
                if !*stood { active.seek_to(PLAYER_IDLE_AT); }
                active.set_speed(0.0);
            } else {
                active.set_speed(rate);
            }
        }
    }
    *stood = standing;
}

/// PLAYER-BODY-1 — the stance still reads on the rig: the whole figure leans with the reach and bow tells.
fn pose_traveler_body(
    presence: Res<SoftPresence>,
    attend: Res<PersonAttend>,
    body: Option<Res<LivingBody>>,
    mut scenes: Query<&mut Transform, With<TravelerBodyScene>>,
) {
    let speed = Vec2::new(presence.velocity.x, presence.velocity.z).length();
    let tell = body.as_ref().map(|b| b.tell()).unwrap_or_default();
    for mut tf in &mut scenes {
        tf.rotation = Quat::from_rotation_x(body_lean(attend.level, tell, speed));
    }
}

/// Build the nine-clip AnimationGraph once the UAL1 glTF named animations load.
fn setup_ual1_animation_graph(
    mut commands: Commands,
    handle: Option<Res<Ual1GltfHandle>>,
    gltfs: Res<Assets<Gltf>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    existing: Option<Res<Ual1Anim>>,
) {
    if existing.is_some() {
        return;
    }
    let Some(handle) = handle else {
        return;
    };
    let Some(gltf) = gltfs.get(&handle.0) else {
        return;
    };
    let mut clips = Vec::with_capacity(9);
    for name in UAL1_CLIP_NAMES {
        let Some(clip) = gltf.named_animations.get(name) else {
            return;
        };
        clips.push(clip.clone());
    }
    let (graph, indices) = AnimationGraph::from_clips(clips);
    let Ok(nodes) = <[AnimationNodeIndex; 9]>::try_from(indices) else {
        return;
    };
    commands.insert_resource(Ual1Anim {
        graph: graphs.add(graph),
        nodes,
    });
}

/// Attach the graph to the scene's AnimationPlayer once WorldAssetRoot has spawned it.
fn attach_ual1_animation_player(
    mut commands: Commands,
    anim: Option<Res<Ual1Anim>>,
    roots: Query<Entity, With<AuthoredBodyRoot>>,
    children: Query<&Children>,
    mut players: Query<(Entity, &mut AnimationPlayer), Without<AnimationGraphHandle>>,
) {
    let Some(anim) = anim else {
        return;
    };
    for root in &roots {
        for desc in children.iter_descendants(root) {
            let Ok((entity, mut player)) = players.get_mut(desc) else {
                continue;
            };
            let mut transitions = AnimationTransitions::new();
            transitions
                .play(&mut player, anim.nodes[Ual1Clip::IdleLoop as usize], Duration::ZERO)
                .repeat();
            commands
                .entity(entity)
                .insert(AnimationGraphHandle(anim.graph.clone()))
                .insert(transitions);
        }
    }
}

/// Map today's pose_person inputs onto a UAL1 clip name index.
/// Jump uses SoftPresence grounded / vertical velocity; crouch is Winded standing still.
/// Heavy keeps the stride clips and its waist bow.
fn ual1_clip_for_pose(speed: f32, grounded: bool, vel_y: f32, tell: BodyTell) -> Ual1Clip {
    if !grounded {
        if vel_y > 0.8 {
            return Ual1Clip::JumpStart;
        }
        if vel_y < -1.2 {
            return Ual1Clip::JumpLand;
        }
        return Ual1Clip::JumpLoop;
    }
    if matches!(tell, BodyTell::Winded) && speed <= f32::EPSILON {
        return Ual1Clip::CrouchIdleLoop;
    }
    if speed < STRIDE_SPEED {
        Ual1Clip::IdleLoop
    } else if speed < WALK * 0.85 {
        Ual1Clip::WalkLoop
    } else if speed < SPRINT * 0.92 {
        Ual1Clip::JogFwdLoop
    } else {
        Ual1Clip::SprintLoop
    }
}

/// Clip picker for the authored body — reads only SoftPresence / LivingBody tells
/// that pose_person already consumes (:1437-1449 family).
fn pick_ual1_clip(
    presence: Res<SoftPresence>,
    body: Option<Res<LivingBody>>,
    anim: Option<Res<Ual1Anim>>,
    mut players: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
    mut current: Local<Option<Ual1Clip>>,
) {
    let Some(anim) = anim else {
        return;
    };
    let speed = Vec2::new(presence.velocity.x, presence.velocity.z).length();
    let tell = body.as_ref().map(|b| b.tell()).unwrap_or_default();
    let wanted = ual1_clip_for_pose(speed, presence.grounded, presence.velocity.y, tell);
    if *current == Some(wanted) {
        return;
    }
    *current = Some(wanted);
    let node = anim.nodes[wanted as usize];
    for (mut player, mut transitions) in &mut players {
        transitions
            .play(&mut player, node, Duration::from_millis(150))
            .repeat();
    }
}

/// CARD CAM-MOUSE-ORBIT-1 — yaw, pitch, and distance around the player.
/// Defaults are the CAMERA-CO-1 raised view: CO_PITCH down from CO_DIST away.
#[derive(Resource, Debug, Clone, Copy)]
struct FollowOrbit {
    yaw: f32,
    pitch: f32,
    distance: f32,
}

impl Default for FollowOrbit {
    fn default() -> Self {
        Self {
            yaw: 0.0,
            pitch: default_orbit_pitch(),
            distance: default_orbit_distance(),
        }
    }
}

impl FollowOrbit {
    fn offset(self) -> Vec3 {
        orbit_offset(self.yaw, self.pitch, self.distance)
    }
}

fn default_orbit_pitch() -> f32 {
    CO_PITCH
}

fn default_orbit_distance() -> f32 {
    CO_DIST
}

/// Yaw 0, positive pitch: camera sits on +Z, above the player.
fn orbit_offset(yaw: f32, pitch: f32, distance: f32) -> Vec3 {
    let horiz = distance * pitch.cos();
    Vec3::new(horiz * yaw.sin(), distance * pitch.sin(), horiz * yaw.cos())
}

/// Same gate as STILL-BEFORE-YARD-1. Orbit input only in the open yard.
/// A missing door or house keeps today's follow, so the mouse still applies.
fn orbit_input_open(door: Option<&LaunchDoor>, house: Option<&HouseLabel>) -> bool {
    match (door, house) {
        (Some(door), Some(label)) => *door == LaunchDoor::InYard && !label.settings_open,
        _ => true,
    }
}

fn scroll_lines(scroll: &AccumulatedMouseScroll, pixels_per_line: f32) -> f32 {
    let per = if pixels_per_line.is_finite() && pixels_per_line > 0.0 {
        pixels_per_line
    } else {
        ORBIT_PIXELS_PER_LINE
    };
    match scroll.unit {
        MouseScrollUnit::Line => scroll.delta.y,
        MouseScrollUnit::Pixel => scroll.delta.y / per,
    }
}

/// CARD CAM-MOUSELOOK-1A — grab only in the open, focused yard.
/// Settings and HUD edit keep the cursor free. A lost focus releases it.
fn mouse_look_grab_eligible(
    mouse_look: bool,
    in_yard: bool,
    settings_open: bool,
    hud_edit: bool,
    focused: bool,
) -> bool {
    mouse_look && in_yard && !settings_open && !hud_edit && focused
}

/// `Locked` hides the cursor. `bevy_winit` falls back to `Confined` when the
/// platform rejects `Locked`. A free cursor is `None` and visible.
fn mouse_look_cursor(eligible: bool) -> (CursorGrabMode, bool) {
    if eligible {
        (CursorGrabMode::Locked, false)
    } else {
        (CursorGrabMode::None, true)
    }
}

/// `Locked` is the request. `Confined` still counts: that is the platform fallback.
fn cursor_counts_as_grabbed(mode: CursorGrabMode) -> bool {
    matches!(mode, CursorGrabMode::Locked | CursorGrabMode::Confined)
}

/// Each Update asks again, before `follow_camera`. A menu, HUD edit, title
/// door, or lost focus releases on that frame. The next eligible frame grabs.
fn sync_mouse_look_grab(
    look: Option<Res<LocalLookFeel>>,
    door: Option<Res<LaunchDoor>>,
    house: Option<Res<HouseLabel>>,
    edit: Option<Res<crate::hud_edit_mode::HudEditMode>>,
    mut windows: Query<(&Window, &mut CursorOptions), With<PrimaryWindow>>,
) {
    let mouse_look = look.as_ref().is_some_and(|feel| feel.mouse_look);
    let in_yard = door.as_deref().copied() == Some(LaunchDoor::InYard);
    let settings_open = house.as_deref().is_some_and(|label| label.settings_open);
    let hud_edit = edit.as_deref().is_some_and(|mode| mode.active);
    for (window, mut cursor) in &mut windows {
        let eligible = mouse_look_grab_eligible(
            mouse_look,
            in_yard,
            settings_open,
            hud_edit,
            window.focused,
        );
        let (grab, visible) = mouse_look_cursor(eligible);
        // Write only when the cursor would change, so mouse_look off leaves
        // a default cursor untouched.
        if cursor.grab_mode != grab {
            cursor.grab_mode = grab;
        }
        if cursor.visible != visible {
            cursor.visible = visible;
        }
    }
}

/// Per-axis deadzone, then rescale the live band onto 0..1. Matches the
/// left stick's 0.18 cutoff (`|v| > deadzone`) and removes the edge jump.
fn rescale_stick_axis(value: f32) -> f32 {
    if !value.is_finite() {
        return 0.0;
    }
    let deadzone = crate::input::STICK_DEADZONE;
    let mag = value.abs();
    if mag <= deadzone {
        return 0.0;
    }
    let span = 1.0 - deadzone;
    if span <= 0.0 {
        return 0.0;
    }
    ((mag - deadzone) / span).min(1.0).copysign(value)
}

/// Right-stick look. `(stick x, stick y, dt, look_sens, invert_y)` becomes
/// the same delta `LocalLookFeel::apply_delta` returns for the mouse: pixels
/// after sensitivity, with invert-Y on pitch only. `dy = -stickY` so stick-up
/// looks up. A centred stick or a non-finite `dt` is exactly `(0, 0)`.
fn stick_look_delta(
    stick_x: f32,
    stick_y: f32,
    dt: f32,
    look_sens: f32,
    invert_y: bool,
) -> (f32, f32) {
    if !dt.is_finite() || !look_sens.is_finite() {
        return (0.0, 0.0);
    }
    let x = rescale_stick_axis(stick_x);
    let y = rescale_stick_axis(stick_y);
    if x == 0.0 && y == 0.0 {
        return (0.0, 0.0);
    }
    // Pixel rates that the existing per-pixel orbit turns back into rad/s.
    let raw_dx = x * STICK_LOOK_YAW_RATE * dt / ORBIT_YAW_PER_PX;
    let raw_dy = -y * STICK_LOOK_PITCH_RATE * dt / ORBIT_PITCH_PER_PX;
    LocalLookFeel {
        sensitivity: look_sens,
        invert_y,
        mouse_look: false,
        raw_look: false,
    }
    .apply_delta(raw_dx, raw_dy)
}

/// First connected pad only, same query order as move input. No pad is `(0, 0)`.
fn first_pad_right_stick(pads: &Query<&Gamepad>) -> (f32, f32) {
    let Some(gamepad) = pads.iter().next() else {
        return (0.0, 0.0);
    };
    (
        gamepad.get(GamepadAxis::RightStickX).unwrap_or(0.0),
        gamepad.get(GamepadAxis::RightStickY).unwrap_or(0.0),
    )
}

/// Writes a non-zero stick delta with the same yaw and pitch signs as the mouse.
/// A centred stick does not write. Call this before `apply_orbit_input` so that
/// function's pitch clamp still covers the stick.
fn apply_stick_look(
    orbit: &mut FollowOrbit,
    stick_x: f32,
    stick_y: f32,
    dt: f32,
    look: &LocalLookFeel,
) {
    let (stick_dx, stick_dy) =
        stick_look_delta(stick_x, stick_y, dt, look.sensitivity, look.invert_y);
    if stick_dx.is_finite() && stick_dx != 0.0 {
        orbit.yaw -= stick_dx * ORBIT_YAW_PER_PX;
    }
    if stick_dy.is_finite() && stick_dy != 0.0 {
        orbit.pitch += stick_dy * ORBIT_PITCH_PER_PX;
    }
}

fn apply_orbit_input(
    orbit: &mut FollowOrbit,
    buttons: &ButtonInput<MouseButton>,
    motion: &AccumulatedMouseMotion,
    scroll: &AccumulatedMouseScroll,
    pixels_per_line: f32,
    look: &LocalLookFeel,
    grabbed: bool,
) {
    if buttons.pressed(MouseButton::Right) || (look.mouse_look && grabbed) {
        // Sensitivity scales both axes. Invert-Y flips pitch only.
        // Scroll distance stays on the raw line rate so default feel matches today.
        let (dx, dy) = look.apply_delta(motion.delta.x, motion.delta.y);
        if dx.is_finite() {
            // Mouse right turns the view right: the camera swings toward -X.
            orbit.yaw -= dx * ORBIT_YAW_PER_PX;
        }
        if dy.is_finite() {
            // Mouse down (positive y) raises the camera and looks down at the player.
            orbit.pitch += dy * ORBIT_PITCH_PER_PX;
        }
    }
    let lines = scroll_lines(scroll, pixels_per_line);
    if lines.is_finite() && lines != 0.0 {
        orbit.distance -= lines * ORBIT_DIST_PER_LINE;
    }
    orbit.pitch = orbit.pitch.clamp(CAM_PITCH_MIN, CAM_PITCH_MAX);
    orbit.distance = orbit.distance.clamp(CAM_DIST_MIN, CAM_DIST_MAX);
}

/// `1 - (1 - 0.12)^(dt * 60)`. Exactly `FOLLOW_LERP_AT_60` when `dt` is 1/60.
fn follow_lerp_t(dt: f32) -> f32 {
    if !dt.is_finite() || dt <= 0.0 {
        return 0.0;
    }
    let t = 1.0 - (1.0 - FOLLOW_LERP_AT_60).powf(dt * 60.0);
    if t.is_finite() {
        t.clamp(0.0, 1.0)
    } else {
        1.0
    }
}

/// CARD CAM-RAW — raw look drops the follow-lerp smoothing (weight 1).
fn look_follow_t(dt: f32, raw_look: bool) -> f32 {
    if raw_look {
        1.0
    } else {
        follow_lerp_t(dt)
    }
}

/// Time and the pad query share one param. `follow_camera` is already at
/// Bevy's 16-parameter ceiling.
#[derive(SystemParam)]
struct FollowTimePads<'w, 's> {
    time: Res<'w, Time>,
    fixed: Option<Res<'w, Time<Fixed>>>,
    pads: Query<'w, 's, &'static Gamepad>,
    /// CARD CAMERA-UX-1a — absent reads as Walk.
    mode: Option<Res<'w, CameraMode>>,
    /// CARD CAMERA-UX-1d — the close-up scale actually applied this frame.
    zoom: Local<'s, CloseUpZoom>,
    /// CAM-MOVE-POLISH-1 — look-ahead lead and eased zoom (absent keeps today's follow). Read-only
    /// handle: the state sits behind a mutex, so the pad bundle stays read-only.
    polish: Option<Res<'w, crate::cam_move_polish::CamMovePolish>>,
}

/// CARD CAMERA-UX-1d — raw look eases this toward the mode's scale; raw off sets it.
struct CloseUpZoom(f32);

/// FIND-PICKUP-2 — a look-only effect mesh (the loot glow's disc and pillar, the find gem, the defeat beat): the follow camera's wall
/// ray passes through it, so standing in a loot glow or taking a gem never pulls the camera in to the hero's head.
#[derive(Component, Debug, Default, Clone, Copy)]
pub struct CamSeeThrough;

impl Default for CloseUpZoom {
    fn default() -> Self {
        Self(1.0)
    }
}

/// CARD CAMERA-UX-1a — K pulls the follow camera in for a close look.
/// Session only, never persisted. Walk is today's camera.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
enum CameraMode {
    #[default]
    Walk,
    CloseUp,
}

/// CloseUp scales the follow offset. `orbit.distance` stays the wheel's.
const CLOSE_UP_SCALE: f32 = 0.55;

fn close_up_offset_scale(mode: Option<&CameraMode>) -> f32 {
    match mode {
        Some(CameraMode::CloseUp) => CLOSE_UP_SCALE,
        _ => 1.0,
    }
}

/// CARD CAMERA-UX-1b — the K offer is spent by the first K that toggles. Session only.
#[derive(Resource, Debug, Default)]
pub(crate) struct CloseUpOffer {
    pub(crate) spent: bool,
}

pub(crate) fn peace_key_k_is_bound(s: &LocalSettings) -> bool {
    [s.key_move_up, s.key_move_down, s.key_move_left, s.key_move_right, s.key_jump, s.key_sprint, s.key_use, s.key_satchel, s.key_hide, s.key_allocate]
        .into_iter()
        .any(|k| k == PeaceKey::K)
}

/// Same runtime guard as lineage C (`player_lineage.rs`).
fn close_up_k_is_free(settings_open: bool, text_entry: bool, panel_open: bool, k_peace_bound: bool) -> bool {
    !settings_open && !text_entry && !panel_open && !k_peace_bound
}

/// CARD CAMERA-UX-1c — the K guard's read-only inputs, shared by the toggle and the offer.
#[derive(SystemParam)]
pub(crate) struct CloseUpGate<'w> {
    house: Option<Res<'w, HouseLabel>>,
    door: Option<Res<'w, LaunchDoor>>,
    persona: Option<Res<'w, crate::title_screen::PersonaCreatorState>>,
    places: Option<Res<'w, crate::hex_travel::PlacesPlate>>,
    hud_edit: Option<Res<'w, crate::hud_edit_mode::HudEditMode>>,
    settings: Option<Res<'w, LocalSettingsState>>,
    presence: Option<Res<'w, SoftPresence>>,
}

impl CloseUpGate<'_> {
    /// True when a K press would flip the mode (the toggle's guard, minus the keypress).
    pub(crate) fn k_toggles(&self) -> bool {
        !self.presence.as_deref().is_some_and(|p| presence_reads_ambrosian_lift(p.position)) && close_up_k_is_free(
            self.house.as_deref().is_some_and(|h| h.settings_open),
            self.door.as_deref().is_some_and(|d| *d != LaunchDoor::InYard) || self.persona.as_deref().is_some_and(|p| p.open),
            self.places.as_deref().is_some_and(|p| p.open) || self.hud_edit.as_deref().is_some_and(|h| h.active),
            self.settings.as_deref().is_some_and(|s| peace_key_k_is_bound(&s.inner)),
        )
    }
}

fn toggle_close_up(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut mode: ResMut<CameraMode>,
    gate: CloseUpGate,
    offer: Option<ResMut<CloseUpOffer>>,
) {
    // CARD CAMERA-UX-1b-0 — yard only (no reset on door change), and never while lifted.
    if !keyboard.just_pressed(KeyCode::KeyK) || !gate.k_toggles() {
        return;
    }
    *mode = match *mode {
        CameraMode::Walk => CameraMode::CloseUp,
        CameraMode::CloseUp => CameraMode::Walk,
    };
    if let Some(mut offer) = offer {
        offer.spent = true;
    }
}

fn follow_camera(
    mut clock: FollowTimePads,
    presence: Res<SoftPresence>,
    pool: Option<Res<SoftRbePool>>,
    feedback: Res<LocalFeedbackFeel>,
    look: Res<LocalLookFeel>,
    mesh_lod: Option<Res<LocalMeshLodFeel>>,
    realm: Option<Res<crate::living_practice_loop::SoftPlayerRealm>>,
    door: Option<Res<LaunchDoor>>,
    house: Option<Res<HouseLabel>>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    mouse_motion: Res<AccumulatedMouseMotion>,
    mouse_scroll: Res<AccumulatedMouseScroll>,
    scroll_px: Option<Res<MouseScrollPixelsPerLine>>,
    mut orbit: ResMut<FollowOrbit>,
    mut cams: Query<&mut Transform, With<Camera3d>>,
    cursors: Query<&CursorOptions, With<PrimaryWindow>>,
) {
    let dt = clock.time.delta_secs();
    let raw_look = look.raw_look;
    // CARD CAM-MOUSE-ORBIT-1 — same yard gate as STILL-BEFORE-YARD-1.
    if orbit_input_open(door.as_deref(), house.as_deref()) {
        let pixels_per_line = scroll_px.map(|px| **px).unwrap_or(ORBIT_PIXELS_PER_LINE);
        let grabbed = cursors
            .iter()
            .any(|cursor| cursor_counts_as_grabbed(cursor.grab_mode));
        let (stick_x, stick_y) = first_pad_right_stick(&clock.pads);
        apply_stick_look(&mut orbit, stick_x, stick_y, dt, &look);
        apply_orbit_input(
            &mut orbit,
            &mouse_buttons,
            &mouse_motion,
            &mouse_scroll,
            pixels_per_line,
            &look,
            grabbed,
        );
    }
    let kick = pool.map(|p| p.kick).unwrap_or(0.0);
    let preset = mesh_lod
        .map(|f| f.preset)
        .unwrap_or(GraphicsPreset::Medium);
    let punch_scale = punch_scale_for_graphics(feedback.camera_punch_scale, preset);
    let punch_delta = presence_punch_camera_delta(kick, punch_scale);
    let look_lift = presence_punch_look_lift(kick, punch_scale);
    // CARD L7 — Ambrosian lift: ease UP and look-down on the existing yard/well.
    // Same Camera3d / SoftPresence. No hull mesh. Human / other lands keep yard follow.
    // PLAYTEST-STRAFE-FIX-1 — follow + look_at the same interpolated point.
    let overstep = clock.fixed.as_ref().map(|t| t.overstep_fraction()).unwrap_or(1.0);
    let pos = presence.render_position(overstep);
    let look_down = presence_reads_ambrosian_lift(pos);
    let target = close_up_offset_scale(clock.mode.as_deref());
    let zoom = if raw_look { clock.zoom.0 + (target - clock.zoom.0) * follow_lerp_t(dt) } else { target };
    clock.zoom.0 = if (target - zoom).abs() < 1e-4 { target } else { zoom };
    // CAM-MOVE-POLISH-1 — eased zoom + pitch coupling and velocity look-ahead, folded into the
    // follow target here in Update, before the PostUpdate combat camera punch.
    let (lead, orbit_off) = match clock.polish.as_deref().map(|p| p.lock()) {
        Some(mut polish) if !look_down => crate::cam_move_polish::camera_frame(
            &mut polish,
            Some(&*feedback),
            presence.velocity,
            orbit.pitch,
            orbit.distance,
            dt,
            |pitch, distance| orbit_offset(orbit.yaw, pitch, distance),
        ),
        _ => (Vec3::ZERO, orbit.offset()),
    };
    let desired = if look_down {
        pos + Vec3::new(0.0, CAM_UP + 1.1, CAM_BACK - 1.4)
    } else {
        pos + lead + orbit_off * clock.zoom.0 + punch_delta
    };
    let look = if look_down {
        Vec3::new(pos.x, 0.45, pos.z)
    } else {
        pos + Vec3::Y * (follow_look_height_for_realm(realm.and_then(|r| r.current)) + look_lift) + lead
    };
    let follow_t = look_follow_t(dt, raw_look);
    for mut cam in &mut cams {
        cam.translation = cam.translation.lerp(desired, follow_t);
        cam.look_at(look, Vec3::Y);
    }
}

/// Distance from the follow pivot after a wall test.
///
/// `want` is the current distance from the pivot to the camera. `hit` is the
/// nearest accepted mesh along that ray. No hit leaves `want`. A hit closer
/// than the camera snaps to `hit - margin`, and the result is never under the floor.
fn pulled_camera_distance(want: f32, hit: Option<f32>) -> f32 {
    let Some(hit) = hit else {
        return want;
    };
    if !want.is_finite() || !hit.is_finite() || hit >= want {
        return want;
    }
    (hit - CAM_WALL_MARGIN).max(CAM_WALL_FLOOR)
}

/// Snap when the wall is closer. Ease back out with the same frame-rate
/// independent weight as CAM-FEEL-PASS-1 when the resolved distance is farther.
fn camera_distance_after_pull(current: f32, resolved: f32, dt: f32) -> f32 {
    if !current.is_finite() || !resolved.is_finite() {
        return current;
    }
    if resolved < current {
        resolved
    } else if resolved > current {
        let t = follow_lerp_t(dt);
        current + (resolved - current) * t
    } else {
        current
    }
}

/// The presence root and every descendant are not walls.
fn follow_ray_keeps_entity(entity: Entity, body: &[Entity]) -> bool {
    !body.contains(&entity)
}

fn extend_presence_body(entity: Entity, children: &Query<&Children>, body: &mut Vec<Entity>) {
    let start = body.len();
    body.push(entity);
    let mut index = start;
    while index < body.len() {
        let node = body[index];
        index += 1;
        if let Ok(kids) = children.get(node) {
            body.extend(kids.iter());
        }
    }
}

/// CARD CAM-COLLIDE-1 — one ray from the follow pivot toward the camera.
///
/// Chained after `follow_camera`. A closer hit snaps translation in
/// (hit − margin, floored) so the camera never spends the frame inside a wall.
/// No hit leaves the translation `follow_camera` just wrote; that system eases
/// back out with [`follow_lerp_t`]. Does not write orbit, yaw, pitch, or rotation,
/// so mouse look and the glance keep the facing they already set. InYard only.
fn pull_camera_from_walls(
    time: Res<Time>,
    presence: Res<SoftPresence>,
    realm: Option<Res<crate::living_practice_loop::SoftPlayerRealm>>,
    door: Option<Res<LaunchDoor>>,
    mut ray_cast: MeshRayCast,
    (roots, see_through): (Query<Entity, With<HumanPresence>>, Query<(), With<CamSeeThrough>>),
    children: Query<&Children>,
    mut cams: Query<&mut Transform, With<Camera3d>>,
    mut body: Local<Vec<Entity>>,
    (trunks, mut trunk_mats, mut fade, mut occluding): (Query<(), With<CamTrunk>>, TrunkMats, FadeRes, Local<Vec<Entity>>),
) {
    occluding.clear();
    if door.as_deref().copied() != Some(LaunchDoor::InYard) {
        // CARD PT-CAM-TRUNK-1 A3 — leaving the yard still restores faded trunks.
        fade_occluding_trunks(&occluding, &mut trunk_mats, &mut fade);
        return;
    }
    body.clear();
    for root in &roots {
        extend_presence_body(root, &children, &mut body);
    }
    // CARD PT-CAM-TRUNK-1 A1 — trunks leave the pull ray in the filter, so a wall behind one still pulls.
    // FIND-PICKUP-2 — look-only effects (CamSeeThrough) leave the pull ray too.
    let filter = |entity: Entity| follow_ray_keeps_entity(entity, body.as_slice()) && !trunks.contains(entity) && !see_through.contains(entity);
    let trunk_filter = |entity: Entity| trunks.contains(entity);
    let trunk_settings = MeshRayCastSettings::default().with_filter(&trunk_filter).never_early_exit();
    let settings = MeshRayCastSettings::default()
        .with_filter(&filter)
        .with_visibility(RayCastVisibility::Visible)
        .always_early_exit();
    let pivot = presence.position
        + Vec3::Y * follow_look_height_for_realm(realm.and_then(|realm| realm.current));
    let dt = time.delta_secs();
    for mut cam in &mut cams {
        let to_cam = cam.translation - pivot;
        let current = to_cam.length();
        if !current.is_finite() || current <= f32::EPSILON {
            continue;
        }
        let Some(direction) = Dir3::new(to_cam).ok() else {
            continue;
        };
        // The ray stops at the camera. Anything farther is not between the pivot and the lens.
        let hit = {
            let hits = ray_cast.cast_ray(Ray3d::new(pivot, direction), &settings);
            hits.iter()
                .map(|(_, hit)| hit.distance)
                .find(|distance| distance.is_finite() && *distance < current)
        };
        let ray = Ray3d::new(pivot, direction);
        let hits = ray_cast.cast_ray(ray, &trunk_settings).iter().filter(|(_, hit)| hit.distance < current);
        occluding.extend(hits.map(|(entity, _)| *entity));
        let resolved = pulled_camera_distance(current, hit);
        let distance = camera_distance_after_pull(current, resolved, dt);
        if (distance - current).abs() > f32::EPSILON {
            cam.translation = pivot + *direction * distance;
        }
    }
    fade_occluding_trunks(&occluding, &mut trunk_mats, &mut fade);
}

/// CARD PT-CAM-TRUNK-1 T-b — faded trunk alpha. Playtest-tunable placeholder.
const TRUNK_FADE_ALPHA: f32 = 0.35;

/// CARD PT-CAM-TRUNK-1 H-T2 — the original handle a faded trunk gets back on restore.
#[derive(Component)]
struct TrunkFaded(Handle<StandardMaterial>);

type TrunkMats<'w, 's> = Query<'w, 's, (Entity, &'static mut MeshMaterial3d<StandardMaterial>, Option<&'static TrunkFaded>), With<CamTrunk>>;
type FadeRes<'w, 's> = (Option<ResMut<'w, Assets<StandardMaterial>>>, Option<ResMut<'w, TrunkFadeCache>>, Commands<'w, 's>);

/// CARD PT-CAM-TRUNK-1 T-b — occluding trunks swap to a cached Blend clone; others get their original back.
/// Shared materials are never mutated. No-op without `Assets<StandardMaterial>` (A5).
fn fade_occluding_trunks(occluding: &[Entity], trunk_mats: &mut TrunkMats, fade: &mut FadeRes) {
    let (Some(materials), Some(cache), commands) = fade else { return };
    for (entity, mut mat, faded) in trunk_mats.iter_mut() {
        match (occluding.contains(&entity), faded) {
            (true, None) => {
                let src = mat.0.clone();
                let clone = cache.0.iter().find(|(id, _)| *id == src.id()).map(|(_, h)| h.clone());
                mat.0 = clone.unwrap_or_else(|| {
                    let mut faded = materials.get(&src).cloned().unwrap_or_default();
                    faded.alpha_mode = AlphaMode::Blend;
                    faded.base_color.set_alpha(TRUNK_FADE_ALPHA);
                    let handle = materials.add(faded);
                    cache.0.push((src.id(), handle.clone()));
                    handle
                });
                commands.entity(entity).insert(TrunkFaded(src));
            }
            (false, Some(TrunkFaded(original))) => {
                mat.0 = original.clone();
                commands.entity(entity).remove::<TrunkFaded>();
            }
            _ => {}
        }
    }
}

/// CARD VP-SKY-1 — rest look height in the Sanctuary valley, so the sky and
/// the mountain ring sit in frame.
pub const SANCTUARY_FOLLOW_LOOK_Y: f32 = 1.15;
/// Rest look height everywhere else (unchanged from before VP-SKY-1).
pub const FOLLOW_LOOK_Y: f32 = 0.45;

/// Rest look height above the presence for the follow camera, by realm.
/// Sanctuary (`None` / `Some(0)`) is 1.15; every other realm stays 0.45.
/// The Ambrosian look-down in `follow_camera` does not use this.
pub fn follow_look_height_for_realm(realm: Option<u8>) -> f32 {
    match realm {
        None | Some(0) => SANCTUARY_FOLLOW_LOOK_Y,
        _ => FOLLOW_LOOK_Y,
    }
}

// --- Schedule presence rhyme (H-2026-09-11-E3 stub/feel) -------------------
// Local person-read rhymes with LivingDay posts / sacred five / Place·mood
// greet. Presentation only — not an NPC roster. No peer spawn. Hour finishes
// with zero scheduled persons.

/// Known posts the local person-read may rhyme with (same four as LivingDay).
pub fn known_schedule_posts() -> [&'static str; 4] {
    [
        SchedulePlace::Sanctuary.post(),
        SchedulePlace::Heartwood.post(),
        SchedulePlace::Threshold.post(),
        SchedulePlace::Depths.post(),
    ]
}

/// Sacred five the local body may show as work intent — same verbs, no NPC-only.
pub fn sacred_five() -> [SacredVerb; 5] {
    [
        SacredVerb::Tend,
        SacredVerb::Take,
        SacredVerb::Flow,
        SacredVerb::Reserve,
        SacredVerb::Mend,
    ]
}

/// Local person-read work intent at a Place / period (reuses LivingDay).
pub fn presence_work_intent(place: SchedulePlace, period: DayPeriod) -> PreferredWork {
    preferred_work(place, period)
}

/// Still-frame: presence at a known post doing Place-honest work.
/// Period · post · verb — no second HUD, no roster spawn.
pub fn presence_still_frame(place: SchedulePlace, phase: f32) -> String {
    still_frame_line(place, phase)
}

/// Place · well mood greet on the one HUD (H hush). Reuses LivingDay helper.
pub fn presence_greet_rhyme(place: SchedulePlace, mood: WellMood) -> &'static str {
    greet_by_place_mood(place, mood)
}

/// Reach (Peace E) is the local body attending Place-honest work at the post.
pub fn presence_shows_place_work(stance: Stance) -> bool {
    matches!(stance, Stance::Reach)
}

/// This file remains the local stacked-capsule body — not an NPC roster product.
pub fn local_body_is_npc_roster() -> bool {
    false
}

/// Scheduled peer persons this slice adds. Zero — helpers, not a spawn.
pub fn scheduled_person_count() -> usize {
    0
}

/// Hour-finish bar: the hour still finishes if every person is removed.
pub fn hour_finishes_without_persons() -> bool {
    scheduled_person_count() == 0 && !local_body_is_npc_roster()
}

/// Presence / greet copy refuses crime · ownership · theft · fence · gold · Market · Online.
pub fn presence_copy_is_honest(s: &str) -> bool {
    schedule_copy_is_honest(s)
}

#[cfg(test)]
mod tests {
    // PLAYTEST-STRAFE-FIX-1 — render-side interpolation (Candidate B).
    #[test]
    fn strafe_fix_1_prev_curr_update_per_fixed_tick() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        let mut fixed = Time::<Fixed>::from_hz(60.0);
        fixed.advance_by(std::time::Duration::from_secs_f64(1.0 / 60.0));
        world.insert_resource(fixed);
        world.insert_resource(crate::input::PlayerInput {
            movement: Vec2::new(1.0, 0.0),
            ..Default::default()
        });
        world.insert_resource(super::JumpLatch::default());
        world.insert_resource(super::LandingRecovery::default());
        world.insert_resource(super::SoftPresence::default());
        let start = world.resource::<super::SoftPresence>().position;
        world.run_system_once(super::apply_locomotion).unwrap();
        let p = world.resource::<super::SoftPresence>();
        assert_eq!(p.prev_tick, Some(start));
        assert_eq!(p.curr_tick, Some(p.position));
        let end1 = p.position;
        world.run_system_once(super::apply_locomotion).unwrap();
        let p = world.resource::<super::SoftPresence>();
        assert_eq!(p.prev_tick, Some(end1));
        assert_eq!(p.curr_tick, Some(p.position));
    }

    #[test]
    fn strafe_fix_1_render_position_lerps_by_overstep() {
        let prev = Vec3::new(0.0, 0.9, 0.0);
        let curr = Vec3::new(2.0, 0.9, -4.0);
        let p = super::SoftPresence {
            position: curr,
            prev_tick: Some(prev),
            curr_tick: Some(curr),
            ..Default::default()
        };
        assert_eq!(p.render_position(0.0), prev);
        assert_eq!(p.render_position(1.0), curr);
        assert_eq!(p.render_position(0.5), Vec3::new(1.0, 0.9, -2.0));
        // Before the first tick, or after an out-of-tick teleport: raw position.
        let raw = super::SoftPresence { position: curr, ..Default::default() };
        assert_eq!(raw.render_position(0.5), curr);
        let moved = super::SoftPresence { position: Vec3::splat(9.0), ..p };
        assert_eq!(moved.render_position(0.5), Vec3::splat(9.0));
    }

    #[test]
    fn strafe_fix_1_sync_body_and_camera_use_interpolated_point() {
        let src = include_str!("human_presence.rs");
        let body = &src[src.find("fn sync_body(").unwrap()..];
        let body = &body[..body.find("\n}\n").unwrap()];
        assert!(body.contains("overstep_fraction()"));
        assert!(body.contains("tf.translation = render_pos;"));
        let cam = &src[src.find("fn follow_camera(").unwrap()..];
        let cam = &cam[..cam.find("\n}\n").unwrap()];
        assert!(cam.contains("overstep_fraction()"));
        assert!(cam.contains("let pos = presence.render_position(overstep);"));
        // look_at target and follow point are built from `pos`, never raw position.
        assert!(!cam.contains("presence.position"));
        assert!(cam.contains("cam.look_at(look, Vec3::Y);"));
        assert!(cam.contains("pos + Vec3::Y *"));
    }

    #[test]
    fn vp_char_1_low_medium_accent_non_metal_keeps_use_mute_readable() {
        for p in [GraphicsPreset::Mobile, GraphicsPreset::Low, GraphicsPreset::Medium] {
            let m = super::character_material_plan(p);
            assert_eq!(m.accent_metallic, 0.0);
            assert!(m.cloth_roughness >= 0.8);
        }
        // Use/Mute glow range unchanged: rest floor and full-Use ceiling.
        assert!((super::accent_glow(0.0, 0.0, 0.0) - 0.25).abs() < 1e-6);
        assert!(super::accent_glow(1.0, 1.0, 0.0) > 1.0);
    }

    #[test]
    fn vp_char_1_high_ultra_richer_metal_only_on_accent() {
        for p in [GraphicsPreset::High, GraphicsPreset::Ultra] {
            let m = super::character_material_plan(p);
            assert!(m.accent_metallic > 0.5 && m.accent_metallic <= 1.0);
            assert!(m.accent_roughness < 0.42);
        }
        assert_eq!(
            super::character_material_plan(GraphicsPreset::High),
            super::character_material_plan(GraphicsPreset::Ultra),
            "no Ultra-only stack"
        );
    }

    #[test]
    fn vp_char_1_silhouette_contrast_and_values_in_range() {
        for p in [
            GraphicsPreset::Mobile,
            GraphicsPreset::Low,
            GraphicsPreset::Medium,
            GraphicsPreset::High,
            GraphicsPreset::Ultra,
        ] {
            let m = super::character_material_plan(p);
            for v in [m.cloth_roughness, m.cloth_reflectance, m.accent_roughness] {
                assert!((0.0..=1.0).contains(&v));
            }
            // Cloth stays rougher than the accent so the gold hand pops.
            assert!(m.cloth_roughness > m.accent_roughness);
        }
        let body = super::BODY_EARTH.to_srgba();
        let gold = super::SANCTUARY_GOLD.to_srgba();
        assert!(gold.red - body.red > 0.5, "accent vs body value contrast");
    }

    use super::*;
    use crate::local_settings::LocalSettingsState;
    use shared::local_settings::{LocalSettings, PeaceKey};

    /// CARD VP-SKY-1 — follow-camera look height: Sanctuary 1.15, every other
    /// realm 0.45, and the Ambrosian look-down stays exactly 0.45.
    #[test]
    fn vp_sky_follow_look_height_sanctuary_other_and_ambrosian() {
        assert_eq!(follow_look_height_for_realm(None), 1.15);
        assert_eq!(follow_look_height_for_realm(Some(0)), 1.15);
        for realm in 1u8..=8 {
            assert_eq!(follow_look_height_for_realm(Some(realm)), 0.45, "realm {realm}");
        }
        // Ambrosian look-down literal in follow_camera is untouched.
        let src = include_str!("human_presence.rs");
        let body = &src[src.find("fn follow_camera(").expect("follow_camera")..];
        let body = &body[..body.find("\n}\n").expect("end of follow_camera")];
        assert!(body.contains(
            "let look = if look_down {\n        Vec3::new(pos.x, 0.45, pos.z)\n    } else {"
        ));
        assert!(body.contains("follow_look_height_for_realm(realm.and_then(|r| r.current))"));
    }

    #[test]
    fn accel_ramps_toward_walk() {
        let dt = 1.0 / 60.0;
        let mut v = Vec2::ZERO;
        let wish = Vec2::new(WALK, 0.0);
        for _ in 0..30 {
            v = approach_horizontal(v, wish, MOVE_ACCEL, MOVE_DECEL, dt);
        }
        assert!(
            (v.x - WALK).abs() < 0.05,
            "expected near walk speed, got {}",
            v.x
        );
        assert!(v.y.abs() < 1e-5);
    }

    #[test]
    fn stop_on_release_zeros_without_ice_skate() {
        let dt = 1.0 / 60.0;
        let mut v = Vec2::new(WALK, 0.0);
        // ~0.15s of decel at 48 u/s² clears 3.4 walk.
        for _ in 0..12 {
            v = approach_horizontal(v, Vec2::ZERO, MOVE_ACCEL, MOVE_DECEL, dt);
        }
        assert!(
            v.length() < 0.05,
            "expected stop-on-release, residual {}",
            v.length()
        );
    }

    #[test]
    fn parts_stack_into_a_standing_person() {
        let s = silhouette();
        // Feet on the plane, head where the old single capsule topped out.
        assert!(s.feet.abs() < 0.06, "feet floating at {}", s.feet);
        assert!(
            (s.head.1 - 1.74).abs() < 0.02,
            "head top drifted to {}",
            s.head.1
        );
        assert!(s.head.1 - s.feet > 1.6, "person too short");
        // Head over torso over hips over legs, each mass touching the next.
        assert!(s.head.0 < s.torso.1, "head floats off the torso");
        assert!(s.head.0 > s.torso.0, "head sank into the torso");
        assert!(s.torso.0 < s.hips.1, "torso floats off the hips");
        assert!(s.hips.0 <= s.legs_top, "hips float off the legs");
        // Head reads smaller than the torso mass — person, not blob.
        assert!(HEAD_R < TORSO_R);
    }

    #[test]
    fn look_silhouette_default_body_exact_values() {
        let got = [
            HIP_R,
            HIP_LEN,
            WAIST_Y,
            TORSO_R,
            TORSO_LEN,
            TORSO_Y,
            HEAD_R,
            HEAD_Y,
            BROW_R,
            SHOULDER_X,
            SHOULDER_Y,
            ARM_R,
            ARM_LEN,
            ARM_Y,
            HAND_Y,
            LEG_R,
            LEG_LEN,
            LEG_Y,
            HIP_PIVOT_X,
            HIP_PIVOT_Y,
            ACCENT_R,
            PLAYER_TRUNK_RADIUS,
            STAND,
        ];
        let want = [
            0.17, 0.12, -0.05, 0.205, 0.38, 0.33, 0.15, 0.74, 0.055, 0.235, 0.60, 0.068, 0.40,
            -0.27, -0.545, 0.10, 0.48, -0.34, 0.115, -0.20, 0.055, 0.3, 0.90,
        ];
        assert_eq!(got, want);
        let s = silhouette();
        let close = |a: f32, b: f32| assert!((a - b).abs() < 1e-5, "{a} != {b}");
        close(s.feet, 0.02);
        close(s.legs_top, 0.70);
        close(s.hips.0, 0.67);
        close(s.hips.1, 1.13);
        close(s.torso.0, 0.785);
        close(s.torso.1, 1.575);
        close(s.head.0, 1.44);
        close(s.head.1, 1.74);
        for scale in [0.65, 1.0, 1.15] {
            let tf = lod_mesh_tf(0.1, 0.2, 0.3, scale);
            assert_eq!(tf.scale, Vec3::splat(scale));
            assert_eq!(tf.translation, Vec3::new(0.1, 0.2, 0.3));
            assert!(presence_still_capsule_readable(scale));
        }
        let cheap = CharacterMaterialPlan {
            cloth_roughness: 0.86,
            cloth_reflectance: 0.30,
            accent_metallic: 0.0,
            accent_roughness: 0.42,
        };
        let metal = CharacterMaterialPlan {
            cloth_roughness: 0.82,
            cloth_reflectance: 0.35,
            accent_metallic: 0.65,
            accent_roughness: 0.30,
        };
        for p in [GraphicsPreset::Mobile, GraphicsPreset::Low, GraphicsPreset::Medium] {
            assert_eq!(character_material_plan(p), cheap);
        }
        for p in [GraphicsPreset::High, GraphicsPreset::Ultra] {
            assert_eq!(character_material_plan(p), metal);
        }
        assert_eq!(SANCTUARY_GOLD, Color::srgb(0.86, 0.66, 0.29));
        assert_eq!(BODY_EARTH, Color::srgb(0.14, 0.34, 0.80));
    }

    #[test]
    fn look_silhouette_plate_wider_caster_taller_every_tier() {
        // Mobile reaches these tiers only through Mobile -> MeshLod::Low (0.65).
        assert_eq!(presence_lod_scale(GraphicsPreset::Mobile), 0.65);
        for scale in [0.65, 1.0, 1.15] {
            let (pw, ph) = mass_silhouette(BodyMass::Plate, scale);
            let (cw, ch) = mass_silhouette(BodyMass::Caster, scale);
            let (plate_wh, caster_wh) = (pw / ph, cw / ch);
            assert!(
                plate_wh > caster_wh * MASS_WH_RATIO_MIN,
                "w/h {plate_wh} vs {caster_wh}"
            );
            assert!(ch > ph, "caster {ch} not taller than plate {ph}");
            assert!(pw > cw, "plate {pw} not wider than caster {cw}");
        }
    }

    #[test]
    fn stance_names_use_over_load_and_stride() {
        assert_eq!(stance_read(0.0, 0.0, BodyTell::Easy), Stance::Idle);
        assert_eq!(stance_read(WALK, 0.0, BodyTell::Easy), Stance::Stride);
        assert_eq!(stance_read(0.0, 0.0, BodyTell::Heavy), Stance::Heavy);
        assert_eq!(stance_read(0.0, 0.0, BodyTell::Winded), Stance::Winded);
        // Peace E is the point: the reach reads over carry and over the stride.
        assert_eq!(stance_read(WALK, 1.0, BodyTell::Winded), Stance::Reach);
        assert_eq!(stance_read(0.0, 0.4, BodyTell::Heavy), Stance::Reach);
    }

    #[test]
    fn idle_reach_and_carry_are_told_apart_in_a_still() {
        let idle_arm = shoulder_pitch(1.0, 0.0, 0.0, 0.0);
        let reach_arm = shoulder_pitch(1.0, 0.0, 0.0, 1.0);
        // The attending arm swings forward far enough to read from the yard.
        assert!(reach_arm < -0.9, "reach arm only at {reach_arm}");
        assert!(idle_arm.abs() < 0.05, "idle arm not at rest: {idle_arm}");
        assert!(idle_arm - reach_arm > 0.9);

        let idle_lean = waist_pitch(0.0, BodyTell::Easy);
        let reach_lean = waist_pitch(1.0, BodyTell::Easy);
        let heavy_lean = waist_pitch(0.0, BodyTell::Heavy);
        let winded_lean = waist_pitch(0.0, BodyTell::Winded);
        assert!(reach_lean - idle_lean > 0.15);
        assert!(heavy_lean - idle_lean > 0.1);
        assert!(winded_lean > heavy_lean);
        // Carry drops the knees; an idle stand does not.
        assert_eq!(crouch_drop(0.0, BodyTell::Easy), 0.0);
        assert!(crouch_drop(0.0, BodyTell::Winded) > crouch_drop(0.0, BodyTell::Heavy));
        assert_eq!(bow_tell(BodyTell::Winded, 0.2), BodyTell::Easy);
        assert_eq!(bow_tell(BodyTell::Winded, 0.0), BodyTell::Winded);
        assert_eq!(bow_tell(BodyTell::Winded, f32::EPSILON), BodyTell::Winded);
        assert_eq!(bow_tell(BodyTell::Heavy, WALK), BodyTell::Heavy);
        assert_eq!(bow_tell(BodyTell::Easy, WALK), BodyTell::Easy);
    }

    #[test]
    fn reach_leads_with_one_arm_and_plants_the_legs() {
        let lead = shoulder_pitch(1.0, 0.0, 0.0, 1.0);
        let trail = shoulder_pitch(-1.0, 0.0, 0.0, 1.0);
        assert!(lead < trail, "both arms swung the same amount");
        assert!(trail < 0.0, "trailing arm did not join the reach");
        // Legs stop swinging while the body attends the glow.
        let planted = hip_pitch(1.0, SPRINT, PI * 0.5, 1.0);
        assert!(planted.abs() < 1e-4, "legs still striding: {planted}");
        let striding = hip_pitch(1.0, SPRINT, PI * 0.5, 0.0);
        assert!(striding.abs() > 0.3, "stride swing too small: {striding}");
    }

    #[test]
    fn arms_swing_opposite_the_same_side_leg() {
        let phase = PI * 0.5;
        let arm = shoulder_pitch(1.0, WALK, phase, 0.0);
        let leg = hip_pitch(1.0, WALK, phase, 0.0);
        assert!(arm * leg < 0.0, "arm {arm} and leg {leg} swung together");
    }

    #[test]
    fn use_read_lingers_past_the_tap() {
        let dt = 1.0 / 60.0;
        let mut level = attend_level(0.0, true, false, dt);
        assert_eq!(level, 1.0);
        // Still reading the verb a third of a second after the edge.
        for _ in 0..20 {
            level = attend_level(level, false, false, dt);
        }
        assert!(level > 0.3, "Use read faded too fast: {level}");
        for _ in 0..20 {
            level = attend_level(level, false, false, dt);
        }
        assert_eq!(level, 0.0, "Use read never let go");
        // Hold-E tend keeps the reach up.
        assert_eq!(attend_level(0.2, false, true, dt), 1.0);
    }

    #[test]
    fn accent_is_brightest_attending_a_glow() {
        let idle = accent_glow(0.0, 0.0, 0.0);
        let near = accent_glow(0.0, 1.0, 0.0);
        let using = accent_glow(1.0, 1.0, 0.0);
        let far_using = accent_glow(1.0, 0.0, 0.0);
        assert!(using > far_using);
        assert!(far_using > idle);
        assert_eq!(idle, near, "the accent must not light up on its own");
        assert!(using <= 1.6, "accent blew past one accent: {using}");
        assert_eq!(glow_proximity(HARVEST_REACH), 1.0);
        assert_eq!(glow_proximity(HARVEST_REACH * 2.4), 0.0);
    }

    /// CARD OPT-REDUCED-MOTION-PULSE — reduced motion and Comfort Low hold
    /// the harvest punch at rest. Full motion still takes the first-take kick.
    #[test]
    fn reduced_motion_caps_presence_punch() {
        use shared::local_settings::LocalSettings;

        let full_delta = presence_punch_camera_delta(1.0, 1.0);
        let full_lift = presence_punch_look_lift(1.0, 1.0);
        assert!((full_delta.y - 0.22).abs() < 1e-5);
        assert!((full_delta.z - (-0.35)).abs() < 1e-5);
        assert!((full_lift - 0.08).abs() < 1e-5);
        assert!((scaled_presence_punch(0.42, 1.0) - 0.42).abs() < 1e-5);

        let rest_delta = presence_punch_camera_delta(1.0, 0.0);
        assert_eq!(rest_delta, Vec3::ZERO);
        assert_eq!(presence_punch_look_lift(1.0, 0.0), 0.0);
        assert_eq!(scaled_presence_punch(1.0, 0.0), 0.0);

        let accent_full = accent_glow(1.0, 1.0, scaled_presence_punch(1.0, 1.0));
        let accent_rest = accent_glow(1.0, 1.0, scaled_presence_punch(1.0, 0.0));
        assert!(accent_full > accent_rest);
        assert_eq!(accent_rest, accent_glow(1.0, 1.0, 0.0));

        let mut low = LocalSettings::peace_defaults();
        low.set_graphics_preset(GraphicsPreset::Low);
        assert!(low.reduced_motion, "Comfort Low is reduced motion");
        assert_eq!(low.camera_punch_scale(), 0.0);
        assert_eq!(
            presence_punch_camera_delta(1.0, low.camera_punch_scale()),
            Vec3::ZERO
        );
        assert_eq!(
            accent_glow(1.0, 1.0, scaled_presence_punch(1.0, low.camera_punch_scale())),
            accent_rest
        );

        let mut toggled = LocalSettings::peace_defaults();
        toggled.toggle_reduced_motion();
        assert!(toggled.reduced_motion);
        assert_eq!(
            presence_punch_camera_delta(1.0, toggled.camera_punch_scale()),
            Vec3::ZERO
        );

        let mut mid = LocalSettings::peace_defaults();
        mid.set_graphics_preset(GraphicsPreset::Medium);
        assert!(!mid.reduced_motion);
        assert_eq!(mid.camera_punch_scale(), 1.0);
        assert_eq!(
            presence_punch_camera_delta(1.0, mid.camera_punch_scale()),
            full_delta
        );
    }

    /// CARD OPT-PUNCH-LOW — Graphics Low caps camera punch. Reduced motion
    /// (scale 0, including Comfort Low) stays at rest and wins over the cap.
    #[test]
    fn graphics_low_caps_camera_punch_reduced_motion_wins() {
        use shared::local_settings::LocalSettings;

        assert_eq!(punch_scale_for_graphics(0.0, GraphicsPreset::Low), 0.0);
        assert_eq!(
            presence_punch_camera_delta(
                1.0,
                punch_scale_for_graphics(0.0, GraphicsPreset::Low)
            ),
            Vec3::ZERO
        );
        assert_eq!(
            presence_punch_look_lift(1.0, punch_scale_for_graphics(0.0, GraphicsPreset::Low)),
            0.0
        );

        let mut comfort_low = LocalSettings::peace_defaults();
        comfort_low.set_graphics_preset(GraphicsPreset::Low);
        assert!(comfort_low.reduced_motion);
        assert_eq!(comfort_low.camera_punch_scale(), 0.0);
        let comfort_scale =
            punch_scale_for_graphics(comfort_low.camera_punch_scale(), comfort_low.graphics_preset);
        assert_eq!(comfort_scale, 0.0);
        assert_eq!(presence_punch_camera_delta(1.0, comfort_scale), Vec3::ZERO);

        let mut motion_off = LocalSettings::peace_defaults();
        motion_off.set_graphics_preset(GraphicsPreset::Low);
        motion_off.toggle_reduced_motion();
        assert_eq!(motion_off.graphics_preset, GraphicsPreset::Low);
        assert!(!motion_off.reduced_motion);
        assert_eq!(motion_off.camera_punch_scale(), 1.0);
        let low_scale =
            punch_scale_for_graphics(motion_off.camera_punch_scale(), motion_off.graphics_preset);
        assert!((low_scale - GRAPHICS_LOW_PUNCH_AMPLITUDE).abs() < 1e-5);
        assert!(low_scale > 0.0 && low_scale < 1.0);

        let full = presence_punch_camera_delta(1.0, 1.0);
        let low_delta = presence_punch_camera_delta(1.0, low_scale);
        let low_lift = presence_punch_look_lift(1.0, low_scale);
        assert!(low_delta.length() > 0.0);
        assert!(low_delta.length() < full.length());
        assert!(low_lift > 0.0 && low_lift < presence_punch_look_lift(1.0, 1.0));

        assert_eq!(punch_scale_for_graphics(1.0, GraphicsPreset::Medium), 1.0);
        assert_eq!(punch_scale_for_graphics(1.0, GraphicsPreset::High), 1.0);
        assert_eq!(
            punch_scale_for_graphics(1.0, GraphicsPreset::Mobile),
            punch_scale_for_graphics(1.0, GraphicsPreset::Low)
        );
        assert_eq!(
            punch_scale_for_graphics(1.0, GraphicsPreset::Ultra),
            punch_scale_for_graphics(1.0, GraphicsPreset::High)
        );
        assert_eq!(
            presence_punch_camera_delta(
                1.0,
                punch_scale_for_graphics(1.0, GraphicsPreset::Medium)
            ),
            full
        );
        assert_eq!(
            presence_punch_camera_delta(
                1.0,
                punch_scale_for_graphics(1.0, GraphicsPreset::High)
            ),
            full
        );
        assert_eq!(GraphicsPreset::ALL.len(), 5);
        assert_eq!(GraphicsPreset::Low.label(), "Low");
        assert_eq!(GraphicsPreset::Medium.label(), "Medium");
        assert_eq!(GraphicsPreset::High.label(), "High");
        assert!(!GraphicsPreset::Low.label().contains("Ultra"));
        assert!(!GraphicsPreset::Medium.label().contains("Ultra"));
        assert!(!GraphicsPreset::High.label().contains("Ultra"));
    }

    #[test]
    fn standing_use_turns_the_front_to_the_glow() {
        let from = Vec3::new(0.0, STAND, 0.0);
        let target = Vec3::new(3.6, 0.55, 0.0);
        let yaw = yaw_toward(from, target).expect("a glow to the side has a yaw");
        let front = Quat::from_rotation_y(yaw) * Vec3::Z;
        assert!(front.x > 0.99, "front did not turn to the glow: {front:?}");
        assert!(yaw_toward(from, from).is_none());
    }

    #[test]
    fn release_decel_faster_than_ice_skate() {
        // One tick of zero wish must cut speed; ice-skate would keep full velocity.
        let dt = 1.0 / 60.0;
        let before = Vec2::new(WALK, 0.0);
        let after = approach_horizontal(before, Vec2::ZERO, MOVE_ACCEL, MOVE_DECEL, dt);
        assert!(after.length() < before.length());
        assert!(after.x > 0.0); // not teleport-stop in one tick, but braking
    }

    #[test]
    fn presence_rhymes_living_day_posts_and_sacred_five() {
        assert_eq!(
            known_schedule_posts(),
            [
                "Sanctuary well",
                "Heartwood Wards",
                "Threshold pipe",
                "Depths landing",
            ]
        );
        assert_eq!(
            sacred_five(),
            [
                SacredVerb::Tend,
                SacredVerb::Take,
                SacredVerb::Flow,
                SacredVerb::Reserve,
                SacredVerb::Mend,
            ]
        );
        // Default LivingDay phase 0.18 is Day — Sanctuary well · Take.
        let work = presence_work_intent(SchedulePlace::Sanctuary, DayPeriod::Day);
        assert_eq!(work.post, "Sanctuary well");
        assert_eq!(work.verb, SacredVerb::Take);
        let line = presence_still_frame(SchedulePlace::Sanctuary, 0.18);
        assert_eq!(line, still_frame_line(SchedulePlace::Sanctuary, 0.18));
        assert_eq!(line, "Day · Sanctuary well · Take");
        assert!(presence_copy_is_honest(&line));
        // Reach is the still-frame "doing the Place's job" on the local body.
        assert!(presence_shows_place_work(Stance::Reach));
        assert!(!presence_shows_place_work(Stance::Idle));
        assert!(!presence_shows_place_work(Stance::Stride));
    }

    #[test]
    fn presence_work_is_place_honest() {
        for period in [
            DayPeriod::Dawn,
            DayPeriod::Day,
            DayPeriod::Dusk,
            DayPeriod::Night,
        ] {
            let pipe = presence_work_intent(SchedulePlace::Threshold, period);
            assert_ne!(pipe.verb, SacredVerb::Take, "Threshold {period:?}");
            assert_eq!(pipe.post, "Threshold pipe");
            let landing = presence_work_intent(SchedulePlace::Depths, period);
            assert_ne!(landing.verb, SacredVerb::Take, "Depths {period:?}");
            assert!(
                matches!(landing.verb, SacredVerb::Tend | SacredVerb::Mend),
                "Depths restore verb"
            );
            assert_eq!(landing.post, "Depths landing");
        }
        assert_eq!(
            presence_work_intent(SchedulePlace::Heartwood, DayPeriod::Day).post,
            "Heartwood Wards"
        );
    }

    #[test]
    fn greet_rhyme_on_one_hud_h_hush() {
        for place in [
            SchedulePlace::Sanctuary,
            SchedulePlace::Heartwood,
            SchedulePlace::Threshold,
            SchedulePlace::Depths,
        ] {
            for mood in [
                WellMood::Idle,
                WellMood::Glowing,
                WellMood::Tended,
                WellMood::Resting,
                WellMood::Stressed,
            ] {
                let greet = presence_greet_rhyme(place, mood);
                assert_eq!(greet, greet_by_place_mood(place, mood));
                assert!(presence_copy_is_honest(greet), "{greet}");
            }
        }
    }

    #[test]
    fn local_body_not_roster_hour_finishes_without_persons() {
        assert!(!local_body_is_npc_roster());
        assert_eq!(scheduled_person_count(), 0);
        assert!(hour_finishes_without_persons());
        // Removing scheduled persons cannot strand these flags — count stays zero.
        assert_eq!(scheduled_person_count(), 0);
        assert!(hour_finishes_without_persons());
    }

    #[test]
    fn refuse_crime_gold_market_online_copy() {
        assert!(!presence_copy_is_honest("sell gold on Market"));
        assert!(!presence_copy_is_honest("crime meter Online"));
        assert!(!presence_copy_is_honest("theft and fence ownership"));
        assert!(!presence_copy_is_honest("pickpocket the stall"));
        assert!(presence_copy_is_honest("Day · Sanctuary well · Take"));
        assert!(presence_copy_is_honest(
            "Threshold pipe — Tend, not Take."
        ));
        for place in [
            SchedulePlace::Sanctuary,
            SchedulePlace::Heartwood,
            SchedulePlace::Threshold,
            SchedulePlace::Depths,
        ] {
            let line = presence_still_frame(place, 0.18);
            assert!(presence_copy_is_honest(&line), "{line}");
        }
    }

    #[test]
    fn comfort_mesh_lod_plan_scales_stacked_capsule_low_stays_readable() {
        assert!((presence_lod_scale(GraphicsPreset::Low) - 0.65).abs() < f32::EPSILON);
        assert!((presence_lod_scale(GraphicsPreset::Medium) - 1.0).abs() < f32::EPSILON);
        assert!((presence_lod_scale(GraphicsPreset::High) - 1.15).abs() < f32::EPSILON);
        assert_eq!(
            presence_lod_scale(GraphicsPreset::Mobile),
            presence_lod_scale(GraphicsPreset::Low)
        );
        assert_eq!(
            presence_lod_scale(GraphicsPreset::Ultra),
            presence_lod_scale(GraphicsPreset::High)
        );
        assert!(presence_low_stays_capsule_readable());
        assert!(presence_still_capsule_readable(0.65));
        assert!(presence_still_capsule_readable(1.0));
        assert!(presence_still_capsule_readable(1.15));

        let low = mesh_lod::plan_for_preset(GraphicsPreset::Low);
        assert!(low.primitives_only);
        assert!(!mesh_lod::lived_presence_uses_authored_glb(&low));
        assert!(!presence_dress_active(GraphicsPreset::Low, true));
        assert!(!presence_dress_active(GraphicsPreset::Medium, true));
        assert!(presence_dress_active(GraphicsPreset::High, true));
        assert!(!presence_dress_active(GraphicsPreset::High, false));
        assert_eq!(
            presence_dress_active(GraphicsPreset::High, mesh_lod::optional_authored_glb_present()),
            mesh_lod::lived_persona_dress_active(&mesh_lod::plan_for_preset(GraphicsPreset::High))
        );
    }

    #[test]
    fn ual1_clip_picker_maps_pose_inputs() {
        assert_eq!(
            ual1_clip_for_pose(0.0, true, 0.0, BodyTell::Easy),
            Ual1Clip::IdleLoop
        );
        assert_eq!(
            ual1_clip_for_pose(1.0, true, 0.0, BodyTell::Easy),
            Ual1Clip::WalkLoop
        );
        assert_eq!(
            ual1_clip_for_pose(WALK, true, 0.0, BodyTell::Easy),
            Ual1Clip::JogFwdLoop
        );
        assert_eq!(
            ual1_clip_for_pose(SPRINT, true, 0.0, BodyTell::Easy),
            Ual1Clip::SprintLoop
        );
        assert_eq!(
            ual1_clip_for_pose(0.0, false, 2.0, BodyTell::Easy),
            Ual1Clip::JumpStart
        );
        assert_eq!(
            ual1_clip_for_pose(0.0, false, 0.0, BodyTell::Easy),
            Ual1Clip::JumpLoop
        );
        assert_eq!(
            ual1_clip_for_pose(0.0, false, -2.0, BodyTell::Easy),
            Ual1Clip::JumpLand
        );
        assert_eq!(
            ual1_clip_for_pose(0.0, true, 0.0, BodyTell::Heavy),
            Ual1Clip::IdleLoop
        );
        assert_eq!(
            ual1_clip_for_pose(1.0, true, 0.0, BodyTell::Winded),
            Ual1Clip::WalkLoop
        );
        assert_eq!(ual1_clip_for_pose(WALK, true, 0.0, BodyTell::Winded), Ual1Clip::JogFwdLoop);
        assert_eq!(ual1_clip_for_pose(WALK * 0.82, true, 0.0, BodyTell::Winded), Ual1Clip::WalkLoop);
        assert_eq!(ual1_clip_for_pose(0.0, true, 0.0, BodyTell::Winded), Ual1Clip::CrouchIdleLoop);
        assert_eq!(ual1_clip_for_pose(f32::EPSILON, true, 0.0, BodyTell::Winded), Ual1Clip::CrouchIdleLoop);
        assert_eq!(ual1_clip_for_pose(0.2, true, 0.0, BodyTell::Winded), Ual1Clip::IdleLoop);
    }

    /// CARD SIT-POSE-1 — Heavy pool keeps stride clips; Winded crouches only when still.
    #[test]
    fn sit_pose_1_heavy_pool_walk_and_idle_play_stride_clips() {
        use bevy::time::TimeUpdateStrategy;
        fn sit_pose_1_pool_app(movement: Vec2, body: Option<LivingBody>) -> App {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, crate::living_body::LivingBodyPlugin))
                .insert_resource(Time::<Fixed>::from_hz(60.0))
                .insert_resource(TimeUpdateStrategy::FixedTimesteps(1))
                .init_resource::<SoftPresence>()
                .init_resource::<JumpLatch>()
                .init_resource::<LandingRecovery>()
                .init_resource::<PlayerInput>()
                .insert_resource(crate::living_practice_loop::SoftPlayerRealm { current: Some(0) })
                .insert_resource(SoftRbePool { vitality: 3.2, ..Default::default() })
                .add_systems(FixedUpdate, apply_locomotion)
                .add_systems(Update, pick_ual1_clip)
                .insert_resource(Ual1Anim {
                    graph: Handle::default(),
                    nodes: std::array::from_fn(AnimationNodeIndex::new),
                });
            app.world_mut().spawn((AnimationPlayer::default(), AnimationTransitions::new()));
            app.world_mut().resource_mut::<PlayerInput>().movement = movement;
            if let Some(body) = body {
                app.insert_resource(body);
            }
            app
        }
        fn sit_pose_1_main_node(app: &mut App) -> AnimationNodeIndex {
            app.world_mut()
                .query::<&AnimationTransitions>()
                .single(app.world())
                .unwrap()
                .get_main_animation()
                .unwrap()
        }
        let mut walk = sit_pose_1_pool_app(Vec2::Y, None);
        for _ in 0..30 {
            walk.update();
        }
        assert_eq!(walk.world().resource::<LivingBody>().tell(), BodyTell::Heavy);
        let velocity = walk.world().resource::<SoftPresence>().velocity;
        let horiz = Vec2::new(velocity.x, velocity.z).length();
        assert!((horiz - WALK * 0.82).abs() < 1e-3, "{horiz}");
        let walk_main = sit_pose_1_main_node(&mut walk);
        let walk_node = walk.world().resource::<Ual1Anim>().nodes[Ual1Clip::WalkLoop as usize];
        let mut idle = sit_pose_1_pool_app(Vec2::ZERO, None);
        for _ in 0..10 {
            idle.update();
        }
        assert_eq!(idle.world().resource::<LivingBody>().tell(), BodyTell::Heavy);
        let idle_main = sit_pose_1_main_node(&mut idle);
        let idle_node = idle.world().resource::<Ual1Anim>().nodes[Ual1Clip::IdleLoop as usize];
        let mut winded = sit_pose_1_pool_app(
            Vec2::Y,
            Some(LivingBody { breath: 0.05, winded: true, heavy: true, ..Default::default() }),
        );
        for _ in 0..10 {
            winded.update();
        }
        assert_eq!(winded.world().resource::<LivingBody>().tell(), BodyTell::Winded);
        let winded_main = sit_pose_1_main_node(&mut winded);
        let winded_node = winded.world().resource::<Ual1Anim>().nodes[Ual1Clip::WalkLoop as usize];
        // One comparison so a red run shows walk, idle, and the Winded control together.
        assert_eq!(
            (walk_main, idle_main, winded_main),
            (walk_node, idle_node, winded_node),
            "walk, idle, winded"
        );
    }

    /// GROUND-SNAP-3 B — real sprint, Winded, stop, walk: no crouch clip while moving.
    #[test]
    fn ground_snap_3_winded_after_sprint_walks_without_crouch() {
        use bevy::time::TimeUpdateStrategy;
        for vitality in [0.0_f32, 3.2] {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, crate::living_body::LivingBodyPlugin))
                .insert_resource(Time::<Fixed>::from_hz(60.0))
                .insert_resource(TimeUpdateStrategy::FixedTimesteps(1))
                .init_resource::<SoftPresence>()
                .init_resource::<JumpLatch>()
                .init_resource::<LandingRecovery>()
                .init_resource::<PlayerInput>()
                .insert_resource(crate::living_practice_loop::SoftPlayerRealm { current: Some(0) })
                .insert_resource(SoftRbePool { vitality, ..Default::default() })
                .add_systems(FixedUpdate, apply_locomotion)
                .add_systems(Update, pick_ual1_clip)
                .insert_resource(Ual1Anim {
                    graph: Handle::default(),
                    nodes: std::array::from_fn(AnimationNodeIndex::new),
                });
            app.world_mut().spawn((AnimationPlayer::default(), AnimationTransitions::new()));
            crate::test_env::single_thread(&mut app);
            let node = |c: Ual1Clip| AnimationNodeIndex::new(c as usize);
            let mut rows = Vec::new();
            for (phase, movement, sprint, ticks) in
                [(0u8, Vec2::Y, true, 210), (1, Vec2::ZERO, false, 6), (2, Vec2::Y, true, 60), (3, Vec2::Y, false, 90)]
            {
                for _ in 0..ticks {
                    {
                        let mut input = app.world_mut().resource_mut::<PlayerInput>();
                        input.movement = movement;
                        input.sprint = sprint;
                    }
                    app.update();
                    let v = app.world().resource::<SoftPresence>().velocity;
                    let tell = app.world().resource::<LivingBody>().tell();
                    let main = app
                        .world_mut()
                        .query::<&AnimationTransitions>()
                        .single(app.world())
                        .unwrap()
                        .get_main_animation();
                    rows.push((phase, Vec2::new(v.x, v.z).length(), tell, main));
                }
            }
            let crouch = [Some(node(Ual1Clip::CrouchFwdLoop)), Some(node(Ual1Clip::CrouchIdleLoop))];
            assert!(rows.iter().all(|r| r.3 != crouch[0]), "CrouchFwdLoop picked (vitality {vitality})");
            assert!(
                rows.iter().all(|r| r.1 <= 0.0 || !crouch.contains(&r.3)),
                "crouch clip while moving (vitality {vitality})"
            );
            assert!(rows.iter().any(|r| r.0 == 0 && r.2 == BodyTell::Winded), "sprint never winded");
            if vitality == 0.0 {
                assert!(rows.iter().any(|r| r.0 == 0 && r.3 == Some(node(Ual1Clip::SprintLoop))));
            }
            let stop = rows.iter().rfind(|r| r.0 == 1).unwrap();
            assert_eq!((stop.1, stop.2, stop.3), (0.0, BodyTell::Winded, crouch[1]), "winded stop");
            let (stride, cruise) = if vitality == 0.0 { (Ual1Clip::JogFwdLoop, WALK) } else { (Ual1Clip::WalkLoop, WALK * 0.82) };
            let walked: Vec<_> = rows.iter().filter(|r| r.0 == 2 && r.2 == BodyTell::Winded && r.1 >= cruise - 1e-3).collect();
            assert!(walked.len() >= 30, "winded walk rows {}", walked.len());
            assert!(walked.iter().all(|r| r.3 == Some(node(stride))), "winded walk clip (vitality {vitality})");
            let last = rows.last().unwrap();
            assert!(last.2 != BodyTell::Winded && last.3 == Some(node(stride)), "recovered (vitality {vitality})");
        }
    }

    /// GROUND-SNAP-3 C — primitives lane at Low: Winded bows and gives at the knee only when still.
    #[test]
    fn ground_snap_3_primitives_winded_bow_only_when_still() {
        use bevy::time::TimeUpdateStrategy;
        fn waist_after(body: LivingBody, vitality: f32, movement: Vec2) -> (Quat, f32, f32, Quat) {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
                .init_asset::<Mesh>()
                .init_asset::<StandardMaterial>()
                .insert_resource(Time::<Fixed>::from_hz(60.0))
                .insert_resource(TimeUpdateStrategy::FixedTimesteps(1))
                .insert_resource(LocalMeshLodFeel { preset: GraphicsPreset::Low })
                .init_resource::<SoftPresence>()
                .init_resource::<JumpLatch>()
                .init_resource::<LandingRecovery>()
                .init_resource::<PlayerInput>()
                .init_resource::<LocalFeedbackFeel>()
                .init_resource::<PersonAttend>()
                .init_resource::<PersonRhythm>()
                .insert_resource(crate::living_practice_loop::SoftPlayerRealm { current: Some(0) })
                .insert_resource(SoftRbePool { vitality, ..Default::default() })
                .insert_resource(body)
                .add_systems(Startup, spawn_human_presence)
                .add_systems(FixedUpdate, apply_locomotion)
                .add_systems(Update, pose_person);
            crate::test_env::single_thread(&mut app);
            app.world_mut().resource_mut::<PlayerInput>().movement = movement;
            for _ in 0..20 {
                app.update();
            }
            let v = app.world().resource::<SoftPresence>().velocity;
            let world = app.world_mut();
            let mut q = world.query::<(&PersonPart, &Transform)>();
            let waist = q.iter(world).find(|(p, _)| matches!(p, PersonPart::Waist)).unwrap().1;
            let head = q.iter(world).find(|(p, _)| matches!(p, PersonPart::Head)).unwrap().1.rotation;
            (waist.rotation, waist.translation.y, Vec2::new(v.x, v.z).length(), head)
        }
        let winded = || LivingBody { breath: 0.05, winded: true, ..Default::default() };
        let heavy = || LivingBody { heavy: true, ..Default::default() };
        let cases = [
            ("winded moving", winded(), 0.0, Vec2::Y, BodyTell::Easy, true),
            ("winded still", winded(), 0.0, Vec2::ZERO, BodyTell::Winded, false),
            ("heavy moving", heavy(), 3.2, Vec2::Y, BodyTell::Heavy, true),
        ];
        for (name, body, vitality, movement, pose_tell, moving) in cases {
            let (rot, y, speed, head) = waist_after(body, vitality, movement);
            assert_eq!(speed > 0.0, moving, "{name} speed {speed}");
            let want = Quat::from_rotation_x(waist_pitch(0.0, pose_tell));
            assert!(rot.angle_between(want) < 1e-4, "{name} waist {rot:?} want {want:?}");
            assert!((y - (WAIST_Y - crouch_drop(0.0, pose_tell))).abs() < 1e-5, "{name} waist y {y}");
            // X9: the chin drop reads the raw tell, so a winded mover keeps it (bow_tell is waist-only).
            let chin = Quat::from_rotation_x(head_pitch(0.0, if vitality > 0.0 { BodyTell::Heavy } else { BodyTell::Winded }));
            assert!(head.angle_between(chin) < 1e-4, "{name} head {head:?} want {chin:?}");
        }
    }

    #[test]
    fn ual1_absent_file_keeps_primitives_lane() {
        let mid = mesh_lod::plan_for_preset(GraphicsPreset::Medium);
        let high = mesh_lod::plan_for_preset(GraphicsPreset::High);
        let low = mesh_lod::plan_for_preset(GraphicsPreset::Low);
        // Explicit absent-file gate: authored lane stays off.
        assert!(!mesh_lod::use_optional_glb(&mid, false));
        assert!(!mesh_lod::use_optional_glb(&high, false));
        assert!(!mesh_lod::use_optional_glb(&low, true));
        // Low never takes the authored body even if the private file exists.
        assert!(low.primitives_only);
        assert!(!mesh_lod::lived_presence_uses_authored_glb(&low));
        // When the private pack is missing on this machine, the AssetServer-root
        // probe is false and Medium/High stay on today's primitives.
        if !mesh_lod::optional_ual1_standard_glb_present() {
            assert!(!mesh_lod::use_optional_glb(
                &mid,
                mesh_lod::optional_ual1_standard_glb_present()
            ));
            assert!(!mesh_lod::use_optional_glb(
                &high,
                mesh_lod::optional_ual1_standard_glb_present()
            ));
        }
    }

    #[test]
    fn comfort_lod_does_not_mute_peace_e_or_open_race_lobby() {
        assert_eq!(attend_level(0.0, true, false, 1.0 / 60.0), 1.0);
        assert_eq!(stance_read(0.0, 1.0, BodyTell::Easy), Stance::Reach);
        assert_eq!(stance_read(WALK, 1.0, BodyTell::Winded), Stance::Reach);
        assert!(!presence_face_picks_class());
        assert!(!presence_practices_gate_peace());
        assert!(!presence_opens_race_lobby());
        assert!(mesh_lod::face_is_not_class());
        assert!(mesh_lod::practices_after_house());
        assert!(mesh_lod::race_lobby_closed());
        assert_eq!(GraphicsPreset::ALL.len(), 5);
        assert_eq!(GraphicsPreset::Low.label(), "Low");
        assert_eq!(GraphicsPreset::Medium.label(), "Medium");
        assert_eq!(GraphicsPreset::High.label(), "High");
    }

    /// CARD L7 — Human wake is the existing Sanctuary yard helper.
    #[test]
    fn l7_human_wake_is_sanctuary_yard_helper() {
        let wake = people_landing_wake(PeopleLanding::SanctuaryYard);
        assert_eq!(wake, sanctuary_yard_wake());
        assert_eq!(arrival_camera_ease(PeopleLanding::SanctuaryYard), ArrivalCameraEase::Down);
        assert!(!presence_reads_ambrosian_lift(wake));
        let beat = run_arrival_beat(PeopleLanding::SanctuaryYard);
        assert!(beat.armed);
        assert_eq!(beat.landing, Some(PeopleLanding::SanctuaryYard));
    }

    /// CARD L7 — Ambrosian wake Y > Human. Same Sanctuary disk. No hull mesh.
    #[test]
    fn l7_ambrosian_wake_y_above_human() {
        let human = people_landing_wake(PeopleLanding::SanctuaryYard);
        let amb = people_landing_wake(PeopleLanding::SanctuaryWellFromAbove);
        assert!(amb.y > human.y);
        assert_eq!(amb.x, human.x);
        assert_eq!(amb.z, human.z);
        assert!(presence_reads_ambrosian_lift(amb));
        assert_eq!(
            arrival_camera_ease(PeopleLanding::SanctuaryWellFromAbove),
            ArrivalCameraEase::Up
        );
        assert_eq!(
            arrival_camera_ease(PeopleLanding::Threshold),
            ArrivalCameraEase::None
        );
        assert!(!arrival_beat_after_land(None).armed);
    }

    /// CARD F5 — unsealed light may cross door → L7 beat armed · still unsealed until E/Q.
    #[test]
    fn f5_unsealed_light_may_cross_door_l7_beat_armed_still_unsealed_until_eq() {
        use crate::hour_sacred::{
            confirm_gate_seal, still_unsealed_until_eq, soul_is_light, HousePeople,
        };
        use shared::local_settings::PeaceKey;

        let mut presence = SoftPresence::default();
        wake_people_landing(&mut presence, PeopleLanding::SanctuaryYard);
        let beat = run_arrival_beat(PeopleLanding::SanctuaryYard);
        assert!(beat.armed);
        assert_eq!(presence.position, sanctuary_yard_wake());
        assert!(still_unsealed_until_eq(None));
        assert!(soul_is_light(None));
        let pending = Some((HousePeople::Human, PeopleLanding::SanctuaryYard));
        assert!(confirm_gate_seal(PeaceKey::Digit1, pending).is_none());
        let sealed = confirm_gate_seal(PeaceKey::E, pending).expect("E");
        assert!(!still_unsealed_until_eq(Some(sealed)));
    }

    /// CARD F5 — decline / wrong door → garden wake · beat disarmed · not Ambrosian lift.
    #[test]
    fn f5_decline_wrong_door_garden_light_not_sealed_place_id_garden() {
        let mut presence = SoftPresence::default();
        wake_people_landing(&mut presence, PeopleLanding::SanctuaryWellFromAbove);
        assert!(presence_reads_ambrosian_lift(presence.position));
        assert!(run_arrival_beat(PeopleLanding::SanctuaryWellFromAbove).armed);

        wake_garden_bounce(&mut presence);
        assert_eq!(presence.position, garden_bounce_wake());
        assert_eq!(presence.position, sanctuary_yard_wake());
        assert!(!presence_reads_ambrosian_lift(presence.position));
        assert!(!wrong_door_bounce_disarms_arrival_beat().armed);
        assert!(presence.grounded);
    }

    /// CARD F5 — Peace recall does not clear seal / vision home for light.
    #[test]
    fn f5_peace_recall_does_not_clear_seal_vision_home_for_light() {
        use crate::hour_sacred::{peace_recall, HousePeople, PEACE_RECALL_VISION_HOME};

        let sealed = Some((HousePeople::Draek, PeopleLanding::DepthsTealWayHome));
        let (after, line) = peace_recall(sealed);
        assert_eq!(after, sealed);
        assert_eq!(line, PEACE_RECALL_VISION_HOME);
        let (light_after, light_line) = peace_recall(None);
        assert!(light_after.is_none());
        assert_eq!(light_line, "vision home");
    }

    /// CARD F5 — PlaceId / LOCAL_HEXES len == 3.
    #[test]
    fn f5_place_id_local_hexes_len_three() {
        use shared::hex_travel::{PlaceId, LOCAL_HEXES};

        assert_eq!(LOCAL_HEXES.len(), 3);
        match PlaceId::Sanctuary {
            PlaceId::Sanctuary | PlaceId::Heartwood | PlaceId::Depths | PlaceId::TheWell | PlaceId::Taun | PlaceId::BroodSpire | PlaceId::StalactiteCity => {}
        }
    }

    /// CARD F5 — STEWARD_ONLINE_YES false.
    #[test]
    fn f5_steward_online_yes_false() {
        use shared::persona::{ONLINE_PICKER_ENABLED, STEWARD_ONLINE_YES};

        assert!(!STEWARD_ONLINE_YES);
        assert!(!ONLINE_PICKER_ENABLED);
        assert!(!shared::hex_protocol::default_client_listens());
    }

    /// CARD F5 — no fifth Place · no Title race lobby.
    #[test]
    fn f5_no_fifth_place_no_title_race_lobby() {
        use crate::hour_sacred::{f5_title_is_race_lobby, garden_roster_is_race_portrait_lobby};
        use shared::hex_travel::LOCAL_HEXES;

        assert_eq!(LOCAL_HEXES.len(), 3);
        assert!(!presence_opens_race_lobby());
        assert!(!f5_title_is_race_lobby());
        assert!(!garden_roster_is_race_portrait_lobby());
        assert!(mesh_lod::race_lobby_closed());
    }

    /// CARD STILL-BEFORE-YARD-1 — held W. Caller steps the fixed clock.
    fn yard_w_world(door: Option<LaunchDoor>, settings_open: Option<bool>) -> App {
        use bevy::time::TimeUpdateStrategy;

        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(Time::<Fixed>::from_hz(60.0))
            .insert_resource(TimeUpdateStrategy::FixedTimesteps(12))
            .init_resource::<SoftPresence>()
            .init_resource::<JumpLatch>()
            .init_resource::<LandingRecovery>()
            .insert_resource(PlayerInput {
                movement: Vec2::new(0.0, 1.0),
                ..Default::default()
            })
            .add_systems(FixedUpdate, apply_locomotion);
        if let Some(door) = door {
            app.insert_resource(door);
        }
        if let Some(open) = settings_open {
            app.insert_resource(HouseLabel {
                house: shared::house_name::HouseName::default(),
                persist_present: false,
                hour_two_held: false,
                book_held: false,
                settings_open: open,
                draft: String::new(),
                naming_offered: false,
                seals_offered: false,
            });
        }
        app
    }

    /// The first `update` only stamps the clock; the second runs the steps.
    fn yard_w_app(door: Option<LaunchDoor>, settings_open: Option<bool>) -> App {
        let mut app = yard_w_world(door, settings_open);
        app.update();
        app.update();
        assert!(
            app.world().resource::<Time<Fixed>>().elapsed_secs() > 0.0,
            "fixed clock did not step"
        );
        app
    }

    /// (a) Title + W stays at spawn.
    #[test]
    fn still_before_yard_title_w_stays_at_spawn() {
        let app = yard_w_app(Some(LaunchDoor::Title), Some(false));
        let spawn = Vec3::new(0.0, STAND, 0.0);
        let presence = app.world().resource::<SoftPresence>();
        assert_eq!(presence.position, spawn);
        assert_eq!(presence.velocity, Vec3::ZERO);
        assert!(presence.grounded);
    }

    /// (b) Esc pause (settings_open, InYard) + W leaves horizontal position and velocity.
    #[test]
    fn still_before_yard_pause_w_leaves_horizontal_unchanged() {
        let app = yard_w_app(Some(LaunchDoor::InYard), Some(true));
        let presence = app.world().resource::<SoftPresence>();
        assert_eq!(presence.position.x, 0.0);
        assert_eq!(presence.position.z, 0.0);
        assert_eq!(presence.velocity.x, 0.0);
        assert_eq!(presence.velocity.z, 0.0);
    }

    /// (c) An airborne body under pause still lands.
    #[test]
    fn still_before_yard_pause_airborne_still_lands() {
        let mut app = yard_w_app(Some(LaunchDoor::InYard), Some(true));
        {
            let mut presence = app.world_mut().resource_mut::<SoftPresence>();
            presence.position = Vec3::new(0.0, STAND + 0.25, 0.0);
            presence.velocity = Vec3::ZERO;
            presence.grounded = false;
        }
        app.update();
        let presence = app.world().resource::<SoftPresence>();
        assert!(presence.grounded);
        assert_eq!(presence.position.y, STAND);
        assert_eq!(presence.velocity.y, 0.0);
        assert_eq!(presence.position.x, 0.0);
        assert_eq!(presence.position.z, 0.0);
        assert_eq!(presence.velocity.x, 0.0);
        assert_eq!(presence.velocity.z, 0.0);
    }

    /// CARD JUMP-BUFFER-1 — open yard, one exact 1/60 fixed tick per update; `drop` starts at STAND + 2.
    fn jb_app(drop: bool) -> App {
        let mut app = yard_w_app(None, None);
        app.insert_resource(bevy::time::TimeUpdateStrategy::FixedTimesteps(1));
        let mut presence = app.world_mut().resource_mut::<SoftPresence>();
        (presence.position.y, presence.velocity, presence.grounded) = (STAND + if drop { 2.0 } else { 0.0 }, Vec3::ZERO, !drop);
        app
    }
    fn jb_step(app: &mut App) -> bool {
        app.update();
        assert_eq!(app.world().resource::<Time<Fixed>>().delta_secs(), 1.0 / 60.0);
        app.world().resource::<SoftPresence>().velocity.y == JUMP
    }
    struct JbRun {
        rises: usize,
        /// Highest `LandingRecovery.remaining` observed after a fixed tick.
        peak: f32,
        /// Remaining after the run, which continues 60 ticks past the landing.
        end: f32,
    }
    /// Arms `k` airborne ticks before the clamp land (arm and landing tick counted); `hook` runs after tick land - `back`.
    fn jb_rises(k: usize, held: bool, back: usize, hook: fn(&mut SoftPresence)) -> JbRun {
        let mut dry = jb_app(true);
        let n = (1..)
            .find(|_| !jb_step(&mut dry) && dry.world().resource::<SoftPresence>().grounded)
            .unwrap();
        let mut app = jb_app(true);
        app.add_systems(Update, arm_jump_latch);
        let mut peak = 0.0f32;
        let rises = (1..=n + 60)
            .filter(|&t| {
                // Held: one `jump: true` frame; Update arms after this tick, so it lands on the next.
                app.world_mut().resource_mut::<PlayerInput>().jump = held && t + k == n;
                app.world_mut().resource_mut::<JumpLatch>().pending |= !held && t + k == n + 1;
                let rise = jb_step(&mut app);
                peak = peak.max(app.world().resource::<LandingRecovery>().remaining);
                if t + back == n {
                    hook(&mut app.world_mut().resource_mut::<SoftPresence>());
                }
                rise
            })
            .count();
        JbRun {
            rises,
            peak,
            end: app.world().resource::<LandingRecovery>().remaining,
        }
    }
    #[test]
    fn jump_buffer_6_and_12_no_rise_through_recovery() {
        let early = jb_rises(6, false, 0, |_| {});
        let late = jb_rises(12, false, 0, |_| {});
        assert_eq!((early.rises, late.rises), (0, 0));
        assert_eq!(
            (early.peak, late.peak),
            (LANDING_RECOVERY_SECS, LANDING_RECOVERY_SECS)
        );
        assert_eq!((early.end, late.end), (0.0, 0.0));
    }
    #[test]
    fn jump_buffer_boundary_7_and_8_no_rise_through_recovery() {
        let inside = jb_rises(7, false, 0, |_| {});
        let outside = jb_rises(8, false, 0, |_| {});
        assert_eq!((inside.rises, outside.rises), (0, 0));
        assert_eq!(
            (inside.peak, outside.peak),
            (LANDING_RECOVERY_SECS, LANDING_RECOVERY_SECS)
        );
        assert_eq!((inside.end, outside.end), (0.0, 0.0));
    }
    #[test]
    fn jump_buffer_held_key_no_rise_through_recovery() {
        let run = jb_rises(4, true, 0, |_| {});
        assert_eq!(run.rises, 0);
        assert_eq!(run.peak, LANDING_RECOVERY_SECS);
        assert_eq!(run.end, 0.0);
    }
    #[test]
    fn jump_buffer_grounded_press_unchanged() {
        let mut app = jb_app(false);
        assert_eq!(app.world().resource::<LandingRecovery>().remaining, 0.0);
        assert!(app.world().resource::<SoftPresence>().grounded);
        app.world_mut().resource_mut::<JumpLatch>().pending = true;
        assert!(jb_step(&mut app) && !app.world().resource::<SoftPresence>().grounded);
        assert!(!app.world().resource::<JumpLatch>().pending);
        assert_eq!(app.world().resource::<LandingRecovery>().remaining, 0.0);
    }
    #[test]
    fn jump_buffer_reseat_does_not_hop() {
        let wake = jb_rises(3, false, 0, |p| {
            let landed = p.position;
            wake_garden_bounce(p);
            assert_ne!(p.position, landed);
        });
        assert_eq!(wake.rises, 0);
        // The drop's seated clamp arms recovery before this post-tick wake.
        // The wake itself adds no hop, and the clock is not stuck afterwards.
        assert_eq!(wake.peak, LANDING_RECOVERY_SECS);
        assert_eq!(wake.end, 0.0);
        let reseat = jb_rises(4, false, 2, |p| {
            assert!(!p.grounded);
            p.grounded = true;
        });
        assert_eq!(reseat.rises, 0);
        assert_eq!(reseat.peak, 0.0);
        assert_eq!(reseat.end, 0.0);
    }

    fn jr_grounded_jump(app: &mut App) {
        assert_eq!(app.world().resource::<LandingRecovery>().remaining, 0.0);
        assert!(app.world().resource::<SoftPresence>().grounded);
        app.world_mut().resource_mut::<JumpLatch>().pending = true;
        assert!(jb_step(app), "grounded pending did not launch");
        assert!(!app.world().resource::<SoftPresence>().grounded);
        assert_eq!(app.world().resource::<LandingRecovery>().remaining, 0.0);
        assert!(!app.world().resource::<JumpLatch>().pending);
    }

    /// Real rise and fall until the STAND clamp. Recovery stays 0 until that tick.
    fn jr_fall_to_clamp(app: &mut App) {
        for tick in 1..120 {
            let before_ground = app.world().resource::<SoftPresence>().grounded;
            assert_eq!(
                app.world().resource::<LandingRecovery>().remaining,
                0.0,
                "armed on pre-clamp tick {tick}"
            );
            let rise = jb_step(app);
            let presence = app.world().resource::<SoftPresence>();
            let recovery = app.world().resource::<LandingRecovery>().remaining;
            if presence.grounded {
                assert!(!before_ground, "clamp tick began already grounded");
                assert!(!rise, "landing tick fired a jump");
                assert_eq!(presence.position.y, STAND);
                assert_eq!(presence.velocity.y, 0.0);
                assert_eq!(recovery, LANDING_RECOVERY_SECS);
                let latch = app.world().resource::<JumpLatch>();
                assert!(!latch.pending);
                assert_eq!(latch.buffer, 0.0);
                assert!(!latch.clamp_landed);
                return;
            }
            assert_eq!(recovery, 0.0);
        }
        panic!("jump did not reach the STAND clamp");
    }

    fn jr_reject_press(app: &mut App) {
        {
            let mut latch = app.world_mut().resource_mut::<JumpLatch>();
            latch.pending = true;
            latch.buffer = JUMP_BUFFER_SECS;
        }
        assert!(!jb_step(app), "recovery tick launched");
        let presence = app.world().resource::<SoftPresence>();
        assert!(presence.grounded);
        assert_ne!(presence.velocity.y, JUMP);
        let latch = app.world().resource::<JumpLatch>();
        // CARD JUMP-PRESS-1 — the press is held for the first allowed tick; the buffer is still dropped.
        assert!(latch.pending);
        assert_eq!(latch.buffer, 0.0);
    }

    #[test]
    fn landing_recovery_blocks_nine_fixed_ticks_then_one_fresh_jump() {
        let mut app = jb_app(false);
        assert_eq!(app.world().resource::<LandingRecovery>().remaining, 0.0);
        jr_grounded_jump(&mut app);
        jr_fall_to_clamp(&mut app);
        for tick in 1..=9 {
            let began = app.world().resource::<LandingRecovery>().remaining;
            assert!(began > 0.0, "tick {tick} began clear");
            if tick == 1 {
                assert_eq!(began, LANDING_RECOVERY_SECS);
            }
            jr_reject_press(&mut app);
            let now = app.world().resource::<LandingRecovery>().remaining;
            assert!(now < began, "tick {tick} did not count down");
            if tick < 9 {
                assert!(now > 0.0, "tick {tick} expired early");
            } else {
                assert_eq!(now, 0.0, "ninth following tick should end at 0");
            }
        }
        app.world_mut().resource_mut::<JumpLatch>().pending = true;
        assert!(
            jb_step(&mut app),
            "tenth following tick rejected a fresh pending"
        );
        assert!(!app.world().resource::<SoftPresence>().grounded);
        assert!(!app.world().resource::<JumpLatch>().pending);
        assert_eq!(app.world().resource::<LandingRecovery>().remaining, 0.0);
        assert!(!jb_step(&mut app), "fresh pending jumped more than once");
        assert_ne!(app.world().resource::<SoftPresence>().velocity.y, JUMP);
    }

    /// CARD JUMP-PRESS-1 (F1) — a fresh press first seen on lock tick L+k (k in 1..=9) is held, not fired,
    /// and fires once on the first allowed tick L+10. k = 10 is the control.
    #[test]
    fn jump_press_1_lock_press_fires_once_on_first_allowed_tick() {
        for k in 1..=10 {
            let mut app = jb_app(false);
            jr_grounded_jump(&mut app);
            jr_fall_to_clamp(&mut app);
            for tick in 1..=9 {
                assert!(app.world().resource::<LandingRecovery>().remaining > 0.0, "k={k}: tick {tick} began clear");
                app.world_mut().resource_mut::<JumpLatch>().pending |= tick == k;
                assert!(!jb_step(&mut app), "k={k}: lock tick {tick} rose");
                let latch = app.world().resource::<JumpLatch>();
                assert_eq!(latch.pending, tick >= k, "k={k}: tick {tick} pending");
                assert_eq!(latch.buffer, 0.0, "k={k}: tick {tick} buffer");
                assert!(app.world().resource::<SoftPresence>().grounded);
            }
            assert_eq!(app.world().resource::<LandingRecovery>().remaining, 0.0, "k={k}: lock outlived L+9");
            app.world_mut().resource_mut::<JumpLatch>().pending |= k == 10;
            assert!(jb_step(&mut app), "k={k}: first allowed tick L+10 did not fire");
            assert!(!app.world().resource::<JumpLatch>().pending);
            assert_eq!((0..60).filter(|_| jb_step(&mut app)).count(), 0, "k={k}: one press jumped twice");
        }
    }

    /// CARD JUMP-PRESS-1 (F2) — Space held through landing is one `just_pressed` edge: one rise, one landing, no re-jump.
    #[test]
    fn jump_press_1_held_space_through_landing_jumps_once() {
        let mut app = jb_app(false);
        app.add_systems(Update, arm_jump_latch);
        let (mut rises, mut landings) = (0, 0);
        for frame in 0..150 {
            app.world_mut().resource_mut::<PlayerInput>().jump = frame == 0;
            let before = app.world().resource::<SoftPresence>().grounded;
            rises += usize::from(jb_step(&mut app));
            landings += usize::from(!before && app.world().resource::<SoftPresence>().grounded);
        }
        assert_eq!((rises, landings), (1, 1));
        assert!(app.world().resource::<SoftPresence>().grounded);
        assert!(!app.world().resource::<JumpLatch>().pending);
        assert_eq!(app.world().resource::<LandingRecovery>().remaining, 0.0);
    }

    #[test]
    fn landing_recovery_initial_ground_floor_is_immediate() {
        let mut app = jb_app(false);
        assert!(app.world().resource::<SoftPresence>().grounded);
        assert_eq!(app.world().resource::<LandingRecovery>().remaining, 0.0);
        let z0 = app.world().resource::<SoftPresence>().position.z;
        assert!(!jb_step(&mut app));
        let presence = app.world().resource::<SoftPresence>();
        assert!(presence.grounded);
        assert!(
            presence.position.z < z0,
            "ground W did not step, z={}",
            presence.position.z
        );
        assert!(presence.velocity.z < 0.0);
        assert_eq!(app.world().resource::<LandingRecovery>().remaining, 0.0);
        app.world_mut().resource_mut::<JumpLatch>().pending = true;
        assert!(jb_step(&mut app));
        assert!(!app.world().resource::<SoftPresence>().grounded);
        assert_eq!(app.world().resource::<LandingRecovery>().remaining, 0.0);
    }

    #[test]
    fn landing_recovery_air_approach_decels_then_resumes() {
        let mut app = jb_app(false);
        let wish = Vec2::new(0.0, -WALK);
        let dt = 1.0 / 60.0;
        jr_grounded_jump(&mut app);
        let mut saw_air_speed = false;
        let mut landing_speed = 0.0;
        for _ in 0..120 {
            let before_ground = app.world().resource::<SoftPresence>().grounded;
            let before_vel = app.world().resource::<SoftPresence>().velocity;
            let before_h = Vec2::new(before_vel.x, before_vel.z);
            if !before_ground && before_h.length() > 0.0 {
                saw_air_speed = true;
            }
            jb_step(&mut app);
            let after = app.world().resource::<SoftPresence>();
            let after_h = Vec2::new(after.velocity.x, after.velocity.z);
            if after.grounded {
                assert!(!before_ground, "clamp tick began grounded");
                assert_eq!(
                    app.world().resource::<LandingRecovery>().remaining,
                    LANDING_RECOVERY_SECS
                );
                let expected = approach_horizontal(before_h, wish, MOVE_ACCEL, MOVE_DECEL, dt);
                assert!(
                    (after_h - expected).length() < 1.0e-4,
                    "landing tick left approach, got {after_h:?} want {expected:?}"
                );
                assert!(
                    after_h.length() > 1.0,
                    "landing horizontal snapped, speed {}",
                    after_h.length()
                );
                landing_speed = after_h.length();
                break;
            }
            let expected = approach_horizontal(before_h, wish, MOVE_ACCEL, MOVE_DECEL, dt);
            assert!(
                (after_h - expected).length() < 1.0e-4,
                "air tick left approach, got {after_h:?} want {expected:?}"
            );
            assert!(
                after_h.length() > 0.0,
                "air approach produced no horizontal speed"
            );
        }
        assert!(saw_air_speed, "no pre-clamp tick had horizontal speed");
        assert!(landing_speed > 1.0, "did not clamp with air speed");
        let mut prev_h = {
            let presence = app.world().resource::<SoftPresence>();
            Vec2::new(presence.velocity.x, presence.velocity.z)
        };
        let mut held_still: Option<Vec2> = None;
        for tick in 1..=9 {
            assert!(
                app.world().resource::<LandingRecovery>().remaining > 0.0,
                "recovery tick {tick} began clear"
            );
            jb_step(&mut app);
            let presence = app.world().resource::<SoftPresence>();
            assert!(presence.grounded);
            let now_h = Vec2::new(presence.velocity.x, presence.velocity.z);
            let expected = approach_horizontal(prev_h, wish, MOVE_ACCEL, MOVE_DECEL, dt);
            assert!(
                (now_h - expected).length() < 1.0e-4,
                "tick {tick} left the held walk, got {now_h:?} want {expected:?}"
            );
            assert!(now_h.length() > WALK - 0.2, "tick {tick} lost walk {}", now_h.length());
            if expected == Vec2::ZERO {
                let xz = Vec2::new(presence.position.x, presence.position.z);
                if let Some(locked) = held_still {
                    assert_eq!(xz, locked, "held W crept during zero-residual recovery");
                } else {
                    held_still = Some(xz);
                }
            }
            prev_h = now_h;
        }
        assert!(held_still.is_none(), "recovery zeroed a held walk");
        assert_eq!(app.world().resource::<LandingRecovery>().remaining, 0.0);
        let before_z = app.world().resource::<SoftPresence>().position.z;
        jb_step(&mut app);
        let presence = app.world().resource::<SoftPresence>();
        let now_h = Vec2::new(presence.velocity.x, presence.velocity.z);
        let expected = approach_horizontal(prev_h, wish, MOVE_ACCEL, MOVE_DECEL, dt);
        assert!(
            (now_h - expected).length() < 1.0e-4,
            "expiry tick left approach, got {now_h:?} want {expected:?}"
        );
        assert!(now_h.length() > 0.0, "expiry tick did not resume approach");
        assert!(presence.position.z < before_z, "expiry tick did not move");
        assert_eq!(app.world().resource::<LandingRecovery>().remaining, 0.0);
    }

    #[test]
    fn landing_recovery_paused_airborne_seated_consumes_without_rearm() {
        let mut app = yard_w_app(Some(LaunchDoor::InYard), Some(false));
        app.insert_resource(bevy::time::TimeUpdateStrategy::FixedTimesteps(1));
        jr_grounded_jump(&mut app);
        app.world_mut().resource_mut::<HouseLabel>().settings_open = true;
        let mut armed = false;
        for _ in 0..120 {
            let before_ground = app.world().resource::<SoftPresence>().grounded;
            if !before_ground {
                assert_eq!(
                    app.world().resource::<LandingRecovery>().remaining,
                    0.0,
                    "paused air armed before the clamp"
                );
            }
            jb_step(&mut app);
            let presence = app.world().resource::<SoftPresence>();
            assert_eq!(presence.velocity.x, 0.0);
            assert_eq!(presence.velocity.z, 0.0);
            if presence.grounded && !before_ground {
                assert_eq!(presence.position.y, STAND);
                assert_eq!(presence.velocity.y, 0.0);
                assert_eq!(
                    app.world().resource::<LandingRecovery>().remaining,
                    LANDING_RECOVERY_SECS
                );
                let latch = app.world().resource::<JumpLatch>();
                assert!(!latch.pending && latch.buffer == 0.0 && !latch.clamp_landed);
                armed = true;
                break;
            }
        }
        assert!(armed, "paused airborne body did not clamp");
        let mut prev = LANDING_RECOVERY_SECS;
        for tick in 1..=9 {
            assert_eq!(app.world().resource::<LandingRecovery>().remaining, prev);
            {
                let mut latch = app.world_mut().resource_mut::<JumpLatch>();
                latch.pending = true;
                latch.buffer = JUMP_BUFFER_SECS;
            }
            assert!(!jb_step(&mut app), "paused recovery tick {tick} jumped");
            let presence = app.world().resource::<SoftPresence>();
            assert!(presence.grounded);
            assert_eq!(presence.position.y, STAND);
            assert_eq!(presence.velocity, Vec3::ZERO);
            let latch = app.world().resource::<JumpLatch>();
            assert!(!latch.pending);
            assert_eq!(latch.buffer, 0.0);
            let now = app.world().resource::<LandingRecovery>().remaining;
            assert!(now < prev, "paused floor rearmed recovery");
            prev = now;
        }
        assert_eq!(prev, 0.0);
        app.world_mut().resource_mut::<JumpLatch>().pending = true;
        assert!(!jb_step(&mut app), "paused ground jumped after recovery");
        assert!(
            app.world().resource::<JumpLatch>().pending,
            "paused ground cleared pending"
        );
        assert_eq!(app.world().resource::<LandingRecovery>().remaining, 0.0);
        assert_eq!(app.world().resource::<SoftPresence>().velocity, Vec3::ZERO);
        assert!(app.world().resource::<SoftPresence>().grounded);
    }

    #[test]
    fn landing_recovery_paused_ground_does_not_arm() {
        let mut app = yard_w_app(Some(LaunchDoor::InYard), Some(true));
        app.insert_resource(bevy::time::TimeUpdateStrategy::FixedTimesteps(1));
        app.world_mut().resource_mut::<JumpLatch>().pending = true;
        let origin = app.world().resource::<SoftPresence>().position;
        for _ in 0..5 {
            assert!(!jb_step(&mut app));
            let presence = app.world().resource::<SoftPresence>();
            assert!(presence.grounded);
            assert_eq!(presence.velocity, Vec3::ZERO);
            assert_eq!(presence.position.x, origin.x);
            assert_eq!(presence.position.z, origin.z);
            assert_eq!(presence.position.y, STAND);
            assert!(app.world().resource::<JumpLatch>().pending);
            assert_eq!(app.world().resource::<LandingRecovery>().remaining, 0.0);
        }
    }

    #[test]
    fn landing_recovery_wake_does_not_arm_or_restart() {
        let mut app = jb_app(false);
        {
            let mut presence = app.world_mut().resource_mut::<SoftPresence>();
            let before = presence.position;
            wake_garden_bounce(&mut presence);
            assert_ne!(presence.position, before);
            assert!(presence.grounded);
        }
        {
            let mut latch = app.world_mut().resource_mut::<JumpLatch>();
            latch.pending = false;
            latch.buffer = JUMP_BUFFER_SECS;
            latch.clamp_landed = true;
        }
        assert!(!jb_step(&mut app), "external wake spent a stale buffer");
        assert_eq!(app.world().resource::<LandingRecovery>().remaining, 0.0);
        assert!(app.world().resource::<SoftPresence>().grounded);
        assert_ne!(app.world().resource::<SoftPresence>().velocity.y, JUMP);

        let mut app = jb_app(false);
        jr_grounded_jump(&mut app);
        jr_fall_to_clamp(&mut app);
        assert!(!jb_step(&mut app));
        let mid = app.world().resource::<LandingRecovery>().remaining;
        assert!(mid > 0.0 && mid < LANDING_RECOVERY_SECS);
        {
            let mut presence = app.world_mut().resource_mut::<SoftPresence>();
            wake_garden_bounce(&mut presence);
            assert!(presence.grounded);
        }
        {
            let mut latch = app.world_mut().resource_mut::<JumpLatch>();
            latch.pending = true;
            latch.buffer = JUMP_BUFFER_SECS;
        }
        assert!(!jb_step(&mut app), "wake during recovery hopped");
        let now = app.world().resource::<LandingRecovery>().remaining;
        assert!(now < mid, "wake restarted recovery");
        assert!(now > 0.0);
        assert_ne!(now, LANDING_RECOVERY_SECS);
        assert!(app.world().resource::<SoftPresence>().grounded);
        assert!(!app.world().resource::<JumpLatch>().pending);
        assert_eq!(app.world().resource::<JumpLatch>().buffer, 0.0);
    }

    fn mf_fresh() -> App {
        let mut app = jb_app(false);
        mf_stick(&mut app, 0.0, 0.0, false);
        let mut p = app.world_mut().resource_mut::<SoftPresence>();
        (p.position, p.velocity, p.grounded) = (Vec3::new(0.0, STAND, 0.0), Vec3::ZERO, true);
        (p.prev_tick, p.curr_tick) = (Some(p.position), Some(p.position));
        drop(p);
        *app.world_mut().resource_mut::<JumpLatch>() = JumpLatch::default();
        app.world_mut().resource_mut::<LandingRecovery>().remaining = 0.0;
        app
    }
    fn mf_stick(app: &mut App, x: f32, y: f32, sprint: bool) {
        let mut input = app.world_mut().resource_mut::<PlayerInput>();
        (input.movement, input.sprint) = (Vec2::new(x, y), sprint);
    }
    fn mf_horiz(app: &App) -> Vec2 { let v = app.world().resource::<SoftPresence>().velocity; Vec2::new(v.x, v.z) }
    fn mf_fly_until_land(app: &mut App) -> bool {
        (0..90).any(|_| { let before = app.world().resource::<SoftPresence>().grounded; jb_step(app); !before && app.world().resource::<SoftPresence>().grounded })
    }
    fn mf_sprint_east(app: &mut App) {
        mf_stick(app, 1.0, 0.0, true);
        for _ in 0..16 { jb_step(app); }
    }
    fn mf_land_from_east_holding(x: f32, y: f32, sprint: bool) -> App {
        let mut app = mf_fresh();
        mf_sprint_east(&mut app);
        app.world_mut().resource_mut::<JumpLatch>().pending = true;
        jb_step(&mut app);
        mf_stick(&mut app, x, y, sprint);
        assert!(mf_fly_until_land(&mut app), "no landing");
        app
    }

    #[test]
    fn move_feel_m1_wasd_during_jump_leaves_horizontal_unchanged() {
        for (name, x, y, sprint) in [("opposite", -1.0, 0.0, true), ("perpendicular", 0.0, 1.0, true), ("same", 1.0, 0.0, true), ("none", 0.0, 0.0, false)] {
            let mut app = mf_fresh();
            mf_sprint_east(&mut app);
            app.world_mut().resource_mut::<JumpLatch>().pending = true;
            jb_step(&mut app);
            let takeoff = mf_horiz(&app);
            assert!((takeoff - Vec2::new(SPRINT, 0.0)).length() < 1e-3, "{name} takeoff {takeoff:?}");
            mf_stick(&mut app, x, y, sprint);
            let mut saw_air = false;
            for _ in 0..80 {
                let before = app.world().resource::<SoftPresence>().grounded;
                jb_step(&mut app);
                let presence = app.world().resource::<SoftPresence>();
                if !presence.grounded {
                    saw_air = true;
                    let now = Vec2::new(presence.velocity.x, presence.velocity.z);
                    assert!((now - takeoff).length() < 1e-4, "{name} air {now:?} takeoff {takeoff:?}");
                }
                if !before && presence.grounded { break; }
            }
            assert!(saw_air, "{name}");
        }
    }
    fn mf_replay_land_xz(v: Vec2) -> (Vec2, u32) {
        let dt = 1.0 / 60.0;
        let (mut y, mut vy, mut xz, mut ticks) = (STAND, 0.0, Vec2::ZERO, 0u32);
        loop {
            vy -= GRAVITY * dt; if ticks == 0 { vy = JUMP; }
            y += vy * dt; xz += v * dt; ticks += 1;
            if ticks > 1 && y <= STAND { return (xz, ticks); }
            assert!(ticks < 80, "replay did not clamp");
        }
    }
    #[test]
    fn move_feel_m2_landing_matches_discrete_projection_and_repeats() {
        let land = || {
            let mut app = mf_fresh();
            mf_stick(&mut app, 1.0, 0.0, true);
            let origin = app.world().resource::<SoftPresence>().position.xz();
            app.world_mut().resource_mut::<JumpLatch>().pending = true;
            jb_step(&mut app);
            let takeoff = mf_horiz(&app);
            assert!(mf_fly_until_land(&mut app), "no landing");
            (app.world().resource::<SoftPresence>().position.xz() - origin, takeoff)
        };
        let (once, takeoff) = land();
        let (twice, _) = land();
        assert_eq!(once, twice, "repeated landing xz diverged");
        let (replay, ticks) = mf_replay_land_xz(takeoff);
        assert_eq!(ticks, 46, "lived jump is 46 integrations");
        assert!((once - replay).length() < 0.01, "landing {once:?} replay {replay:?}");
    }
    #[test]
    fn move_feel_m3_landing_tick_applies_held_input() {
        let mut app = mf_land_from_east_holding(-1.0, 0.0, true);
        let landed = mf_horiz(&app);
        assert!((landed - Vec2::new(-SPRINT, 0.0)).length() < 1e-4, "clamp {landed:?}");
        jb_step(&mut app);
        let next = mf_horiz(&app);
        let brake = approach_horizontal(landed, Vec2::ZERO, MOVE_ACCEL, MOVE_DECEL, 1.0 / 60.0);
        assert!((next - brake).length() > 1e-3 && next.x < 0.0, "brake {next:?}");
    }
    #[test]
    fn move_feel_m4_takeoff_snaps_to_held_direction() {
        for (sprint, speed) in [(true, SPRINT), (false, WALK)] {
            let mut app = mf_fresh();
            mf_sprint_east(&mut app);
            mf_stick(&mut app, 0.0, 1.0, sprint);
            app.world_mut().resource_mut::<JumpLatch>().pending = true;
            jb_step(&mut app);
            let v = mf_horiz(&app);
            assert!(v.x.abs() < 1e-4 && (v.length() - speed).abs() < 1e-4 && v.y < 0.0, "{v:?} want {speed}");
        }
    }
    #[test]
    fn move_feel_m4_takeoff_without_input_carries_horizontal() {
        let mut app = mf_fresh();
        mf_sprint_east(&mut app);
        let before = mf_horiz(&app);
        assert!((before - Vec2::new(SPRINT, 0.0)).length() < 1e-4, "{before:?}");
        mf_stick(&mut app, 0.0, 0.0, false);
        app.world_mut().resource_mut::<JumpLatch>().pending = true;
        jb_step(&mut app);
        assert!((mf_horiz(&app) - before).length() < 1e-4, "carry {:?} left {before:?}", mf_horiz(&app));
    }
    #[test]
    fn move_feel_m5_landing_180_snaps_west() {
        let mut app = mf_fresh();
        mf_sprint_east(&mut app);
        app.world_mut().resource_mut::<JumpLatch>().pending = true;
        jb_step(&mut app);
        for _ in 0..44 { jb_step(&mut app); }
        assert!(!app.world().resource::<SoftPresence>().grounded, "coast landed early");
        mf_stick(&mut app, -1.0, 0.0, true);
        jb_step(&mut app);
        assert!(app.world().resource::<SoftPresence>().grounded, "west press was not the clamp tick");
        let v = mf_horiz(&app);
        assert!((v - Vec2::new(-SPRINT, 0.0)).length() < 1e-4, "{v:?}");
    }
    #[test]
    fn move_feel_m6_no_wasd_lockout_after_landing() {
        let dt = 1.0 / 60.0;
        let mut held = mf_land_from_east_holding(0.0, 1.0, false);
        for tick in 1..=10 {
            let prev = mf_horiz(&held);
            jb_step(&mut held);
            let now = mf_horiz(&held);
            let honored = approach_horizontal(prev, Vec2::new(0.0, -WALK), MOVE_ACCEL, MOVE_DECEL, dt);
            assert!((now - honored).length() < 1e-4, "tick {tick} {now:?} want {honored:?}");
        }
        let mut app = mf_fresh();
        mf_sprint_east(&mut app);
        mf_stick(&mut app, 0.0, 0.0, false);
        app.world_mut().resource_mut::<JumpLatch>().pending = true;
        assert!(mf_fly_until_land(&mut app), "no land");
        for tick in 1..=10 {
            let prev = mf_horiz(&app);
            jb_step(&mut app);
            let now = mf_horiz(&app);
            let expected = approach_horizontal(prev, Vec2::ZERO, MOVE_ACCEL, MOVE_DECEL, dt);
            assert!((now - expected).length() < 1e-4, "tick {tick} {now:?} want {expected:?}");
        }
    }
    #[test]
    fn move_feel_m7_sprint_release_stops_within_7_ticks() {
        let mut app = mf_fresh();
        mf_sprint_east(&mut app);
        assert!((mf_horiz(&app).length() - SPRINT).abs() < 1e-3);
        mf_stick(&mut app, 0.0, 0.0, false);
        for _ in 0..7 { jb_step(&mut app); }
        assert!(mf_horiz(&app).length() <= 0.05, "{}", mf_horiz(&app).length());
    }
    #[test]
    fn move_feel_m7_landing_with_no_input_stops_within_7_ticks() {
        let mut app = mf_fresh();
        mf_sprint_east(&mut app);
        mf_stick(&mut app, 0.0, 0.0, false);
        app.world_mut().resource_mut::<JumpLatch>().pending = true;
        assert!(mf_fly_until_land(&mut app), "no land");
        for _ in 0..7 { jb_step(&mut app); }
        assert!(mf_horiz(&app).length() <= 0.05, "{}", mf_horiz(&app).length());
    }
    /// CARD GROUND-TURN-1 — run east from rest for 16 grounded ticks (walk or sprint speed).
    fn gt_run_east(sprint: bool) -> App {
        let mut app = mf_fresh();
        mf_stick(&mut app, 1.0, 0.0, sprint);
        for _ in 0..16 { jb_step(&mut app); }
        app
    }
    #[test]
    fn ground_turn_f1_reverse_drops_opposing_and_reaches_95_by_7_and_11() {
        for (sprint, s, n, pin) in [(false, 3.4f32, 7, 3.26667f32), (true, 5.4, 11, 5.13333)] {
            let mut app = gt_run_east(sprint);
            assert!((mf_horiz(&app) - Vec2::new(s, 0.0)).length() < 1e-4, "sprint={sprint} run {:?}", mf_horiz(&app));
            mf_stick(&mut app, -1.0, 0.0, sprint);
            jb_step(&mut app);
            let v1 = mf_horiz(&app);
            assert!(v1.x <= 0.05, "sprint={sprint} tick-1 x {}", v1.x);
            assert!((v1 - Vec2::new(-0.46667, 0.0)).length() < 1e-4, "sprint={sprint} tick-1 {v1:?}");
            for tick in 2..=n {
                jb_step(&mut app);
                let v = mf_horiz(&app);
                assert!(v.y.abs() < 1e-4, "sprint={sprint} tick {tick} {v:?}");
                assert_eq!(-v.x >= 0.95 * s, tick == n, "sprint={sprint} tick {tick} {v:?}");
            }
            assert!((mf_horiz(&app).x + pin).abs() < 1e-4, "sprint={sprint} tick {n} {:?}", mf_horiz(&app));
        }
    }
    #[test]
    fn ground_turn_f2_right_angle_drift_and_reach() {
        for (sprint, s, n, cap, drift_pin, dip_pin) in [(false, 3.4f32, 7, 0.10f32, 0.09333f32, 1.72047f32), (true, 5.4, 11, 0.27, 0.26, 2.72110)] {
            let mut app = gt_run_east(sprint);
            let x0 = app.world().resource::<SoftPresence>().position.x;
            mf_stick(&mut app, 0.0, 1.0, sprint);
            let mut dip = f32::MAX;
            for tick in 1..=n {
                jb_step(&mut app);
                let v = mf_horiz(&app);
                dip = dip.min(v.length());
                assert_eq!(-v.y >= 0.95 * s, tick == n, "sprint={sprint} tick {tick} {v:?}");
            }
            let drift = app.world().resource::<SoftPresence>().position.x - x0;
            assert!(drift <= cap, "sprint={sprint} drift {drift}");
            assert!((drift - drift_pin).abs() < 1e-3, "sprint={sprint} drift {drift}");
            assert!(mf_horiz(&app).x.abs() < 1e-4, "sprint={sprint} side {:?}", mf_horiz(&app));
            assert!((dip - dip_pin).abs() < 1e-3, "sprint={sprint} dip {dip}");
        }
    }
    #[test]
    fn ground_turn_f3_release_is_closed_form_per_tick() {
        for (sprint, s) in [(false, 3.4f32), (true, 5.4)] {
            let mut app = gt_run_east(sprint);
            mf_stick(&mut app, 0.0, 0.0, false);
            for k in 1..=8 {
                jb_step(&mut app);
                let want = Vec2::new((s - 0.8 * k as f32).max(0.0), 0.0);
                assert!((mf_horiz(&app) - want).length() < 1e-4, "sprint={sprint} tick {k} {:?} want {want:?}", mf_horiz(&app));
            }
        }
    }
    #[test]
    fn ground_turn_f4_air_rows_unchanged() {
        for (x, y) in [(-1.0, 0.0), (0.0, 1.0), (1.0, 0.0), (0.0, 0.0)] {
            let mut app = mf_fresh();
            mf_sprint_east(&mut app);
            app.world_mut().resource_mut::<JumpLatch>().pending = true;
            jb_step(&mut app);
            mf_stick(&mut app, x, y, x != 0.0 || y != 0.0);
            let mut air = 0;
            while !app.world().resource::<SoftPresence>().grounded {
                assert!((mf_horiz(&app) - Vec2::new(5.4, 0.0)).length() < 1e-4, "({x},{y}) air {:?}", mf_horiz(&app));
                jb_step(&mut app);
                air += 1;
            }
            assert_eq!(air, 45, "({x},{y}) air ticks");
        }
        let mut app = mf_fresh();
        mf_stick(&mut app, 1.0, 0.0, true);
        app.world_mut().resource_mut::<JumpLatch>().pending = true;
        jb_step(&mut app);
        assert!(mf_fly_until_land(&mut app), "no landing");
        let land = app.world().resource::<SoftPresence>().position.xz();
        assert!((land - Vec2::new(4.14, 0.0)).length() < 1e-3, "M2 land {land:?}");
        for (sprint, s) in [(true, 5.4f32), (false, 3.4)] {
            let mut app = mf_fresh();
            mf_sprint_east(&mut app);
            mf_stick(&mut app, 0.0, 1.0, sprint);
            app.world_mut().resource_mut::<JumpLatch>().pending = true;
            jb_step(&mut app);
            assert!((mf_horiz(&app) - Vec2::new(0.0, -s)).length() < 1e-4, "M4 sprint={sprint} {:?}", mf_horiz(&app));
        }
        let landed = mf_horiz(&mf_land_from_east_holding(-1.0, 0.0, true));
        assert!((landed - Vec2::new(-5.4, 0.0)).length() < 1e-4, "M5 {landed:?}");
    }
    /// CARD MOVE-TUNE-1 — 60 Hz jump from rest through the lived tick, takeoff and landing ticks both counted.
    #[test]
    fn move_tune_1_discrete_jump_pins() {
        for (sprint, land_x) in [(true, 4.1400f32), (false, 2.6067)] {
            let mut app = mf_fresh();
            mf_stick(&mut app, 1.0, 0.0, sprint);
            let x0 = app.world().resource::<SoftPresence>().position.x;
            app.world_mut().resource_mut::<JumpLatch>().pending = true;
            let (mut max_y, mut ticks) = (STAND, 0u32);
            loop {
                jb_step(&mut app);
                ticks += 1;
                let p = app.world().resource::<SoftPresence>();
                max_y = max_y.max(p.position.y);
                if p.grounded { break; }
                assert!(ticks < 90, "sprint={sprint} no landing");
            }
            let land = app.world().resource::<SoftPresence>().position.x - x0;
            assert_eq!(ticks, 46, "sprint={sprint} takeoff-to-landing ticks");
            assert!((max_y - STAND - 1.27267).abs() < 1e-3, "sprint={sprint} apex {}", max_y - STAND);
            assert!((land - land_x).abs() < 1e-3, "sprint={sprint} land x {land}");
        }
    }
    #[test]
    fn ground_turn_f5_shallow_turns_hold_speed_band() {
        let mut lows = Vec::new();
        for (sprint, s) in [(false, 3.4f32), (true, 5.4)] {
            for deg in [15.0f32, 30.0, 45.0] {
                let mut app = gt_run_east(sprint);
                let a = deg.to_radians();
                mf_stick(&mut app, a.cos(), a.sin(), sprint);
                let mut lo = f32::MAX;
                for tick in 1..=20 {
                    jb_step(&mut app);
                    let v = mf_horiz(&app).length();
                    assert!(0.95 * s <= v && v <= s + 1e-4, "sprint={sprint} {deg}deg tick {tick} |v| {v}");
                    lo = lo.min(v);
                }
                let end = mf_horiz(&app);
                assert!((end - Vec2::new(a.cos(), -a.sin()) * s).length() < 1e-3, "sprint={sprint} {deg}deg end {end:?}");
                lows.push(lo);
            }
        }
        for (lo, pin) in lows.into_iter().zip([3.4f32, 3.4, 3.28862, 5.4, 5.4, 5.24139]) {
            assert!((lo - pin).abs() < 1e-3, "low {lo} pin {pin}");
        }
    }
    #[test]
    fn move_feel_m9_held_space_does_not_auto_hop() {
        let mut app = mf_fresh();
        app.add_systems(Update, arm_jump_latch);
        mf_stick(&mut app, 0.0, 0.0, false);
        app.world_mut().resource_mut::<PlayerInput>().jump = true;
        app.world_mut().resource_mut::<JumpLatch>().pending = true;
        assert!(jb_step(&mut app), "no takeoff");
        let mut saw_land = false;
        for _ in 0..90 {
            app.world_mut().resource_mut::<PlayerInput>().jump = true;
            let before = app.world().resource::<SoftPresence>().grounded;
            assert!(!jb_step(&mut app), "hop before lock");
            if !before && app.world().resource::<SoftPresence>().grounded { saw_land = true; break; }
        }
        assert!(saw_land, "no clamp");
        for tick in 1..=9 {
            app.world_mut().resource_mut::<PlayerInput>().jump = true;
            assert!(!jb_step(&mut app), "hop on lock tick {tick}");
        }
        assert_eq!(app.world().resource::<LandingRecovery>().remaining, 0.0);
        assert!(jb_step(&mut app), "no hop after lock");
        assert!(!jb_step(&mut app), "second hop");
    }

    /// (d) NameHouse + W does not move.
    #[test]
    fn still_before_yard_name_house_w_does_not_move() {
        let app = yard_w_app(Some(LaunchDoor::NameHouse), Some(false));
        let spawn = Vec3::new(0.0, STAND, 0.0);
        let presence = app.world().resource::<SoftPresence>();
        assert_eq!(presence.position, spawn);
        assert_eq!(presence.velocity, Vec3::ZERO);
    }

    /// (e) InYard, pause closed, W moves.
    #[test]
    fn still_before_yard_inyard_w_moves() {
        let app = yard_w_app(Some(LaunchDoor::InYard), Some(false));
        let presence = app.world().resource::<SoftPresence>();
        assert!(
            presence.position.z < 0.0,
            "W should step -Z, z={}",
            presence.position.z
        );
        assert!(presence.velocity.z < 0.0);
    }

    /// Walk W in the yard, then Esc. Horizontal position holds on the paused frames.
    #[test]
    fn still_before_yard_esc_holds_walk_xz() {
        let mut app = yard_w_world(Some(LaunchDoor::InYard), Some(false));
        app.update();
        app.update();
        app.update();
        let walked = app.world().resource::<SoftPresence>();
        let (x, z) = (walked.position.x, walked.position.z);
        assert!(z < 0.0, "W should have left spawn, z={z}");
        app.world_mut().resource_mut::<HouseLabel>().settings_open = true;
        for _ in 0..3 {
            app.update();
            let presence = app.world().resource::<SoftPresence>();
            assert_eq!(presence.position.x, x);
            assert_eq!(presence.position.z, z);
        }
    }

    fn yaw_near(a: f32, b: f32) -> bool {
        wrap_pi(a - b).abs() < 1e-3
    }

    fn body_front(app: &mut App) -> Vec3 {
        let world = app.world_mut();
        let mut bodies = world.query::<&Transform>();
        let tf = bodies.iter(world).next().expect("body");
        tf.rotation * Vec3::Z
    }

    /// CARD MOVE-STRAFE-DEFAULT-1 — same clock as the yard gate, plus orbit and preset.
    fn strafe_world(
        preset: ControlPreset,
        yaw: f32,
        movement: Vec2,
        door: Option<LaunchDoor>,
        settings_open: Option<bool>,
        keys: &[KeyCode],
    ) -> App {
        use bevy::time::TimeUpdateStrategy;

        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(Time::<Fixed>::from_hz(60.0))
            .insert_resource(TimeUpdateStrategy::FixedTimesteps(12))
            .init_resource::<SoftPresence>()
            .init_resource::<JumpLatch>()
            .init_resource::<LandingRecovery>()
            .init_resource::<PersonAttend>()
            .insert_resource(preset)
            .init_resource::<BodyFacing>()
            .init_resource::<FollowOrbit>()
            .insert_resource(PlayerInput {
                movement,
                ..Default::default()
            })
            .add_systems(FixedUpdate, apply_locomotion)
            .add_systems(Update, sync_body);
        app.world_mut().resource_mut::<FollowOrbit>().yaw = yaw;
        if let Some(door) = door {
            app.insert_resource(door);
        }
        if let Some(open) = settings_open {
            app.insert_resource(quiet_house(open));
        }
        if !keys.is_empty() {
            app.init_resource::<ButtonInput<KeyCode>>();
            let mut keyboard = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            for key in keys {
                keyboard.press(*key);
            }
        }
        app.world_mut()
            .spawn((HumanPresence, Transform::default()));
        app
    }

    fn strafe_app(
        preset: ControlPreset,
        yaw: f32,
        movement: Vec2,
        door: Option<LaunchDoor>,
        settings_open: Option<bool>,
        keys: &[KeyCode],
    ) -> App {
        let mut app = strafe_world(preset, yaw, movement, door, settings_open, keys);
        app.update();
        app.update();
        app
    }

    /// Default yaw 0: Modern W matches the pre-strafe yard step (-Z, no X).
    #[test]
    fn move_strafe_modern_default_yaw_moves_as_today() {
        assert_eq!(ControlPreset::default(), ControlPreset::Modern);
        let wish = camera_relative_wish(Vec2::new(0.0, 1.0), 0.0);
        assert!(wish.x.abs() < 1e-5 && (wish.z + 1.0).abs() < 1e-5);
        let mut app = strafe_app(
            ControlPreset::Modern,
            0.0,
            Vec2::new(0.0, 1.0),
            Some(LaunchDoor::InYard),
            Some(false),
            &[],
        );
        let (px, pz, vz) = {
            let presence = app.world().resource::<SoftPresence>();
            (presence.position.x, presence.position.z, presence.velocity.z)
        };
        let today = yard_w_app(Some(LaunchDoor::InYard), Some(false));
        let today_p = today.world().resource::<SoftPresence>();
        assert!(pz < 0.0);
        assert!(px.abs() < 1e-4);
        assert!((px - today_p.position.x).abs() < 1e-4);
        assert!((pz - today_p.position.z).abs() < 1e-4);
        assert!((vz - today_p.velocity.z).abs() < 1e-4);
        let front = body_front(&mut app);
        assert!(
            front.z < -0.9 && front.x.abs() < 1e-3,
            "Modern W faces camera forward, front={front:?}"
        );
    }

    /// Yaw 90°: W goes along the camera's forward (-X), same distance as yaw-0 -Z.
    #[test]
    fn move_strafe_modern_yaw_90_w_follows_camera_forward() {
        let yaw0 = strafe_app(
            ControlPreset::Modern,
            0.0,
            Vec2::new(0.0, 1.0),
            Some(LaunchDoor::InYard),
            Some(false),
            &[],
        );
        let mut yaw90 = strafe_app(
            ControlPreset::Modern,
            FRAC_PI_2,
            Vec2::new(0.0, 1.0),
            Some(LaunchDoor::InYard),
            Some(false),
            &[],
        );
        let p0z = yaw0.world().resource::<SoftPresence>().position.z;
        let (p90x, p90z, v90x, v90z) = {
            let p90 = yaw90.world().resource::<SoftPresence>();
            (p90.position.x, p90.position.z, p90.velocity.x, p90.velocity.z)
        };
        assert!(
            (p90x - p0z).abs() < 1e-3,
            "yaw 90 W x {p90x} should match yaw 0 z {p0z}"
        );
        assert!(p90z.abs() < 1e-3, "z={p90z}");
        assert!(v90x < 0.0);
        assert!(v90z.abs() < 1e-3);
        assert!(yaw_near(
            yaw90.world().resource::<BodyFacing>().yaw,
            camera_forward_yaw(FRAC_PI_2)
        ));
        let front = body_front(&mut yaw90);
        assert!(
            front.x < -0.9 && front.z.abs() < 1e-3,
            "body faces camera forward, front={front:?}"
        );
    }

    /// Classic keyboard A turns in place. It does not strafe.
    #[test]
    fn move_strafe_classic_a_turns_without_translating() {
        let mut app = strafe_app(
            ControlPreset::Classic,
            0.0,
            Vec2::new(-1.0, 0.0),
            Some(LaunchDoor::InYard),
            Some(false),
            &[KeyCode::KeyA],
        );
        let presence = app.world().resource::<SoftPresence>();
        assert!(presence.position.x.abs() < 1e-4, "x={}", presence.position.x);
        assert!(presence.position.z.abs() < 1e-4, "z={}", presence.position.z);
        assert!(presence.velocity.x.abs() < 1e-4);
        assert!(presence.velocity.z.abs() < 1e-4);
        let facing = app.world().resource::<BodyFacing>().yaw;
        let turned = wrap_pi(facing - PI);
        assert!(turned > 0.2, "A should turn left, delta={turned}");
        let orbit = app.world().resource::<FollowOrbit>().yaw;
        assert!(
            yaw_near(orbit, wrap_pi(facing + PI)),
            "orbit {orbit} should follow body {facing}"
        );
        let front = body_front(&mut app);
        let want = body_forward(facing);
        assert!(
            front.distance(want) < 1e-3,
            "front={front:?} want={want:?}"
        );
    }

    /// Classic W follows the body, even when that is not the camera forward.
    #[test]
    fn move_strafe_classic_w_follows_body_facing() {
        let mut app = strafe_world(
            ControlPreset::Classic,
            0.0,
            Vec2::new(0.0, 1.0),
            Some(LaunchDoor::InYard),
            Some(false),
            &[KeyCode::KeyW],
        );
        app.world_mut().resource_mut::<BodyFacing>().yaw = 0.0;
        app.update();
        app.update();
        let presence = app.world().resource::<SoftPresence>();
        assert!(
            presence.position.z > 0.0,
            "body facing +Z should step +Z, z={}",
            presence.position.z
        );
        assert!(presence.position.x.abs() < 1e-4);
        assert!(yaw_near(app.world().resource::<BodyFacing>().yaw, 0.0));
        assert!(yaw_near(app.world().resource::<FollowOrbit>().yaw, 0.0));
    }

    /// Pad and touch share `PlayerInput.movement`. Both stay camera-relative
    /// in Modern and Classic. Classic turning stays on the keyboard.
    #[test]
    fn move_strafe_pad_and_touch_camera_relative_in_both_presets() {
        let modern = strafe_app(
            ControlPreset::Modern,
            FRAC_PI_2,
            Vec2::new(0.0, 1.0),
            Some(LaunchDoor::InYard),
            Some(false),
            &[],
        );
        let classic = strafe_app(
            ControlPreset::Classic,
            FRAC_PI_2,
            Vec2::new(0.0, 1.0),
            Some(LaunchDoor::InYard),
            Some(false),
            &[],
        );
        let modern_p = modern.world().resource::<SoftPresence>();
        let classic_p = classic.world().resource::<SoftPresence>();
        assert!(modern_p.position.x < -0.2, "x={}", modern_p.position.x);
        assert!(modern_p.position.z.abs() < 1e-3);
        assert!((modern_p.position.x - classic_p.position.x).abs() < 1e-4);
        assert!((modern_p.position.z - classic_p.position.z).abs() < 1e-4);
        assert!(yaw_near(classic.world().resource::<BodyFacing>().yaw, PI));
        assert!(yaw_near(
            classic.world().resource::<FollowOrbit>().yaw,
            FRAC_PI_2
        ));

        let left = strafe_app(
            ControlPreset::Classic,
            0.0,
            Vec2::new(-1.0, 0.0),
            Some(LaunchDoor::InYard),
            Some(false),
            &[],
        );
        let left_p = left.world().resource::<SoftPresence>();
        assert!(
            left_p.position.x < -0.2,
            "stick left should strafe, x={}",
            left_p.position.x
        );
        assert!(left_p.position.z.abs() < 1e-3);
        assert!(yaw_near(left.world().resource::<BodyFacing>().yaw, PI));
        assert!(yaw_near(left.world().resource::<FollowOrbit>().yaw, 0.0));

        // Modern A/D is a strafe: the body keeps the camera forward, not the stick direction.
        let mut modern_left = strafe_app(
            ControlPreset::Modern,
            0.0,
            Vec2::new(-1.0, 0.0),
            Some(LaunchDoor::InYard),
            Some(false),
            &[],
        );
        let (mx, mz) = {
            let presence = modern_left.world().resource::<SoftPresence>();
            (presence.position.x, presence.position.z)
        };
        assert!(mx < -0.2);
        assert!(mz.abs() < 1e-3);
        let front = body_front(&mut modern_left);
        assert!(
            front.z < -0.9 && front.x.abs() < 1e-3,
            "strafe should not turn the body, front={front:?}"
        );
    }

    /// Title and settings still block wish and Classic A/D. Same gate as #736.
    #[test]
    fn move_strafe_title_and_settings_gate_holds() {
        let title = strafe_app(
            ControlPreset::Modern,
            FRAC_PI_2,
            Vec2::new(0.0, 1.0),
            Some(LaunchDoor::Title),
            Some(false),
            &[],
        );
        let title_p = title.world().resource::<SoftPresence>();
        assert_eq!(title_p.position.x, 0.0);
        assert_eq!(title_p.position.z, 0.0);
        assert_eq!(title_p.velocity.x, 0.0);
        assert_eq!(title_p.velocity.z, 0.0);

        let settings = strafe_app(
            ControlPreset::Modern,
            FRAC_PI_2,
            Vec2::new(0.0, 1.0),
            Some(LaunchDoor::InYard),
            Some(true),
            &[],
        );
        let settings_p = settings.world().resource::<SoftPresence>();
        assert_eq!(settings_p.position.x, 0.0);
        assert_eq!(settings_p.position.z, 0.0);
        assert_eq!(settings_p.velocity.x, 0.0);
        assert_eq!(settings_p.velocity.z, 0.0);

        let title_a = strafe_app(
            ControlPreset::Classic,
            0.0,
            Vec2::new(-1.0, 0.0),
            Some(LaunchDoor::Title),
            Some(false),
            &[KeyCode::KeyA],
        );
        assert!(yaw_near(title_a.world().resource::<BodyFacing>().yaw, PI));
        assert_eq!(title_a.world().resource::<FollowOrbit>().yaw, 0.0);
        assert_eq!(title_a.world().resource::<SoftPresence>().position.x, 0.0);
        assert_eq!(title_a.world().resource::<SoftPresence>().position.z, 0.0);

        let settings_a = strafe_app(
            ControlPreset::Classic,
            0.0,
            Vec2::new(-1.0, 0.0),
            Some(LaunchDoor::InYard),
            Some(true),
            &[KeyCode::KeyA],
        );
        assert!(yaw_near(
            settings_a.world().resource::<BodyFacing>().yaw,
            PI
        ));
        assert_eq!(settings_a.world().resource::<FollowOrbit>().yaw, 0.0);
        assert_eq!(
            settings_a.world().resource::<SoftPresence>().position.x,
            0.0
        );
        assert_eq!(
            settings_a.world().resource::<SoftPresence>().position.z,
            0.0
        );
    }

    /// CARD KEY-REBIND-1 — settings plus raw keys. Movement stays at zero so
    /// the axes, not a stick, are what step the body.
    fn rebind_app(preset: ControlPreset, settings: LocalSettings, keys: &[KeyCode]) -> App {
        let mut app = strafe_world(
            preset,
            0.0,
            Vec2::ZERO,
            Some(LaunchDoor::InYard),
            Some(false),
            keys,
        );
        app.insert_resource(LocalSettingsState {
            inner: settings,
            dirty: false,
        });
        app.update();
        app.update();
        app
    }

    fn xz_near(app: &App, x: f32, z: f32) -> bool {
        let presence = app.world().resource::<SoftPresence>();
        (presence.position.x - x).abs() < 1e-4 && (presence.position.z - z).abs() < 1e-4
    }

    /// Defaults: W and ArrowUp step the same as today's yard W. Classic A turns.
    #[test]
    fn key_rebind_defaults_match_wasd_and_arrows() {
        let today = yard_w_app(Some(LaunchDoor::InYard), Some(false));
        let (tx, tz) = {
            let presence = today.world().resource::<SoftPresence>();
            (presence.position.x, presence.position.z)
        };
        assert!(tz < 0.0, "yard W should step -Z, z={tz}");

        let keyed = rebind_app(
            ControlPreset::Modern,
            LocalSettings::default(),
            &[KeyCode::KeyW],
        );
        assert!(
            xz_near(&keyed, tx, tz),
            "default W left today's step, pos={:?}",
            keyed.world().resource::<SoftPresence>().position
        );

        let bare = strafe_app(
            ControlPreset::Modern,
            0.0,
            Vec2::ZERO,
            Some(LaunchDoor::InYard),
            Some(false),
            &[KeyCode::KeyW],
        );
        assert!(
            xz_near(&bare, tx, tz),
            "missing settings stay on the default map"
        );

        let arrows = rebind_app(
            ControlPreset::Modern,
            LocalSettings::default(),
            &[KeyCode::ArrowUp],
        );
        assert!(
            xz_near(&arrows, tx, tz),
            "ArrowUp stays the forward fallback"
        );

        let classic = rebind_app(
            ControlPreset::Classic,
            LocalSettings::default(),
            &[KeyCode::KeyA],
        );
        let turned = wrap_pi(classic.world().resource::<BodyFacing>().yaw - PI);
        assert!(
            turned > 0.2,
            "default A should still turn left, delta={turned}"
        );
        assert!(xz_near(&classic, 0.0, 0.0), "Classic A does not strafe");

        let arrow_left = rebind_app(
            ControlPreset::Classic,
            LocalSettings::default(),
            &[KeyCode::ArrowLeft],
        );
        assert!(
            yaw_near(
                arrow_left.world().resource::<BodyFacing>().yaw,
                classic.world().resource::<BodyFacing>().yaw
            ),
            "default ArrowLeft still turns with A"
        );
        assert!(xz_near(&arrow_left, 0.0, 0.0));
    }

    /// Remap forward to F: F moves, W does not, and an unbound arrow still does.
    #[test]
    fn key_rebind_forward_other_key_moves_and_w_does_not() {
        let today = yard_w_app(Some(LaunchDoor::InYard), Some(false));
        let (tx, tz) = {
            let presence = today.world().resource::<SoftPresence>();
            (presence.position.x, presence.position.z)
        };
        let mut settings = LocalSettings::default();
        settings.key_move_up = PeaceKey::F;

        let moved = rebind_app(ControlPreset::Modern, settings.clone(), &[KeyCode::KeyF]);
        assert!(
            xz_near(&moved, tx, tz),
            "F should step like W, pos={:?}",
            moved.world().resource::<SoftPresence>().position
        );

        let w = rebind_app(ControlPreset::Modern, settings.clone(), &[KeyCode::KeyW]);
        assert!(
            xz_near(&w, 0.0, 0.0),
            "W is no longer forward, pos={:?}",
            w.world().resource::<SoftPresence>().position
        );
        let w_vel = w.world().resource::<SoftPresence>().velocity;
        assert_eq!(w_vel.x, 0.0);
        assert_eq!(w_vel.z, 0.0);

        let arrow = rebind_app(ControlPreset::Modern, settings, &[KeyCode::ArrowUp]);
        assert!(
            xz_near(&arrow, tx, tz),
            "unbound ArrowUp stays a forward fallback"
        );
    }

    /// An arrow saved on another action does not also move or Classic-turn.
    #[test]
    fn key_rebind_arrow_bound_elsewhere_does_not_move() {
        let mut settings = LocalSettings::default();
        settings.key_use = PeaceKey::ArrowUp;
        let up = rebind_app(ControlPreset::Modern, settings.clone(), &[KeyCode::ArrowUp]);
        assert!(
            xz_near(&up, 0.0, 0.0),
            "ArrowUp bound to Use must not walk, pos={:?}",
            up.world().resource::<SoftPresence>().position
        );
        let up_vel = up.world().resource::<SoftPresence>().velocity;
        assert_eq!(up_vel.x, 0.0);
        assert_eq!(up_vel.z, 0.0);

        let w = rebind_app(ControlPreset::Modern, settings, &[KeyCode::KeyW]);
        assert!(
            w.world().resource::<SoftPresence>().position.z < 0.0,
            "W is still forward"
        );

        let mut classic = LocalSettings::default();
        classic.key_satchel = PeaceKey::ArrowLeft;
        let left = rebind_app(ControlPreset::Classic, classic, &[KeyCode::ArrowLeft]);
        assert!(
            yaw_near(left.world().resource::<BodyFacing>().yaw, PI),
            "ArrowLeft bound to satchel must not turn"
        );
        assert!(xz_near(&left, 0.0, 0.0));
    }

    /// Classic turning follows the saved left and right keys.
    #[test]
    fn key_rebind_classic_turns_on_remapped_keys() {
        let mut settings = LocalSettings::default();
        settings.key_move_left = PeaceKey::Q;
        settings.key_move_right = PeaceKey::C;

        let q = rebind_app(ControlPreset::Classic, settings.clone(), &[KeyCode::KeyQ]);
        let a = rebind_app(
            ControlPreset::Classic,
            LocalSettings::default(),
            &[KeyCode::KeyA],
        );
        assert!(
            yaw_near(
                q.world().resource::<BodyFacing>().yaw,
                a.world().resource::<BodyFacing>().yaw
            ),
            "Q should turn as far as default A"
        );
        assert!(xz_near(&q, 0.0, 0.0), "remapped left does not strafe");

        let old_a = rebind_app(ControlPreset::Classic, settings.clone(), &[KeyCode::KeyA]);
        assert!(
            yaw_near(old_a.world().resource::<BodyFacing>().yaw, PI),
            "A is no longer turn-left"
        );
        assert!(xz_near(&old_a, 0.0, 0.0));

        let c = rebind_app(ControlPreset::Classic, settings.clone(), &[KeyCode::KeyC]);
        let d = rebind_app(
            ControlPreset::Classic,
            LocalSettings::default(),
            &[KeyCode::KeyD],
        );
        assert!(
            yaw_near(
                c.world().resource::<BodyFacing>().yaw,
                d.world().resource::<BodyFacing>().yaw
            ),
            "C should turn as far as default D"
        );
        assert!(xz_near(&c, 0.0, 0.0));

        let old_d = rebind_app(ControlPreset::Classic, settings, &[KeyCode::KeyD]);
        assert!(
            yaw_near(old_d.world().resource::<BodyFacing>().yaw, PI),
            "D is no longer turn-right"
        );
        assert!(xz_near(&old_d, 0.0, 0.0));
    }

    /// `input.rs` clears a custom source after copying it onto canon W.
    /// The pre-remap snapshot still carries F, so forward still steps.
    #[test]
    fn key_rebind_mapped_forward_survives_canon_remap() {
        use bevy::input::keyboard::KeyboardInput;
        use bevy::input::mouse::MouseButtonInput;
        use bevy::input::touch::TouchInput;
        use bevy::time::TimeUpdateStrategy;

        let mut settings = LocalSettings::default();
        settings.key_move_up = PeaceKey::F;
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(Time::<Fixed>::from_hz(60.0))
            .insert_resource(TimeUpdateStrategy::FixedTimesteps(12))
            .add_message::<KeyboardInput>()
            .add_message::<MouseButtonInput>()
            .add_message::<TouchInput>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<SoftPresence>()
            .init_resource::<JumpLatch>()
            .init_resource::<LandingRecovery>()
            .init_resource::<MoveKeySnapshot>()
            .init_resource::<BodyFacing>()
            .init_resource::<FollowOrbit>()
            .insert_resource(ControlPreset::Modern)
            .insert_resource(LocalSettingsState {
                inner: settings,
                dirty: false,
            })
            .add_plugins(crate::input::InputPlugin)
            .add_systems(
                PreUpdate,
                snapshot_move_keys
                    .after(bevy::input::InputSystems)
                    .before(crate::input::PeaceRemapSet),
            )
            .add_systems(FixedUpdate, apply_locomotion);
        // The first update stamps the clock. Re-press so the stepping update
        // still sees F before remap clears it.
        for _ in 0..2 {
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(KeyCode::KeyF);
            app.update();
        }

        let keyboard = app.world().resource::<ButtonInput<KeyCode>>();
        assert!(
            !keyboard.pressed(KeyCode::KeyF),
            "remap consumes the custom forward key"
        );
        let presence = app.world().resource::<SoftPresence>();
        assert!(
            presence.position.z < 0.0,
            "saved forward still steps after remap, z={}",
            presence.position.z
        );
        assert!(presence.position.x.abs() < 1e-4);
    }

    fn quiet_house(settings_open: bool) -> HouseLabel {
        HouseLabel {
            house: shared::house_name::HouseName::default(),
            persist_present: false,
            hour_two_held: false,
            book_held: false,
            settings_open,
            draft: String::new(),
            naming_offered: false,
            seals_offered: false,
        }
    }

    /// Spawn the follow camera and the orbit resources. Door and house are optional.
    fn orbit_world(door: Option<LaunchDoor>, settings_open: Option<bool>) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<SoftPresence>()
            .init_resource::<FollowOrbit>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<AccumulatedMouseMotion>()
            .init_resource::<AccumulatedMouseScroll>()
            .init_resource::<LocalLookFeel>()
            .insert_resource(LocalFeedbackFeel::default())
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::from_secs_f64(1.0 / 60.0),
            ))
            .add_systems(Update, follow_camera);
        if let Some(door) = door {
            app.insert_resource(door);
        }
        if let Some(open) = settings_open {
            app.insert_resource(quiet_house(open));
        }
        app.world_mut().spawn((
            Camera3d::default(),
            Transform::from_xyz(0.0, 8.0, 14.0),
        ));
        app
    }

    fn settle_follow(app: &mut App) {
        for _ in 0..80 {
            app.update();
        }
    }

    fn cam_translation(app: &mut App) -> Vec3 {
        let mut q = app.world_mut().query::<(&Transform, &Camera3d)>();
        q.iter(app.world()).next().expect("camera").0.translation
    }

    fn cam_up_y(app: &mut App) -> f32 {
        let mut q = app.world_mut().query::<(&Transform, &Camera3d)>();
        q.iter(app.world()).next().expect("camera").0.up().as_vec3().y
    }

    /// CAMERA-CO-1 — the default orbit is the raised view: CO_PITCH down, CO_DIST back, on +Z.
    #[test]
    fn cam_mouse_orbit_default_matches_fixed_offset() {
        let orbit = FollowOrbit::default();
        let offset = orbit.offset();
        let fixed = Vec3::new(0.0, CO_DIST * CO_PITCH.sin(), CO_DIST * CO_PITCH.cos());
        assert!(
            offset.distance(fixed) < 1e-4,
            "default orbit {offset:?} left the fixed offset {fixed:?}"
        );
        assert!(default_orbit_pitch() > CAM_PITCH_MIN);
        assert!(default_orbit_pitch() < CAM_PITCH_MAX);
        assert!(default_orbit_distance() > CAM_DIST_MIN);
        assert!(default_orbit_distance() < CAM_DIST_MAX);
    }

    /// A player who never touches the mouse settles on the same follow point.
    #[test]
    fn cam_mouse_orbit_untouched_settles_on_fixed_view() {
        let mut app = orbit_world(Some(LaunchDoor::InYard), Some(false));
        settle_follow(&mut app);
        let presence = app.world().resource::<SoftPresence>().position;
        let want = presence + Vec3::new(0.0, CO_DIST * CO_PITCH.sin(), CO_DIST * CO_PITCH.cos());
        let got = cam_translation(&mut app);
        assert!(
            got.distance(want) < 0.02,
            "untouched camera {got:?} left {want:?}"
        );
        assert!(cam_up_y(&mut app) > 0.0, "default look flipped");
    }

    /// CAMERA-CO-1 C1 — the default view is a raised three-quarter view: between 40 and 60 degrees down, 7.0 to 8.6 m from the pivot,
    /// higher above the pivot than it sits behind it, and inside the orbit clamps.
    #[test]
    fn cc1_c1_default_is_a_raised_three_quarter_view() {
        let orbit = FollowOrbit::default();
        assert!((40f32.to_radians()..=60f32.to_radians()).contains(&orbit.pitch), "pitch {}", orbit.pitch.to_degrees());
        assert!((7.0..=8.6).contains(&orbit.distance), "distance {}", orbit.distance);
        let offset = orbit.offset();
        assert!(offset.y > offset.z && offset.z > 0.0 && offset.x.abs() < 1e-5, "up more than back, behind on +Z: {offset:?}");
        const { assert!(CO_PITCH > CAM_PITCH_MIN && CO_PITCH < CAM_PITCH_MAX && CO_DIST > CAM_DIST_MIN && CO_DIST < CAM_DIST_MAX) };
    }

    /// CAMERA-CO-1 C2 — with Bevy's default 45 degree lens at 1280x800, the default view shows a foe at the stand-off in front of the
    /// hero above the hero's head: its body centre and its top both land at least 8 px higher on screen than the head top. The old
    /// chase view (CAM_BACK, CAM_UP) put even the foe's top below the head top, behind the hero (REVIEW-3 stills 09, 10, 12, 16).
    #[test]
    fn cc1_c2_foe_at_the_stand_off_shows_above_the_hero() {
        use crate::foe_body::{BODY_TOP, STANDOFF};
        use crate::foe_plate::{HERO_SOLE_M, HERO_TOP_M};
        use bevy::camera::{ComputedCameraValues, RenderTargetInfo};
        let target_info = Some(RenderTargetInfo { physical_size: UVec2::new(1280, 800), scale_factor: 1.0 });
        let clip_from_view = bevy::math::proj::perspective_infinite_reverse(std::f32::consts::FRAC_PI_4, 1280.0 / 800.0, 0.1);
        let cam = Camera { computed: ComputedCameraValues { target_info, clip_from_view, ..default() }, ..default() };
        let look = Vec3::Y * SANCTUARY_FOLLOW_LOOK_Y;
        let screen_y = |offset: Vec3, p: Vec3| {
            let gt = GlobalTransform::from(Transform::from_translation(offset).looking_at(look, Vec3::Y));
            cam.world_to_viewport(&gt, p).unwrap().y
        };
        let head = Vec3::Y * HERO_TOP_M;
        let feet = Vec3::new(0.0, -HERO_SOLE_M, -STANDOFF);
        let (centre, top) = (feet + Vec3::Y * BODY_TOP * 0.5, feet + Vec3::Y * BODY_TOP);
        let co = FollowOrbit::default().offset();
        assert!(screen_y(co, centre) < screen_y(co, head) - 8.0, "centre {} head {}", screen_y(co, centre), screen_y(co, head));
        assert!(screen_y(co, top) < screen_y(co, head) - 8.0, "top {} head {}", screen_y(co, top), screen_y(co, head));
        let old = Vec3::new(0.0, CAM_UP, CAM_BACK);
        assert!(screen_y(old, top) > screen_y(old, head), "the old chase view hid the foe behind the hero");
    }

    /// Hold right mouse plus motion changes yaw and pitch.
    #[test]
    fn cam_mouse_orbit_rmb_motion_changes_yaw_and_pitch() {
        let mut app = orbit_world(Some(LaunchDoor::InYard), Some(false));
        {
            let world = app.world_mut();
            world
                .resource_mut::<ButtonInput<MouseButton>>()
                .press(MouseButton::Right);
            world.resource_mut::<AccumulatedMouseMotion>().delta = Vec2::new(30.0, 20.0);
        }
        app.update();
        let orbit = *app.world().resource::<FollowOrbit>();
        assert!(
            (orbit.yaw - (-30.0 * ORBIT_YAW_PER_PX)).abs() < 1e-4,
            "mouse right should turn the view right, yaw={}",
            orbit.yaw
        );
        assert!(
            (orbit.pitch - (default_orbit_pitch() + 20.0 * ORBIT_PITCH_PER_PX)).abs() < 1e-4,
            "mouse down should raise the camera, pitch={}",
            orbit.pitch
        );
        assert!((orbit.distance - default_orbit_distance()).abs() < 1e-4);
    }

    /// Motion without the right button does not change yaw or pitch.
    #[test]
    fn cam_mouse_orbit_motion_without_rmb_holds_angles() {
        let mut app = orbit_world(Some(LaunchDoor::InYard), Some(false));
        app.world_mut().resource_mut::<AccumulatedMouseMotion>().delta = Vec2::new(80.0, -40.0);
        app.update();
        let orbit = *app.world().resource::<FollowOrbit>();
        assert_eq!(orbit.yaw, 0.0);
        assert!((orbit.pitch - default_orbit_pitch()).abs() < 1e-5);
        assert!((orbit.distance - default_orbit_distance()).abs() < 1e-5);
    }

    /// Pitch cannot flip over the pole or drop the camera under the ground.
    #[test]
    fn cam_mouse_orbit_pitch_clamped_no_flip_or_underground() {
        let mut app = orbit_world(Some(LaunchDoor::InYard), Some(false));
        {
            let world = app.world_mut();
            world
                .resource_mut::<ButtonInput<MouseButton>>()
                .press(MouseButton::Right);
            world.resource_mut::<AccumulatedMouseMotion>().delta = Vec2::new(0.0, -100_000.0);
        }
        app.update();
        let low = *app.world().resource::<FollowOrbit>();
        assert_eq!(low.pitch, CAM_PITCH_MIN);
        assert!(low.offset().y > 0.0, "pitch floor still buried the camera");
        app.world_mut().resource_mut::<AccumulatedMouseMotion>().delta = Vec2::ZERO;
        settle_follow(&mut app);
        let grounded = cam_translation(&mut app);
        assert!(
            grounded.y > 0.15,
            "camera went under the ground at y={}",
            grounded.y
        );
        assert!(cam_up_y(&mut app) > 0.0, "low pitch flipped the camera");

        app.world_mut().resource_mut::<AccumulatedMouseMotion>().delta = Vec2::new(0.0, 100_000.0);
        app.update();
        let high = *app.world().resource::<FollowOrbit>();
        assert_eq!(high.pitch, CAM_PITCH_MAX);
        assert!(high.pitch < FRAC_PI_2);
        assert!(high.pitch.cos() > 0.0, "pitch reached the pole");
        app.world_mut().resource_mut::<AccumulatedMouseMotion>().delta = Vec2::ZERO;
        settle_follow(&mut app);
        let up_y = cam_up_y(&mut app);
        // Near overhead, world-up on the camera is small but still positive.
        // A flip would point up.y down through the ground.
        assert!(up_y > 0.0, "high pitch flipped the camera, up.y={up_y}");
        let overhead = cam_translation(&mut app);
        assert!(
            overhead.y > STAND,
            "high pitch dropped the camera, y={}",
            overhead.y
        );
    }

    /// Scroll changes distance and clamps to min and max. The right button is not required.
    #[test]
    fn cam_mouse_orbit_scroll_clamps_distance() {
        let mut app = orbit_world(Some(LaunchDoor::InYard), Some(false));
        {
            let mut scroll = app.world_mut().resource_mut::<AccumulatedMouseScroll>();
            scroll.unit = MouseScrollUnit::Line;
            scroll.delta = Vec2::new(0.0, 1.0);
        }
        app.update();
        let zoomed = app.world().resource::<FollowOrbit>().distance;
        assert!(
            (zoomed - (default_orbit_distance() - ORBIT_DIST_PER_LINE)).abs() < 1e-4,
            "wheel up should zoom in, distance={zoomed}"
        );

        {
            let mut scroll = app.world_mut().resource_mut::<AccumulatedMouseScroll>();
            scroll.unit = MouseScrollUnit::Pixel;
            scroll.delta = Vec2::new(0.0, ORBIT_PIXELS_PER_LINE);
        }
        app.update();
        let pixels = app.world().resource::<FollowOrbit>().distance;
        assert!(
            (pixels - (default_orbit_distance() - 2.0 * ORBIT_DIST_PER_LINE)).abs() < 1e-4,
            "100 px should match one line, distance={pixels}"
        );

        {
            let mut scroll = app.world_mut().resource_mut::<AccumulatedMouseScroll>();
            scroll.unit = MouseScrollUnit::Line;
            scroll.delta = Vec2::new(0.0, 10_000.0);
        }
        app.update();
        assert_eq!(app.world().resource::<FollowOrbit>().distance, CAM_DIST_MIN);

        app.world_mut().resource_mut::<AccumulatedMouseScroll>().delta = Vec2::new(0.0, -10_000.0);
        app.update();
        assert_eq!(app.world().resource::<FollowOrbit>().distance, CAM_DIST_MAX);

        let orbit = *app.world().resource::<FollowOrbit>();
        assert_eq!(orbit.yaw, 0.0);
        assert!((orbit.pitch - default_orbit_pitch()).abs() < 1e-5);
    }

    fn mouse_orbit_attempt(app: &mut App) {
        {
            let world = app.world_mut();
            world
                .resource_mut::<ButtonInput<MouseButton>>()
                .press(MouseButton::Right);
            world.resource_mut::<AccumulatedMouseMotion>().delta = Vec2::new(40.0, 25.0);
            let mut scroll = world.resource_mut::<AccumulatedMouseScroll>();
            scroll.unit = MouseScrollUnit::Line;
            scroll.delta = Vec2::new(0.0, 2.0);
        }
        app.update();
    }

    fn assert_orbit_still_default(app: &App) {
        let orbit = *app.world().resource::<FollowOrbit>();
        assert_eq!(orbit.yaw, 0.0);
        assert!((orbit.pitch - default_orbit_pitch()).abs() < 1e-5);
        assert!((orbit.distance - default_orbit_distance()).abs() < 1e-5);
    }

    /// No orbit on the title screen.
    #[test]
    fn cam_mouse_orbit_title_ignores_mouse() {
        let mut app = orbit_world(Some(LaunchDoor::Title), Some(false));
        mouse_orbit_attempt(&mut app);
        assert_orbit_still_default(&app);
    }

    /// No orbit while settings are open.
    #[test]
    fn cam_mouse_orbit_settings_open_ignores_mouse() {
        let mut app = orbit_world(Some(LaunchDoor::InYard), Some(true));
        mouse_orbit_attempt(&mut app);
        assert_orbit_still_default(&app);
    }

    /// Same gate as #736: NameHouse is not the open yard.
    #[test]
    fn cam_mouse_orbit_name_house_ignores_mouse() {
        let mut app = orbit_world(Some(LaunchDoor::NameHouse), Some(false));
        mouse_orbit_attempt(&mut app);
        assert_orbit_still_default(&app);
    }

    /// A missing door or house keeps today's follow, so the mouse still orbits.
    #[test]
    fn cam_mouse_orbit_missing_door_still_reads_mouse() {
        let mut app = orbit_world(None, None);
        mouse_orbit_attempt(&mut app);
        let orbit = *app.world().resource::<FollowOrbit>();
        assert!(orbit.yaw < 0.0);
        assert!(orbit.pitch > default_orbit_pitch());
        assert!(orbit.distance < default_orbit_distance());
    }

    /// PlayerInput does not orbit. Right-stick look reads the pad axes.
    #[test]
    fn cam_mouse_orbit_player_input_does_not_orbit() {
        let mut app = orbit_world(Some(LaunchDoor::InYard), Some(false));
        app.insert_resource(PlayerInput {
            movement: Vec2::new(1.0, 1.0),
            interact: true,
            interact_held: true,
            jump: true,
            sprint: true,
            ..Default::default()
        });
        app.update();
        assert_orbit_still_default(&app);
    }

    /// Ambrosian look-down keeps the fixed offset. An orbited yaw does not move it.
    #[test]
    fn cam_mouse_orbit_ambrosian_look_down_keeps_fixed_offset() {
        let mut app = orbit_world(Some(LaunchDoor::InYard), Some(false));
        let ambro = Vec3::new(1.0, sanctuary_yard_wake().y + AMBROSIAN_LIFT_DETECT + 1.0, -2.0);
        let fixed = ambro + Vec3::new(0.0, CAM_UP + 1.1, CAM_BACK - 1.4);
        app.world_mut().resource_mut::<SoftPresence>().position = ambro;
        app.world_mut().resource_mut::<FollowOrbit>().yaw = FRAC_PI_2;
        {
            let mut q = app.world_mut().query::<&mut Transform>();
            q.iter_mut(app.world_mut()).next().expect("camera").translation = fixed;
        }
        app.update();
        let got = cam_translation(&mut app);
        assert!(
            got.distance(fixed) < 1e-3,
            "Ambrosian look-down left the fixed offset, got {got:?} want {fixed:?}"
        );
    }

    /// Saved look defaults (sensitivity 1, invert off) keep today's per-pixel orbit.
    #[test]
    fn cam_feel_default_look_matches_today_orbit() {
        let feel = LocalLookFeel::default();
        assert!((feel.sensitivity - 1.0).abs() < 1e-6);
        assert!(!feel.invert_y);
        let mut app = orbit_world(Some(LaunchDoor::InYard), Some(false));
        {
            let world = app.world_mut();
            world
                .resource_mut::<ButtonInput<MouseButton>>()
                .press(MouseButton::Right);
            world.resource_mut::<AccumulatedMouseMotion>().delta = Vec2::new(30.0, 20.0);
        }
        app.update();
        let orbit = *app.world().resource::<FollowOrbit>();
        assert!((orbit.yaw - (-30.0 * ORBIT_YAW_PER_PX)).abs() < 1e-4);
        assert!((orbit.pitch - (default_orbit_pitch() + 20.0 * ORBIT_PITCH_PER_PX)).abs() < 1e-4);
        assert!((orbit.distance - default_orbit_distance()).abs() < 1e-4);
    }

    /// Look sensitivity scales yaw and pitch. Distance stays on the raw scroll rate.
    #[test]
    fn cam_feel_sensitivity_scales_yaw_and_pitch() {
        let mut app = orbit_world(Some(LaunchDoor::InYard), Some(false));
        app.insert_resource(LocalLookFeel {
            sensitivity: 2.0,
            invert_y: false,
            mouse_look: false,
            raw_look: false,
        });
        {
            let world = app.world_mut();
            world
                .resource_mut::<ButtonInput<MouseButton>>()
                .press(MouseButton::Right);
            world.resource_mut::<AccumulatedMouseMotion>().delta = Vec2::new(30.0, 20.0);
            let mut scroll = world.resource_mut::<AccumulatedMouseScroll>();
            scroll.unit = MouseScrollUnit::Line;
            scroll.delta = Vec2::new(0.0, 1.0);
        }
        app.update();
        let orbit = *app.world().resource::<FollowOrbit>();
        assert!(
            (orbit.yaw - (-30.0 * 2.0 * ORBIT_YAW_PER_PX)).abs() < 1e-4,
            "sensitivity should scale yaw, got {}",
            orbit.yaw
        );
        assert!(
            (orbit.pitch - (default_orbit_pitch() + 20.0 * 2.0 * ORBIT_PITCH_PER_PX)).abs()
                < 1e-4,
            "sensitivity should scale pitch, got {}",
            orbit.pitch
        );
        assert!(
            (orbit.distance - (default_orbit_distance() - ORBIT_DIST_PER_LINE)).abs() < 1e-4,
            "sensitivity must not scale zoom, distance={}",
            orbit.distance
        );
    }

    /// Invert-Y flips pitch and leaves yaw on the same sign.
    #[test]
    fn cam_feel_invert_y_flips_pitch_only() {
        let mut app = orbit_world(Some(LaunchDoor::InYard), Some(false));
        app.insert_resource(LocalLookFeel {
            sensitivity: 1.0,
            invert_y: true,
            mouse_look: false,
            raw_look: false,
        });
        {
            let world = app.world_mut();
            world
                .resource_mut::<ButtonInput<MouseButton>>()
                .press(MouseButton::Right);
            world.resource_mut::<AccumulatedMouseMotion>().delta = Vec2::new(30.0, 20.0);
        }
        app.update();
        let orbit = *app.world().resource::<FollowOrbit>();
        assert!((orbit.yaw - (-30.0 * ORBIT_YAW_PER_PX)).abs() < 1e-4);
        assert!(
            (orbit.pitch - (default_orbit_pitch() - 20.0 * ORBIT_PITCH_PER_PX)).abs() < 1e-4,
            "invert-Y should flip pitch, got {}",
            orbit.pitch
        );
    }

    /// Yaw and pitch radians the stick delta becomes through the same per-pixel rates.
    fn stick_orbit_radians(x: f32, y: f32, dt: f32, sens: f32, invert_y: bool) -> (f32, f32) {
        let (dx, dy) = stick_look_delta(x, y, dt, sens, invert_y);
        (-dx * ORBIT_YAW_PER_PX, dy * ORBIT_PITCH_PER_PX)
    }

    fn spawn_right_stick(app: &mut App, x: f32, y: f32) {
        let mut pad = Gamepad::default();
        pad.analog_mut().set(GamepadAxis::RightStickX, x);
        pad.analog_mut().set(GamepadAxis::RightStickY, y);
        app.world_mut().spawn(pad);
    }

    /// Inside the 0.18 deadzone, and a non-finite dt, the delta is exactly 0.
    /// One axis inside the zone does not mute the other.
    #[test]
    fn stick_look_inside_deadzone_is_zero() {
        assert_eq!(crate::input::STICK_DEADZONE, 0.18);
        assert_eq!(stick_look_delta(0.1, -0.1, 1.0, 1.0, false), (0.0, 0.0));
        assert_eq!(stick_look_delta(0.18, 0.18, 1.0, 1.0, false), (0.0, 0.0));
        assert_eq!(stick_look_delta(-0.18, 0.0, 1.0, 1.0, false), (0.0, 0.0));
        assert_eq!(stick_look_delta(0.0, 0.0, 1.0, 1.0, false), (0.0, 0.0));
        assert_eq!(stick_look_delta(1.0, 1.0, f32::NAN, 1.0, false), (0.0, 0.0));
        assert_eq!(
            stick_look_delta(1.0, 1.0, f32::INFINITY, 1.0, false),
            (0.0, 0.0)
        );
        let (dx, dy) = stick_look_delta(0.1, 1.0, 1.0, 1.0, false);
        assert_eq!(dx, 0.0);
        let pitch = dy * ORBIT_PITCH_PER_PX;
        assert!(
            (pitch - (-STICK_LOOK_PITCH_RATE)).abs() < 1e-4,
            "live pitch axis should stay full, got {pitch}"
        );
    }

    /// Full deflection for 1 s at look_sens 1. Stick right yaws −2.5. Stick up pitches −1.875.
    #[test]
    fn stick_look_full_deflection_one_second_matches_rates() {
        let (yaw, pitch) = stick_orbit_radians(1.0, 1.0, 1.0, 1.0, false);
        assert!((yaw - (-STICK_LOOK_YAW_RATE)).abs() < 1e-4, "yaw {yaw}");
        assert!(
            (pitch - (-STICK_LOOK_PITCH_RATE)).abs() < 1e-4,
            "pitch {pitch}"
        );
        assert!((STICK_LOOK_YAW_RATE - 2.5).abs() < 1e-6);
        assert!((STICK_LOOK_PITCH_RATE - 1.875).abs() < 1e-6);
    }

    /// The live band past 0.18 maps onto 0..1. Halfway is half rate, not the raw axis.
    #[test]
    fn stick_look_deadzone_rescales_to_unit_range() {
        let deadzone = crate::input::STICK_DEADZONE;
        let mid = deadzone + 0.5 * (1.0 - deadzone);
        let (yaw, pitch) = stick_orbit_radians(mid, -mid, 1.0, 1.0, false);
        assert!((yaw - (-1.25)).abs() < 1e-4, "yaw {yaw}");
        assert!((pitch - 0.9375).abs() < 1e-4, "pitch {pitch}");
        let (full_yaw, _) = stick_orbit_radians(2.0, 0.0, 1.0, 1.0, false);
        assert!(
            (full_yaw - (-STICK_LOOK_YAW_RATE)).abs() < 1e-4,
            "past full scale stays at the rate, yaw {full_yaw}"
        );
    }

    /// look_sens 2 doubles yaw and pitch.
    #[test]
    fn stick_look_sensitivity_two_doubles_both() {
        let (yaw, pitch) = stick_orbit_radians(1.0, 1.0, 1.0, 2.0, false);
        assert!((yaw - (-5.0)).abs() < 1e-4, "yaw {yaw}");
        assert!((pitch - (-3.75)).abs() < 1e-4, "pitch {pitch}");
    }

    /// Invert-Y flips the pitch sign and leaves yaw alone.
    #[test]
    fn stick_look_invert_y_flips_pitch_sign_only() {
        let (yaw, pitch) = stick_orbit_radians(1.0, 1.0, 1.0, 1.0, true);
        assert!((yaw - (-2.5)).abs() < 1e-4, "yaw {yaw}");
        assert!((pitch - 1.875).abs() < 1e-4, "pitch {pitch}");
    }

    /// Mouse-only orbit, and a centred stick beside it, stay on today's pixel rates.
    #[test]
    fn stick_look_mouse_only_result_is_unchanged() {
        let look = LocalLookFeel {
            sensitivity: 1.0,
            invert_y: false,
            mouse_look: false,
            raw_look: false,
        };
        let plain = orbit_after(look, true, false, Vec2::new(30.0, 20.0));
        assert!((plain.yaw - (-30.0 * ORBIT_YAW_PER_PX)).abs() < 1e-4);
        assert!((plain.pitch - (default_orbit_pitch() + 20.0 * ORBIT_PITCH_PER_PX)).abs() < 1e-4);
        assert!((plain.distance - default_orbit_distance()).abs() < 1e-4);

        let mut with_stick = FollowOrbit::default();
        let mut buttons = ButtonInput::default();
        buttons.press(MouseButton::Right);
        let motion = AccumulatedMouseMotion {
            delta: Vec2::new(30.0, 20.0),
        };
        let scroll = AccumulatedMouseScroll::default();
        apply_stick_look(&mut with_stick, 0.1, -0.1, 1.0, &look);
        apply_orbit_input(
            &mut with_stick,
            &buttons,
            &motion,
            &scroll,
            ORBIT_PIXELS_PER_LINE,
            &look,
            false,
        );
        assert!((with_stick.yaw - plain.yaw).abs() < 1e-6);
        assert!((with_stick.pitch - plain.pitch).abs() < 1e-6);
        assert!((with_stick.distance - plain.distance).abs() < 1e-6);
    }

    /// The existing pitch clamp still bounds a full second of stick look.
    #[test]
    fn stick_look_pitch_clamp_still_applies() {
        let look = LocalLookFeel {
            sensitivity: 1.0,
            invert_y: false,
            mouse_look: false,
            raw_look: false,
        };
        let mut up = FollowOrbit::default();
        let buttons = ButtonInput::default();
        let motion = AccumulatedMouseMotion::default();
        let scroll = AccumulatedMouseScroll::default();
        apply_stick_look(&mut up, 1.0, 1.0, 1.0, &look);
        apply_orbit_input(
            &mut up,
            &buttons,
            &motion,
            &scroll,
            ORBIT_PIXELS_PER_LINE,
            &look,
            false,
        );
        assert!((up.yaw - (-2.5)).abs() < 1e-3, "yaw {}", up.yaw);
        assert_eq!(up.pitch, CAM_PITCH_MIN);

        let mut down = FollowOrbit::default();
        apply_stick_look(&mut down, 0.0, -1.0, 1.0, &look);
        apply_orbit_input(
            &mut down,
            &buttons,
            &motion,
            &scroll,
            ORBIT_PIXELS_PER_LINE,
            &look,
            false,
        );
        assert_eq!(down.pitch, CAM_PITCH_MAX);
    }

    /// Manual time's first frame has delta 0. The next frame carries 1/60.
    fn step_primed(app: &mut App) -> f32 {
        app.update();
        app.update();
        let dt = app.world().resource::<Time>().delta_secs();
        assert!(dt > 0.0, "primed frame should have a timestep");
        dt
    }

    /// The first pad's right stick orbits in the open yard. Title and settings do not.
    #[test]
    fn stick_look_right_stick_orbits_in_the_open_yard_only() {
        let mut yard = orbit_world(Some(LaunchDoor::InYard), Some(false));
        spawn_right_stick(&mut yard, 1.0, 0.0);
        let dt = step_primed(&mut yard);
        let orbit = *yard.world().resource::<FollowOrbit>();
        assert!(
            (orbit.yaw - (-STICK_LOOK_YAW_RATE * dt)).abs() < 1e-4,
            "yard stick yaw {} dt {dt}",
            orbit.yaw
        );
        assert!((orbit.pitch - default_orbit_pitch()).abs() < 1e-4);

        let mut title = orbit_world(Some(LaunchDoor::Title), Some(false));
        spawn_right_stick(&mut title, 1.0, 1.0);
        step_primed(&mut title);
        assert_orbit_still_default(&title);

        let mut settings = orbit_world(Some(LaunchDoor::InYard), Some(true));
        spawn_right_stick(&mut settings, 1.0, 1.0);
        step_primed(&mut settings);
        assert_orbit_still_default(&settings);
    }

    /// A centred first pad hides a deflected second pad.
    #[test]
    fn stick_look_first_pad_only() {
        let mut app = orbit_world(Some(LaunchDoor::InYard), Some(false));
        spawn_right_stick(&mut app, 0.0, 0.0);
        spawn_right_stick(&mut app, 1.0, 1.0);
        step_primed(&mut app);
        assert_orbit_still_default(&app);
    }

    fn look_feel(mouse_look: bool) -> LocalLookFeel {
        LocalLookFeel {
            sensitivity: 1.0,
            invert_y: false,
            mouse_look,
            raw_look: false,
        }
    }

    fn orbit_after(look: LocalLookFeel, rmb: bool, grabbed: bool, delta: Vec2) -> FollowOrbit {
        let mut orbit = FollowOrbit::default();
        let mut buttons = ButtonInput::default();
        if rmb {
            buttons.press(MouseButton::Right);
        }
        let motion = AccumulatedMouseMotion { delta };
        let scroll = AccumulatedMouseScroll::default();
        apply_orbit_input(
            &mut orbit,
            &buttons,
            &motion,
            &scroll,
            ORBIT_PIXELS_PER_LINE,
            &look,
            grabbed,
        );
        orbit
    }

    /// Grab only when mouse-look is on, in the yard, menu closed, HUD edit off, focused.
    /// CARD CAM-RAW — raw look is 1:1 (weight 1); off keeps the follow lerp.
    #[test]
    fn look_follow_t_raw_skips_smoothing() {
        let dt = 1.0 / 60.0;
        assert!((look_follow_t(dt, true) - 1.0).abs() < f32::EPSILON);
        assert!((look_follow_t(dt, false) - follow_lerp_t(dt)).abs() < f32::EPSILON);
        assert!((look_follow_t(dt, false) - FOLLOW_LERP_AT_60).abs() < 1e-5);
    }

    #[test]
    fn mouse_look_grab_eligible_only_in_open_focused_yard() {
        assert!(mouse_look_grab_eligible(true, true, false, false, true));
        assert!(!mouse_look_grab_eligible(false, true, false, false, true));
        assert!(!mouse_look_grab_eligible(true, false, false, false, true));
        assert!(!mouse_look_grab_eligible(true, true, true, false, true));
        assert!(!mouse_look_grab_eligible(true, true, false, true, true));
        assert!(!mouse_look_grab_eligible(true, true, false, false, false));
    }

    /// Eligible asks for Locked and a hidden cursor. Otherwise None and visible.
    /// Confined still counts as grabbed: that is the platform fallback for Locked.
    #[test]
    fn mouse_look_cursor_locks_and_confined_counts_as_grabbed() {
        let (grab, visible) = mouse_look_cursor(true);
        assert_eq!(grab, CursorGrabMode::Locked);
        assert!(!visible);
        let (grab, visible) = mouse_look_cursor(false);
        assert_eq!(grab, CursorGrabMode::None);
        assert!(visible);
        assert!(cursor_counts_as_grabbed(CursorGrabMode::Locked));
        assert!(cursor_counts_as_grabbed(CursorGrabMode::Confined));
        assert!(!cursor_counts_as_grabbed(CursorGrabMode::None));
    }

    /// mouse_look off keeps the RMB orbit and ignores a grabbed cursor.
    #[test]
    fn mouse_look_off_keeps_rmb_orbit_and_ignores_grab() {
        let delta = Vec2::new(30.0, 20.0);
        let off = look_feel(false);
        let held = orbit_after(off, false, true, delta);
        assert_eq!(held.yaw, 0.0);
        assert!((held.pitch - default_orbit_pitch()).abs() < 1e-5);
        let rmb = orbit_after(off, true, false, delta);
        assert!((rmb.yaw - (-30.0 * ORBIT_YAW_PER_PX)).abs() < 1e-4);
        assert!((rmb.pitch - (default_orbit_pitch() + 20.0 * ORBIT_PITCH_PER_PX)).abs() < 1e-4);
        let both = orbit_after(off, true, true, delta);
        assert!((both.yaw - rmb.yaw).abs() < 1e-6);
        assert!((both.pitch - rmb.pitch).abs() < 1e-6);
    }

    /// mouse_look on orbits without RMB only while the cursor is grabbed.
    #[test]
    fn mouse_look_grabbed_orbits_without_rmb() {
        let delta = Vec2::new(30.0, 20.0);
        let on = look_feel(true);
        let free = orbit_after(on, false, false, delta);
        assert_eq!(free.yaw, 0.0);
        assert!((free.pitch - default_orbit_pitch()).abs() < 1e-5);
        let grabbed = orbit_after(on, false, true, delta);
        assert!((grabbed.yaw - (-30.0 * ORBIT_YAW_PER_PX)).abs() < 1e-4);
        assert!(
            (grabbed.pitch - (default_orbit_pitch() + 20.0 * ORBIT_PITCH_PER_PX)).abs() < 1e-4
        );
        let rmb = orbit_after(on, true, false, delta);
        assert!((rmb.yaw - grabbed.yaw).abs() < 1e-6);
        assert!((rmb.pitch - grabbed.pitch).abs() < 1e-6);
    }

    fn spawn_primary_cursor(app: &mut App, hit_test: bool) {
        app.world_mut().spawn((
            Window::default(),
            PrimaryWindow,
            CursorOptions {
                visible: true,
                grab_mode: CursorGrabMode::None,
                hit_test,
            },
        ));
    }

    fn primary_cursor(app: &mut App) -> (CursorGrabMode, bool, bool) {
        let mut q = app
            .world_mut()
            .query_filtered::<&CursorOptions, With<PrimaryWindow>>();
        let cursor = q.iter(app.world()).next().expect("primary cursor");
        (cursor.grab_mode, cursor.visible, cursor.hit_test)
    }

    fn grab_app(mouse_look: bool, door: LaunchDoor, settings_open: bool) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(look_feel(mouse_look))
            .insert_resource(door)
            .insert_resource(quiet_house(settings_open))
            .add_systems(Update, sync_mouse_look_grab);
        spawn_primary_cursor(&mut app, false);
        app
    }

    /// Eligible yard grabs Locked and hides the cursor. Settings, HUD edit,
    /// title, and a lost focus release. The next eligible frame grabs again.
    /// mouse_look off leaves the cursor where it was, including hit_test.
    #[test]
    fn sync_mouse_look_grab_releases_until_the_next_eligible_frame() {
        let mut off = grab_app(false, LaunchDoor::InYard, false);
        off.update();
        assert_eq!(primary_cursor(&mut off), (CursorGrabMode::None, true, false));

        let mut title = grab_app(true, LaunchDoor::Title, false);
        title.update();
        assert_eq!(
            primary_cursor(&mut title),
            (CursorGrabMode::None, true, false)
        );

        let mut app = grab_app(true, LaunchDoor::InYard, true);
        app.update();
        assert_eq!(primary_cursor(&mut app), (CursorGrabMode::None, true, false));

        app.world_mut().resource_mut::<HouseLabel>().settings_open = false;
        app.update();
        assert_eq!(
            primary_cursor(&mut app),
            (CursorGrabMode::Locked, false, false)
        );

        {
            let mut edit = crate::hud_edit_mode::HudEditMode::default();
            edit.active = true;
            app.insert_resource(edit);
        }
        app.update();
        assert_eq!(primary_cursor(&mut app), (CursorGrabMode::None, true, false));

        app.world_mut()
            .resource_mut::<crate::hud_edit_mode::HudEditMode>()
            .active = false;
        app.update();
        assert_eq!(
            primary_cursor(&mut app),
            (CursorGrabMode::Locked, false, false)
        );

        {
            let mut q = app
                .world_mut()
                .query_filtered::<&mut Window, With<PrimaryWindow>>();
            q.iter_mut(app.world_mut()).next().expect("window").focused = false;
        }
        app.update();
        assert_eq!(primary_cursor(&mut app), (CursorGrabMode::None, true, false));

        {
            let mut q = app
                .world_mut()
                .query_filtered::<&mut Window, With<PrimaryWindow>>();
            q.iter_mut(app.world_mut()).next().expect("window").focused = true;
        }
        app.update();
        assert_eq!(
            primary_cursor(&mut app),
            (CursorGrabMode::Locked, false, false)
        );
    }

    /// The grab system and the orbit share one frame: grabbed mouse-look turns
    /// without RMB. mouse_look off does not, and the cursor stays free.
    #[test]
    fn sync_mouse_look_grab_orbits_when_grabbed_and_stays_idle_when_off() {
        let mut on = orbit_world(Some(LaunchDoor::InYard), Some(false));
        on.insert_resource(look_feel(true));
        on.add_systems(Update, sync_mouse_look_grab.before(follow_camera));
        spawn_primary_cursor(&mut on, true);
        on.world_mut().resource_mut::<AccumulatedMouseMotion>().delta = Vec2::new(30.0, 20.0);
        on.update();
        let orbit = *on.world().resource::<FollowOrbit>();
        assert!((orbit.yaw - (-30.0 * ORBIT_YAW_PER_PX)).abs() < 1e-4);
        assert!((orbit.pitch - (default_orbit_pitch() + 20.0 * ORBIT_PITCH_PER_PX)).abs() < 1e-4);
        assert_eq!(
            primary_cursor(&mut on),
            (CursorGrabMode::Locked, false, true)
        );

        let mut idle = orbit_world(Some(LaunchDoor::InYard), Some(false));
        idle.insert_resource(look_feel(false));
        idle.add_systems(Update, sync_mouse_look_grab.before(follow_camera));
        spawn_primary_cursor(&mut idle, true);
        idle.world_mut().resource_mut::<AccumulatedMouseMotion>().delta = Vec2::new(80.0, -40.0);
        idle.update();
        assert_orbit_still_default(&idle);
        assert_eq!(
            primary_cursor(&mut idle),
            (CursorGrabMode::None, true, true)
        );
    }

    fn follow_after(dt_secs: f32, steps: u32) -> Vec3 {
        let mut app = orbit_world(Some(LaunchDoor::InYard), Some(false));
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_secs_f32(dt_secs),
        ));
        // The first update only stamps the clock, so its delta stays zero.
        app.update();
        for _ in 0..steps {
            app.update();
        }
        cam_translation(&mut app)
    }

    /// The 60 fps weight stays 0.12, and 30 fps matches 144 fps over the same time.
    #[test]
    fn cam_feel_follow_matches_at_30_and_144_fps() {
        let at_60 = follow_lerp_t(1.0 / 60.0);
        assert!(
            (at_60 - FOLLOW_LERP_AT_60).abs() < 1e-5,
            "60 fps weight left 0.12, got {at_60}"
        );

        let start = Vec3::new(0.0, 8.0, 14.0);
        let one = follow_after(1.0 / 60.0, 1);
        let presence = Vec3::new(0.0, STAND, 0.0);
        let want = presence + FollowOrbit::default().offset();
        let expected = start.lerp(want, FOLLOW_LERP_AT_60);
        assert!(
            one.distance(expected) < 1e-3,
            "one 60 fps frame left the legacy 0.12 step, got {one:?} want {expected:?}"
        );

        // 5/30 s = 24/144 s. Not settled, so a no-op lerp cannot pass.
        let slow = follow_after(1.0 / 30.0, 5);
        let fast = follow_after(1.0 / 144.0, 24);
        assert!(
            slow.distance(fast) < 1e-3,
            "30 fps {slow:?} left 144 fps {fast:?} over the same time"
        );
        assert!(
            slow.distance(start) > 1.0,
            "follow did not move off the start, got {slow:?}"
        );
        assert!(
            slow.distance(want) > 0.5,
            "follow already sat on the target, got {slow:?}"
        );
    }

    /// A closer hit snaps to hit − margin. The floor holds. No hit leaves the distance.
    #[test]
    fn cam_collide_distance_snaps_to_hit_margin_floor_and_miss() {
        let want = 6.0;
        let hit = 3.0;
        assert_eq!(
            pulled_camera_distance(want, Some(hit)),
            hit - CAM_WALL_MARGIN,
            "a closer hit pulls in to hit − margin"
        );
        let inside = CAM_WALL_MARGIN;
        assert!(inside - CAM_WALL_MARGIN < CAM_WALL_FLOOR);
        assert_eq!(
            pulled_camera_distance(want, Some(inside)),
            CAM_WALL_FLOOR,
            "the floor holds when hit − margin would pass it"
        );
        assert_eq!(pulled_camera_distance(want, None), want);
        assert_eq!(pulled_camera_distance(want, Some(want)), want);
        assert_eq!(pulled_camera_distance(want, Some(want + 1.0)), want);
    }

    /// Pull-in snaps. Easing back out uses the CAM-FEEL-PASS-1 weight, so 30 fps matches 144 fps.
    #[test]
    fn cam_collide_pull_snaps_and_ease_out_matches_feel_pass() {
        assert_eq!(
            camera_distance_after_pull(8.0, 2.0, 1.0 / 30.0),
            2.0,
            "pull-in snaps"
        );
        let current = 2.0;
        let resolved = 8.0;
        let once = camera_distance_after_pull(current, resolved, 1.0 / 60.0);
        let expect = current + (resolved - current) * FOLLOW_LERP_AT_60;
        assert!(
            (once - expect).abs() < 1e-5,
            "60 fps ease left the 0.12 weight, got {once} want {expect}"
        );
        let step = |dt: f32, n: u32| {
            let mut distance = current;
            for _ in 0..n {
                distance = camera_distance_after_pull(distance, resolved, dt);
            }
            distance
        };
        let slow = step(1.0 / 30.0, 5);
        let fast = step(1.0 / 144.0, 24);
        assert!(
            (slow - fast).abs() < 1e-3,
            "ease out at 30 fps {slow} left 144 fps {fast}"
        );
        assert!(slow > current + 0.5, "ease out did not move, got {slow}");
        assert!(slow < resolved - 0.5, "ease out already sat on the target, got {slow}");
    }

    /// CARD PUSH-FEEL-1 — replaces PT-PICKUP-1 H4 `nectar_push_matches_30_and_144_fps_under_cap`, which asserted an
    /// idle player was pushed past 2.0 m/s. Inverse claim: the real FlowWeatherPlugin beside locomotion, no wish.
    fn push_feel_app(fps: u32, realm: u8) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, crate::flow_weather::FlowWeatherPlugin))
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<GlobalAmbientLight>()
            .init_resource::<PlayerInput>()
            .init_resource::<JumpLatch>()
            .init_resource::<LandingRecovery>()
            .insert_resource(SoftPresence { position: sanctuary_yard_wake(), ..default() })
            .insert_resource(crate::living_practice_loop::SoftPlayerRealm { current: Some(realm) })
            .insert_resource(Time::<Fixed>::from_hz(60.0))
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(1.0 / fps as f64)))
            .add_systems(FixedUpdate, apply_locomotion);
        app
    }

    /// The wake sits inside the nectar line. Idle 3 s holds still. `NectarBead` is private to flow_weather,
    /// so beads are found at their 9 seeded spots on the line: Visible in realms 0 and 2, Hidden in 1.
    #[test]
    fn push_feel_idle_at_wake_holds_still_at_30_and_144_fps() {
        use crate::flow_weather::{NECTAR_FROM, NECTAR_TO};
        let (wake, line) = (sanctuary_yard_wake(), NECTAR_TO - NECTAR_FROM);
        let t = ((wake - NECTAR_FROM).dot(line) / line.length_squared()).clamp(0.0, 1.0);
        assert!(wake.distance(NECTAR_FROM + line * t) < 1.0, "the wake left the nectar line");
        let bead_spot = |p: Vec3| (0..9).any(|i| p.distance(NECTAR_FROM + line * (i as f32 / 8.0)) < 1e-4);
        let mut beads = Vec::new();
        for (fps, realm) in [(30, 0), (144, 0), (30, 1), (30, 2), (144, 2)] {
            let mut app = push_feel_app(fps, realm);
            (0..3 * fps).for_each(|_| app.update());
            let moved = app.world().resource::<SoftPresence>().position.distance(wake);
            assert!(app.world().resource::<Time<Fixed>>().elapsed_secs() > 2.9, "realm {realm} {fps} fps: fixed time did not step");
            assert!(moved < 1e-3, "realm {realm} {fps} fps: idle body drifted {moved} m in 3 s");
            let mut q = app.world_mut().query::<(&Transform, &Visibility)>();
            beads.push((realm, q.iter(app.world()).filter(|(tf, _)| bead_spot(tf.translation)).map(|(_, v)| *v).collect::<Vec<_>>()));
        }
        let (show, hide) = (vec![Visibility::Visible; 9], vec![Visibility::Hidden; 9]);
        assert_eq!(beads, [(0, show.clone()), (0, show.clone()), (1, hide), (2, show.clone()), (2, show)], "nectar beads: Visible in realms 0 and 2, Hidden in 1");
    }

    /// A no-wish jump from inside the line lands with zero horizontal velocity on the landing tick.
    #[test]
    fn push_feel_no_wish_jump_in_nectar_line_lands_still() {
        for fps in [30, 144] {
            let mut app = push_feel_app(fps, 0);
            let landings = std::sync::Arc::new(std::sync::Mutex::new(Vec::<Vec3>::new()));
            let log = landings.clone();
            let probe = move |p: Res<SoftPresence>, mut air: Local<bool>| if std::mem::replace(&mut *air, !p.grounded) && p.grounded { log.lock().unwrap().push(p.velocity) };
            app.add_systems(FixedUpdate, probe.after(apply_locomotion));
            (0..fps / 2).for_each(|_| app.update());
            app.world_mut().resource_mut::<JumpLatch>().pending = true;
            (0..2 * fps).for_each(|_| app.update());
            let landings = landings.lock().unwrap();
            assert_eq!(landings.len(), 1, "{fps} fps: one press, one landing");
            assert_eq!(landings[0].xz(), Vec2::ZERO, "{fps} fps: landing tick kept {:?}", landings[0]);
            let moved = app.world().resource::<SoftPresence>().position.xz().distance(sanctuary_yard_wake().xz());
            assert!(moved < 1e-3, "{fps} fps: jump drifted {moved} m");
        }
    }

    fn collide_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<SoftPresence>()
            .init_resource::<Assets<Mesh>>()
            .insert_resource(LaunchDoor::InYard)
            .add_systems(Update, pull_camera_from_walls);
        app
    }

    fn pivot_of(app: &App) -> Vec3 {
        let presence = app.world().resource::<SoftPresence>().position;
        presence + Vec3::Y * follow_look_height_for_realm(None)
    }

    /// A thin wall facing the pivot. Near face sits `near_z` along +Z from the pivot.
    fn spawn_wall(app: &mut App, near_z: f32) -> Entity {
        let half_z = 0.1;
        let pivot = pivot_of(app);
        let center = pivot + Vec3::Z * (near_z + half_z);
        let transform = Transform::from_translation(center);
        let mut meshes = app.world_mut().resource_mut::<Assets<Mesh>>();
        let handle = meshes.add(Mesh::from(Cuboid::new(4.0, 4.0, half_z * 2.0)));
        app.world_mut()
            .spawn((
                Mesh3d(handle),
                transform,
                GlobalTransform::from(transform),
                bevy::camera::primitives::Aabb::from_min_max(
                    Vec3::new(-2.0, -2.0, -half_z),
                    Vec3::new(2.0, 2.0, half_z),
                ),
                InheritedVisibility::VISIBLE,
                ViewVisibility::VISIBLE,
            ))
            .id()
    }

    fn spawn_follow_cam(app: &mut App, distance: f32) {
        let pivot = pivot_of(app);
        app.world_mut().spawn((
            Camera3d::default(),
            Transform::from_translation(pivot + Vec3::Z * distance),
        ));
    }

    fn cam_distance_from_pivot(app: &mut App) -> f32 {
        let pivot = pivot_of(app);
        cam_translation(app).distance(pivot)
    }

    /// The system pulls the lens to the wall hit minus the margin.
    #[test]
    fn cam_collide_system_pulls_in_to_hit_margin() {
        let mut app = collide_app();
        let near_z = 3.0;
        spawn_wall(&mut app, near_z);
        spawn_follow_cam(&mut app, 6.0);
        app.update();
        let got = cam_distance_from_pivot(&mut app);
        let want = pulled_camera_distance(6.0, Some(near_z));
        assert!(
            (got - want).abs() < 1e-3,
            "camera distance {got} left hit−margin {want}"
        );
    }

    /// A hit inside the floor stays on the floor instead of the pivot.
    #[test]
    fn cam_collide_system_floor_holds() {
        let mut app = collide_app();
        spawn_wall(&mut app, CAM_WALL_MARGIN * 0.5);
        spawn_follow_cam(&mut app, 6.0);
        app.update();
        let got = cam_distance_from_pivot(&mut app);
        assert!(
            (got - CAM_WALL_FLOOR).abs() < 1e-3,
            "floor did not hold, distance {got}"
        );
    }

    /// No mesh along the ray leaves the follow distance alone.
    #[test]
    fn cam_collide_system_miss_leaves_distance() {
        let mut app = collide_app();
        let distance = 6.0;
        spawn_follow_cam(&mut app, distance);
        app.update();
        let got = cam_distance_from_pivot(&mut app);
        assert!(
            (got - distance).abs() < 1e-4,
            "miss moved the camera to {got}"
        );
    }

    /// The presence body and its children are not walls, even when a mesh sits on the ray.
    #[test]
    fn cam_collide_system_ignores_presence_body() {
        let mut app = collide_app();
        let near_z = 3.0;
        let wall = spawn_wall(&mut app, near_z);
        let root = app.world_mut().spawn(HumanPresence).id();
        app.world_mut().entity_mut(wall).insert(ChildOf(root));
        let distance = 6.0;
        spawn_follow_cam(&mut app, distance);
        app.update();
        let got = cam_distance_from_pivot(&mut app);
        assert!(
            (got - distance).abs() < 1e-3,
            "presence body pulled the camera to {got}"
        );

        let stranger = Entity::PLACEHOLDER;
        let mut body = Vec::new();
        let world = app.world_mut();
        let mut stack = vec![root];
        while let Some(node) = stack.pop() {
            body.push(node);
            if let Some(kids) = world.get::<Children>(node) {
                stack.extend(kids.iter());
            }
        }
        assert!(body.contains(&root));
        assert!(body.contains(&wall));
        assert!(!follow_ray_keeps_entity(root, &body));
        assert!(!follow_ray_keeps_entity(wall, &body));
        assert!(follow_ray_keeps_entity(stranger, &body));
    }

    /// Title and other doors do not pull, so orbit on the way in stays put.
    #[test]
    fn cam_collide_skips_when_not_in_yard() {
        let mut app = collide_app();
        app.insert_resource(LaunchDoor::Title);
        spawn_wall(&mut app, 3.0);
        let distance = 6.0;
        spawn_follow_cam(&mut app, distance);
        app.update();
        let got = cam_distance_from_pivot(&mut app);
        assert!(
            (got - distance).abs() < 1e-4,
            "door other than InYard pulled the camera to {got}"
        );
    }

    /// CARD PT-COLLIDE-1 F1 — walking into a trunk stops at its radius on x/z; y untouched.
    #[test]
    fn pt_collide_walk_stops_at_trunk_radius() {
        let trunk = (Vec2::new(1.0, 2.0), 0.22);
        let mut pos = Vec3::new(1.0, 0.9, 1.0);
        (0..120).for_each(|_| { pos.z += 0.05; push_out_of_trunks(&mut pos, [trunk]); });
        assert!((pos.xz().distance(trunk.0) - trunk.1 - PLAYER_TRUNK_RADIUS).abs() < 1e-4, "{pos}");
        assert!(pos.z < trunk.0.y && pos.y == 0.9, "walked through or moved y: {pos}");
    }

    fn spawn_tree_part(app: &mut App, mesh: Mesh, at: Vec3, half: Vec3) -> Entity {
        let aabb = bevy::camera::primitives::Aabb::from_min_max(-half, half);
        let handle = app.world_mut().resource_mut::<Assets<Mesh>>().add(mesh);
        let (t, vis) = (Transform::from_translation(at), (InheritedVisibility::VISIBLE, ViewVisibility::VISIBLE));
        app.world_mut().spawn((Mesh3d(handle), t, GlobalTransform::from(t), aabb, vis)).id()
    }

    /// CARD PT-COLLIDE-1 F2 (a) / PT-CAM-TRUNK-1 T-c — pivot pressed on a marked yard trunk, lens
    /// behind it: the trunk fades to its own Blend clone, the distance holds, and moving away restores it.
    #[test]
    fn pt_collide_cam_pivot_beside_trunk() {
        let trunk = crate::living_ecology::YARD_TREE_SPOTS[0];
        let mut app = collide_app();
        app.init_resource::<Assets<StandardMaterial>>().init_resource::<TrunkFadeCache>();
        let mut stand = Vec3::new(trunk.x, STAND, trunk.z - 0.1);
        push_out_of_trunks(&mut stand, [(trunk.xz(), crate::living_ecology::YARD_TRUNK_R)]);
        app.world_mut().resource_mut::<SoftPresence>().position = stand;
        let e = spawn_tree_part(&mut app, Mesh::from(Cylinder::new(0.22, 2.4)), trunk, Vec3::new(0.22, 1.2, 0.22));
        let shared = app.world_mut().resource_mut::<Assets<StandardMaterial>>().add(StandardMaterial::default());
        app.world_mut().entity_mut(e).insert((CamTrunk, MeshMaterial3d(shared.clone())));
        spawn_follow_cam(&mut app, 4.0);
        app.update();
        let now = app.world().get::<MeshMaterial3d<StandardMaterial>>(e).unwrap().0.clone();
        let faded = app.world().resource::<Assets<StandardMaterial>>().get(&now).unwrap();
        assert!(now != shared && matches!(faded.alpha_mode, AlphaMode::Blend) && faded.base_color.alpha() <= 0.4);
        assert!((cam_distance_from_pivot(&mut app) - 4.0).abs() < 1e-3, "lens pulled into the trunk");
        app.world_mut().resource_mut::<SoftPresence>().position.x += 5.0;
        spawn_follow_cam(&mut app, 4.0);
        let mut cams = app.world_mut().query_filtered::<Entity, With<Camera3d>>();
        let old = cams.iter(app.world()).next().unwrap();
        app.world_mut().despawn(old);
        app.update();
        assert_eq!(app.world().get::<MeshMaterial3d<StandardMaterial>>(e).unwrap().0, shared);
    }

    /// FIND-PICKUP-2 FP2-C2 — through the real pull system: an ordinary mesh between the hero and the lens pulls it in (the rig is live);
    /// the same mesh marked CamSeeThrough (a loot glow pillar, a gem) leaves the camera where it was; a real wall behind it still pulls.
    #[test]
    fn fp2_c2_a_see_through_effect_between_hero_and_lens_does_not_pull_but_a_wall_behind_it_does() {
        let mut app = collide_app();
        let at = pivot_of(&app) + Vec3::Z * 1.5;
        let pillar = spawn_tree_part(&mut app, Mesh::from(Cylinder::new(0.3, 2.4)), at, Vec3::new(0.3, 1.2, 0.3));
        spawn_follow_cam(&mut app, 6.0);
        app.update();
        assert!(cam_distance_from_pivot(&mut app) < 2.0, "the rig is live: an ordinary mesh there pulls the lens in");
        let mut app = collide_app();
        let pillar2 = spawn_tree_part(&mut app, Mesh::from(Cylinder::new(0.3, 2.4)), at, Vec3::new(0.3, 1.2, 0.3));
        app.world_mut().entity_mut(pillar2).insert(CamSeeThrough);
        spawn_follow_cam(&mut app, 6.0);
        app.update();
        assert!((cam_distance_from_pivot(&mut app) - 6.0).abs() < 1e-4, "a loot glow pillar or gem (CamSeeThrough) leaves the camera where it was");
        spawn_wall(&mut app, 3.0);
        app.update();
        assert!((cam_distance_from_pivot(&mut app) - pulled_camera_distance(6.0, Some(3.0))).abs() < 1e-3, "a real wall behind it still pulls");
        let _ = pillar;
    }

    /// CARD PT-CAM-TRUNK-1 A1 — a wall behind a marked trunk still pulls to hit − margin.
    #[test]
    fn pt_cam_trunk_wall_behind_trunk_still_pulls() {
        let mut app = collide_app();
        let at = pivot_of(&app) + Vec3::Z * 1.5;
        let e = spawn_tree_part(&mut app, Mesh::from(Cylinder::new(0.22, 2.4)), at, Vec3::new(0.22, 1.2, 0.22));
        app.world_mut().entity_mut(e).insert(CamTrunk);
        spawn_wall(&mut app, 3.0);
        spawn_follow_cam(&mut app, 6.0);
        app.update();
        let want = pulled_camera_distance(6.0, Some(3.0));
        assert!((cam_distance_from_pivot(&mut app) - want).abs() < 1e-3);
    }

    /// CARD PT-COLLIDE-1 F2 — (b) lens inside a yard canopy cone (r 1.05).
    #[test]
    fn pt_collide_cam_lens_in_canopy() {
        let mut app = collide_app();
        let (canopy, half) = (pivot_of(&app) + Vec3::new(0.0, 0.3, 3.0), Vec3::new(1.05, 1.3, 1.05));
        spawn_tree_part(&mut app, Mesh::from(Cone { radius: 1.05, height: 2.6 }), canopy, half);
        spawn_follow_cam(&mut app, 3.0);
        app.update();
        let got = cam_distance_from_pivot(&mut app);
        assert!(got < 3.0 - 1.05 * 0.5, "lens stayed in the canopy at {got}");
    }

    fn preset_follow_app(inner: LocalSettings) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<ControlPreset>()
            .insert_resource(LocalSettingsState {
                inner,
                dirty: false,
            })
            .add_systems(Startup, seed_control_preset_from_settings)
            .add_systems(Update, sync_control_preset_from_settings);
        app
    }

    /// CARD CONTROLS-PRESETS-UI-1 — the resource follows LocalSettings at boot and on change.
    #[test]
    fn control_preset_resource_follows_settings() {
        let legacy = r#"{"schema":"powrush_settings_v1","look_sensitivity":1.0,"mute":false,"invert_y":false,"hide_slabs":false}"#;
        let old = LocalSettings::from_json(legacy).unwrap();
        assert_eq!(old.control_preset, "modern");
        let mut boot_old = preset_follow_app(old);
        boot_old.update();
        assert_eq!(
            *boot_old.world().resource::<ControlPreset>(),
            ControlPreset::Modern
        );

        let mut classic = LocalSettings::peace_defaults();
        classic.cycle_control_preset();
        let mut app = preset_follow_app(classic);
        app.update();
        assert_eq!(*app.world().resource::<ControlPreset>(), ControlPreset::Classic);
        app.world_mut()
            .resource_mut::<LocalSettingsState>()
            .inner
            .cycle_control_preset();
        app.update();
        assert_eq!(*app.world().resource::<ControlPreset>(), ControlPreset::Modern);
        app.world_mut()
            .resource_mut::<LocalSettingsState>()
            .inner
            .control_preset = "classic".into();
        app.update();
        assert_eq!(*app.world().resource::<ControlPreset>(), ControlPreset::Classic);
    }

    #[derive(Resource)]
    struct RealmWrite(Option<u8>);
    fn write_realm(write: Option<Res<RealmWrite>>, mut realm: ResMut<crate::living_practice_loop::SoftPlayerRealm>) {
        if let Some(write) = write { realm.current = write.0; }
    }

    #[test]
    fn wood_blocker_reads_the_doc_on_the_fixed_tick() {
        use bevy::time::TimeUpdateStrategy;
        use crate::wood_expedition::tests::{open_hub, tune_hub};
        let site = crate::wood_expedition::first_passing_site().unwrap();
        let stand = Vec3::new(site.x, STAND, site.y);
        let mut hub = open_hub();
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(Time::<Fixed>::from_hz(60.0))
            .insert_resource(TimeUpdateStrategy::FixedTimesteps(0))
            .init_resource::<SoftPresence>()
            .init_resource::<JumpLatch>()
            .init_resource::<LandingRecovery>()
            .init_resource::<PlayerInput>()
            .insert_resource(crate::hex_travel::HexTravelState { current: shared::hex_travel::PlaceId::Sanctuary })
            .insert_resource(crate::living_practice_loop::SoftPlayerRealm { current: Some(0) })
            .add_systems(PreUpdate, write_realm)
            .add_systems(FixedUpdate, apply_locomotion);
        let shove = |app: &mut App, steps: u32, at: Vec3| {
            app.insert_resource(TimeUpdateStrategy::FixedTimesteps(steps));
            let mut presence = app.world_mut().resource_mut::<SoftPresence>();
            presence.position = at;
            presence.velocity = Vec3::ZERO;
            app.update();
            app.update();
            app.world().resource::<SoftPresence>().position
        };
        tune_hub(&mut hub, false, false, false, false);
        app.insert_resource(hub);
        assert_eq!(shove(&mut app, 4, stand), stand, "unbooted");
        tune_hub(app.world_mut().resource_mut::<crate::wood_expedition::WoodHub>().into_inner(), true, true, false, false);
        assert_eq!(shove(&mut app, 4, stand), stand, "inert");
        tune_hub(app.world_mut().resource_mut::<crate::wood_expedition::WoodHub>().into_inner(), true, false, true, false);
        let contact = 0.11 + PLAYER_TRUNK_RADIUS;
        let kept = shove(&mut app, 4, stand);
        assert!((kept.xz().distance(site) - contact).abs() < 1e-3, "conflict keeps the accepted trunk {kept}");
        tune_hub(app.world_mut().resource_mut::<crate::wood_expedition::WoodHub>().into_inner(), true, false, false, true);
        assert_eq!(shove(&mut app, 4, stand), stand, "depleted");
        tune_hub(app.world_mut().resource_mut::<crate::wood_expedition::WoodHub>().into_inner(), true, false, false, false);
        app.world_mut().resource_mut::<crate::living_practice_loop::SoftPlayerRealm>().current = Some(4);
        assert_eq!(shove(&mut app, 4, stand), stand, "hidden");
        app.world_mut().resource_mut::<crate::hex_travel::HexTravelState>().current = shared::hex_travel::PlaceId::Heartwood;
        app.world_mut().resource_mut::<crate::living_practice_loop::SoftPlayerRealm>().current = Some(0);
        assert_eq!(shove(&mut app, 4, stand), stand, "other place");
        app.world_mut().resource_mut::<crate::hex_travel::HexTravelState>().current = shared::hex_travel::PlaceId::Sanctuary;
        assert_eq!(shove(&mut app, 0, stand), stand, "zero ticks");
        let pushed = shove(&mut app, 8, stand);
        assert!((contact - 0.41).abs() < 1e-5 && (pushed.xz().distance(site) - contact).abs() < 1e-3, "{pushed}");
        assert_eq!(pushed.y, STAND);
        assert_eq!(app.world_mut().query::<&crate::wood_expedition::OwnedTree>().iter(app.world()).count(), 0);
        app.insert_resource(RealmWrite(Some(4)));
        app.world_mut().resource_mut::<crate::living_practice_loop::SoftPlayerRealm>().current = Some(0);
        assert_eq!(shove(&mut app, 4, stand), stand, "preupdate hides before the tick");
        app.insert_resource(RealmWrite(Some(0)));
        app.world_mut().resource_mut::<crate::living_practice_loop::SoftPlayerRealm>().current = Some(4);
        let back = shove(&mut app, 4, stand);
        assert!((back.xz().distance(site) - 0.41).abs() < 1e-3, "preupdate shows before the tick {back}");
        app.world_mut().resource_mut::<crate::wood_expedition::WoodHub>().shutdown();
    }

    fn rock_collide_1_app(realm: Option<u8>, spot: Vec3) -> App {
        use bevy::time::TimeUpdateStrategy;
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(Time::<Fixed>::from_hz(60.0))
            .insert_resource(TimeUpdateStrategy::FixedTimesteps(1))
            .init_resource::<SoftPresence>()
            .init_resource::<JumpLatch>()
            .init_resource::<LandingRecovery>()
            .init_resource::<PlayerInput>()
            .insert_resource(crate::living_practice_loop::SoftPlayerRealm { current: realm })
            .add_systems(PreUpdate, write_realm)
            .add_systems(FixedUpdate, apply_locomotion);
        app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(spot.x, STAND, spot.z + 2.0);
        app.world_mut().resource_mut::<PlayerInput>().movement = Vec2::Y;
        app
    }

    #[test]
    fn rock_collide_1_shown_rock_stops_walk_hidden_rock_does_not() {
        use crate::living_ecology::YARD_ROCK_SPOTS;
        let spot = YARD_ROCK_SPOTS[0];
        let rock = spot.xz();
        let mut shown = rock_collide_1_app(Some(4), spot);
        for _ in 0..150 { shown.update(); }
        let at = shown.world().resource::<SoftPresence>().position;
        assert!((rs_collider(spot, at.xz()).0 - 1.0).abs() < 1e-3 && at.z > rock.y && at.y == STAND, "Some(4) {at}");
        for realm in [None, Some(0), Some(2), Some(3)] {
            let mut hidden = rock_collide_1_app(realm, spot);
            for _ in 0..150 { hidden.update(); }
            let at = hidden.world().resource::<SoftPresence>().position;
            assert!(at.z < rock.y - 1.0, "{realm:?} {at}");
        }
        let mut app = rock_collide_1_app(Some(0), spot);
        let mut overlapped = false;
        for _ in 0..150 {
            app.update();
            let at = app.world().resource::<SoftPresence>().position;
            if rs_collider(spot, at.xz()).0 < 1.0 && at.z > rock.y {
                overlapped = true;
                break;
            }
        }
        assert!(overlapped, "never overlapped the hidden rock");
        app.insert_resource(RealmWrite(Some(4)));
        app.update();
        let at = app.world().resource::<SoftPresence>().position;
        assert!((rs_collider(spot, at.xz()).0 - 1.0).abs() < 1e-3 && at.z > rock.y && at.y == STAND, "first tick {at}");
    }

    #[test]
    fn move_feel_m8_push_out_clears_normal_velocity() {
        use crate::living_ecology::{YARD_ROCK_SPOTS, YARD_TREE_SPOTS, YARD_TRUNK_R};
        let cases = [(Some(4u8), Some(0u8), YARD_ROCK_SPOTS[0], None), (Some(0u8), Some(4u8), YARD_TREE_SPOTS[0], Some(YARD_TRUNK_R))];
        for (shown, hidden, spot, trunk) in cases {
            let center = spot.xz();
            let read = |at: Vec2| trunk.map(|r| ((at - center).length() / (r + PLAYER_TRUNK_RADIUS), (at - center).normalize())).unwrap_or_else(|| rs_collider(spot, at));
            let start = match trunk {
                Some(r) => center + Vec2::X * (r + PLAYER_TRUNK_RADIUS + 0.02),
                None => {
                    let (u, _) = rs_axes(spot);
                    center + u * (0.42 * 1.4 + PLAYER_TRUNK_RADIUS + 0.02)
                }
            };
            let reach = trunk.map_or(1.0, |r| r + PLAYER_TRUNK_RADIUS);
            let approach = trunk.map_or_else(|| {
                let (u, _) = rs_axes(spot);
                Vec3::new(-u.x * 4.5, 0.0, -u.y * 4.5)
            }, |_| Vec3::new(-4.5, 0.0, 2.5));
            let run = |realm: Option<u8>, steps: usize| {
                let mut app = mf_fresh();
                app.insert_resource(crate::living_practice_loop::SoftPlayerRealm { current: realm });
                let mut p = app.world_mut().resource_mut::<SoftPresence>();
                (p.position, p.velocity, p.grounded) = (Vec3::new(start.x, STAND, start.y), approach, true);
                (p.prev_tick, p.curr_tick) = (Some(p.position), Some(p.position));
                drop(p);
                mf_stick(&mut app, 0.0, 0.0, false);
                for _ in 0..steps { jb_step(&mut app); }
                let p = app.world().resource::<SoftPresence>();
                (p.position.xz(), mf_horiz(&app))
            };
            let mut hit = None;
            for step in 1..=20 {
                let (at, vel) = run(shown, step);
                let (k, n) = read(at);
                if trunk.is_some() {
                    if (at - center).length() <= reach + 1e-4 { hit = Some((step, n, vel)); break; }
                } else if k <= 1.0 + 1e-4 {
                    hit = Some((step, n, vel));
                    break;
                }
            }
            let (step, n_out, vel) = hit.expect("no contact");
            assert!(vel.dot(-n_out) <= 1e-4, "inward {} at {center:?}", vel.dot(-n_out));
            let tangent = Vec2::new(-n_out.y, n_out.x);
            let (_, after) = run(shown, step + 2);
            let (_, ctrl) = run(hidden, step + 2);
            assert!(after.dot(tangent).abs() <= ctrl.dot(tangent).abs() + 1e-4, "tangent drift at {center:?}");
        }
    }

    #[test]
    fn yard_edge_1_walk_off_held_inside_plate() {
        let court = crate::terrain::COURT_RADIUS - PLAYER_TRUNK_RADIUS;
        let outer = crate::terrain::SHELF_OUTER[crate::terrain::SHELF_COUNT - 1] - PLAYER_TRUNK_RADIUS;
        let faces = [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0), (1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)];
        for sprint in [false, true] {
            for (sx, sz) in faces {
                let out = Vec2::new(sx, sz);
                let start = out.normalize() * (court - 3.0);
                assert!(start.length() <= court + 1e-4);
                let mut app = mf_fresh();
                let mut p = app.world_mut().resource_mut::<SoftPresence>();
                p.position = Vec3::new(start.x, STAND, start.y);
                (p.prev_tick, p.curr_tick) = (Some(p.position), Some(p.position));
                drop(p);
                mf_stick(&mut app, sx, -sz, sprint);
                let mut crossed = false;
                for tick in 0..240 {
                    jb_step(&mut app);
                    let at = app.world().resource::<SoftPresence>().position;
                    let r = at.xz().length();
                    assert!(r <= outer + 1e-4, "out={out} tick={tick}");
                    let hip = tg_hip_y(at.x, at.z);
                    if r <= court + 1e-4 {
                        assert!((at.y - STAND).abs() < 0.02);
                    } else if app.world().resource::<SoftPresence>().grounded {
                        assert!((at.y - hip).abs() < 0.02);
                    }
                    crossed |= r > court + 0.5;
                }
                let p = app.world().resource::<SoftPresence>();
                assert!(crossed && p.position.xz().length() > court + 0.5 && p.grounded
                    && (p.position.y - tg_hip_y(p.position.x, p.position.z)).abs() < 0.02);
            }
        }
    }

    #[test]
    fn yard_edge_1_sprint_jump_held_inside_plate() {
        let court = crate::terrain::COURT_RADIUS - PLAYER_TRUNK_RADIUS;
        let outer = crate::terrain::SHELF_OUTER[crate::terrain::SHELF_COUNT - 1] - PLAYER_TRUNK_RADIUS;
        for (sx, sz) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0), (1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
            let out = Vec2::new(sx, sz);
            let start = out.normalize() * (court - 2.5);
            assert!(start.length() <= court + 1e-4);
            let mut app = mf_fresh();
            let mut p = app.world_mut().resource_mut::<SoftPresence>();
            p.position = Vec3::new(start.x, STAND, start.y);
            (p.prev_tick, p.curr_tick) = (Some(p.position), Some(p.position));
            drop(p);
            mf_stick(&mut app, sx, -sz, true);
            let (mut air_edge, mut landed) = (false, false);
            for tick in 0..120 {
                app.world_mut().resource_mut::<JumpLatch>().pending |= tick == 16;
                jb_step(&mut app);
                let p = app.world().resource::<SoftPresence>();
                let (at, vel, grounded) = (p.position, mf_horiz(&app), p.grounded);
                let r = at.xz().length();
                let row = format!("out={out} tick={tick} at={at} vel={vel} grounded={grounded}");
                assert!(r <= outer + 1e-4, "past outer shelf bound {row}");
                air_edge |= !grounded && r > court + 0.25;
                if tick > 16 && grounded {
                    let hip = tg_hip_y(at.x, at.z);
                    assert!((at.y - hip).abs() < 0.02, "landing hip {row}");
                    if r <= court + 1e-4 {
                        assert!(vel.dot(out.normalize()) <= 1e-4, "court landing outward {} {row}", vel.dot(out.normalize()));
                    }
                    landed = true;
                    break;
                }
            }
            let p = app.world().resource::<SoftPresence>();
            assert!(air_edge && landed && p.position.xz().length() > court + 0.5
                && (p.position.y - tg_hip_y(p.position.x, p.position.z)).abs() < 0.02);
        }
    }

    /// CARD PLATE-EDGE-CUE-1 P4 — live-constant guard: the real-step jump peak (feet rise) clears
    /// under the rim rail top, and the rail top stays under every realm's follow look point.
    #[test]
    fn plate_edge_p4_jump_peak_under_rail_under_follow_look() {
        let top = crate::climate_plane::PLATE_EDGE_TOP;
        let look = [None, Some(0), Some(1), Some(2), Some(3), Some(4)]
            .map(|realm| STAND + follow_look_height_for_realm(realm)).into_iter().fold(f32::MAX, f32::min);
        for sprint in [false, true] {
            let mut app = mf_fresh();
            mf_stick(&mut app, 1.0, 0.0, sprint);
            app.world_mut().resource_mut::<JumpLatch>().pending = true;
            let mut peak = 0.0f32;
            for _ in 0..90 {
                jb_step(&mut app);
                let p = app.world().resource::<SoftPresence>();
                peak = peak.max(p.position.y - STAND);
                if p.grounded { break; }
            }
            assert!(peak > 1.0 && peak < top && top < look, "sprint={sprint} peak {peak} top {top} look {look}");
        }
        assert!(CAM_PITCH_MIN > 0.0, "camera never looks up from under the rail");
    }

    fn rs_axes(spot: Vec3) -> (Vec2, Vec2) {
        let (s, c) = crate::living_ecology::yard_prop_yaw(spot.x, spot.z).sin_cos();
        (Vec2::new(c, -s), Vec2::new(s, c))
    }
    fn rs_collider(spot: Vec3, at: Vec2) -> (f32, Vec2) {
        let ((u, w), off) = (rs_axes(spot), at - spot.xz());
        let ab = Vec2::new(0.42 * 1.4, 0.42 * 1.1) + PLAYER_TRUNK_RADIUS;
        let l = Vec2::new(off.dot(u), off.dot(w)) / ab;
        (l.length(), (u * (l.x / ab.x) + w * (l.y / ab.y)).normalize())
    }
    fn rs_gap(spot: Vec3, at: Vec3) -> f32 {
        let ((u, w), off) = (rs_axes(spot), at.xz() - spot.xz());
        let (p, ab) = (Vec2::new(off.dot(u), off.dot(w)).abs(), Vec2::new(0.42 * 1.4, 0.42 * 1.1));
        let d = (0..=1024).map(|i| (ab * Vec2::from_angle(i as f32 / 1024.0 * FRAC_PI_2) - p).length()).fold(f32::MAX, f32::min);
        if (p / ab).length_squared() < 1.0 { -d - PLAYER_TRUNK_RADIUS } else { d - PLAYER_TRUNK_RADIUS }
    }

    #[test]
    fn rock_shape_1_rs1_contact_on_both_axes_and_diagonal() {
        for spot in crate::living_ecology::YARD_ROCK_SPOTS {
            let (u, w) = rs_axes(spot);
            for (name, dir) in [("long", u), ("short", w), ("45deg", (u + w).normalize())] {
                let dir = if crate::living_ecology::YARD_CRYSTAL_SPOTS.iter().any(|c| (c.xz() - spot.xz()).dot(dir) > 0.0 && (c.xz() - spot.xz()).perp_dot(dir).abs() < 0.5) { -dir } else { dir }; // CRYSTAL-SOLID-1: mirrored side when a spire is in the approach
                let mut app = rock_collide_1_app(Some(4), spot);
                let s = spot.xz() + dir * 2.5;
                app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(s.x, STAND, s.y);
                mf_stick(&mut app, -dir.x, dir.y, false);
                for _ in 0..150 { app.update(); }
                let at = app.world().resource::<SoftPresence>().position;
                assert!(rs_gap(spot, at).abs() <= 0.05 && at.y == STAND, "{name} {spot} {at}");
            }
        }
    }

    #[test]
    fn rock_shape_1_rs2_jump_at_apex_passes_over() {
        let top = 0.48712f32;
        for spot in crate::living_ecology::YARD_ROCK_SPOTS {
            let (u, w) = rs_axes(spot);
            for dir in [u, w] {
                let mut app = mf_fresh();
                app.insert_resource(crate::living_practice_loop::SoftPlayerRealm { current: Some(4) });
                let c = spot.xz() + crate::living_ecology::YARD_CRYSTAL_SPOTS.map(|k| ((k.xz() - spot.xz()).perp_dot(dir), (k.xz() - spot.xz()).dot(dir))).into_iter().filter(|(p, a)| p.abs() < 0.5 && a.abs() < 2.6).fold(Vec2::ZERO, |o, (p, _)| o + dir.perp() * (p.signum() * 0.5 - p)); // CRYSTAL-SOLID-1: line shifted clear of a spire
                let s = c + dir * (23.0 * 5.4 / 60.0);
                let mut p = app.world_mut().resource_mut::<SoftPresence>();
                p.position = Vec3::new(s.x, STAND, s.y);
                (p.prev_tick, p.curr_tick) = (Some(p.position), Some(p.position));
                drop(p);
                mf_stick(&mut app, -dir.x, dir.y, true);
                app.world_mut().resource_mut::<JumpLatch>().pending = true;
                let mut apex = Vec3::ZERO;
                for _ in 1..=90 {
                    jb_step(&mut app);
                    let p = app.world().resource::<SoftPresence>();
                    let feet = p.position.y - STAND + silhouette().feet;
                    if !p.grounded && feet >= top {
                        assert!((mf_horiz(&app) + dir * 5.4).length() < 1e-4, "{spot} feet {feet} pushed {:?}", mf_horiz(&app));
                    }
                    if p.position.y > apex.y { apex = p.position; }
                    if p.grounded { break; }
                }
                assert!(apex.y - STAND + silhouette().feet > top && apex.xz().distance(c) < 0.1, "{spot} {apex}");
            }
        }
    }

    #[test]
    fn rock_shape_1_rs3_grounded_walk_still_stopped() {
        for spot in crate::living_ecology::YARD_ROCK_SPOTS {
            let (_, w) = rs_axes(spot);
            for dir in [w, -w] {
                let mut app = rock_collide_1_app(Some(1), spot);
                let s = spot.xz() + dir * 2.5;
                app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(s.x, STAND, s.y);
                mf_stick(&mut app, -dir.x, dir.y, true);
                for _ in 0..120 { app.update(); }
                let at = app.world().resource::<SoftPresence>().position;
                assert!(at.y == STAND && rs_gap(spot, at).abs() <= 0.05, "{spot} {at}");
            }
        }
    }

    // HOMELAND-PILOT-1 — real locomotion: the beacon base and each gate pylon stop the walk at their disc; the road through the gate does not.
    #[test]
    fn hp13_the_beacon_base_and_gate_pylons_stop_the_walk_and_the_road_stays_open() {
        use crate::homeland::{solid_discs, HomelandSolids, BEACON_SOLID_R, BEACON_SPOT, GATE_SPOT, PYLON_OFFSET, PYLON_SOLID_R};
        let end = |solid: bool, from: Vec2, dir: Vec2| {
            let mut app = rock_collide_1_app(None, Vec3::ZERO);
            app.init_resource::<HomelandSolids>();
            if solid { app.world_mut().resource_mut::<HomelandSolids>().0 = solid_discs().to_vec(); }
            sp_walk(&mut app, from, dir, 120)[119].xz()
        };
        let beacon = Vec2::from(BEACON_SPOT);
        let [gx, gz] = GATE_SPOT;
        for (centre, r) in [(beacon, BEACON_SOLID_R), (Vec2::new(gx, gz - PYLON_OFFSET), PYLON_SOLID_R), (Vec2::new(gx, gz + PYLON_OFFSET), PYLON_SOLID_R)] {
            let from = centre + Vec2::new(2.0, 0.0);
            let stopped = end(true, from, Vec2::NEG_X);
            assert!((stopped.distance(centre) - r - PLAYER_TRUNK_RADIUS).abs() <= 0.03 && stopped.x > centre.x, "stops at the disc {centre}: {stopped}");
            assert!(end(false, from, Vec2::NEG_X).x < centre.x - 0.2, "with no solid the same walk goes through {centre}");
        }
        let through = end(true, Vec2::new(gx - 2.0, gz), Vec2::X);
        assert!(through.x > gx + 1.0 && (through.y - gz).abs() < 0.05, "the road runs through the gate: {through}");
    }

    // CARD CRYSTAL-SOLID-1 — real locomotion plus the spawned ecology under dress_for_climate. The four spires as (spot,
    // visible, axis away from the nearest yard rock), by x. `sp_walk` holds the stick along `dir`, one position per fixed tick.
    fn sp_app(realm: Option<u8>) -> (App, Vec<(Vec3, bool, Vec2)>) {
        use crate::living_ecology::{EcologyProp, PropKind, YARD_ROCK_SPOTS};
        let mut app = rock_collide_1_app(realm, Vec3::ZERO);
        app.add_plugins(AssetPlugin::default()).init_asset::<Image>().init_asset::<Mesh>().init_asset::<StandardMaterial>().init_asset::<crate::painterly_shader::PainterlyMaterial>().init_resource::<crate::world_answer::WorldAnswer>().add_plugins(crate::living_ecology::LivingEcologyPlugin).update();
        let ids: Vec<Entity> = app.world_mut().query_filtered::<Entity, With<EcologyProp>>().iter(app.world()).collect();
        for e in ids { app.world_mut().entity_mut(e).insert(Visibility::Inherited); } app.update();
        let away = |s: Vec3| YARD_ROCK_SPOTS.map(|r| s.xz() - r.xz()).into_iter().min_by(|a, b| a.length().total_cmp(&b.length())).unwrap().normalize();
        let mut spires: Vec<_> = app.world_mut().query::<(&EcologyProp, &Transform, &Visibility)>().iter(app.world()).filter(|p| p.0.kind == PropKind::Crystal).map(|(_, t, v)| (t.translation, *v == Visibility::Visible, away(t.translation))).collect();
        spires.sort_by(|a, b| a.0.x.total_cmp(&b.0.x)); assert_eq!(spires.len(), 4); (app, spires)
    }
    fn sp_walk(app: &mut App, from: Vec2, dir: Vec2, ticks: usize) -> Vec<Vec3> {
        app.world_mut().resource_mut::<SoftPresence>().position = Vec3::new(from.x, STAND, from.y); mf_stick(app, dir.x, -dir.y, false);
        (0..ticks).map(|_| { app.update(); app.world().resource::<SoftPresence>().position }).collect()
    }
    #[test]
    fn crystal_solid_1_r1_walk_stops_at_each_spire_in_realm_1_and_4() {
        for (realm, (mut app, spires)) in [Some(1), Some(4)].map(|r| (r, sp_app(r))) {
            for (spot, _, dir) in spires { let at = sp_walk(&mut app, spot.xz() + dir * 2.0, -dir, 90)[89]; assert!((at.xz().distance(spot.xz()) - 0.16 - PLAYER_TRUNK_RADIUS).abs() <= 0.02 && (at.xz() - spot.xz()).dot(dir) > 0.0, "{realm:?} {spot} {at}"); }
        }
    }
    #[test]
    fn crystal_solid_1_r2_walk_passes_through_spire_spots_in_realms_none_0_2_3() {
        for (realm, (mut app, spires)) in [None, Some(0), Some(2), Some(3)].map(|r| (r, sp_app(r))) {
            for (spot, _, dir) in spires { let at = sp_walk(&mut app, spot.xz() + dir * 2.0, -dir, 90)[89]; assert!((at.xz() - spot.xz()).dot(dir) < -1.0, "{realm:?} {spot} {at}"); }
        }
    }
    #[test]
    fn crystal_solid_1_r3_spire_visible_equals_solid_every_realm() {
        for (realm, (mut app, spires)) in [None, Some(0), Some(1), Some(2), Some(3), Some(4)].map(|r| (r, sp_app(r))) {
            for (spot, visible, dir) in spires { let at = sp_walk(&mut app, spot.xz() + dir * 0.4, Vec2::ZERO, 1)[0]; assert_eq!(at.xz().distance(spot.xz()) >= 0.16 + PLAYER_TRUNK_RADIUS - 0.005, visible, "{realm:?} {spot} {at}"); }
        }
    }
    /// R6 (7068905925, 7068990896, 7069041675): each rock-to-spire crease, both sides, stick at the crease point 0.36 m off the spire. From contact
    /// (both push): rest in 60 ticks, held 0.5 mm 10 more; per axis <= 2 sign flips in ticks 0-10, none after; spire overlap 0; rock <= 0.045, <= 0.025 at rest.
    #[test]
    fn crystal_solid_1_r6_rock_spire_creases_settle_within_60_ticks() {
        for (realm, (mut app, spires)) in [Some(1), Some(4)].map(|r| (r, sp_app(r))) {
            let creases: Vec<_> = spires.iter().flat_map(|s| crate::living_ecology::YARD_ROCK_SPOTS.map(|r| (s.0, r))).filter(|(s, r)| s.xz().distance(r.xz()) < 1.5).collect();
            assert_eq!(creases.len(), 2, "{realm:?}");
            for ((spot, rock), side) in creases.into_iter().flat_map(|(s, r)| [1.0, -1.0].map(|k| ((s, r), (s.xz() - r.xz()).perp().normalize() * k))) {
                let (k, rk, sp) = (spot.xz() + (rock.xz() - spot.xz()).normalize() * 0.36, |a: &Vec3| -rs_gap(rock, *a), |a: &Vec3| 0.16 + PLAYER_TRUNK_RADIUS - a.xz().distance(spot.xz()));
                let mut path = vec![(k + side * 1.5).extend(STAND).xzy()];
                for _ in 0..140 { let at = path.last().unwrap().xz(); path.extend(sp_walk(&mut app, at, (k - at).normalize_or_zero(), 1)); }
                let c = path.iter().position(|a| sp(a) >= -0.001 && rk(a) >= -0.005).unwrap();
                let rest = (c..path.len() - 10).find(|&t| path[t..=t + 10].iter().all(|p| p.distance(path[t]) <= 0.0005)).unwrap();
                let flips = |r: std::ops::Range<usize>, i: usize| path[r].windows(2).map(|w| (w[1] - w[0])[i]).filter(|d| d.abs() > 1e-5).collect::<Vec<_>>().windows(2).filter(|s| s[0].signum() != s[1].signum()).count();
                assert!(rest <= c + 60 && [0, 2].iter().all(|&i| flips(c..c + 11, i) <= 2 && flips(c + 10..rest + 11, i) == 0), "{realm:?} {spot} {side} contact t{c} rest t{rest}");
                assert!(path.iter().all(|a| a.is_finite() && sp(a) <= 1e-4 && rk(a) <= 0.045) && path[rest..=rest + 10].iter().all(|a| rk(a) <= 0.025), "{realm:?} {spot} {side} overlap");
            }
        }
    }

    fn tg_hip_y(x: f32, z: f32) -> f32 {
        STAND + crate::terrain::shelf_offset(x, z)
    }

    fn moat_edge_hold(x0: f32, stick: Vec2, ring: f32, into: Vec2) {
        let hip = tg_hip_y(x0, 0.0);
        let mut app = mf_fresh();
        let mut p = app.world_mut().resource_mut::<SoftPresence>();
        (p.position, p.velocity, p.grounded) = (Vec3::new(x0, hip, 0.0), Vec3::ZERO, true);
        (p.prev_tick, p.curr_tick) = (Some(p.position), Some(p.position));
        drop(p);
        mf_stick(&mut app, stick.x, stick.y, true);
        for tick in 0..60 {
            jb_step(&mut app);
            let p = app.world().resource::<SoftPresence>();
            assert!((p.position.x - ring).abs() < 0.01 && mf_horiz(&app).dot(into) <= 1e-4, "tick={tick}");
        }
    }

    #[test]
    fn terrain_ground_1_tg1_wall_lifted_shelf_one_spawn() {
        let x = 45.0f32;
        let hip = tg_hip_y(x, 0.0);
        let mut app = mf_fresh();
        {
            let mut p = app.world_mut().resource_mut::<SoftPresence>();
            (p.position, p.velocity, p.grounded) = (Vec3::new(x, STAND, 0.0), Vec3::ZERO, true);
            (p.prev_tick, p.curr_tick) = (Some(p.position), Some(p.position));
        }
        mf_stick(&mut app, 0.0, 0.0, false);
        jb_step(&mut app);
        let p = app.world().resource::<SoftPresence>();
        let bound = crate::terrain::PLAY_HALF - PLAYER_TRUNK_RADIUS;
        assert!((p.position.x - bound).abs() > 0.5, "old plate wall at {}", p.position.x);
        assert!((p.position.x - x).abs() < 0.05, "x moved {}", p.position.x);
        assert!(p.position.z.abs() < 0.05, "z moved {}", p.position.z);
        assert!((p.position.y - hip).abs() < 0.01, "y {:?} want hip {hip}", p.position.y);
        assert!(p.grounded);
        assert_eq!(p.velocity.y, 0.0);
    }

    #[test]
    fn terrain_ground_1_moat_ac_edge_hold_no_jitter() {
        use crate::water::{BATH_INNER, BATH_OUTER};
        moat_edge_hold(BATH_INNER - PLAYER_TRUNK_RADIUS, Vec2::X, BATH_INNER - PLAYER_TRUNK_RADIUS, Vec2::X);
        moat_edge_hold(BATH_OUTER + PLAYER_TRUNK_RADIUS, Vec2::new(-1.0, 0.0), BATH_OUTER + PLAYER_TRUNK_RADIUS, Vec2::new(-1.0, 0.0));
    }

    #[test]
    fn terrain_ground_1_moat_b_inside_stick_away_keeps_outward_vel() {
        use crate::water::{BATH_INNER, BATH_OUTER};
        let x0 = BATH_INNER + 4.0;
        let mut app = mf_fresh();
        let mut p = app.world_mut().resource_mut::<SoftPresence>();
        (p.position, p.velocity, p.grounded) = (Vec3::new(x0, tg_hip_y(x0, 0.0), 0.0), Vec3::ZERO, true);
        (p.prev_tick, p.curr_tick) = (Some(p.position), Some(p.position));
        drop(p);
        mf_stick(&mut app, -1.0, 0.0, true);
        jb_step(&mut app);
        let r = app.world().resource::<SoftPresence>().position.xz().length();
        assert!((r <= BATH_INNER - PLAYER_TRUNK_RADIUS + 0.05 || r >= BATH_OUTER + PLAYER_TRUNK_RADIUS - 0.05) && mf_horiz(&app).x < -1e-4);
    }

    #[test]
    fn terrain_ground_1_tg2_walk_off_first_riser_falls_to_shelf_one() {
        let start_r = crate::terrain::COURT_RADIUS - 2.0;
        let mut app = mf_fresh();
        {
            let mut p = app.world_mut().resource_mut::<SoftPresence>();
            (p.position, p.velocity, p.grounded) =
                (Vec3::new(start_r, STAND, 0.0), Vec3::ZERO, true);
            (p.prev_tick, p.curr_tick) = (Some(p.position), Some(p.position));
        }
        mf_stick(&mut app, 1.0, 0.0, false);
        let mut landed_shelf_one = false;
        for tick in 0..240 {
            jb_step(&mut app);
            let p = app.world().resource::<SoftPresence>();
            let hip = tg_hip_y(p.position.x, p.position.z);
            if p.grounded && p.position.x > crate::terrain::COURT_RADIUS + 0.5 {
                assert!((p.position.y - hip).abs() < 0.01, "tick={tick} y={} hip={hip}", p.position.y);
                assert!(p.velocity.y.abs() < 1e-4, "tick={tick} vy={}", p.velocity.y);
                landed_shelf_one = true;
                break;
            }
        }
        assert!(landed_shelf_one, "never landed on shelf 1 past the court riser");
    }

    #[test]
    fn terrain_ground_1_tg3_riser_lip_blocks_jump_does_not_clear() {
        let x = 43.0f32;
        let hip = tg_hip_y(x, 0.0);
        let mut app = mf_fresh();
        {
            let mut p = app.world_mut().resource_mut::<SoftPresence>();
            (p.position, p.velocity, p.grounded) = (Vec3::new(x, hip, 0.0), Vec3::ZERO, true);
            (p.prev_tick, p.curr_tick) = (Some(p.position), Some(p.position));
        }
        mf_stick(&mut app, -1.0, 0.0, false);
        let lip = crate::terrain::COURT_RADIUS + PLAYER_TRUNK_RADIUS;
        let mut met_lip = false;
        for _ in 0..180 {
            jb_step(&mut app);
            let p = app.world().resource::<SoftPresence>();
            let r = p.position.xz().length();
            if (r - lip).abs() <= 0.06 {
                met_lip = true;
                assert!(
                    (r - crate::terrain::COURT_RADIUS).abs() <= PLAYER_TRUNK_RADIUS + 0.05,
                    "lip contact r={r}"
                );
            }
        }
        assert!(met_lip, "never met the first riser lip");
        let mut app = mf_fresh();
        {
            let mut p = app.world_mut().resource_mut::<SoftPresence>();
            (p.position, p.grounded) = (Vec3::new(x, hip, 0.0), true);
            (p.prev_tick, p.curr_tick) = (Some(p.position), Some(p.position));
        }
        mf_stick(&mut app, -1.0, 0.0, false);
        app.world_mut().resource_mut::<JumpLatch>().pending = true;
        let foot_clear =
            crate::terrain::SHELF_Y[0] - crate::terrain::PLAY_FLOOR_Y + silhouette().feet;
        let mut max_feet = f32::MIN;
        for _ in 0..90 {
            jb_step(&mut app);
            let p = app.world().resource::<SoftPresence>();
            max_feet = max_feet.max(p.position.y - STAND + silhouette().feet);
            if p.grounded {
                break;
            }
        }
        assert!(max_feet < foot_clear, "jump put feet on upper tread {max_feet} >= {foot_clear}");
    }

    #[test]
    fn terrain_ground_1_tg4_jump_apex_under_first_riser() {
        let first_riser = crate::terrain::SHELF_Y[0] - crate::terrain::SHELF_Y[1];
        let feet_rise = first_riser - (silhouette().feet - crate::terrain::PLAY_FLOOR_Y);
        let analytic = JUMP * JUMP / (2.0 * GRAVITY);
        let discrete = 1.27267f32;
        assert!((first_riser - 1.38).abs() < 1e-3);
        assert!(discrete < first_riser);
        assert!(discrete < feet_rise);
        assert!(analytic < feet_rise);
    }

    #[test]
    fn terrain_ground_1_tg_rs_yard_rocks_on_shelf_zero() {
        use crate::living_ecology::{YARD_ROCK_MESH_R, YARD_ROCK_SCALE, YARD_ROCK_SPOTS, YARD_ROCK_JITTER};
        let reach = YARD_ROCK_SCALE.x * YARD_ROCK_MESH_R + PLAYER_TRUNK_RADIUS;
        for spot in YARD_ROCK_SPOTS {
            assert_eq!(spot.y, 0.22);
            assert_eq!(crate::terrain::terrace_shelf(spot.x, spot.z), 0);
            assert!((tg_hip_y(spot.x, spot.z) - STAND).abs() < 1e-6, "{spot}");
            let r = spot.xz().length();
            assert!(r + reach < crate::terrain::COURT_RADIUS);
        }
        let top = 0.22 + YARD_ROCK_MESH_R * YARD_ROCK_SCALE.y * (1.0 + YARD_ROCK_JITTER);
        assert!(silhouette().feet < top);
    }

    // CARD CAMERA-UX-1a — K close-up on the real HumanPresencePlugin schedule.
    // Behaviour only: pivot-to-eye distance and FollowOrbit, no new symbols.
    fn cux_world(pre: impl FnOnce(&mut App)) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .set_error_handler(bevy::ecs::error::ignore)
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<LocalLookFeel>()
            .insert_resource(LocalFeedbackFeel::default())
            .insert_resource(LaunchDoor::InYard)
            .insert_resource(quiet_house(false))
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::from_secs_f64(1.0 / 60.0),
            ))
            .add_plugins(HumanPresencePlugin);
        pre(&mut app);
        app.world_mut()
            .spawn((Camera3d::default(), Transform::from_xyz(0.0, 8.0, 14.0)));
        settle_follow(&mut app);
        app
    }

    fn cux_tap_k(app: &mut App) {
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::KeyK);
        app.update();
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.release(KeyCode::KeyK);
        keys.clear();
    }

    /// Pivot-to-eye over today's orbit distance: 1.0 Walk, 0.55 CloseUp.
    fn cux_ratio(app: &mut App) -> f32 {
        let pos = app.world().resource::<SoftPresence>().position;
        let d = app.world().resource::<FollowOrbit>().distance;
        cam_translation(app).distance(pos) / d
    }

    fn cux_transform(app: &mut App) -> Transform {
        let mut q = app.world_mut().query::<(&Transform, &Camera3d)>();
        *q.iter(app.world()).next().expect("camera").0
    }

    #[test]
    fn cux1a_m1_walk_at_rest_matches_main_follow() {
        let mut real = cux_world(|_| {});
        let mut main = orbit_world(Some(LaunchDoor::InYard), Some(false));
        settle_follow(&mut main);
        let (a, b) = (cux_transform(&mut real), cux_transform(&mut main));
        assert_eq!(a.translation.to_array().map(f32::to_bits), b.translation.to_array().map(f32::to_bits));
        assert_eq!(a.rotation.to_array().map(f32::to_bits), b.rotation.to_array().map(f32::to_bits));
        assert!((cux_ratio(&mut real) - 1.0).abs() < 1e-3);
    }

    #[test]
    fn cux1a_m2_k_press_pulls_eye_to_0_55_and_keeps_orbit_distance() {
        let mut app = cux_world(|_| {});
        cux_tap_k(&mut app);
        settle_follow(&mut app);
        let r = cux_ratio(&mut app);
        assert!((r - 0.55).abs() < 1e-2, "close-up ratio {r}");
        assert_eq!(app.world().resource::<FollowOrbit>().distance, default_orbit_distance());
    }

    #[test]
    fn cux1a_m3_second_k_returns_to_walk() {
        let mut app = cux_world(|_| {});
        cux_tap_k(&mut app);
        settle_follow(&mut app);
        assert!((cux_ratio(&mut app) - 0.55).abs() < 1e-2, "first K is close-up");
        cux_tap_k(&mut app);
        settle_follow(&mut app);
        settle_follow(&mut app);
        let mut main = orbit_world(Some(LaunchDoor::InYard), Some(false));
        settle_follow(&mut main);
        let (a, b) = (cam_translation(&mut app), cam_translation(&mut main));
        assert!(a.distance(b) < 1e-3, "walk again {a:?} vs main {b:?}");
    }

    #[test]
    fn cux1a_m4_wheel_still_owns_orbit_distance_in_close_up() {
        let mut app = cux_world(|_| {});
        cux_tap_k(&mut app);
        {
            let mut scroll = app.world_mut().resource_mut::<AccumulatedMouseScroll>();
            scroll.unit = MouseScrollUnit::Line;
            scroll.delta = Vec2::new(0.0, 1.0);
        }
        app.update();
        app.world_mut().resource_mut::<AccumulatedMouseScroll>().delta = Vec2::ZERO;
        let d = app.world().resource::<FollowOrbit>().distance;
        assert!((d - (default_orbit_distance() - ORBIT_DIST_PER_LINE)).abs() < 1e-4, "wheel distance {d}");
        settle_follow(&mut app);
        let r = cux_ratio(&mut app);
        assert!((r - 0.55).abs() < 1e-2, "close-up follows the wheel, ratio {r}");
    }

    #[test]
    fn cux1a_m5_no_mode_change_without_k() {
        let mut app = cux_world(|_| {});
        for f in 0..120 {
            app.update();
            assert!((cux_ratio(&mut app) - 1.0).abs() < 1e-3, "walk frame {f}");
        }
        cux_tap_k(&mut app);
        settle_follow(&mut app);
        for f in 0..120 {
            app.update();
            assert!((cux_ratio(&mut app) - 0.55).abs() < 1e-2, "close-up frame {f}");
        }
    }

    #[test]
    fn cux1a_m6_k_bound_to_peace_action_does_not_toggle() {
        let mut inner = LocalSettings::default();
        inner.key_jump = PeaceKey::K;
        let mut app = cux_world(|app| {
            app.insert_resource(LocalSettingsState { inner, dirty: false });
        });
        cux_tap_k(&mut app);
        settle_follow(&mut app);
        assert!((cux_ratio(&mut app) - 1.0).abs() < 1e-3, "K is jump, no close-up");
        // Control: rebind jump away from K and the same tap toggles.
        app.world_mut().resource_mut::<LocalSettingsState>().inner.key_jump = LocalSettings::default().key_jump;
        cux_tap_k(&mut app);
        settle_follow(&mut app);
        assert!((cux_ratio(&mut app) - 0.55).abs() < 1e-2, "K free again toggles");
    }

    #[test]
    fn cux1a_m7_no_toggle_while_text_entry_settings_or_panel_open() {
        let blocks: [fn(&mut App); 5] = [
            |app| { app.insert_resource(quiet_house(true)); },
            |app| { app.insert_resource(LaunchDoor::NameHouse); },
            |app| { app.insert_resource(crate::title_screen::PersonaCreatorState { open: true, ..default() }); },
            |app| { let mut p = crate::hex_travel::PlacesPlate::default(); p.open = true; app.insert_resource(p); },
            |app| { let mut h = crate::hud_edit_mode::HudEditMode::default(); h.active = true; app.insert_resource(h); },
        ];
        for (i, block) in blocks.into_iter().enumerate() {
            let mut app = cux_world(block);
            let before = cam_translation(&mut app);
            cux_tap_k(&mut app);
            settle_follow(&mut app);
            assert!(cam_translation(&mut app).distance(before) < 1e-3, "block {i} toggled");
        }
    }

    // CARD CAMERA-UX-1b-0 — K acts only in the yard, on the ground.
    #[test]
    fn cux1b0_f1_k_on_title_or_house_dress_leaves_walk_into_yard() {
        for door in [LaunchDoor::Title, LaunchDoor::HouseDress] {
            let mut app = cux_world(|app| { app.insert_resource(door); });
            cux_tap_k(&mut app);
            assert_eq!(*app.world().resource::<CameraMode>(), CameraMode::Walk, "{door:?} K flipped the mode");
            app.insert_resource(LaunchDoor::InYard);
            settle_follow(&mut app);
            let mut yard = cux_world(|_| {});
            yard.update();
            settle_follow(&mut yard);
            let (a, b) = (cux_transform(&mut app), cux_transform(&mut yard));
            assert_eq!(a.translation.to_array().map(f32::to_bits), b.translation.to_array().map(f32::to_bits), "{door:?}");
            assert_eq!(a.rotation.to_array().map(f32::to_bits), b.rotation.to_array().map(f32::to_bits), "{door:?}");
        }
    }

    #[test]
    fn cux1b0_f2_k_while_lifted_leaves_mode_unchanged() {
        let lifted = sanctuary_yard_wake().y + AMBROSIAN_LIFT_DETECT + 1.0;
        for start_close_up in [false, true] {
            let mut app = cux_world(|_| {});
            if start_close_up {
                cux_tap_k(&mut app);
            }
            let want = *app.world().resource::<CameraMode>();
            app.world_mut().resource_mut::<SoftPresence>().position.y = lifted;
            assert!(presence_reads_ambrosian_lift(app.world().resource::<SoftPresence>().position));
            cux_tap_k(&mut app);
            assert_eq!(*app.world().resource::<CameraMode>(), want, "lifted K, start close-up {start_close_up}");
        }
    }

    // CARD CAMERA-UX-1b — K close-up offer on the CarePrompt line. Real FHE, HudLayout and
    // HumanPresence plugins; behaviour only (the rendered Text and root Visibility).
    const OFFER_TAIL: &str = "  ·  K look closer";

    fn offer_world(pre: impl FnOnce(&mut App)) -> App {
        use crate::first_harvest_epiphany::{FirstHarvestEpiphany, FirstHarvestEpiphanyPlugin};
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .set_error_handler(bevy::ecs::error::ignore)
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .add_plugins((FirstHarvestEpiphanyPlugin, crate::hud_presets::HudLayoutPlugin, crate::ui_font::UiFontPlugin, HumanPresencePlugin))
            .insert_resource(crate::hud_presets::ActiveHudPreset { id: Some(crate::hud_presets::HudPresetId::Classic) })
            .insert_resource(LaunchDoor::InYard)
            .insert_resource(quiet_house(false))
            .insert_resource(LocalSettingsState { inner: { let mut tips = LocalSettings::default(); tips.choose_gameplay_tips(true); tips }, dirty: false })
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<LocalLookFeel>()
            .insert_resource(LocalFeedbackFeel::default())
            .init_resource::<crate::first_session_guidance::FirstSessionGuidance>()
            .insert_resource(crate::mercy_harvest_nodes::NearbyMercyNode { distance: 1.0, in_range: true, nodes_exist: true, ..default() })
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(Duration::from_millis(100)));
        app.world_mut().resource_mut::<Time<Virtual>>().set_max_delta(Duration::from_secs(10));
        app.world_mut().resource_mut::<FirstHarvestEpiphany>().first_harvest_lived = true;
        pre(&mut app);
        app.update();
        app.update();
        app
    }

    fn offer_step(app: &mut App, secs: f64) {
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(secs)));
        app.update();
    }

    fn offer_at(app: &mut App, distance: f32) {
        let mut n = app.world_mut().resource_mut::<crate::mercy_harvest_nodes::NearbyMercyNode>();
        n.distance = distance;
        n.in_range = distance <= crate::mercy_harvest_nodes::HARVEST_REACH;
        offer_step(app, 0.1);
    }

    fn care_line(app: &mut App) -> String {
        let mut q = app.world_mut().query_filtered::<&Text, With<crate::first_harvest_epiphany::WorldCarePromptText>>();
        q.single(app.world()).expect("care text").as_str().to_string()
    }

    fn care_visible(app: &mut App) -> bool {
        let mut q = app.world_mut().query_filtered::<&Visibility, With<crate::first_harvest_epiphany::WorldCarePromptRoot>>();
        *q.single(app.world()).expect("care root") == Visibility::Visible
    }

    fn offered(app: &mut App) -> bool {
        care_line(app).ends_with(OFFER_TAIL)
    }

    /// TIPS-OPT-IN-1: fresh default hides the bottom-right care tip; opting in shows it.
    #[test]
    fn tips_opt_in_1_fresh_default_hides_care_tip_and_opt_in_shows_it() {
        let mut app = offer_world(|app| {
            app.world_mut().resource_mut::<LocalSettingsState>().inner.show_gameplay_tips = None;
        });
        assert!(!care_visible(&mut app), "fresh default hides the care tip");
        app.world_mut().resource_mut::<LocalSettingsState>().inner.choose_gameplay_tips(true);
        app.update();
        assert!(care_visible(&mut app), "opting in shows the care tip");
    }

    fn cux1b_o1_offer_suffix_visible_classic_in_yard() {
        let mut app = offer_world(|_| {});
        assert!(care_visible(&mut app), "CarePrompt root hidden");
        assert!(offered(&mut app), "no offer: {:?}", care_line(&mut app));
    }

    #[test]
    fn cux1b_o2_gated_visit_latches_until_walk_out() {
        let mut app = offer_world(|app| {
            app.world_mut().resource_mut::<crate::first_harvest_epiphany::FirstHarvestEpiphany>().first_harvest_lived = false;
        });
        assert!(!offered(&mut app), "gated offer");
        app.world_mut().resource_mut::<crate::first_harvest_epiphany::FirstHarvestEpiphany>().first_harvest_lived = true;
        offer_step(&mut app, 0.1);
        assert!(!offered(&mut app), "gate opened mid-visit");
        offer_at(&mut app, 3.4);
        offer_at(&mut app, 1.0);
        assert!(offered(&mut app), "next approach offers");
    }

    #[test]
    fn cux1b_o3_offer_shows_at_5_9_and_expires_by_6_1() {
        let mut app = offer_world(|app| {
            app.world_mut().resource_mut::<crate::mercy_harvest_nodes::NearbyMercyNode>().in_range = false;
            app.world_mut().resource_mut::<crate::mercy_harvest_nodes::NearbyMercyNode>().distance = 5.0;
        });
        offer_at(&mut app, 1.0);
        assert!(offered(&mut app), "armed");
        offer_step(&mut app, 5.9);
        assert!(offered(&mut app), "5.9 s");
        offer_step(&mut app, 0.2);
        assert!(!offered(&mut app), "6.1 s");
        assert!(care_visible(&mut app), "quiet expiry keeps the care line");
    }

    #[test]
    fn cux1b_o4_rearm_needs_reach_plus_pad() {
        let mut app = offer_world(|_| {});
        assert!(offered(&mut app));
        offer_step(&mut app, 6.1);
        offer_at(&mut app, 3.0);
        offer_at(&mut app, 1.0);
        assert!(!offered(&mut app), "3.0 m re-armed");
        offer_at(&mut app, 3.4);
        offer_at(&mut app, 1.0);
        assert!(offered(&mut app), "3.4 m did not re-arm");
    }

    #[test]
    fn cux1b_o5_real_k_spends_same_frame_blocked_k_does_not() {
        let mut app = offer_world(|_| {});
        app.insert_resource(quiet_house(true));
        cux_tap_k(&mut app);
        assert!(!app.world().resource::<CloseUpOffer>().spent, "blocked K spent the offer");
        assert_eq!(*app.world().resource::<CameraMode>(), CameraMode::Walk);
        app.insert_resource(quiet_house(false));
        offer_step(&mut app, 0.1);
        assert!(offered(&mut app), "offer before K");
        cux_tap_k(&mut app);
        assert_eq!(*app.world().resource::<CameraMode>(), CameraMode::CloseUp);
        assert!(!offered(&mut app), "K frame still offers");
        cux_tap_k(&mut app);
        offer_at(&mut app, 3.4);
        offer_at(&mut app, 1.0);
        assert!(!offered(&mut app), "spent offer came back");
    }

    #[test]
    fn cux1b_o6_camera_mode_has_one_writer() {
        let src = include_str!("human_presence.rs");
        let prod = src.split("\n#[cfg(test)]\nmod tests {").next().unwrap();
        assert_eq!(prod.matches("ResMut<CameraMode>").count(), 1);
        let body = &prod[prod.find("fn toggle_close_up(").unwrap()..];
        assert!(body[..body.find("\n}\n").unwrap()].contains("ResMut<CameraMode>"));
    }

    #[test]
    fn cux1b_o7_k_bound_to_jump_shows_no_offer() {
        let mut app = offer_world(|app| {
            app.world_mut().resource_mut::<LocalSettingsState>().inner.key_jump = PeaceKey::K;
        });
        assert!(!offered(&mut app), "offer names a bound K");
        app.world_mut().resource_mut::<LocalSettingsState>().inner.key_jump = LocalSettings::default().key_jump;
        offer_step(&mut app, 0.1);
        assert!(offered(&mut app), "K free again offers");
    }

    #[test]
    fn cux1b_o8_rendered_line_has_no_slots_and_ends_with_key() {
        let mut app = offer_world(|_| {});
        let line = care_line(&mut app);
        assert!(!line.contains("[[") && !line.contains("]]") && !line.contains("{key}"), "{line}");
        assert_eq!(line, format!("{}{OFFER_TAIL}", crate::first_harvest_epiphany::tap_vs_hold_prompt()));
    }

    // CARD CAMERA-UX-1c — the offer shows only when a K press would toggle.
    #[test]
    fn cux1c_x1_blocked_k_hides_tail_keeps_line_and_window() {
        // Root visibility per row is today's R5 modal yield (hud_presets.rs): places, settings and
        // persona hide the HUD band; HUD edit keeps it. The Text must carry no tail on every row.
        let rows: [(&str, bool, fn(&mut App, bool)); 4] = [
            ("places", false, |app, on| app.world_mut().resource_mut::<crate::hex_travel::PlacesPlate>().open = on),
            ("hud_edit", true, |app, on| app.world_mut().resource_mut::<crate::hud_edit_mode::HudEditMode>().active = on),
            ("settings", false, |app, on| { app.insert_resource(quiet_house(on)); }),
            ("persona", false, |app, on| app.world_mut().resource_mut::<crate::title_screen::PersonaCreatorState>().open = on),
        ];
        let mut red = Vec::new();
        for (name, visible, set) in rows {
            let mut app = offer_world(|app| {
                app.init_resource::<crate::hex_travel::PlacesPlate>()
                    .init_resource::<crate::hud_edit_mode::HudEditMode>()
                    .init_resource::<crate::title_screen::PersonaCreatorState>();
            });
            assert!(offered(&mut app), "{name}: armed");
            set(&mut app, true);
            offer_step(&mut app, 0.1);
            if care_visible(&mut app) != visible || care_line(&mut app) != crate::first_harvest_epiphany::tap_vs_hold_prompt() {
                red.push(format!("{name}: visible {} line {:?}", care_visible(&mut app), care_line(&mut app)));
                continue;
            }
            cux_tap_k(&mut app);
            assert!(!app.world().resource::<CloseUpOffer>().spent, "{name}: blocked K spent");
            assert_eq!(*app.world().resource::<CameraMode>(), CameraMode::Walk, "{name}");
            set(&mut app, false);
            offer_step(&mut app, 0.1);
            assert!(offered(&mut app), "{name}: cleared blocker inside 6 s brings the tail back");
        }
        assert!(red.is_empty(), "tail shown while K is blocked: {red:?}");
    }

    #[test]
    fn cux1c_x2_lifted_shows_no_tail() {
        let mut app = offer_world(|_| {});
        assert!(offered(&mut app), "armed");
        let ground = app.world().resource::<SoftPresence>().position.y;
        app.world_mut().resource_mut::<SoftPresence>().position.y = sanctuary_yard_wake().y + AMBROSIAN_LIFT_DETECT + 1.0;
        offer_step(&mut app, 0.001);
        assert!(presence_reads_ambrosian_lift(app.world().resource::<SoftPresence>().position));
        assert_eq!(care_line(&mut app), crate::first_harvest_epiphany::tap_vs_hold_prompt(), "lifted tail");
        app.world_mut().resource_mut::<SoftPresence>().position.y = ground;
        offer_step(&mut app, 0.001);
        assert!(offered(&mut app), "back on the ground inside 6 s");
    }

    #[test]
    fn cux1c_x3_gate_is_read_only_and_writers_stay_single() {
        let src = include_str!("human_presence.rs");
        let prod = src.split("\n#[cfg(test)]\nmod tests {").next().unwrap();
        let gate = &prod[prod.find("struct CloseUpGate<").expect("CloseUpGate")..];
        assert!(!gate[..gate.find("\n}\n").unwrap()].contains("ResMut"));
        assert_eq!(prod.matches("ResMut<CameraMode>").count(), 1);
        assert_eq!(prod.matches("ResMut<CloseUpOffer>").count(), 1);
        let fhe = include_str!("first_harvest_epiphany.rs");
        assert!(!fhe.split("#[cfg(test)]").next().unwrap().contains("ResMut<crate::human_presence::CloseUpOffer>"));
    }

    // CARD CAMERA-UX-1e — the 6 s offer window only spends on frames the tail could be seen.
    fn offer_hold(app: &mut App, secs: f64, row: fn(&mut App, bool), on: bool) {
        for _ in 0..(secs / 0.25).round() as usize { row(app, on); offer_step(app, 0.25); }
    }

    fn places_row(app: &mut App, on: bool) {
        let mut p = crate::hex_travel::PlacesPlate::default(); p.open = on; app.insert_resource(p);
    }

    fn offer_full_window(app: &mut App, row: fn(&mut App, bool), name: &str) {
        row(app, false);
        offer_step(app, 0.1);
        assert!(care_visible(app) && offered(app), "{name}: shown once cleared");
        offer_step(app, 5.7); assert!(offered(app), "{name}: 5.8 s seen still offers");
        offer_step(app, 0.4); assert!(!offered(app) && care_visible(app), "{name}: expires after 6 s seen");
    }

    #[test]
    fn cux1e_s1_arrive_hidden_then_shown_gets_full_window() {
        let rows: [(&str, fn(&mut App, bool)); 4] = [
            ("places", places_row),
            ("settings", |app, on| { app.insert_resource(quiet_house(on)); }),
            ("persona", |app, on| { app.insert_resource(crate::title_screen::PersonaCreatorState { open: on, ..default() }); }),
            ("care_strip", |app, on| { let mut c = crate::mercy_harvest_nodes::CareCycleOffer::default(); c.active = on; app.insert_resource(c); }),
        ];
        for (name, row) in rows {
            let mut app = offer_world(|app| row(app, true));
            offer_hold(&mut app, 6.5, row, true);
            assert!(!care_visible(&mut app) && !offered(&mut app), "{name}: hidden");
            offer_full_window(&mut app, row, name);
        }
    }

    #[test]
    fn cux1e_s1b_mid_window_hide_pauses() {
        let mut app = offer_world(|_| {});
        offer_step(&mut app, 3.0); assert!(offered(&mut app), "3 s seen");
        offer_hold(&mut app, 10.0, places_row, true);
        assert!(!care_visible(&mut app), "places hides");
        places_row(&mut app, false);
        offer_step(&mut app, 0.1); assert!(offered(&mut app), "back after places");
        offer_step(&mut app, 2.6); assert!(offered(&mut app), "5.7 s seen");
        offer_step(&mut app, 0.4); assert!(!offered(&mut app), "6.1 s seen");
    }

    #[test]
    fn cux1e_s2_blocked_k_while_visible_keeps_window() {
        let rows: [(&str, fn(&mut App, bool)); 3] = [
            ("k_jump", |app, on| app.world_mut().resource_mut::<LocalSettingsState>().inner.key_jump = if on { PeaceKey::K } else { LocalSettings::default().key_jump }),
            ("hud_edit", |app, on| { let mut h = crate::hud_edit_mode::HudEditMode::default(); h.active = on; app.insert_resource(h); }),
            ("lifted", |app, on| {
                let mut p = app.world_mut().resource_mut::<SoftPresence>();
                (p.position.y, p.velocity) = (if on { sanctuary_yard_wake().y + AMBROSIAN_LIFT_DETECT + 1.0 } else { STAND }, Vec3::ZERO);
            }),
        ];
        for (name, row) in rows {
            let mut app = offer_world(|app| row(app, true));
            offer_hold(&mut app, 6.5, row, true);
            assert_eq!((care_visible(&mut app), care_line(&mut app)), (true, crate::first_harvest_epiphany::tap_vs_hold_prompt().to_string()), "{name}");
            offer_full_window(&mut app, row, name);
        }
    }

    #[test]
    fn cux1e_s3_seen_window_boundary_and_spent_stay_today() {
        let mut app = offer_world(|_| {});
        (offer_at(&mut app, 5.0), offer_at(&mut app, 1.0));
        let seen: Vec<bool> = (0..26).map(|_| { offer_step(&mut app, 0.25); offered(&mut app) }).collect();
        assert_eq!(seen, (1..=26).map(|k| k <= 23).collect::<Vec<_>>(), "0.25 s steps");
        assert!(care_visible(&mut app));
        let mut app = offer_world(|_| {});
        cux_tap_k(&mut app);
        offer_hold(&mut app, 1.0, places_row, true);
        places_row(&mut app, false);
        offer_step(&mut app, 0.1); assert!(!offered(&mut app), "spent stays spent through places");
    }

    #[test]
    fn cux1e_s4_one_freeze_one_latch_counts_hold() {
        let fhe = include_str!("first_harvest_epiphany.rs").split("#[cfg(test)]").next().unwrap();
        let counts = ["arm.until +=", "(arm.latched, arm.until) =", "ResMut<", "add_systems", "const CLOSE_UP", "#[derive(Resource"].map(|k| fhe.matches(k).count());
        assert_eq!(counts, [1, 1, 14, 2, 4, 2]);
        let sig = &fhe[fhe.find("fn update_world_care_prompt(").unwrap()..];
        assert_eq!(sig[..sig.find("\n) {").unwrap()].lines().skip(1).count(), 10);
        let hp = include_str!("human_presence.rs").split("\n#[cfg(test)]\nmod tests {").next().unwrap();
        assert_eq!(hp.matches("ResMut<CloseUpOffer>").count(), 1);
    }

    // CARD CAMERA-UX-1d — raw look eases only the close-up zoom scale; raw off is today's.
    fn cux_raw_world() -> App {
        cux_world(|app| {
            app.insert_resource(LocalLookFeel { raw_look: true, ..default() });
        })
    }

    /// Frame 0 is the K frame. Ratios over `frames` more frames after it.
    fn cux_ease(app: &mut App, frames: usize) -> (f32, Vec<f32>) {
        cux_tap_k(app);
        let first = cux_ratio(app);
        let rest = (0..frames).map(|_| { app.update(); cux_ratio(app) }).collect();
        (first, rest)
    }

    #[test]
    fn cux1d_z1_raw_k_eases_in_without_undershoot() {
        let mut app = cux_raw_world();
        let (first, rest) = cux_ease(&mut app, 120);
        assert!(first > 0.85, "K frame landed {first}");
        let mut prev = first;
        for (i, r) in rest.iter().enumerate() {
            assert!(*r <= prev + 1e-6 && *r >= 0.55 - 1e-4, "frame {} ratio {r} after {prev}", i + 1);
            prev = *r;
        }
        assert!((rest[59] - 0.55).abs() < 1e-3, "1.0 s ratio {}", rest[59]);
        let settled = cux_transform(&mut app);
        app.update();
        assert_eq!(cux_transform(&mut app).translation.to_array().map(f32::to_bits), settled.translation.to_array().map(f32::to_bits));
    }

    #[test]
    fn cux1d_z2_raw_second_k_eases_out_without_overshoot() {
        let mut app = cux_raw_world();
        cux_ease(&mut app, 120);
        let (first, rest) = cux_ease(&mut app, 60);
        assert!(first < 0.70, "second K frame landed {first}");
        let mut prev = first;
        for (i, r) in rest.iter().enumerate() {
            assert!(*r >= prev - 1e-6 && *r <= 1.0 + 1e-4, "frame {} ratio {r} after {prev}", i + 1);
            prev = *r;
        }
        assert!((rest[59] - 1.0).abs() < 1e-3, "1.0 s ratio {}", rest[59]);
    }

    #[test]
    fn cux1d_z3_raw_orbit_stays_one_to_one_in_close_up() {
        let mut app = cux_raw_world();
        cux_ease(&mut app, 120);
        app.world_mut().resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Right);
        app.world_mut().resource_mut::<AccumulatedMouseMotion>().delta = Vec2::new(40.0, 0.0);
        let yaw = app.world().resource::<FollowOrbit>().yaw;
        app.update();
        let orbit = *app.world().resource::<FollowOrbit>();
        assert!(orbit.yaw != yaw, "yaw did not move");
        let dir = (cam_translation(&mut app) - app.world().resource::<SoftPresence>().position).normalize();
        assert!(dir.distance(orbit.offset().normalize()) < 1e-4, "{dir:?} vs {:?}", orbit.offset().normalize());
        assert!((cux_ratio(&mut app) - 0.55).abs() < 1e-3);
    }

    #[test]
    fn cux1d_z4_raw_off_k_frame_is_todays_lerp() {
        let mut app = cux_world(|_| {});
        let prev = cam_translation(&mut app);
        cux_tap_k(&mut app);
        let pos = app.world().resource::<SoftPresence>().position;
        let off = app.world().resource::<FollowOrbit>().offset();
        let dt = app.world().resource::<Time>().delta_secs();
        let want = prev.lerp(pos + off * 0.55 + presence_punch_camera_delta(0.0, 1.0), follow_lerp_t(dt));
        assert_eq!(cam_translation(&mut app).to_array().map(f32::to_bits), want.to_array().map(f32::to_bits));
    }

    #[test]
    fn cux1d_z5_one_mode_writer_16_params_read_only_pads() {
        let src = include_str!("human_presence.rs");
        let prod = src.split("\n#[cfg(test)]\nmod tests {").next().unwrap();
        assert_eq!(prod.matches("ResMut<CameraMode>").count(), 1);
        let sig = &prod[prod.find("fn follow_camera(").unwrap()..];
        assert_eq!(sig[..sig.find("\n) {").unwrap()].lines().skip(1).count(), 16);
        let pads = &prod[prod.find("struct FollowTimePads<").unwrap()..];
        assert!(!pads[..pads.find("\n}\n").unwrap()].contains("ResMut"));
    }

    // CARD COLLIDE-SPLIT-1 — the 3 Heartwood ward posts push like trunks, only in Heartwood.
    fn cs_walk(place: Option<shared::hex_travel::PlaceId>, realm: Option<u8>, from: Vec2, to: Vec2, ticks: usize) -> Vec<(Vec3, Vec3)> {
        let mut app = mf_fresh();
        if let Some(current) = place { app.insert_resource(crate::hex_travel::HexTravelState { current }); }
        app.insert_resource(crate::living_practice_loop::SoftPlayerRealm { current: realm });
        let mut p = app.world_mut().resource_mut::<SoftPresence>();
        (p.position, p.prev_tick, p.curr_tick) = (Vec3::new(from.x, STAND, from.y), Some(Vec3::new(from.x, STAND, from.y)), Some(Vec3::new(from.x, STAND, from.y)));
        mf_stick(&mut app, (to - from).normalize().x, -(to - from).normalize().y, false);
        (0..ticks).map(|_| { jb_step(&mut app); let p = app.world().resource::<SoftPresence>(); (p.position, p.velocity) }).collect()
    }
    const CS_POSTS: [(Vec2, Vec2); 3] = [(Vec2::new(8.0, 4.0), Vec2::new(8.0, 5.5)), (Vec2::new(11.0, 0.0), Vec2::new(12.5, 0.0)), (Vec2::new(8.0, -4.0), Vec2::new(8.0, -5.5))];

    #[test]
    fn collide_split_1_s1_walk_into_each_ward_post_stops_at_contact() {
        use shared::heartwood_wards::{WARD_FOOTPRINT_RADIUS, WARD_POST_CENTERS};
        let reach = WARD_FOOTPRINT_RADIUS + crate::collide::PLAYER_TRUNK_RADIUS;
        for (i, (c, from)) in CS_POSTS.into_iter().enumerate() {
            assert_eq!(Vec2::new(WARD_POST_CENTERS[i][0], WARD_POST_CENTERS[i][2]), c);
            let run = cs_walk(Some(shared::hex_travel::PlaceId::Heartwood), Some(2), from, c, 120);
            for (t, (pos, vel)) in run.iter().enumerate() {
                let off = pos.xz() - c;
                assert!(off.length() >= reach - 1e-3, "post {i} tick {t}: walked into it at {pos}");
                if off.length() < reach + 0.01 { assert!(-Vec2::new(vel.x, vel.z).dot(off.normalize()) <= 1e-3, "post {i} tick {t}: inward {vel}"); }
            }
            assert!((run[119].0.xz() - c).length() < reach + 0.01, "post {i}: reached contact");
        }
    }

    #[test]
    fn collide_split_1_s3_gate_off_outside_heartwood() {
        let (c, from) = CS_POSTS[1];
        let none = cs_walk(None, Some(2), from, c, 120);
        assert_eq!(cs_walk(Some(shared::hex_travel::PlaceId::Sanctuary), Some(2), from, c, 120), none);
        assert!(none[119].0.x < c.x - 1.0, "walks straight through at Sanctuary {}", none[119].0);
    }

    #[test]
    fn collide_split_1_s4_e_still_claims_at_contact() {
        use shared::heartwood_wards::{WARD_FOOTPRINT_RADIUS as R, WARD_POST_CENTERS, WARD_USE_RADIUS};
        assert!(CS_POSTS.iter().map(|&(c, from)| c + (from - c).normalize() * (R + crate::collide::PLAYER_TRUNK_RADIUS)).all(|at| WARD_POST_CENTERS.iter().any(|w| at.distance(Vec2::new(w[0], w[2])) <= WARD_USE_RADIUS)));
        assert!(crate::heartwood_wards::claim_ward_use(true, false, true, &mut crate::heartwood_wards::WardSession::default()));
    }

    #[test]
    fn collide_split_1_s5_logs_ribs_and_stones_stay_passable() {
        use shared::heartwood_lamp::HEARTWOOD_LIP_INSTANCES as LIP;
        for (from, to) in [(Vec2::new(LIP[0].center[0], 3.7), Vec2::new(LIP[0].center[0], 9.0)), (Vec2::new(LIP[3].center[0] - 1.5, LIP[3].center[2]), Vec2::new(9.0, LIP[3].center[2]))] {
            let run = cs_walk(Some(shared::hex_travel::PlaceId::Heartwood), Some(2), from, to, 60);
            assert_eq!(run, cs_walk(None, Some(2), from, to, 60), "walkway and rib push nothing");
            assert!(run[59].0.xz().distance(from) > 2.2, "walked past the dress to {}", run[59].0);
        }
        assert!(cs_walk(Some(shared::hex_travel::PlaceId::Sanctuary), Some(1), Vec2::ZERO, Vec2::new(-2.4, 3.1), 90).iter().all(|(p, _)| p.xz().perp_dot(Vec2::new(-2.4, 3.1).normalize()).abs() < 1e-4), "stone ray displaced");
    }

    #[test]
    fn collide_split_1_s6_post_placement_and_clearance() {
        use {crate::living_ecology::{yard_trees_shown, YARD_TREE_SPOTS, YARD_TRUNK_R}, shared::heartwood_wards::{WARD_FOOTPRINT_RADIUS as R, WARD_POST_CENTERS, WARD_POST_SIZE}};
        use shared::heartwood_lamp::{HEARTWOOD_BATH_RETURN as WAKE, WATER_POND_CENTER as POND, WATER_POND_RADIUS};
        let reach = R + crate::collide::PLAYER_TRUNK_RADIUS;
        assert!(yard_trees_shown(Some(2)) && R >= WARD_POST_SIZE[0].hypot(WARD_POST_SIZE[2]) / 2.0);
        for w in WARD_POST_CENTERS.map(|w| Vec2::new(w[0], w[2])) {
            assert!(w.distance(Vec2::from(WAKE)) > 8.24 && w.distance(Vec2::from(POND)) - WATER_POND_RADIUS >= reach);
            assert!(YARD_TREE_SPOTS.iter().all(|t| w.distance(t.xz()) - (reach + YARD_TRUNK_R + crate::collide::PLAYER_TRUNK_RADIUS) >= 0.5), "body channel at {w}");
            assert!([Vec2::new(3.6, 0.0), Vec2::new(-2.4, 3.1), Vec2::new(1.2, -3.4)].iter().all(|n| w.distance(*n) >= crate::mercy_harvest_nodes::HARVEST_REACH + reach), "node clear at {w}");
        }
    }

    #[test]
    fn collide_split_1_s7_one_helper_two_calls_no_new_writers() {
        let cut = "\n#[cfg(test)]\nmod tests {";
        let col = include_str!("collide.rs").split(cut).next().unwrap();
        let hp = include_str!("human_presence.rs").split(cut).next().unwrap();
        assert_eq!([col.matches("fn prop_solids(").count(), col.matches("prop_solids(").count(), hp.matches("prop_solids(").count()], [1, 3, 1]);
        assert_eq!([col.matches("WARD_FOOTPRINT_RADIUS").count(), col.matches("ResMut<").count(), col.matches("add_systems").count(), col.matches("Collider").count()], [1, 1, 3, 5]);
        assert_eq!([hp.matches("ResMut<").count(), hp.matches("add_systems").count(), hp.matches("push_out_of_rock(").count(), col.matches("push_out_of_rock(").count()], [24, 5, 1, 3]); // PLAYER-BODY-1: 21st ResMut is the rig walk graph (Assets<AnimationGraph>); it touches no collision state // LEDGE-ESCAPE-1: ledge_rescue adds ResMut LedgeRescue, SoftPresence and BodyFacing, and one FixedUpdate system; it writes no collision state
        assert!(col.contains("pub(crate) fn push_out_of_rock(pos: &mut Vec3, vel: &mut Vec3, spot: Vec3, stand: f32, feet: f32) {") && !col.contains("rapier") && !col.contains("avian"));
    }

    // GROUND-SNAP-2 — walk height, lips and fall edge follow the drawn terrace mesh.
    // F1 probes sit 0.40 off each rim, outside the lip band (trunk + 0.05).
    fn gs2_app(preset: Option<GraphicsPreset>) -> App {
        let mut app = mf_fresh();
        crate::test_env::single_thread(&mut app); // no test_env lock is taken; executors only
        if let Some(p) = preset {
            let mut inner = LocalSettings::default();
            inner.set_graphics_preset(p);
            app.insert_resource(LocalSettingsState { inner, dirty: false });
        }
        app
    }
    fn gs2_place(app: &mut App, at: Vec3, stick: Vec2) {
        mf_stick(app, stick.x, stick.y, false);
        let mut p = app.world_mut().resource_mut::<SoftPresence>();
        (p.position, p.velocity, p.grounded) = (at, Vec3::ZERO, true);
        (p.prev_tick, p.curr_tick) = (Some(at), Some(at));
    }
    fn gs2_hip(mesh: &Mesh, x: f32, z: f32) -> f32 {
        STAND + crate::terrain::drawn_tread_y(mesh, x, z).unwrap() - crate::terrain::PLAY_FLOOR_Y
    }
    /// Unit stick for world direction (c, s): yaw 0 maps the stick (x, y) to (x, 0, -y).
    fn gs2_stick(c: f32, s: f32) -> Vec2 {
        Vec2::new(c, -s)
    }
    fn gs2_cases() -> Vec<(GraphicsPreset, usize, f32)> {
        let mut v = Vec::new();
        for p in GraphicsPreset::ALL {
            for ix in [0, 2, 3] {
                v.push((p, ix, 0.5 * std::f32::consts::TAU / crate::terrain::terrain_plan(p).segments as f32));
            }
        }
        v
    }

    #[test]
    fn ground_snap_2_walk_height_matches_drawn_tread_every_preset() {
        use crate::terrain::{rim_radius, terrace_mesh, terrain_plan};
        let (mut probes, mut bad) = (0, Vec::new());
        for arm in GraphicsPreset::ALL.into_iter().map(Some).chain([None]) {
            let plan = terrain_plan(arm.unwrap_or(GraphicsPreset::Medium));
            let mesh = terrace_mesh(plan);
            let mut app = gs2_app(arm);
            let n = plan.segments;
            for ix in 0..5 {
                for i in [0, n / 4, n / 2, 3 * n / 4] {
                    for f in [1e-4_f32, 0.5] {
                        let t = (i as f32 + f) * std::f32::consts::TAU / n as f32;
                        let rho = rim_radius(t.cos(), t.sin(), ix, plan);
                        for rr in [rho - 0.40, rho + 0.40] {
                            if (47.7..=66.3).contains(&rr) {
                                continue;
                            }
                            let (x, z) = (t.cos() * rr, t.sin() * rr);
                            let mut truth = gs2_hip(&mesh, x, z);
                            // LEDGE-ESCAPE-1 — Low ix 0 probes sit on the 15 degree ramp's top tread.
                            if ix == 0 && crate::terrain::on_court_ramp(x, z) {
                                truth = STAND + crate::terrain::walk_ground_offset(x, z, plan, None);
                            }
                            gs2_place(&mut app, Vec3::new(x, truth, z), Vec2::ZERO);
                            jb_step(&mut app);
                            let p = app.world().resource::<SoftPresence>();
                            probes += 1;
                            if (p.position.y - truth).abs() > 0.01 || !p.grounded {
                                bad.push(format!("{arm:?} ix {ix} i {i} f {f} r {rr:.2} y {:.3} truth {truth:.3} grounded {}", p.position.y, p.grounded));
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(probes, 72 + 4 * 80 + 80);
        assert!(bad.is_empty(), "{} off the drawn tread:\n{}", bad.len(), bad.join("\n"));
    }

    #[test]
    fn ground_snap_2_inward_walk_stops_at_drawn_riser() {
        use crate::terrain::{rim_radius, terrace_mesh, terrain_plan};
        for (p, ix, t) in gs2_cases() {
            let plan = terrain_plan(p);
            let mesh = terrace_mesh(plan);
            let (c, s) = (t.cos(), t.sin());
            let rho = rim_radius(c, s, ix, plan);
            let start = rho + 2.0;
            let lower = gs2_hip(&mesh, c * start, s * start);
            let mut app = gs2_app(Some(p));
            gs2_place(&mut app, Vec3::new(c * start, lower, s * start), gs2_stick(-c, -s));
            let mut min_r = f32::MAX;
            // LEDGE-ESCAPE-1 — Low ix 0 walks straight up the 15 degree ramp, so it
            // climbs the stair onto the court. Every other case is unchanged.
            let on_ramp = ix == 0 && crate::terrain::court_ramp_at(c * start, s * start).is_some();
            for tick in 0..150 {
                jb_step(&mut app);
                let at = app.world().resource::<SoftPresence>().position;
                min_r = min_r.min(at.xz().length());
                if !on_ramp {
                    assert!(at.y <= lower + 1e-3, "{p:?} ix {ix} tick {tick} climbed y {} lower {lower}", at.y);
                }
            }
            if on_ramp {
                let at = app.world().resource::<SoftPresence>().position;
                assert!(p == GraphicsPreset::Low && at.xz().length() < rho && (at.y - STAND).abs() < 1e-3, "{p:?} ix {ix} ramp climb ended at {at}");
                continue;
            }
            assert!((min_r - (rho + PLAYER_TRUNK_RADIUS)).abs() <= 0.06, "{p:?} ix {ix} min r {min_r} rho {rho}");
        }
    }

    #[test]
    fn ground_snap_2_outward_walk_falls_at_drawn_edge() {
        use crate::terrain::{rim_radius, terrace_mesh, terrain_plan};
        for (p, ix, t) in gs2_cases() {
            let plan = terrain_plan(p);
            let mesh = terrace_mesh(plan);
            let (c, s) = (t.cos(), t.sin());
            let rho = rim_radius(c, s, ix, plan);
            let start = rho - 2.0;
            let mut app = gs2_app(Some(p));
            gs2_place(&mut app, Vec3::new(c * start, gs2_hip(&mesh, c * start, s * start), s * start), gs2_stick(c, s));
            let fell = (0..150).find_map(|_| {
                jb_step(&mut app);
                let at = app.world().resource::<SoftPresence>();
                (!at.grounded).then(|| at.position.xz().length())
            });
            let r_f = fell.unwrap_or_else(|| panic!("{p:?} ix {ix} never left the tread"));
            // LEDGE-ESCAPE-1 — Low ix 0 walks out down the 15 degree ramp, so it steps
            // down the treads and only leaves the top tread past the ramp's outer end.
            if ix == 0 && crate::terrain::on_court_ramp(c * (start + 2.5), s * (start + 2.5)) {
                assert!(p == GraphicsPreset::Low && r_f > rho + 0.06, "{p:?} ix {ix} ramp descent left at {r_f} rho {rho}");
                continue;
            }
            // GROUND-SNAP-5: no gravity-sag lip shove; the body leaves the tread on its first tick past the rim.
            assert!((rho - 0.01..=rho + 0.06).contains(&r_f), "{p:?} ix {ix} fell at {r_f} rho {rho}");
        }
    }

    #[test]
    fn ground_snap_2_walk_height_follows_live_preset_switch() {
        let t = std::f32::consts::PI / 8.0;
        let (x, z) = (40.0 * t.cos(), 40.0 * t.sin());
        let mut app = gs2_app(Some(GraphicsPreset::Medium));
        gs2_place(&mut app, Vec3::new(x, STAND, z), Vec2::ZERO);
        jb_step(&mut app);
        let y = app.world().resource::<SoftPresence>().position.y;
        assert!((y - STAND).abs() <= 0.01, "Medium y {y}");
        app.world_mut().resource_mut::<LocalSettingsState>().inner.set_graphics_preset(GraphicsPreset::Mobile);
        jb_step(&mut app);
        let y = app.world().resource::<SoftPresence>().position.y;
        assert!((y - (STAND - 1.38)).abs() <= 0.01, "Mobile y {y}");
    }

    // GROUND-SNAP-4 — realms 1–4 draw no terrace: the walk, lips and moat follow what is drawn.
    fn gs4_app(preset: GraphicsPreset, realm: Option<u8>) -> App {
        let mut app = gs2_app(Some(preset));
        app.insert_resource(crate::living_practice_loop::SoftPlayerRealm { current: realm });
        app
    }

    #[test]
    fn ground_snap_4_walk_height_follows_drawn_ground_per_realm() {
        use crate::terrain::{rim_radius, terrace_mesh, terrain_plan};
        let (mut probes, mut bad) = (0, Vec::new());
        for p in [GraphicsPreset::Medium, GraphicsPreset::Mobile] {
            let (plan, n) = (terrain_plan(p), terrain_plan(p).segments);
            let mesh = terrace_mesh(plan);
            for realm in [None, Some(0), Some(1), Some(2), Some(3), Some(4)] {
                let mut app = gs4_app(p, realm);
                for (ix, i) in (0..5).flat_map(|ix| [(ix, 0), (ix, n / 2)]) {
                    let t = (i as f32 + 0.5) * std::f32::consts::TAU / n as f32;
                    let rho = rim_radius(t.cos(), t.sin(), ix, plan);
                    for rr in [rho - 0.40, rho + 0.40] {
                        if crate::water::water_shown(realm) && (47.7..=66.3).contains(&rr) {
                            continue;
                        }
                        let (x, z) = (t.cos() * rr, t.sin() * rr);
                        // Truth is spelled out here, not read from terrain::terrace_shown.
                        let truth = if matches!(realm, None | Some(0)) { gs2_hip(&mesh, x, z) } else { STAND };
                        // WORLD-TRAVEL-1a: realms 1–4 hold the body at the plate rail (27.7 = PLAY_HALF − trunk), spelled out.
                        let want = if matches!(realm, None | Some(0)) { Vec2::new(x, z) } else { Vec2::new(x, z).clamp(Vec2::splat(-27.7), Vec2::splat(27.7)) };
                        gs2_place(&mut app, Vec3::new(x, truth, z), Vec2::ZERO);
                        jb_step(&mut app);
                        let at = app.world().resource::<SoftPresence>();
                        probes += 1;
                        if (at.position.y - truth).abs() > 0.01 || !at.grounded || (at.position.xz() - want).length() > 1e-3 {
                            bad.push(format!("{p:?} {realm:?} ix {ix} r {rr:.2} at {:?} truth {truth:.3}", at.position));
                        }
                    }
                }
            }
        }
        assert!(probes >= 220, "probes {probes}");
        assert!(bad.is_empty(), "{} off the drawn ground:\n{}", bad.len(), bad.join("\n"));
    }

    #[test]
    fn ground_snap_4_realm_switch_mid_step() {
        let set = |app: &mut App, r: Option<u8>| app.world_mut().resource_mut::<crate::living_practice_loop::SoftPlayerRealm>().current = r;
        let shelf1 = STAND - 1.38;
        // (a) Still on shelf 1 in the Sanctuary; the switch to Heartwood seats the body on the plate in one tick.
        let mut app = gs4_app(GraphicsPreset::Medium, Some(0));
        gs2_place(&mut app, Vec3::new(43.5, shelf1, 0.0), Vec2::ZERO);
        jb_step(&mut app);
        assert!((app.world().resource::<SoftPresence>().position.y - shelf1).abs() <= 0.01, "(a) shelf 1 first");
        set(&mut app, Some(2));
        jb_step(&mut app);
        let p = app.world().resource::<SoftPresence>();
        assert!((p.position.y - STAND).abs() <= 1e-4 && p.grounded, "(a) {:?}", p.position);
        // (b) Heartwood: walk out toward rim 42; flat, grounded, and held at the plate rail (WORLD-TRAVEL-1a).
        gs2_place(&mut app, Vec3::new(25.0, STAND, 0.0), gs2_stick(1.0, 0.0));
        let mut last = 25.0;
        for tick in 0..450 {
            jb_step(&mut app);
            let p = app.world().resource::<SoftPresence>();
            let r = p.position.xz().length();
            assert!((p.position.y - STAND).abs() <= 1e-4 && p.grounded && r >= last - 1e-5 && r <= 27.7 + 1e-4, "(b) tick {tick} {:?}", p.position);
            last = r;
        }
        assert!((last - 27.7).abs() <= 1e-3, "(b) stopped at {last}");
        // (c) Back to the Sanctuary at r 44 walking out: the tread drop starts a fall onto shelf 1.
        gs2_place(&mut app, Vec3::new(44.0, STAND, 0.0), gs2_stick(1.0, 0.0));
        set(&mut app, Some(0));
        jb_step(&mut app);
        assert!(!app.world().resource::<SoftPresence>().grounded, "(c) no fall on the switch tick");
        let landed = (0..40).any(|_| {
            jb_step(&mut app);
            let p = app.world().resource::<SoftPresence>();
            p.grounded && (p.position.y - shelf1).abs() <= 0.01
        });
        assert!(landed, "(c) never landed on shelf 1");
        // (d) The same switch standing still snaps down on that tick (placed at r 44 under realm 2, switched before any Heartwood tick).
        set(&mut app, Some(2));
        gs2_place(&mut app, Vec3::new(44.0, STAND, 0.0), Vec2::ZERO);
        set(&mut app, Some(0));
        jb_step(&mut app);
        let p = app.world().resource::<SoftPresence>();
        assert!((p.position.y - shelf1).abs() <= 1e-4 && p.grounded, "(d) {:?}", p.position);
    }

    #[test]
    fn ground_snap_4_lips_and_moat_inactive_where_nothing_drawn() {
        let plan = crate::terrain::terrain_plan(GraphicsPreset::Medium);
        let mesh = crate::terrain::terrace_mesh(plan);
        let t = 0.5 * std::f32::consts::TAU / plan.segments as f32;
        let rho = crate::terrain::rim_radius(t.cos(), t.sin(), 1, plan);
        let (lx, lz) = (t.cos() * (rho + 0.10), t.sin() * (rho + 0.10));
        // Feet on shelf 2 just outside rim 70 (arrival mid-fall), and still in the moat band.
        let lip = (Vec3::new(lx, gs2_hip(&mesh, lx, lz), lz), rho + PLAYER_TRUNK_RADIUS);
        let moat = (Vec3::new(55.0, STAND - 1.38, 0.0), crate::water::BATH_INNER - PLAYER_TRUNK_RADIUS);
        for realm in [Some(0), Some(1), Some(2), Some(3), Some(4)] {
            let mut app = gs4_app(GraphicsPreset::Medium, realm);
            for (what, (at, pushed)) in [("lip", lip), ("moat", moat)] {
                gs2_place(&mut app, at, Vec2::ZERO);
                jb_step(&mut app);
                let p = app.world().resource::<SoftPresence>().position;
                let want = if realm == Some(0) { pushed } else { at.xz().clamp(Vec2::splat(-27.7), Vec2::splat(27.7)).length() };
                assert!((p.xz().length() - want).abs() <= 1e-3, "{realm:?} {what} r {} want {want}", p.xz().length());
                assert!(realm == Some(0) || (p.y - STAND).abs() <= 1e-4, "{realm:?} {what} y {}", p.y);
            }
        }
    }

    // WORLD-TRAVEL-1a — realms 1–4 draw nothing past the plate, so the walk stops at the rail; the Sanctuary keeps the shelves.
    #[test]
    fn world_travel_1a_heartwood_and_depths_walk_stops_at_the_rail() {
        for realm in [Some(1), Some(2), Some(3), Some(4)] {
            for (sx, sz) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0), (1.0, 1.0)] {
                let mut app = gs4_app(GraphicsPreset::Medium, realm);
                gs2_place(&mut app, Vec3::new(sx * 24.0, STAND, sz * 24.0), gs2_stick(sx, sz));
                for tick in 0..240 {
                    jb_step(&mut app);
                    let p = app.world().resource::<SoftPresence>();
                    assert!(p.position.x.abs() <= 27.7 + 1e-4 && p.position.z.abs() <= 27.7 + 1e-4 && p.grounded && (p.position.y - STAND).abs() <= 1e-4, "{realm:?} ({sx},{sz}) tick {tick} {:?}", p.position);
                }
                let p = app.world().resource::<SoftPresence>().position;
                assert!((p.x.abs().max(p.z.abs()) - 27.7).abs() <= 1e-3, "{realm:?} ({sx},{sz}) never reached the rail {p:?}");
                assert!(mf_horiz(&app).dot(Vec2::new(sx, sz)) <= 1e-4, "{realm:?} ({sx},{sz}) kept outward speed at the rail {:?}", mf_horiz(&app));
            }
        }
        let mut app = gs4_app(GraphicsPreset::Medium, Some(0));
        gs2_place(&mut app, Vec3::new(24.0, STAND, 0.0), gs2_stick(1.0, 0.0));
        for _ in 0..240 { jb_step(&mut app); }
        assert!(app.world().resource::<SoftPresence>().position.x > 28.5, "Sanctuary still walks out over the shelves");
        let mut app = gs4_app(GraphicsPreset::Medium, Some(2));
        gs2_place(&mut app, Vec3::new(27.6, STAND, 0.0), gs2_stick(1.0, 0.0));
        { app.world_mut().resource_mut::<JumpLatch>().pending = true; app.world_mut().resource_mut::<LandingRecovery>().remaining = 0.0; }
        let landed = (0..90).map(|_| { jb_step(&mut app); (app.world().resource::<SoftPresence>().grounded, mf_horiz(&app).x) }).skip_while(|s| s.0).find(|s| s.0);
        assert!(matches!(landed, Some((true, vx)) if vx <= 1e-4), "landing at the rail kept outward speed {landed:?}");
    }

    // GROUND-SNAP-5 — riser lips read the feet from before this tick's fall: no gravity-sag shove.
    #[test]
    fn ground_snap_5_still_near_rim_stays_on_tread() {
        use crate::terrain::{rim_radius, terrace_mesh, terrain_plan};
        let mut bad = Vec::new();
        for (p, ix, t) in gs2_cases() {
            let (plan, (c, s)) = (terrain_plan(p), (t.cos(), t.sin()));
            let (mesh, rho) = (terrace_mesh(plan), rim_radius(c, s, ix, plan));
            let mut app = gs2_app(Some(p));
            for d in [0.02_f32, 0.15, 0.30, 0.34] {
                let r = rho - d;
                let at = Vec3::new(c * r, gs2_hip(&mesh, c * r, s * r), s * r);
                gs2_place(&mut app, at, Vec2::ZERO);
                for tick in 0..20 {
                    jb_step(&mut app);
                    let q = app.world().resource::<SoftPresence>();
                    if !q.grounded || (q.position.xz() - at.xz()).length() > 1e-4 || (q.position.y - at.y).abs() > 0.01 {
                        bad.push(format!("{p:?} ix {ix} d {d} tick {tick} at {:?} want {at:?} grounded {}", q.position, q.grounded));
                        break;
                    }
                }
            }
        }
        assert!(bad.is_empty(), "{} shoved off the tread:\n{}", bad.len(), bad.join("\n"));
    }

    #[test]
    fn ground_snap_5_airborne_lip_reads_feet_before_fall() {
        use crate::terrain::{rim_radius, terrace_mesh, terrain_plan};
        let fly = |app: &mut App, at: Vec3, vy: f32| {
            gs2_place(app, at, Vec2::ZERO);
            let mut q = app.world_mut().resource_mut::<SoftPresence>();
            (q.velocity.y, q.grounded) = (vy, false);
        };
        for (p, ix, t) in gs2_cases() {
            let (plan, (c, s)) = (terrain_plan(p), (t.cos(), t.sin()));
            let (mesh, rho) = (terrace_mesh(plan), rim_radius(c, s, ix, plan));
            let up = gs2_hip(&mesh, c * (rho - 0.15), s * (rho - 0.15));
            let at = |r: f32, dy: f32| Vec3::new(c * r, up + dy, s * r);
            let mut app = gs2_app(Some(p));
            // (a) Landing 0.15 inside the rim stays on the upper tread.
            fly(&mut app, at(rho - 0.15, 0.5), 0.0);
            assert!((0..60).any(|_| { jb_step(&mut app); app.world().resource::<SoftPresence>().grounded }), "{p:?} ix {ix} never landed");
            let q = app.world().resource::<SoftPresence>().position;
            assert!((q.xz() - at(rho - 0.15, 0.0).xz()).length() <= 1e-4 && (q.y - up).abs() <= 0.01, "{p:?} ix {ix} landed at {q:?}");
            // (b) Rising past the lip top on this tick clears it; (c) feet under the lip top before and after are pushed to rho + trunk.
            for (dy, vy, want) in [(-0.02, 3.0, rho + 0.10), (-0.10, 0.0, rho + PLAYER_TRUNK_RADIUS)] {
                fly(&mut app, at(rho + 0.10, dy), vy);
                jb_step(&mut app);
                let r = app.world().resource::<SoftPresence>().position.xz().length();
                // LEDGE-ESCAPE-1 — Low ix 0 is the 15 degree ramp mouth: the court lip is open there.
                if ix == 0 && crate::terrain::in_court_ramp_mouth(c * (rho + 0.10), s * (rho + 0.10)) {
                    assert!(p == GraphicsPreset::Low && (r - (rho + 0.10)).abs() <= 1e-3, "{p:?} ix {ix} dy {dy} r {r} pushed in the ramp mouth");
                    continue;
                }
                assert!((r - want).abs() <= 1e-3, "{p:?} ix {ix} dy {dy} r {r} want {want}");
            }
        }
    }

    /// GS-5 C3 (banked, ACCEPT-SHIP 7173085373) — the grounded jump tick reads max(pre-fall, post-fall) too: a jump that rises past the lip top on this tick clears it.
    #[test]
    fn ground_snap_5_grounded_jump_tick_reads_rising_feet() {
        use crate::terrain::{rim_radius, terrace_mesh, terrain_plan};
        for (p, ix, t) in gs2_cases() {
            let (plan, (c, s)) = (terrain_plan(p), (t.cos(), t.sin()));
            let (mesh, rho) = (terrace_mesh(plan), rim_radius(c, s, ix, plan));
            let up = gs2_hip(&mesh, c * (rho - 0.15), s * (rho - 0.15));
            let mut app = gs2_app(Some(p));
            // Grounded 0.02 under the lip top in the band (a non-tread ground); the jump tick rises JUMP / 60 past it.
            gs2_place(&mut app, Vec3::new(c * (rho + 0.10), up - 0.02, s * (rho + 0.10)), Vec2::ZERO);
            app.world_mut().resource_mut::<JumpLatch>().pending = true;
            app.world_mut().resource_mut::<LandingRecovery>().remaining = 0.0;
            assert!(jb_step(&mut app), "{p:?} ix {ix} jump did not fire");
            let r = app.world().resource::<SoftPresence>().position.xz().length();
            assert!((r - (rho + 0.10)).abs() <= 1e-3, "{p:?} ix {ix} jump tick r {r} want {}", rho + 0.10);
        }
    }

    // LOD-LIMBS-1: capsules keep length under Comfort LOD, spheres stay round, every joint stays touching.
    #[test]
    fn lod_limbs_1_joint_overlaps_hold_every_tier() {
        let winded = LivingBody { breath: 0.0, winded: true, ..Default::default() }.breath_rise();
        assert!((winded - 0.058).abs() < 1e-6);
        for p in GraphicsPreset::ALL {
            let s = presence_lod_scale(p);
            let o = presence_joint_overlaps(s);
            assert!(presence_still_capsule_readable(s), "{p:?}");
            assert!(o.iter().all(|g| *g >= -JOINT_EPS), "{p:?} {o:?}");
            assert!(o[1] - winded >= 0.0, "{p:?} winded neck {}", o[1] - winded);
        }
        for (p, want) in [
            (GraphicsPreset::Low, [0.345, 0.0825, -0.002, 0.0147, 0.02875, 0.030]),
            (GraphicsPreset::Medium, [0.345, 0.135, -0.002, 0.0226, 0.048, 0.030]),
            (GraphicsPreset::High, [0.345, 0.1575, -0.002, 0.0260, 0.05625, 0.030]),
        ] {
            let got = presence_joint_overlaps(presence_lod_scale(p));
            assert!(got.iter().zip(want).all(|(g, w)| (g - w).abs() < 5e-4), "{p:?} {got:?}");
        }
    }

    // LOD-LIMBS-1 banked X8 (ACCEPT-SHIP 7165522467) — the joint tolerance is 5 mm; the Medium shoulder's designed 2 mm gap sits inside it.
    #[test]
    fn lod_limbs_1_joint_eps_is_five_mm() {
        assert!((JOINT_EPS - 0.005).abs() < 1e-9, "JOINT_EPS {JOINT_EPS}");
        let shoulder = presence_joint_overlaps(1.0)[2];
        assert!((shoulder + 0.002).abs() < 1e-4 && shoulder >= -JOINT_EPS, "shoulder {shoulder}");
    }

    fn ll1_world(w: &World, e: Entity) -> Transform {
        let (mut tf, mut cur) = (*w.get::<Transform>(e).unwrap(), e);
        while let Some(p) = w.get::<ChildOf>(cur).map(|c| c.parent()) {
            (tf, cur) = (w.get::<Transform>(p).unwrap().mul_transform(tf), p);
        }
        tf
    }
    /// Every primitive part, found by its parent joint (no LOD marker), so this runs on main too.
    fn ll1_check(app: &mut App, s: f32, tag: &str) {
        let w = app.world_mut();
        let mut q = w.query_filtered::<(Entity, &ChildOf, Has<PersonAccent>, Has<PersonPart>), With<Mesh3d>>();
        let rows: Vec<_> = q.iter(w).map(|(e, c, a, j)| (e, c.parent(), a, j)).collect();
        let w = app.world();
        let at = |e: Entity| ll1_world(w, e);
        let near = |a: Vec3, b: Vec3, tol: f32, what: &str| assert!(a.abs_diff_eq(b, tol), "{tag} {what}: {a} vs {b}");
        let (girth, whole, eps) = (Vec3::new(s, 1.0, s), Vec3::splat(s), JOINT_EPS);
        let (mut torso, mut head, mut seen) = (None, None, [0usize; 5]);
        for &(e, p, _, joint) in &rows {
            if w.get::<PersonPart>(p).is_some_and(|j| matches!(j, PersonPart::Waist)) {
                if joint { head = Some(e) } else { torso = Some(e) }
            }
        }
        let (torso, head) = (at(torso.unwrap()), at(head.unwrap()));
        near(torso.scale, girth, 1e-4, "(g) torso scale");
        near(head.scale, whole, 1e-4, "(g) head scale");
        let torso_top = torso.transform_point(Vec3::Y * (TORSO_LEN * 0.5 + TORSO_R));
        assert!(head.translation.distance(torso_top) <= HEAD_R * s + eps, "{tag} (c) neck gap");
        for &(e, p, accent, _) in &rows {
            let tf = at(e);
            match w.get::<PersonPart>(p).copied() {
                Some(PersonPart::Head) => {
                    seen[0] += 1;
                    near(tf.scale, whole, 1e-4, "(f) brow scale");
                    near(tf.translation - head.translation, head.rotation * Vec3::new(0.0, 0.01, HEAD_R * 0.86) * s, 1e-4, "(f) brow offset");
                    assert!((BROW_R * tf.scale.x - BROW_R * s).abs() < 1e-4, "{tag} (f) brow radius");
                }
                Some(PersonPart::Shoulder(side)) if accent => {
                    seen[1] += 1;
                    near(tf.scale, whole, 1e-4, "(g) hand scale");
                    let arm = rows.iter().find(|r| r.1 == p && !r.2).map(|r| at(r.0)).unwrap();
                    let wrist = arm.transform_point(-Vec3::Y * (ARM_LEN * 0.5 + ARM_R));
                    assert!(side > 0.0 && tf.translation.distance(wrist) <= ACCENT_R * s, "{tag} (b) wrist gap {}", tf.translation.distance(wrist));
                }
                Some(PersonPart::Shoulder(side)) => {
                    seen[2] += 1;
                    near(tf.scale, girth, 1e-4, "(g) arm scale");
                    let pivot = at(p).translation;
                    let top = tf.transform_point(Vec3::Y * (ARM_LEN * 0.5 + ARM_R));
                    assert!(top.distance(pivot) <= 0.002 + eps, "{tag} (a) shoulder gap {}", top.distance(pivot));
                    let x = w.get::<Transform>(p).unwrap().translation.x;
                    assert!((x - side * SHOULDER_X * s).abs() < 1e-4, "{tag} (e) shoulder x {x}");
                }
                Some(PersonPart::Hip(_)) => {
                    seen[3] += 1;
                    near(tf.scale, girth, 1e-4, "(g) leg scale");
                    let top = tf.transform_point(Vec3::Y * (LEG_LEN * 0.5 + LEG_R)).y - (STAND - HIP_LEN * 0.5 - HIP_R);
                    let foot = tf.transform_point(-Vec3::Y * (LEG_LEN * 0.5 + LEG_R)).y;
                    assert!((top - 0.03).abs() <= eps && (foot - 0.02).abs() <= eps, "{tag} (d) hip {top} foot {foot}");
                }
                _ => seen[4] += 1,
            }
        }
        assert_eq!(seen, [1, 1, 2, 2, 2], "{tag} brow, hand, arms, legs, torso+head");
    }

    #[test]
    fn lod_limbs_1_real_lod_switch_keeps_every_joint() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<StandardMaterial>()
            .insert_resource(LocalMeshLodFeel { preset: GraphicsPreset::Low })
            .add_systems(Update, apply_presence_mesh_lod);
        crate::test_env::single_thread(&mut app); // no test_env lock is taken; no IO
        // The spawn alone, before any apply, must already hold every joint.
        bevy::ecs::system::RunSystemOnce::run_system_once(app.world_mut(), spawn_human_presence).unwrap();
        ll1_check(&mut app, presence_lod_scale(GraphicsPreset::Low), "spawn Low");
        app.update();
        ll1_check(&mut app, presence_lod_scale(GraphicsPreset::Low), "first apply Low");
        use GraphicsPreset::*;
        for p in [Mobile, Medium, High, Ultra, Low] {
            app.world_mut().resource_mut::<LocalMeshLodFeel>().preset = p;
            app.update();
            ll1_check(&mut app, presence_lod_scale(p), &format!("{p:?}"));
        }
        let mut q = app.world_mut().query::<(&PersonPart, &mut Transform)>();
        let mut posed = Vec::new();
        for (part, mut tf) in q.iter_mut(app.world_mut()) {
            match *part {
                PersonPart::Waist => tf.rotation = Quat::from_rotation_x(0.29),
                PersonPart::Shoulder(side) => tf.rotation = Quat::from_rotation_x(-0.8) * Quat::from_rotation_z(side * 0.17),
                _ => continue,
            }
            posed.push(tf.rotation);
        }
        app.world_mut().resource_mut::<LocalMeshLodFeel>().preset = High;
        app.update();
        let after: Vec<Quat> = q.iter(app.world()).filter(|(p, _)| matches!(p, PersonPart::Waist | PersonPart::Shoulder(_))).map(|(_, tf)| tf.rotation).collect();
        assert_eq!(after, posed, "LOD switch kept the pose");
        ll1_check(&mut app, presence_lod_scale(High), "posed High");
    }

    /// PLAYER-BODY-1, widened by PLACEHOLDER-SWEEP-1. The rig lane needs the file on disk, the glTF assets and no UAL1 body, and
    /// no preset gate (Sherif's newer no-capsule-people word beats VISUAL_TARGET "Low = capsule"). Low and Mobile are the cheaper
    /// body: no shadow; Medium and up cast one.
    #[test]
    fn pb1_the_rig_lane_needs_the_file_at_every_preset() {
        assert!(traveler_body_lane(true, true, false));
        assert!(!traveler_body_lane(false, true, false), "no file");
        assert!(!traveler_body_lane(true, false, false), "no glTF assets");
        assert!(!traveler_body_lane(true, true, true), "UAL1 already the lane");
        for p in [GraphicsPreset::Mobile, GraphicsPreset::Low] {
            assert!(!rig_casts_shadow(&mesh_lod::plan_for_preset(p)), "{p:?} is the cheaper body");
        }
        for p in [GraphicsPreset::Medium, GraphicsPreset::High, GraphicsPreset::Ultra] {
            assert!(rig_casts_shadow(&mesh_lod::plan_for_preset(p)), "{p:?} casts");
        }
    }

    /// PLAYER-BODY-1. The clip follows the real ground speed: still under the idle speed, the clip's own pace at 1.35 m/s,
    /// faster as the player sprints and never past the cap; the idle frame sits inside the 1.333 s Walk clip.
    #[test]
    fn pb1_walk_rate_follows_speed_and_idles() {
        assert_eq!(body_walk_rate(0.0), 0.0);
        assert_eq!(body_walk_rate(PLAYER_IDLE_SPEED - 0.01), 0.0);
        assert!(body_walk_rate(PLAYER_IDLE_SPEED) > 0.0);
        assert!((body_walk_rate(PLAYER_WALK_CLIP_SPEED) - 1.0).abs() < 1e-6);
        assert!(body_walk_rate(2.7) > body_walk_rate(1.35) && body_walk_rate(1.35) > body_walk_rate(0.8));
        assert_eq!(body_walk_rate(40.0), PLAYER_RATE_MAX, "capped");
        assert!(body_walk_rate(0.2) >= 0.5, "a slow shuffle still reads as steps");
        const _: () = assert!(PLAYER_IDLE_AT > 0.0 && PLAYER_IDLE_AT < 1.3333); // the idle frame is inside the Walk clip
    }

    /// PLAYER-BODY-1. The stance still reads on the rig: no lean at rest, the reach and bow tells lean the whole figure forward, small.
    #[test]
    fn pb1_the_rig_leans_with_the_stance() {
        assert_eq!(body_lean(0.0, BodyTell::default(), 0.0), 0.0);
        let reach = body_lean(1.0, BodyTell::default(), 0.0);
        assert!(reach > 0.1 && reach < 0.35, "a reach leans {reach} rad");
        assert!(body_lean(0.5, BodyTell::default(), 0.0) < reach, "half a reach leans less");
    }

    /// PLACEHOLDER-SWEEP-1. The cheaper Low body: the rig's late-arriving meshes cast no shadow on Low, and cast again after a
    /// switch to Medium; a mesh outside the rig is never touched.
    #[test]
    fn ps1_low_rig_meshes_skip_the_shadow_and_medium_restores_it() {
        use bevy::light::NotShadowCaster;
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).insert_resource(LocalMeshLodFeel { preset: GraphicsPreset::Low }).add_systems(Update, rig_shadow_for_preset);
        let mesh = Mesh3d::default();
        let root = app.world_mut().spawn(TravelerBodyRoot).id();
        let scene = app.world_mut().spawn(ChildOf(root)).id();
        let part = app.world_mut().spawn((mesh.clone(), ChildOf(scene))).id();
        let other = app.world_mut().spawn(mesh).id();
        app.update();
        let has = |app: &App, e: Entity| app.world().entity(e).contains::<NotShadowCaster>();
        assert!(has(&app, part) && !has(&app, scene) && !has(&app, other), "Low: only the rig's mesh skips the shadow");
        app.world_mut().resource_mut::<LocalMeshLodFeel>().preset = GraphicsPreset::Medium;
        app.update();
        assert!(!has(&app, part), "Medium casts again");
    }

    /// PLAYER-BODY-1, widened by PLACEHOLDER-SWEEP-1. The real startup system picks the lane: with the licensed file on disk
    /// every preset (Low and Mobile too) spawns the rig root (no Mesh3d, no PersonPart children, the scene child); an asset root
    /// without the file spawns the capsule stack (the no-file fallback).
    #[test]
    fn pb1_startup_picks_the_lane() {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").canonicalize().unwrap();
        let bare = std::env::temp_dir().join(format!("ps1-no-rig-{}", std::process::id()));
        std::fs::create_dir_all(bare.join("assets")).unwrap();
        for (preset, at, rig) in [
            (GraphicsPreset::Medium, &root, true), (GraphicsPreset::High, &root, true), (GraphicsPreset::Low, &root, true),
            (GraphicsPreset::Mobile, &root, true), (GraphicsPreset::Low, &bare, false),
        ] {
            crate::test_env::with_bevy_asset_root(at, || {
                let mut app = App::new();
                app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()))
                    .init_asset::<Mesh>()
                    .init_asset::<StandardMaterial>()
                    .init_asset::<Gltf>()
                    .init_asset::<bevy::world_serialization::WorldAsset>()
                    .insert_resource(LocalMeshLodFeel { preset })
                    .add_systems(Startup, spawn_human_presence);
                crate::test_env::single_thread(&mut app);
                app.update();
                let world = app.world_mut();
                let mut q = world.query_filtered::<(Entity, Has<TravelerBodyRoot>, Has<Mesh3d>), With<HumanPresence>>();
                let rows: Vec<_> = q.iter(world).collect();
                assert_eq!(rows.len(), 1, "{preset:?}: one player");
                assert_eq!((rows[0].1, rows[0].2), (rig, !rig), "{preset:?}: rig lane {rig}");
                let mut scenes = world.query_filtered::<&Transform, With<TravelerBodyScene>>();
                if rig {
                    let tf = scenes.single(world).expect("one scene child");
                    assert_eq!(tf.translation, Vec3::new(0.0, -STAND, 0.0), "feet on the ground");
                    assert!(world.contains_resource::<TravelerBodyGltf>());
                    let mut parts = world.query::<&PersonPart>();
                    assert_eq!(parts.iter(world).count(), 0, "no capsule joints on the rig");
                } else {
                    assert_eq!(scenes.iter(world).count(), 0);
                    assert!(!world.contains_resource::<TravelerBodyGltf>());
                }
            });
        }
    }

    /// HERO-CAM-FRAME-1: the closer default stays inside the wheel zoom range,
    /// and the Sanctuary look-at height stays above the hero's feet.
    #[test]
    fn hero_cam_frame_1_closer_default_stays_in_zoom_bounds_and_looks_above_feet() {
        let d = default_orbit_distance();
        assert!((d - 7.8).abs() < 1e-4, "default distance {d}");
        assert!(d > CAM_DIST_MIN && d < CAM_DIST_MAX, "default {d} outside zoom bounds");
        assert!(CAM_DIST_MIN < d && CAM_DIST_MAX > 11.0, "zoom range still reaches the old far view");
        assert_eq!(CAM_DIST_MIN, 2.2);
        assert_eq!(CAM_DIST_MAX, 16.0);
        let look = follow_look_height_for_realm(None);
        assert!(look > 0.0, "look-at {look} is not above the feet");
        assert_eq!(look, SANCTUARY_FOLLOW_LOOK_Y);
        // About 41% larger on screen than the old 11 m default.
        assert!((11.0 / d) > 1.35 && (11.0 / d) < 1.50, "scale {}", 11.0 / d);
    }

    // SIM-SHARED-1 r2: verbatim BASE apply_locomotion (1326d6ac:1430-1639) with its verbatim
    // BASE helpers approach_horizontal (1407-1428) and push_out_of_plate_edge (1705-1716).
    fn base_approach_horizontal(current: Vec2, wish: Vec2, accel: f32, decel: f32, dt: f32) -> Vec2 {
        if wish.length_squared() < 1e-8 {
            let speed = current.length();
            let max_step = decel * dt;
            if speed <= max_step {
                return Vec2::ZERO;
            }
            return current * ((speed - max_step) / speed);
        }
        let wish_speed = wish.length();
        let dir = wish / wish_speed;
        let along = current.dot(dir).max(0.0);
        let along = along + (wish_speed - along).clamp(-accel * dt, accel * dt);
        let side = current - dir * current.dot(dir);
        let side_speed = side.length();
        let side = if side_speed <= decel * dt {
            Vec2::ZERO
        } else {
            side * ((side_speed - decel * dt) / side_speed)
        };
        (dir * along + side).clamp_length_max(current.length().max(wish_speed))
    }
    fn push_out_of_plate_edge(xz: Vec2, realm: Option<u8>) -> (Vec2, Vec2) {
        if !crate::terrain::terrace_shown(realm) {
            let b = crate::terrain::PLAY_HALF - PLAYER_TRUNK_RADIUS;
            let at = xz.clamp(Vec2::splat(-b), Vec2::splat(b));
            return (at, (at - xz).normalize_or_zero());
        }
        let bound = crate::terrain::SHELF_OUTER[crate::terrain::SHELF_COUNT - 1] - PLAYER_TRUNK_RADIUS;
        let r = xz.length();
        if r <= bound {
            return (xz, Vec2::ZERO);
        }
        let at = xz.normalize_or_zero() * bound;
        (at, (at - xz).normalize_or_zero())
    }
    fn base_apply_locomotion(
        input: Res<PlayerInput>,
        time: Res<Time<Fixed>>,
        bond: Option<Res<CompanionBond>>,
        body: Option<Res<LivingBody>>,
        door: Option<Res<LaunchDoor>>,
        house: Option<Res<HouseLabel>>,
        preset: Option<Res<ControlPreset>>,
        mut orbit: Option<ResMut<FollowOrbit>>,
        mut facing: Option<ResMut<BodyFacing>>,
        keyboard: Option<Res<ButtonInput<KeyCode>>>,
        move_keys: Option<Res<MoveKeySnapshot>>,
        settings: Option<Res<LocalSettingsState>>,
        mut latch: ResMut<JumpLatch>,
        mut landing: ResMut<LandingRecovery>,
        mut presence: ResMut<SoftPresence>,
        trees: (
            Option<Res<crate::living_practice_loop::SoftPlayerRealm>>,
            Option<Res<crate::vegetation::FieldTrunks>>,
            Option<Res<crate::wood_expedition::WoodHub>>,
            Option<Res<crate::hex_travel::HexTravelState>>,
            Option<Res<crate::homeland::HomelandSolids>>,
        ),
    ) {
        // PLAYTEST-STRAFE-FIX-1 — snapshot last tick's end before integrating.
        // CARD JUMP-BUFFER-1 — reseat guard, read before anything moves the position this tick.
        let seated = presence.curr_tick == Some(presence.position);
        presence.prev_tick = Some(presence.position);
        let dt = time.delta_secs();
        // Clamp tick begins at 0. A tick that starts above zero is locked, including
        // the ninth fixed step, whose subtract reaches zero. f32 `0.15 - 9*(1/60)`
        // leaves ~1e-8; that dust must not hold a tenth locked step.
        let recovering = landing.remaining > 0.0;
        let mut next_remaining = (landing.remaining - dt).max(0.0);
        if next_remaining < dt * 1.0e-3 {
            next_remaining = 0.0;
        }
        landing.remaining = next_remaining;
        let sprint_ok = body.as_ref().map(|b| b.can_sprint()).unwrap_or(true);
        let mut speed = if input.sprint && sprint_ok {
            SPRINT
        } else {
            WALK
        };
        if let Some(b) = body.as_ref() {
            speed *= b.carry_mul();
        }
        if bond.map(|b| b.mounted).unwrap_or(false) {
            speed *= 1.28;
        }
        // CARD STILL-BEFORE-YARD-1 — wish and jump only in the open yard.
        // A closed gate zeros horizontal velocity so a walk stops. Gravity still runs below.
        // A missing door or house keeps today's move.
        let carried = Vec2::new(presence.velocity.x, presence.velocity.z);
        let mut wish_vel = Vec2::ZERO;
        let began_grounded = presence.grounded;
        let yard_step = match (door.as_deref(), house.as_deref()) {
            (Some(door), Some(label)) => *door == LaunchDoor::InYard && !label.settings_open,
            _ => true,
        };
        if yard_step {
            // CARD MOVE-STRAFE-DEFAULT-1 — yaw 0 keeps today's wish (x, 0, -y).
            let preset_now = preset.as_deref().copied().unwrap_or_default();
            let orbit_yaw = orbit.as_deref().map(|o| o.yaw).unwrap_or(0.0);
            let keys = keyboard_axes(
                |code| move_key_held(code, move_keys.as_deref(), keyboard.as_deref()),
                settings.as_deref().map(|state| &state.inner),
            );
            let facing_yaw = facing.as_deref().map(|f| f.yaw).unwrap_or(PI);
            let wish = strafe_wish(preset_now, input.movement, keys, orbit_yaw, facing_yaw);
            if preset_now == ControlPreset::Classic && keys.x != 0.0 {
                if let Some(facing) = facing.as_deref_mut() {
                    // A is -1. Subtracting that increases yaw: a left turn.
                    facing.yaw = wrap_pi(facing.yaw - keys.x * CLASSIC_TURN_RATE * dt);
                    facing.turning = true;
                    let followed = wrap_pi(facing.yaw + PI);
                    if let Some(orbit) = orbit.as_deref_mut() {
                        orbit.yaw = followed;
                    }
                }
            } else if let Some(facing) = facing.as_deref_mut() {
                facing.turning = false;
                if preset_now == ControlPreset::Modern && wish.length_squared() > 1e-8 {
                    facing.yaw = camera_forward_yaw(orbit_yaw);
                }
            }
            wish_vel = Vec2::new(wish.x * speed, wish.z * speed);
            // CARD MOVE-FEEL-1 — no air control. Takeoff and landing snap below.
            if began_grounded {
                let horiz = base_approach_horizontal(
                    carried,
                    wish_vel,
                    MOVE_ACCEL,
                    MOVE_DECEL,
                    dt,
                );
                presence.velocity.x = horiz.x;
                presence.velocity.z = horiz.y;
            }
        } else {
            presence.velocity.x = 0.0;
            presence.velocity.z = 0.0;
            if let Some(facing) = facing.as_deref_mut() {
                facing.turning = false;
            }
        }
        presence.velocity.y -= GRAVITY * dt;
        // CARD JUMP-BUFFER-1 — the clamp-landing flag is read and cleared on every tick.
        let clamp_landed = std::mem::take(&mut latch.clamp_landed);
        let buffered = yard_step && latch.buffer > 0.0 && clamp_landed && seated;
        if recovering {
            // CARD JUMP-PRESS-1 — old buffer dropped; a fresh open-yard, seated press is held for the first allowed tick.
            latch.pending &= yard_step && seated;
            latch.buffer = 0.0;
        } else if presence.grounded && buffered {
            // Buffered jump on the first grounded tick after a clamp landing: one press, one jump.
            presence.velocity.y = JUMP;
            presence.grounded = false;
            latch.pending = false;
            latch.buffer = 0.0;
        } else if yard_step && presence.grounded && latch.pending {
            presence.velocity.y = JUMP;
            presence.grounded = false;
            latch.pending = false;
            latch.buffer = 0.0;
        } else if !presence.grounded {
            // Airborne: a pending edge arms the buffer, then it decrements on the same tick.
            // Decrement on airborne ticks only. Pending never carries to landing (no auto-hop).
            if yard_step && latch.pending {
                latch.buffer = JUMP_BUFFER_SECS;
            }
            latch.pending = false;
            latch.buffer = if yard_step { latch.buffer - dt } else { 0.0 };
        } else {
            // Grounded tick that does not fire: drop the buffer; a paused grounded press keeps pending.
            latch.buffer = 0.0;
        }
        if began_grounded && !presence.grounded {
            let snap = if wish_vel.length_squared() > 1e-8 { wish_vel } else { carried };
            presence.velocity.x = snap.x;
            presence.velocity.z = snap.y;
        }
        let (velocity, pre_y) = (presence.velocity, presence.position.y);
        presence.position += velocity * dt;
        // CARD PT-COLLIDE-1 — trunks and yard rocks push out on x/z, only for the set shown in this realm.
        use crate::living_ecology::{yard_rocks_shown, yard_trees_shown, YARD_ROCK_SPOTS, YARD_TREE_SPOTS, YARD_TRUNK_R};
        let realm = trees.0.as_ref().and_then(|realm| realm.current);
        let yard = yard_trees_shown(realm).then_some(YARD_TREE_SPOTS).into_iter().flatten().map(|spot| (spot.xz(), YARD_TRUNK_R));
        let field = trees.1.iter().flat_map(|f| f.0.iter().copied());
        let owned = crate::wood_expedition::owned_blocker(trees.2.as_deref(), trees.3.as_ref().map(|state| state.current), realm);
        let feet = silhouette().feet;
        let mut vel = presence.velocity;
        crate::collide::push_out_clear(&mut presence.position, &mut vel, yard);
        // CARD ROCK-SHAPE-1 — yard rocks push as their yawed mesh ellipse, only while the feet are under the rock top.
        for spot in yard_rocks_shown(realm).then_some(YARD_ROCK_SPOTS).into_iter().flatten() {
            crate::collide::push_out_of_rock(&mut presence.position, &mut vel, spot, STAND, feet);
        }
        crate::collide::push_out_clear(&mut presence.position, &mut vel, field.chain(owned).chain(crate::collide::prop_solids(trees.3.as_ref().map(|s| s.current), realm)).chain(trees.4.iter().flat_map(|h| h.0.iter().copied())));
        if crate::water::water_shown(realm) { push_out_of_moat(&mut presence.position, &mut vel); }
        let plan = crate::terrain::live_plan(settings.as_deref());
        push_out_of_riser_lips(&mut presence.position, &mut vel, plan, realm, pre_y);
        presence.velocity = vel;
        // CARD TERRAIN-GROUND-1 / YARD-EDGE-1 — outer shelf bound after the push-outs; outward vel drops M8-style.
        let (plate, n) = push_out_of_plate_edge(presence.position.xz(), realm);
        (presence.position.x, presence.position.z) = (plate.x, plate.y);
        let into = presence.velocity.x * n.x + presence.velocity.z * n.y;
        if into < 0.0 {
            presence.velocity.x -= into * n.x;
            presence.velocity.z -= into * n.y;
        }
        // The landing snap below reads `wish_vel`; at the edge it keeps only the part along the bound.
        let (_, rim) = push_out_of_plate_edge(presence.position.xz() + wish_vel * dt, realm);
        wish_vel -= wish_vel.dot(rim).min(0.0) * rim;
        let ground = crate::terrain::ground_offset(presence.position.x, presence.position.z, plan, realm);
        let hip = STAND + ground;
        let tread_drop = ground < -1e-4;
        if tread_drop && presence.grounded && presence.position.y > hip + 1e-4 && presence.position.y <= STAND {
            let still = wish_vel.length_squared() < 1e-8
                && Vec2::new(presence.velocity.x, presence.velocity.z).length_squared() < 1e-8
                && presence.velocity.y <= 1e-4;
            if still {
                presence.position.y = hip;
                presence.velocity.y = 0.0;
                latch.clamp_landed = true;
            } else {
                presence.grounded = false;
            }
        }
        if presence.position.y <= hip {
            // Airline is the pre-clamp grounded flag plus the seated guard.
            // Height and vertical speed do not arm recovery by themselves.
            let landed_from_air = !presence.grounded && seated;
            presence.position.y = hip;
            presence.velocity.y = 0.0;
            presence.grounded = true;
            if landed_from_air {
                latch.pending = false;
                latch.buffer = 0.0;
                latch.clamp_landed = false;
                landing.remaining = LANDING_RECOVERY_SECS;
                if wish_vel.length_squared() > 1e-8 {
                    presence.velocity.x = wish_vel.x;
                    presence.velocity.z = wish_vel.y;
                }
            } else {
                latch.clamp_landed = true;
            }
        }
        presence.curr_tick = Some(presence.position);
    }

    #[derive(Clone, Copy, Debug)]
    struct Ss1Frame {
        movement: Vec2,
        sprint: bool,
        jump: bool,
        mounted: bool,
        heavy: bool,
    }

    fn ss1_frame(movement: Vec2, sprint: bool, mounted: bool, heavy: bool) -> Ss1Frame {
        Ss1Frame { movement, sprint, jump: false, mounted, heavy }
    }

    fn ss1_world(start: Vec3, realm: Option<u8>) -> World {
        let mut world = World::new();
        let mut fixed = Time::<Fixed>::from_hz(60.0);
        fixed.advance_by(std::time::Duration::from_secs_f64(1.0 / 60.0));
        world.insert_resource(fixed);
        world.insert_resource(crate::input::PlayerInput::default());
        world.insert_resource(JumpLatch::default());
        world.insert_resource(LandingRecovery::default());
        world.insert_resource(SoftPresence {
            position: start,
            curr_tick: Some(start),
            ..Default::default()
        });
        world.insert_resource(crate::living_practice_loop::SoftPlayerRealm { current: realm });
        world.insert_resource(CompanionBond::default());
        world.insert_resource(LivingBody::default());
        world
    }

    type Ss1Snap = (Vec3, Vec3, bool, Option<Vec3>, Option<Vec3>, bool, f32, bool, f32);

    fn ss1_snap(world: &World) -> Ss1Snap {
        let p = world.resource::<SoftPresence>();
        let l = world.resource::<JumpLatch>();
        (p.position, p.velocity, p.grounded, p.prev_tick, p.curr_tick, l.pending, l.buffer, l.clamp_landed, world.resource::<LandingRecovery>().remaining)
    }

    /// Runs the verbatim BASE system and the real HEAD apply_locomotion system on
    /// identical worlds, frame by frame, and asserts every state field is equal.
    fn ss1_run(start: Vec3, realm: Option<u8>, frames: &[Ss1Frame]) -> Vec<Ss1Snap> {
        use bevy::ecs::system::RunSystemOnce;
        let mut base = ss1_world(start, realm);
        let mut head = ss1_world(start, realm);
        let mut out = Vec::new();
        for f in frames {
            for w in [&mut base, &mut head] {
                w.resource_mut::<crate::input::PlayerInput>().movement = f.movement;
                w.resource_mut::<crate::input::PlayerInput>().sprint = f.sprint;
                if f.jump {
                    w.resource_mut::<JumpLatch>().pending = true;
                }
                w.resource_mut::<CompanionBond>().mounted = f.mounted;
                w.resource_mut::<LivingBody>().heavy = f.heavy;
            }
            base.run_system_once(base_apply_locomotion).expect("BASE system runs");
            head.run_system_once(apply_locomotion).expect("HEAD system runs");
            let (b, h) = (ss1_snap(&base), ss1_snap(&head));
            assert_eq!(h, b, "HEAD apply_locomotion differs from verbatim BASE");
            out.push(h);
        }
        out
    }

    /// SIM-SHARED-1 golden (r2): the verbatim BASE apply_locomotion system (with carry,
    /// trunk/rock/prop/moat push-outs, riser lips, terrain ground_offset, tread drop and
    /// the real hip) vs the real HEAD apply_locomotion system, run side by side on
    /// identical worlds at the 60 Hz FixedUpdate dt. Every state field is compared each
    /// frame, and exact positions, velocities and flags are pinned.
    #[test]
    fn sim_shared_1_golden_movement_walk_sprint_mounted_stop_bounds_matches_base() {
        let fwd = Vec2::new(0.0, 1.0);
        let origin = Vec3::new(0.0, STAND, 0.0);
        let plan = crate::terrain::live_plan(None);

        // 1. Walk 30 frames (-Z), then release for 10 frames (stop).
        let walk = vec![ss1_frame(fwd, false, false, false); 30];
        let o = ss1_run(origin, None, &walk);
        assert_eq!((o[29].0, o[29].1), (Vec3::new(0.0, 0.9, -1.5211108), Vec3::new(0.0, 0.0, -3.4)));
        let mut walk_stop = walk.clone();
        walk_stop.extend(vec![ss1_frame(Vec2::ZERO, false, false, false); 10]);
        let o = ss1_run(origin, None, &walk_stop);
        assert_eq!((o[39].0, o[39].1), (Vec3::new(0.0, 0.9, -1.614444), Vec3::ZERO));

        // 2. Sprint 30 frames: vz = -5.4.
        let o = ss1_run(origin, None, &vec![ss1_frame(fwd, true, false, false); 30]);
        assert_eq!((o[29].0, o[29].1), (Vec3::new(0.0, 0.9, -2.2233336), Vec3::new(0.0, 0.0, -5.4)));

        // 3. Mounted sprint 30 frames: vz = -5.4 * 1.28 = -6.912.
        let o = ss1_run(origin, None, &vec![ss1_frame(fwd, true, true, false); 30]);
        assert_eq!((o[29].0, o[29].1), (Vec3::new(0.0, 0.9, -2.6598673), Vec3::new(0.0, 0.0, -6.912)));

        // 4. Carry (LivingBody heavy, carry_mul 0.82) 30 frames: walk vz = -3.4 * 0.82 = -2.788,
        //    sprint vz = -5.4 * 0.82 = -4.428.
        let o = ss1_run(origin, None, &vec![ss1_frame(fwd, false, false, true); 30]);
        assert_eq!((o[29].0, o[29].1), (Vec3::new(0.0, 0.9, -1.2783334), Vec3::new(0.0, 0.0, -2.788)));
        let o = ss1_run(origin, None, &vec![ss1_frame(fwd, true, false, true); 30]);
        assert_eq!((o[29].0, o[29].1), (Vec3::new(0.0, 0.9, -1.8997998), Vec3::new(0.0, 0.0, -4.428)));

        // 5. Trunk push-out: start at x = -3.4 beside the yard tree at (-4.4, -1.3) and walk -X.
        //    The body stops at x = -3.88 (trunk edge plus PLAYER_TRUNK_RADIUS) with vx = 0.
        let o = ss1_run(Vec3::new(-3.4, STAND, -1.3), None, &vec![ss1_frame(Vec2::new(-1.0, 0.0), false, false, false); 40]);
        assert_eq!((o[39].0, o[39].1), (Vec3::new(-3.88, 0.9, -1.3), Vec3::ZERO));
        assert!(o[39].0.x > -4.4 + crate::living_ecology::YARD_TRUNK_R, "held outside the trunk");

        // 6. Moat push-out: standing still at r = 50 inside the Sanctuary moat annulus is pushed
        //    to the inner edge x = 47.7 (BATH_INNER - PLAYER_TRUNK_RADIUS).
        let o = ss1_run(Vec3::new(50.0, STAND, 0.0), None, &vec![ss1_frame(Vec2::ZERO, false, false, false); 1]);
        assert_eq!((o[0].0, o[0].1), (Vec3::new(47.7, -0.48000002, 0.0), Vec3::ZERO));

        // 7. Riser-lip push-out: from the shelf 1 tread at r = 43, walking inward (-X) stops at
        //    x = 42.3 (court rim 42 + PLAYER_TRUNK_RADIUS) with vx = 0.
        let shelf_hip = STAND + crate::terrain::ground_offset(43.0, 0.0, plan, None);
        let o = ss1_run(Vec3::new(43.0, shelf_hip, 0.0), None, &vec![ss1_frame(Vec2::new(-1.0, 0.0), false, false, false); 40]);
        assert_eq!((o[39].0, o[39].1), (Vec3::new(42.3, -0.48000002, 0.0), Vec3::ZERO));

        // 8. Non-zero ground_offset: shelf 1 at r = 45 has offset -1.38, hip -0.48. Walk 30 frames.
        assert_eq!(crate::terrain::ground_offset(45.0, 0.0, plan, None), -1.38);
        let hip45 = STAND - 1.38;
        let o = ss1_run(Vec3::new(45.0, hip45, 0.0), None, &walk);
        assert_eq!((o[29].0, o[29].1, o[29].2), (Vec3::new(45.0, -0.48000002, -1.5211108), Vec3::new(0.0, 0.0, -3.4), true));

        // 9. Tread drop, still: at r = 45 and y = STAND over the lower tread, the still body snaps
        //    down to the hip -0.48 on the first tick.
        let o = ss1_run(Vec3::new(45.0, STAND, 0.0), None, &vec![ss1_frame(Vec2::ZERO, false, false, false); 2]);
        assert_eq!((o[0].0, o[0].2, o[0].7), (Vec3::new(45.0, -0.48000002, 0.0), true, true));

        // 10. Tread drop, moving: walking off leaves the ground (frame 1 airborne), falls, and
        //     lands on the hip at frame 25 with landing recovery armed.
        let o = ss1_run(Vec3::new(45.0, STAND, 0.0), None, &walk);
        assert_eq!((o[0].0, o[0].1, o[0].2), (Vec3::new(45.0, 0.895, -0.007777779), Vec3::new(0.0, -0.3, -0.4666667), false));
        assert_eq!((o[19].0.y, o[19].2), (-0.15000007, false));
        assert_eq!((o[24].0, o[24].2, o[24].8), (Vec3::new(45.0, -0.48000002, -0.29222226), true, 0.116666675));
        assert_eq!((o[29].0, o[29].1), (Vec3::new(45.0, -0.48000002, -0.5755556), Vec3::new(0.0, 0.0, -3.4)));

        // 11. Jump while walking, 51 frames: takeoff on frame 1, landed by frame 50 with recovery.
        let mut jump = vec![Ss1Frame { movement: fwd, sprint: false, jump: true, mounted: false, heavy: false }];
        jump.extend(vec![ss1_frame(fwd, false, false, false); 50]);
        let o = ss1_run(origin, None, &jump);
        assert_eq!((o[0].0, o[0].1, o[0].2), (Vec3::new(0.0, 1.0103333, -0.056666672), Vec3::new(0.0, 6.62, -3.4), false));
        assert_eq!((o[19].0.y, o[19].2), (2.1566665, false));
        assert_eq!((o[49].0, o[49].1, o[49].2, o[49].8), (Vec3::new(0.0, 0.9, -2.8333318), Vec3::new(0.0, 0.0, -3.4), true, 0.08333334));

        // 12. Square plate rail (realm 1, no terrace): sprint +X clamps at x = 27.7.
        let b = crate::terrain::PLAY_HALF - PLAYER_TRUNK_RADIUS;
        let o = ss1_run(Vec3::new(b - 0.1, STAND, 0.0), Some(1), &vec![ss1_frame(Vec2::new(1.0, 0.0), true, false, false); 20]);
        assert_eq!((o[19].0, o[19].1), (Vec3::new(27.7, 0.9, 0.0), Vec3::ZERO));

        // 13. Circular outer shelf bound (realm None): sprint +X clamps at x = 859.69995.
        let cb = crate::terrain::SHELF_OUTER[crate::terrain::SHELF_COUNT - 1] - PLAYER_TRUNK_RADIUS;
        let hipc = STAND + crate::terrain::ground_offset(cb - 0.1, 0.0, plan, None);
        let o = ss1_run(Vec3::new(cb - 0.1, hipc, 0.0), None, &vec![ss1_frame(Vec2::new(1.0, 0.0), true, false, false); 20]);
        assert_eq!((o[19].0, o[19].1), (Vec3::new(859.69995, -6.2799997, 0.0), Vec3::ZERO));

        // approach_horizontal wrapper still matches its verbatim BASE body.
        let dt = 1.0_f32 / 60.0_f32;
        let turned = approach_horizontal(Vec2::new(2.0, 0.0), Vec2::new(0.0, -3.4), MOVE_ACCEL, MOVE_DECEL, dt);
        assert_eq!(turned, base_approach_horizontal(Vec2::new(2.0, 0.0), Vec2::new(0.0, -3.4), MOVE_ACCEL, MOVE_DECEL, dt));
        assert_eq!(turned, Vec2::new(1.1999999, -0.4666667));
    }

    // ---- LEDGE-ESCAPE-1 ----------------------------------------------------
    // Stick for a world direction (x, z): yaw 0 maps the stick (x, y) to (x, 0, -y).
    const LE1_PLAN: crate::terrain::TerrainPlan = crate::terrain::terrain_plan(shared::local_settings::GraphicsPreset::Medium);

    fn le1_place(app: &mut App, at: Vec3) {
        let mut p = app.world_mut().resource_mut::<SoftPresence>();
        (p.position, p.velocity, p.grounded) = (at, Vec3::ZERO, true);
        (p.prev_tick, p.curr_tick) = (Some(at), Some(at));
    }

    fn le1_shelf_hip() -> f32 {
        STAND + crate::terrain::SHELF_Y[1] - crate::terrain::PLAY_FLOOR_Y
    }

    /// mf_fresh plus the LEDGE-ESCAPE-1 rescue system, as HumanPresencePlugin runs it.
    fn le1_rescue_app() -> App {
        let mut app = mf_fresh();
        app.init_resource::<LedgeRescue>()
            .add_systems(FixedUpdate, ledge_rescue.after(apply_locomotion));
        app
    }

    fn le1_on_court(app: &App) -> bool {
        let p = app.world().resource::<SoftPresence>();
        p.position.xz().length() < crate::terrain::COURT_RADIUS && p.grounded && (p.position.y - STAND).abs() < 0.02
    }

    /// Bound 1: verbatim BASE behaviour. Locomotion alone (no rescue system), a body
    /// grounded on shelf 1 at r 44 on +X holding inward for 600 ticks stays on shelf 1
    /// at the lip, r = 42.3.
    #[test]
    fn ledge_escape_1_base_inward_hold_600_ticks_stays_stuck_on_shelf_one() {
        let mut app = mf_fresh();
        le1_place(&mut app, Vec3::new(44.0, le1_shelf_hip(), 0.0));
        mf_stick(&mut app, -1.0, 0.0, false);
        for tick in 0..600 {
            jb_step(&mut app);
            let p = app.world().resource::<SoftPresence>();
            let r = p.position.xz().length();
            assert!(r > crate::terrain::COURT_RADIUS, "tick {tick} r {r} reached the court");
            assert!((p.position.y - le1_shelf_hip()).abs() < 0.01, "tick {tick} y {}", p.position.y);
        }
        let r = app.world().resource::<SoftPresence>().position.xz().length();
        assert!((r - (crate::terrain::COURT_RADIUS + PLAYER_TRUNK_RADIUS)).abs() < 0.01, "stuck r {r}");
    }

    /// Bound 3/4: the same 600-tick inward hold, with the rescue, ends on the court.
    #[test]
    fn ledge_escape_1_inward_hold_600_ticks_ends_on_court() {
        let mut app = le1_rescue_app();
        le1_place(&mut app, Vec3::new(44.0, le1_shelf_hip(), 0.0));
        mf_stick(&mut app, -1.0, 0.0, false);
        let mut first = None;
        for tick in 1..=600 {
            jb_step(&mut app);
            if first.is_none() && le1_on_court(&app) {
                first = Some(tick);
            }
        }
        assert!(le1_on_court(&app), "not on court: {:?}", app.world().resource::<SoftPresence>().position);
        // Walks from r 44 to the lip at 42.3 (progress), then 90 stuck ticks.
        assert_eq!(first, Some(122), "rescue tick");
        assert_eq!(app.world().resource::<LedgeRescue>().rescues, 1);
    }

    /// Bound 3: fires at tick 90, not at 89. Starts pressed against the lip at
    /// r 42.3, so the count begins on the first tick.
    #[test]
    fn ledge_escape_1_rescue_fires_at_90_not_before() {
        let mut app = le1_rescue_app();
        le1_place(&mut app, Vec3::new(crate::terrain::COURT_RADIUS + PLAYER_TRUNK_RADIUS, le1_shelf_hip(), 0.0));
        mf_stick(&mut app, -1.0, 0.0, false);
        for tick in 1..=89 {
            jb_step(&mut app);
            assert!(!le1_on_court(&app), "rescued early at tick {tick}");
        }
        jb_step(&mut app);
        assert!(le1_on_court(&app), "not rescued at tick 90");
        let p = app.world().resource::<SoftPresence>().position;
        assert!((p.xz().length() - (crate::terrain::COURT_RADIUS - LEDGE_COURT_INSET)).abs() < 1e-3);
        assert!((p.x - (crate::terrain::COURT_RADIUS - LEDGE_COURT_INSET)).abs() < 1e-3, "nearest court point {p}");
        let yaw = app.world().get_resource::<BodyFacing>().map(|f| f.yaw);
        if let Some(yaw) = yaw {
            assert!((yaw - (-1.0_f32).atan2(0.0)).abs() < 1e-4, "faces inward, yaw {yaw}");
        }
    }

    /// Bound 3: no held input, no rescue.
    #[test]
    fn ledge_escape_1_rescue_needs_held_input() {
        let mut app = le1_rescue_app();
        le1_place(&mut app, Vec3::new(44.0, le1_shelf_hip(), 0.0));
        mf_stick(&mut app, 0.0, 0.0, false);
        for _ in 0..300 {
            jb_step(&mut app);
        }
        assert_eq!(app.world().resource::<LedgeRescue>().rescues, 0);
        assert!(app.world().resource::<SoftPresence>().position.xz().length() > 43.9);
    }

    /// Bound 3: never while airborne.
    #[test]
    fn ledge_escape_1_rescue_never_while_airborne() {
        let mut rescue = LedgeRescue::default();
        let mut p = SoftPresence { position: Vec3::new(44.0, le1_shelf_hip() + 0.6, 0.0), grounded: false, ..Default::default() };
        for _ in 0..200 {
            assert!(!ledge_rescue_step(&mut rescue, &mut p, None, true, None, false, LE1_PLAN));
        }
        assert_eq!((rescue.rescues, rescue.stuck_ticks), (0, 0));
    }

    /// Bound 3: never mid-fight.
    #[test]
    fn ledge_escape_1_rescue_never_mid_fight() {
        let mut rescue = LedgeRescue::default();
        let mut p = SoftPresence { position: Vec3::new(44.0, le1_shelf_hip(), 0.0), grounded: true, ..Default::default() };
        for _ in 0..200 {
            assert!(!ledge_rescue_step(&mut rescue, &mut p, None, true, None, true, LE1_PLAN));
        }
        assert_eq!(rescue.rescues, 0);
        // The fight ends: the count starts again and fires 90 ticks later.
        for t in 1..=89 {
            assert!(!ledge_rescue_step(&mut rescue, &mut p, None, true, None, false, LE1_PLAN), "tick {t}");
        }
        assert!(ledge_rescue_step(&mut rescue, &mut p, None, true, None, false, LE1_PLAN));
    }

    /// Bound 3: never on a ramp, and never outside Sanctuary.
    #[test]
    fn ledge_escape_1_rescue_never_on_a_ramp_or_outside_sanctuary() {
        let a = crate::terrain::COURT_RAMP_ANGLES[2];
        let mut rescue = LedgeRescue::default();
        let mut p = SoftPresence { position: Vec3::new(a.cos() * 44.0, le1_shelf_hip(), a.sin() * 44.0), grounded: true, ..Default::default() };
        assert!(crate::terrain::on_court_ramp(p.position.x, p.position.z));
        for _ in 0..200 {
            assert!(!ledge_rescue_step(&mut rescue, &mut p, None, true, None, false, LE1_PLAN));
        }
        let mut q = SoftPresence { position: Vec3::new(44.0, le1_shelf_hip(), 0.0), grounded: true, ..Default::default() };
        for _ in 0..200 {
            assert!(!ledge_rescue_step(&mut rescue, &mut q, None, true, Some(2), false, LE1_PLAN));
        }
        assert_eq!(rescue.rescues, 0);
    }

    /// Bound 2: four ramps, four steps, each rise 0.345 m (at most 0.45), top tread at court height.
    #[test]
    fn ledge_escape_1_ramps_have_four_steps_of_at_most_0_45() {
        use crate::terrain::*;
        assert_eq!(COURT_RAMP_ANGLES.len(), 4);
        assert!(COURT_RAMP_STEPS >= 4);
        let rise = court_riser_height() / COURT_RAMP_STEPS as f32;
        assert!(rise <= 0.45 + 1e-6, "rise {rise}");
        assert!((court_riser_height() - 1.38).abs() < 1e-4);
        for k in 0..COURT_RAMP_STEPS {
            let top = crate::ledge_ramps::step_top(k);
            let below = if k == 0 { SHELF_Y[1] } else { crate::ledge_ramps::step_top(k - 1) };
            assert!(top - below <= 0.45 + 1e-5, "step {k} rise {}", top - below);
        }
        assert!((crate::ledge_ramps::step_top(COURT_RAMP_STEPS - 1) - SHELF_Y[0]).abs() < 1e-5);
        assert!(!crate::climate_plane::is_brown_beige_family(Color::srgb(
            crate::ledge_ramps::RAMP_STONE_SRGB[0],
            crate::ledge_ramps::RAMP_STONE_SRGB[1],
            crate::ledge_ramps::RAMP_STONE_SRGB[2]
        )));
    }

    /// Bound 2: every ramp climbs from shelf 1 to the court by walking inward.
    #[test]
    fn ledge_escape_1_each_ramp_climbs_to_the_court() {
        for (i, &a) in crate::terrain::COURT_RAMP_ANGLES.iter().enumerate() {
            let (c, s) = (a.cos(), a.sin());
            let mut app = le1_rescue_app();
            le1_place(&mut app, Vec3::new(c * 46.5, le1_shelf_hip(), s * 46.5));
            mf_stick(&mut app, -c, s, false);
            let mut climbed = None;
            let mut max_rise = 0.0_f32;
            let mut last_y = le1_shelf_hip();
            for tick in 1..=300 {
                jb_step(&mut app);
                let y = app.world().resource::<SoftPresence>().position.y;
                if y > last_y {
                    max_rise = max_rise.max(y - last_y);
                }
                last_y = y;
                if climbed.is_none() && le1_on_court(&app) {
                    climbed = Some(tick);
                }
            }
            assert!(climbed.is_some(), "ramp {i} never reached the court");
            assert_eq!(app.world().resource::<LedgeRescue>().rescues, 0, "ramp {i} used the rescue");
            assert!(max_rise <= 0.45 + 1e-3, "ramp {i} rise {max_rise}");
        }
    }

    /// Bound 2: a shelf-1 body cannot enter a high step through the ramp side.
    #[test]
    fn ledge_escape_1_ramp_sides_block_shelf_entry_onto_high_steps() {
        let a = crate::terrain::COURT_RAMP_ANGLES[0];
        let (c, s) = (a.cos(), a.sin());
        // Beside the top tread, outside the ramp width.
        let along = crate::terrain::COURT_RADIUS + 0.3;
        let across = crate::terrain::COURT_RAMP_HALF_WIDTH + PLAYER_TRUNK_RADIUS + 0.4;
        let (x, z) = (along * c - across * s, along * s + across * c);
        let mut app = mf_fresh();
        le1_place(&mut app, Vec3::new(x, le1_shelf_hip(), z));
        // Walk sideways toward the ramp centre line: world direction (-sin a, cos a) * -sign.
        let (wx, wz) = (s, -c);
        mf_stick(&mut app, wx, -wz, false);
        for tick in 0..120 {
            jb_step(&mut app);
            let p = app.world().resource::<SoftPresence>();
            let (_, ac) = crate::terrain::court_ramp_frame(0, p.position.x, p.position.z);
            assert!(ac.abs() >= crate::terrain::COURT_RAMP_HALF_WIDTH - 1e-3, "tick {tick} entered side, across {ac}");
            assert!((p.position.y - le1_shelf_hip()).abs() < 0.02, "tick {tick} lifted to {}", p.position.y);
        }
    }

    /// Bound 2: the moat stays blocked.
    #[test]
    fn ledge_escape_1_moat_stays_blocked() {
        let mut app = le1_rescue_app();
        le1_place(&mut app, Vec3::new(44.0, le1_shelf_hip(), 0.0));
        mf_stick(&mut app, 1.0, 0.0, false);
        for tick in 0..300 {
            jb_step(&mut app);
            let r = app.world().resource::<SoftPresence>().position.xz().length();
            assert!(r <= crate::water::BATH_INNER - PLAYER_TRUNK_RADIUS + 1e-3, "tick {tick} entered the moat r {r}");
        }
    }

    /// Bound 2: no plant stands on a ramp.
    #[test]
    fn ledge_escape_1_no_foliage_on_ramps() {
        for preset in shared::local_settings::GraphicsPreset::ALL {
            for p in crate::vegetation::vegetation_plants(preset) {
                let fp = 0.0;
                assert!(!crate::terrain::court_ramp_near(p.x, p.z, fp), "{preset:?} plant on a ramp at ({}, {})", p.x, p.z);
            }
        }
    }

    /// Bound 4: 64-angle drop-and-return sweep. Walk off the rim at each angle,
    /// land on shelf 1, walk along the ring to the foot of the nearest ramp and
    /// inward once lined up; return to the court (r < 42, standing height) by ramp
    /// or rescue. Exact ticks are pinned.
    #[test]
    fn ledge_escape_1_sweep_64_angles_drop_and_return_to_court() {
        let mut ticks = Vec::new();
        let mut by_rescue = 0;
        for k in 0..64 {
            let a = std::f32::consts::TAU * k as f32 / 64.0;
            let (c, s) = (a.cos(), a.sin());
            let mut app = le1_rescue_app();
            le1_place(&mut app, Vec3::new(c * 40.0, STAND, s * 40.0));
            mf_stick(&mut app, c, -s, false);
            let mut landed = false;
            for _ in 0..240 {
                jb_step(&mut app);
                let p = app.world().resource::<SoftPresence>();
                if p.grounded && p.position.xz().length() > crate::terrain::COURT_RADIUS + 0.5 {
                    landed = true;
                    break;
                }
            }
            assert!(landed, "angle {k} never landed on shelf 1");
            // Nearest ramp.
            let target = crate::terrain::court_ramp_nearest(c, s).unwrap();
            let ta = crate::terrain::COURT_RAMP_ANGLES[target];
            let mut done = None;
            let mut aligned = false;
            for tick in 1..=900 {
                let p = app.world().resource::<SoftPresence>().position;
                let (along, across) = crate::terrain::court_ramp_frame(target, p.x, p.z);
                let foot = crate::terrain::COURT_RADIUS + crate::terrain::court_ramp_length();
                let r = p.xz().length();
                if across.abs() <= 0.3 || (crate::terrain::on_court_ramp(p.x, p.z) && across.abs() < 1.0) {
                    aligned = true;
                }
                let (wx, wz) = if !aligned {
                    // Walk around the ring outside the ramp foot, then enter the ramp.
                    let angle = (ta - p.z.atan2(p.x)).sin();
                    let side = if angle >= 0.0 { 1.0 } else { -1.0 };
                    let radial = ((46.6 - r) * 2.0).clamp(-1.0, 1.0);
                    (-p.z / r * side + p.x / r * radial, p.x / r * side + p.z / r * radial)
                } else if along > foot + 0.2 {
                    (ta.cos() * (foot - 0.2) - p.x, ta.sin() * (foot - 0.2) - p.z)
                } else {
                    (-ta.cos(), -ta.sin())
                };
                let l = (wx * wx + wz * wz).sqrt();
                mf_stick(&mut app, wx / l, -wz / l, false);
                jb_step(&mut app);
                if le1_on_court(&app) {
                    done = Some(tick);
                    break;
                }
            }
            let t = done.unwrap_or_else(|| panic!("angle {k} never returned: {:?}", app.world().resource::<SoftPresence>().position));
            if app.world().resource::<LedgeRescue>().rescues > 0 {
                by_rescue += 1;
            }
            ticks.push(t);
        }
        assert_eq!(
            ticks,
            [
                314, 237, 183, 45, 207, 291, 373, 452, 530, 614, 696, 722, 637, 560, 480, 399,
                314, 237, 183, 45, 207, 291, 373, 452, 530, 614, 696, 722, 637, 560, 480, 399,
                314, 237, 183, 45, 207, 291, 373, 452, 530, 614, 696, 722, 637, 560, 480, 399,
                314, 237, 183, 45, 207, 291, 373, 452, 530, 614, 696, 722, 637, 560, 480, 399,
            ]
        );
        assert_eq!(by_rescue, 0);
        assert_eq!(ticks.len() - by_rescue, 64);
    }

    /// Walking along shelf 1 toward a ramp is progress: no rescue, from either side.
    #[test]
    fn ledge_escape_1_ring_walk_to_ramp_has_no_rescue() {
        for (target, ta) in crate::terrain::COURT_RAMP_ANGLES.into_iter().enumerate() {
            for offset in [-40.0_f32, -20.0, 20.0, 40.0] {
                let a = ta + offset.to_radians();
                let mut app = le1_rescue_app();
                le1_place(&mut app, Vec3::new(a.cos() * 46.6, le1_shelf_hip(), a.sin() * 46.6));
                let mut reached = false;
                let mut walked = 0;
                for tick in 1..=900 {
                    let p = app.world().resource::<SoftPresence>().position;
                    let (along, across) = crate::terrain::court_ramp_frame(target, p.x, p.z);
                    let foot = crate::terrain::COURT_RADIUS + crate::terrain::court_ramp_length();
                    let r = p.xz().length();
                    let (wx, wz) = if across.abs() > 0.3 && !reached {
                        // Follow the ring at r 46.6, outside the ramp foot, to the ramp centre line.
                        let side = if offset > 0.0 { -1.0 } else { 1.0 };
                        let radial = ((46.6 - r) * 2.0).clamp(-1.0, 1.0);
                        (-p.z / r * side + p.x / r * radial, p.x / r * side + p.z / r * radial)
                    } else {
                        reached = true;
                        let (c, sn) = (ta.cos(), ta.sin());
                        if along > foot + 0.2 {
                            let gx = c * (foot - 0.2) - p.x;
                            let gz = sn * (foot - 0.2) - p.z;
                            (gx, gz)
                        } else {
                            (-c, -sn)
                        }
                    };
                    let l = (wx * wx + wz * wz).sqrt();
                    mf_stick(&mut app, wx / l, -wz / l, false);
                    jb_step(&mut app);
                    walked = tick;
                    let rescue = app.world().resource::<LedgeRescue>();
                    assert_eq!(rescue.rescues, 0, "ramp {target} offset {offset} tick {tick}");
                    if le1_on_court(&app) {
                        break;
                    }
                }
                assert!(reached && le1_on_court(&app), "ramp {target} offset {offset} ended at {:?}", app.world().resource::<SoftPresence>().position);
                if offset.abs() > 30.0 {
                    assert!(walked > LEDGE_RESCUE_TICKS as i32, "long ring walk took {walked} ticks");
                }
                assert_eq!(app.world().resource::<LedgeRescue>().rescues, 0);
            }
        }
    }

    // ---- LEDGE-ESCAPE-1 r2: exact BASE and head pins for changed goldens ----

    // Records the placements and ticks of the verbatim BASE goldens.
    mod le1_trace {
        use super::*;

        type Tick = (Vec3, bool);
        thread_local! {
            static TRACE: std::cell::RefCell<Option<Vec<Vec<Tick>>>> = const { std::cell::RefCell::new(None) };
        }

        pub(super) fn gs2_place(app: &mut App, at: Vec3, stick: Vec2) {
            super::gs2_place(app, at, stick);
            let p = app.world().resource::<SoftPresence>();
            TRACE.with(|t| {
                if let Some(v) = t.borrow_mut().as_mut() {
                    v.push(vec![(p.position, p.grounded)]);
                }
            });
        }

        pub(super) fn jb_step(app: &mut App) -> bool {
            let jumped = super::jb_step(app);
            let p = app.world().resource::<SoftPresence>();
            TRACE.with(|t| {
                if let Some(v) = t.borrow_mut().as_mut() {
                    if let Some(last) = v.last_mut() {
                        last.push((p.position, p.grounded));
                    }
                }
            });
            jumped
        }

        pub(super) fn capture(f: impl FnOnce()) -> Vec<Vec<Tick>> {
            TRACE.with(|t| *t.borrow_mut() = Some(Vec::new()));
            f();
            TRACE.with(|t| t.borrow_mut().take().unwrap())
        }
    }

    // Generates the same ramp-case probes for BASE and head.
    macro_rules! le1_ramp_probes {
        () => {
            type Le1Tick = (Vec3, bool);

            fn le1_case() -> (crate::terrain::TerrainPlan, f32, f32, f32, Mesh) {
                let (p, ix, t) = gs2_cases().into_iter()
                    .find(|(p, ix, _)| *p == GraphicsPreset::Low && *ix == 0).unwrap();
                let plan = crate::terrain::terrain_plan(p);
                let (c, s) = (t.cos(), t.sin());
                let rho = crate::terrain::rim_radius(c, s, ix, plan);
                (plan, c, s, rho, crate::terrain::terrace_mesh(plan))
            }

            pub(super) fn le1_walk_height() -> Vec<(u32, [Vec3; 2], [Vec3; 2], [bool; 2])> {
                use crate::terrain::{rim_radius, terrace_mesh, terrain_plan};
                let mut rows = Vec::new();
                let mut probe = 0u32;
                for arm in GraphicsPreset::ALL.into_iter().map(Some).chain([None]) {
                    let plan = terrain_plan(arm.unwrap_or(GraphicsPreset::Medium));
                    let mesh = terrace_mesh(plan);
                    let mut app = gs2_app(arm);
                    let n = plan.segments;
                    for ix in 0..5 {
                        for i in [0, n / 4, n / 2, 3 * n / 4] {
                            for f in [1e-4_f32, 0.5] {
                                let t = (i as f32 + f) * std::f32::consts::TAU / n as f32;
                                let rho = rim_radius(t.cos(), t.sin(), ix, plan);
                                for rr in [rho - 0.40, rho + 0.40] {
                                    if (47.7..=66.3).contains(&rr) {
                                        continue;
                                    }
                                    let (x, z) = (t.cos() * rr, t.sin() * rr);
                                    probe += 1;
                                    if ix == 0 && crate::terrain::on_court_ramp(x, z) {
                                        let drawn = gs2_hip(&mesh, x, z);
                                        let start = if HEAD_PLACEMENT {
                                            STAND + crate::terrain::walk_ground_offset(x, z, plan, None)
                                        } else {
                                            drawn
                                        };
                                        gs2_place(&mut app, Vec3::new(x, start, z), Vec2::ZERO);
                                        jb_step(&mut app);
                                        let p = app.world().resource::<SoftPresence>();
                                        rows.push((probe - 1, [Vec3::new(x, drawn, z), Vec3::new(x, start, z)],
                                            [p.position, p.velocity], [p.grounded, arm == Some(GraphicsPreset::Low)]));
                                    }
                                }
                            }
                        }
                    }
                }
                rows
            }

            pub(super) fn le1_inward() -> Vec<Le1Tick> {
                let (_, c, s, rho, mesh) = le1_case();
                let start = rho + 2.0;
                let mut app = gs2_app(Some(GraphicsPreset::Low));
                gs2_place(&mut app, Vec3::new(c * start, gs2_hip(&mesh, c * start, s * start), s * start), gs2_stick(-c, -s));
                let mut rows = Vec::new();
                for _ in 0..150 {
                    jb_step(&mut app);
                    let p = app.world().resource::<SoftPresence>();
                    rows.push((p.position, p.grounded));
                }
                rows
            }

            pub(super) fn le1_outward() -> Vec<Le1Tick> {
                let (_, c, s, rho, mesh) = le1_case();
                let start = rho - 2.0;
                let mut app = gs2_app(Some(GraphicsPreset::Low));
                gs2_place(&mut app, Vec3::new(c * start, gs2_hip(&mesh, c * start, s * start), s * start), gs2_stick(c, s));
                let mut rows = Vec::new();
                for _ in 0..150 {
                    jb_step(&mut app);
                    let p = app.world().resource::<SoftPresence>();
                    rows.push((p.position, p.grounded));
                    if !p.grounded {
                        break;
                    }
                }
                rows
            }

            pub(super) fn le1_airborne() -> Vec<Vec<Le1Tick>> {
                let (_, c, s, rho, mesh) = le1_case();
                let up = gs2_hip(&mesh, c * (rho - 0.15), s * (rho - 0.15));
                let mut app = gs2_app(Some(GraphicsPreset::Low));
                let mut all = Vec::new();
                let cases = [(rho - 0.15, 0.5, 0.0, true), (rho + 0.10, -0.02, 3.0, false), (rho + 0.10, -0.10, 0.0, false)];
                for (r, dy, vy, land) in cases {
                    gs2_place(&mut app, Vec3::new(c * r, up + dy, s * r), Vec2::ZERO);
                    app.world_mut().resource_mut::<SoftPresence>().velocity.y = vy;
                    app.world_mut().resource_mut::<SoftPresence>().grounded = false;
                    let mut rows = Vec::new();
                    for _ in 0..(if land { 60 } else { 1 }) {
                        jb_step(&mut app);
                        let p = app.world().resource::<SoftPresence>();
                        rows.push((p.position, p.grounded));
                        if land && p.grounded {
                            break;
                        }
                    }
                    all.push(rows);
                }
                all
            }
        };
    }

    // Every function between BEGIN BASE and END BASE is byte-verbatim from
    // bef7b895 client/src/human_presence.rs, including its name and attributes.
    mod le1_base_bef7b895 {
        use super::*;
        use super::le1_trace::{gs2_place, jb_step};
        pub(super) fn call_goldens(which: usize) {
            match which {
                0 => ground_snap_2_walk_height_matches_drawn_tread_every_preset(),
                1 => ground_snap_2_inward_walk_stops_at_drawn_riser(),
                2 => ground_snap_2_outward_walk_falls_at_drawn_edge(),
                3 => ground_snap_5_airborne_lip_reads_feet_before_fall(),
                _ => collide_split_1_s7_one_helper_two_calls_no_new_writers(),
            }
        }


        const HEAD_PLACEMENT: bool = false;
        le1_ramp_probes!();

        // BEGIN BASE bef7b895:1421-1554 apply_locomotion
fn apply_locomotion(
    input: Res<PlayerInput>,
    time: Res<Time<Fixed>>,
    bond: Option<Res<CompanionBond>>,
    body: Option<Res<LivingBody>>,
    door: Option<Res<LaunchDoor>>,
    house: Option<Res<HouseLabel>>,
    preset: Option<Res<ControlPreset>>,
    mut orbit: Option<ResMut<FollowOrbit>>,
    mut facing: Option<ResMut<BodyFacing>>,
    keyboard: Option<Res<ButtonInput<KeyCode>>>,
    move_keys: Option<Res<MoveKeySnapshot>>,
    settings: Option<Res<LocalSettingsState>>,
    mut latch: ResMut<JumpLatch>,
    mut landing: ResMut<LandingRecovery>,
    mut presence: ResMut<SoftPresence>,
    trees: (
        Option<Res<crate::living_practice_loop::SoftPlayerRealm>>,
        Option<Res<crate::vegetation::FieldTrunks>>,
        Option<Res<crate::wood_expedition::WoodHub>>,
        Option<Res<crate::hex_travel::HexTravelState>>,
        Option<Res<crate::homeland::HomelandSolids>>,
    ),
) {
    // SIM-SHARED-1: offline keeps 60 Hz FixedUpdate dt; movement integration and
    // ground/bounds clamps delegate to shared::sim_step.
    let dt = time.delta_secs();
    let sprint_ok = body.as_ref().map(|b| b.can_sprint()).unwrap_or(true);
    let carry_mul = body.as_ref().map(|b| b.carry_mul()).unwrap_or(1.0);
    let mounted = bond.map(|b| b.mounted).unwrap_or(false);
    let yard_step = match (door.as_deref(), house.as_deref()) {
        (Some(door), Some(label)) => *door == LaunchDoor::InYard && !label.settings_open,
        _ => true,
    };
    let mut wish_dir_xz = [0.0, 0.0];
    if yard_step {
        // CARD MOVE-STRAFE-DEFAULT-1 -- yaw 0 keeps today's wish (x, 0, -y).
        let preset_now = preset.as_deref().copied().unwrap_or_default();
        let orbit_yaw = orbit.as_deref().map(|o| o.yaw).unwrap_or(0.0);
        let keys = keyboard_axes(
            |code| move_key_held(code, move_keys.as_deref(), keyboard.as_deref()),
            settings.as_deref().map(|state| &state.inner),
        );
        let facing_yaw = facing.as_deref().map(|f| f.yaw).unwrap_or(PI);
        let wish = strafe_wish(preset_now, input.movement, keys, orbit_yaw, facing_yaw);
        if preset_now == ControlPreset::Classic && keys.x != 0.0 {
            if let Some(facing) = facing.as_deref_mut() {
                // A is -1. Subtracting that increases yaw: a left turn.
                facing.yaw = wrap_pi(facing.yaw - keys.x * CLASSIC_TURN_RATE * dt);
                facing.turning = true;
                let followed = wrap_pi(facing.yaw + PI);
                if let Some(orbit) = orbit.as_deref_mut() {
                    orbit.yaw = followed;
                }
            }
        } else if let Some(facing) = facing.as_deref_mut() {
            facing.turning = false;
            if preset_now == ControlPreset::Modern && wish.length_squared() > 1e-8 {
                facing.yaw = camera_forward_yaw(orbit_yaw);
            }
        }
        wish_dir_xz = [wish.x, wish.z];
    } else if let Some(facing) = facing.as_deref_mut() {
        facing.turning = false;
    }

    let mut body_state = shared::sim_step::MoveBodyState {
        position: [presence.position.x, presence.position.y, presence.position.z],
        velocity: [presence.velocity.x, presence.velocity.y, presence.velocity.z],
        grounded: presence.grounded,
        prev_tick: presence.prev_tick.map(|v| [v.x, v.y, v.z]),
        curr_tick: presence.curr_tick.map(|v| [v.x, v.y, v.z]),
        jump_pending: latch.pending,
        jump_buffer: latch.buffer,
        clamp_landed: latch.clamp_landed,
        landing_remaining: landing.remaining,
    };
    let move_input = shared::sim_step::MoveStepInput {
        wish_dir_xz,
        yard_step,
        sprint_pressed: input.sprint,
        can_sprint: sprint_ok,
        carry_mul,
        mounted,
    };
    let step_out = shared::sim_step::step_move_integrate(&mut body_state, &move_input, dt);
    presence.position = Vec3::from_array(body_state.position);
    presence.velocity = Vec3::from_array(body_state.velocity);

    // CARD PT-COLLIDE-1 -- trunks and yard rocks push out on x/z, only for the set shown in this realm.
    use crate::living_ecology::{yard_rocks_shown, yard_trees_shown, YARD_ROCK_SPOTS, YARD_TREE_SPOTS, YARD_TRUNK_R};
    let realm = trees.0.as_ref().and_then(|realm| realm.current);
    let yard = yard_trees_shown(realm).then_some(YARD_TREE_SPOTS).into_iter().flatten().map(|spot| (spot.xz(), YARD_TRUNK_R));
    let field = trees.1.iter().flat_map(|f| f.0.iter().copied());
    let owned = crate::wood_expedition::owned_blocker(trees.2.as_deref(), trees.3.as_ref().map(|state| state.current), realm);
    let feet = silhouette().feet;
    let mut vel = presence.velocity;
    crate::collide::push_out_clear(&mut presence.position, &mut vel, yard);
    // CARD ROCK-SHAPE-1 -- yard rocks push as their yawed mesh ellipse, only while the feet are under the rock top.
    for spot in yard_rocks_shown(realm).then_some(YARD_ROCK_SPOTS).into_iter().flatten() {
        crate::collide::push_out_of_rock(&mut presence.position, &mut vel, spot, STAND, feet);
    }
    crate::collide::push_out_clear(&mut presence.position, &mut vel, field.chain(owned).chain(crate::collide::prop_solids(trees.3.as_ref().map(|s| s.current), realm)).chain(trees.4.iter().flat_map(|h| h.0.iter().copied())));
    if crate::water::water_shown(realm) { push_out_of_moat(&mut presence.position, &mut vel); }
    let plan = crate::terrain::live_plan(settings.as_deref());
    push_out_of_riser_lips(&mut presence.position, &mut vel, plan, realm, step_out.pre_y);
    body_state.position = [presence.position.x, presence.position.y, presence.position.z];
    body_state.velocity = [vel.x, vel.y, vel.z];

    let circular_plate = crate::terrain::terrace_shown(realm);
    let plate_bound = if circular_plate {
        crate::terrain::SHELF_OUTER[crate::terrain::SHELF_COUNT - 1] - PLAYER_TRUNK_RADIUS
    } else {
        crate::terrain::PLAY_HALF - PLAYER_TRUNK_RADIUS
    };
    shared::sim_step::step_move_ground_and_bounds(
        &mut body_state,
        &step_out,
        plate_bound,
        circular_plate,
        |x, z| crate::terrain::ground_offset(x, z, plan, realm),
        dt,
    );

    presence.position = Vec3::from_array(body_state.position);
    presence.velocity = Vec3::from_array(body_state.velocity);
    presence.grounded = body_state.grounded;
    presence.prev_tick = body_state.prev_tick.map(Vec3::from_array);
    presence.curr_tick = body_state.curr_tick.map(Vec3::from_array);
    latch.pending = body_state.jump_pending;
    latch.buffer = body_state.jump_buffer;
    latch.clamp_landed = body_state.clamp_landed;
    landing.remaining = body_state.landing_remaining;
}
        // END BASE apply_locomotion

        // BEGIN BASE bef7b895:1585-1616 push_out_of_riser_lips
fn push_out_of_riser_lips(pos: &mut Vec3, vel: &mut Vec3, plan: crate::terrain::TerrainPlan, realm: Option<u8>, pre_y: f32) {
    let feet = pos.y.max(pre_y) - STAND + silhouette().feet;
    let xz = pos.xz();
    let r = xz.length();
    if r < 1e-4 || !crate::terrain::terrace_shown(realm) {
        return;
    }
    let dir = xz / r;
    for lip in 1..crate::terrain::SHELF_COUNT {
        let lip_r = crate::terrain::rim_radius(pos.x, pos.z, lip - 1, plan);
        let reach = lip_r + PLAYER_TRUNK_RADIUS;
        if (r - lip_r).abs() > PLAYER_TRUNK_RADIUS + 0.05 {
            continue;
        }
        let clear =
            crate::terrain::SHELF_Y[lip - 1] - crate::terrain::PLAY_FLOOR_Y + silhouette().feet;
        if feet + 1e-4 >= clear {
            continue;
        }
        if r + 1e-4 >= reach {
            continue;
        }
        let out = dir * reach;
        (pos.x, pos.z) = (out.x, out.y);
        let center = Vec2::new(-dir.x, -dir.y);
        let into = vel.x * center.x + vel.z * center.y;
        if into > 0.0 {
            vel.x -= into * center.x;
            vel.z -= into * center.y;
        }
    }
}
        // END BASE push_out_of_riser_lips

        fn gs2_app(preset: Option<GraphicsPreset>) -> App {
            let mut app = App::new();
            app.add_plugins(MinimalPlugins)
                .insert_resource(Time::<Fixed>::from_hz(60.0))
                .insert_resource(bevy::time::TimeUpdateStrategy::FixedTimesteps(12))
                .init_resource::<SoftPresence>()
                .init_resource::<JumpLatch>()
                .init_resource::<LandingRecovery>()
                .insert_resource(PlayerInput {
                    movement: Vec2::new(0.0, 1.0),
                    ..Default::default()
                })
                .add_systems(FixedUpdate, apply_locomotion);
            app.update();
            app.update();
            assert!(app.world().resource::<Time<Fixed>>().elapsed_secs() > 0.0);
            app.insert_resource(bevy::time::TimeUpdateStrategy::FixedTimesteps(1));
            mf_stick(&mut app, 0.0, 0.0, false);
            let at = Vec3::new(0.0, STAND, 0.0);
            {
                let mut p = app.world_mut().resource_mut::<SoftPresence>();
                (p.position, p.velocity, p.grounded) = (at, Vec3::ZERO, true);
                (p.prev_tick, p.curr_tick) = (Some(at), Some(at));
            }
            *app.world_mut().resource_mut::<JumpLatch>() = JumpLatch::default();
            app.world_mut().resource_mut::<LandingRecovery>().remaining = 0.0;
            crate::test_env::single_thread(&mut app);
            if let Some(p) = preset {
                let mut inner = LocalSettings::default();
                inner.set_graphics_preset(p);
                app.insert_resource(LocalSettingsState { inner, dirty: false });
            }
            app
        }

        // Reconstruct the BASE production source so the verbatim BASE
        // collide_split_1_s7 golden reads the counts it checked before the ramps.
        pub(super) fn base_production_source() -> &'static str {
            static BASE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
            BASE.get_or_init(|| {
                let src = std::include_str!("human_presence.rs");
                let nl = char::from(10);
                let mut prod = String::from(src);
                let marker = format!("{nl}#[cfg(test)]{nl}mod tests {{");
                let end = prod.find(&marker).unwrap();
                prod.truncate(end);
                {
                    let added = r####"        // LEDGE-ESCAPE-1 — backstop rescue, right after locomotion on the same fixed clock.
        app.init_resource::<LedgeRescue>()
            .add_systems(FixedUpdate, ledge_rescue.after(apply_locomotion));
        app.add_plugins(crate::ledge_ramps::LedgeRampsPlugin);
"####;
                    assert_eq!(prod.matches(added).count(), 1);
                    prod = prod.replacen(added, "", 1);
                }
                {
                    let added = r####"    // LEDGE-ESCAPE-1 — a ramp side is solid where its tread stands more than one
    // step above the shelf: a body on shelf 1 cannot walk in sideways and be lifted.
    let ramp_prev = presence.prev_tick;
    push_out_of_ramp_sides(&mut presence.position, &mut vel, ramp_prev, realm);
"####;
                    assert_eq!(prod.matches(added).count(), 1);
                    prod = prod.replacen(added, "", 1);
                }
                {
                    let added = r####"        // LEDGE-ESCAPE-1 — the court lip opens only inside a ramp stair.
        if lip == 1 && crate::terrain::in_court_ramp_mouth(pos.x, pos.z) {
            continue;
        }
"####;
                    assert_eq!(prod.matches(added).count(), 1);
                    prod = prod.replacen(added, "", 1);
                }
                {
                    let added = r####"/// LEDGE-ESCAPE-1 — keep a shelf-1 body from entering a ramp through its side
/// where the tread there is more than [`crate::terrain::COURT_RAMP_SIDE_STEP`] above
/// shelf 1. Entry from the foot, from the court, or along the stair stays open.
fn push_out_of_ramp_sides(pos: &mut Vec3, vel: &mut Vec3, prev: Option<Vec3>, realm: Option<u8>) {
    use crate::terrain::*;
    if !terrace_shown(realm) {
        return;
    }
    let Some(i) = court_ramp_at(pos.x, pos.z) else { return };
    let Some(k) = court_ramp_step(i, pos.x, pos.z) else { return };
    let rise = court_riser_height() / COURT_RAMP_STEPS as f32;
    if rise * (k + 1) as f32 <= COURT_RAMP_SIDE_STEP {
        return;
    }
    let Some(prev) = prev else { return };
    let (_, prev_across) = court_ramp_frame(i, prev.x, prev.z);
    if court_ramp_at(prev.x, prev.z) == Some(i) || prev_across.abs() <= COURT_RAMP_HALF_WIDTH {
        return;
    }
    let (along, _) = court_ramp_frame(i, pos.x, pos.z);
    let side = if prev_across < 0.0 { -1.0 } else { 1.0 };
    let across = side * (COURT_RAMP_HALF_WIDTH + PLAYER_TRUNK_RADIUS);
    let a = COURT_RAMP_ANGLES[i];
    let (c, sn) = (a.cos(), a.sin());
    let (nx, nz) = (along * c - across * sn, along * sn + across * c);
    let n = Vec2::new(nx - pos.x, nz - pos.z).normalize_or_zero();
    (pos.x, pos.z) = (nx, nz);
    let into = vel.x * n.x + vel.z * n.y;
    if into < 0.0 {
        vel.x -= into * n.x;
        vel.z -= into * n.y;
    }
}

/// LEDGE-ESCAPE-1 — backstop rescue from the shelf-1 ring between the court
/// riser and the moat. Fixed 60 Hz ticks only: no wall clock, no `sim_rng`,
/// nothing saved.
#[derive(Resource, Debug, Clone, Copy, Default)]
pub struct LedgeRescue {
    /// Consecutive eligible ticks with held input and no progress.
    pub stuck_ticks: u32,
    /// Smallest radius reached since the count began.
    pub best_r: f32,
    /// Last angle, signed travel along the ring, and the extent of that travel.
    pub ring_angle: f32,
    pub ring_travel: f32,
    pub ring_min: f32,
    pub ring_max: f32,
    /// Rescues so far this session (tests read it).
    pub rescues: u32,
}

/// About 1.5 s at 60 Hz.
pub const LEDGE_RESCUE_TICKS: u32 = 90;
/// Inward radial progress that resets the stuck count, metres.
pub const LEDGE_PROGRESS_M: f32 = 0.05;
/// Where the rescue sets the body down: this far inside the court rim.
pub const LEDGE_COURT_INSET: f32 = 1.0;
/// A live foe this close means mid-fight (combat_bars NAME_RANGE).
pub const LEDGE_FIGHT_RANGE: f32 = crate::foe_plate::NAME_RANGE;

/// One rescue tick. Returns true when the body was moved onto the court.
pub fn ledge_rescue_step(
    rescue: &mut LedgeRescue,
    presence: &mut SoftPresence,
    facing_yaw: Option<&mut f32>,
    held: bool,
    realm: Option<u8>,
    mid_fight: bool,
    plan: crate::terrain::TerrainPlan,
) -> bool {
    use crate::terrain::{on_court_ramp, rim_radius, terrace_shown};
    let (x, z) = (presence.position.x, presence.position.z);
    let r = presence.position.xz().length();
    let inner = crate::water::BATH_INNER - PLAYER_TRUNK_RADIUS;
    // Outside the drawn court rim (its chords sit inside the 42 m circle on
    // coarse presets) and short of the moat edge, standing on shelf 1.
    let shelf_hip = STAND + crate::terrain::SHELF_Y[1] - crate::terrain::PLAY_FLOOR_Y;
    let in_ring = r > rim_radius(x, z, 0, plan) && r < inner && (presence.position.y - shelf_hip).abs() < 0.05;
    let eligible = terrace_shown(realm)
        && in_ring
        && presence.grounded
        && held
        && !mid_fight
        && !on_court_ramp(presence.position.x, presence.position.z);
    let angle = z.atan2(x);
    if !eligible {
        rescue.stuck_ticks = 0;
        rescue.best_r = r;
        return false;
    }
    if rescue.stuck_ticks == 0 {
        rescue.best_r = r;
        rescue.ring_angle = angle;
        rescue.ring_travel = 0.0;
        rescue.ring_min = 0.0;
        rescue.ring_max = 0.0;
        rescue.stuck_ticks = 1;
        return false;
    }
    let delta = angle - rescue.ring_angle;
    rescue.ring_angle = angle;
    rescue.ring_travel += delta.sin().atan2(delta.cos()) * crate::terrain::COURT_RADIUS;
    let inward = r < rescue.best_r - LEDGE_PROGRESS_M;
    let mut along_ring = false;
    if rescue.ring_travel > rescue.ring_max + LEDGE_PROGRESS_M {
        rescue.ring_max = rescue.ring_travel;
        along_ring = true;
    }
    if rescue.ring_travel < rescue.ring_min - LEDGE_PROGRESS_M {
        rescue.ring_min = rescue.ring_travel;
        along_ring = true;
    }
    if inward {
        rescue.best_r = r;
    }
    if inward || along_ring {
        rescue.stuck_ticks = 1;
        return false;
    }
    rescue.stuck_ticks += 1;
    if rescue.stuck_ticks < LEDGE_RESCUE_TICKS {
        return false;
    }
    let dir = presence.position.xz() / r;
    let at = dir * (rim_radius(x, z, 0, plan) - LEDGE_COURT_INSET);
    presence.position.x = at.x;
    presence.position.z = at.y;
    presence.position.y = STAND;
    presence.velocity = Vec3::ZERO;
    presence.grounded = true;
    presence.prev_tick = Some(presence.position);
    presence.curr_tick = Some(presence.position);
    if let Some(yaw) = facing_yaw {
        // Face the court centre (inward).
        *yaw = (-dir.x).atan2(-dir.y);
    }
    rescue.stuck_ticks = 0;
    rescue.rescues += 1;
    true
}

#[allow(clippy::too_many_arguments)] // LEDGE-ESCAPE-1: reads input, body, facing, realm, preset, combat and foes
fn ledge_rescue(
    input: Res<PlayerInput>,
    mut rescue: ResMut<LedgeRescue>,
    mut presence: ResMut<SoftPresence>,
    mut facing: Option<ResMut<BodyFacing>>,
    realm: Option<Res<crate::living_practice_loop::SoftPlayerRealm>>,
    settings: Option<Res<LocalSettingsState>>,
    combat: Option<Res<crate::combat_core::CombatState>>,
    foes: Query<&GlobalTransform, With<crate::combat_core::Predator>>,
) {
    let realm = realm.as_ref().and_then(|r| r.current);
    let p = presence.position;
    let mid_fight = combat.as_ref().is_some_and(|c| c.predator_taken < crate::combat_core::HEALTH)
        && foes.iter().any(|f| {
            let t = f.translation();
            Vec2::new(t.x - p.x, t.z - p.z).length() <= LEDGE_FIGHT_RANGE
        });
    let held = input.movement.length_squared() > 1e-6;
    let yaw = facing.as_deref_mut().map(|f| &mut f.yaw);
    let plan = crate::terrain::live_plan(settings.as_deref());
    ledge_rescue_step(&mut rescue, &mut presence, yaw, held, realm, mid_fight, plan);
}

"####;
                    assert_eq!(prod.matches(added).count(), 1);
                    prod = prod.replacen(added, "", 1);
                }
                prod.replace(
                    "crate::terrain::walk_ground_offset(x, z, plan, realm)",
                    "crate::terrain::ground_offset(x, z, plan, realm)",
                )
            }).as_str()
        }

        macro_rules! include_str {
            ("human_presence.rs") => {
                $crate::human_presence::tests::le1_base_bef7b895::base_production_source()
            };
            ($file:literal) => {
                std::include_str!($file)
            };
        }

        // BEGIN BASE bef7b895:7868-7877 collide_split_1_s7_one_helper_two_calls_no_new_writers
    #[test]
    fn collide_split_1_s7_one_helper_two_calls_no_new_writers() {
        let cut = "\n#[cfg(test)]\nmod tests {";
        let col = include_str!("collide.rs").split(cut).next().unwrap();
        let hp = include_str!("human_presence.rs").split(cut).next().unwrap();
        assert_eq!([col.matches("fn prop_solids(").count(), col.matches("prop_solids(").count(), hp.matches("prop_solids(").count()], [1, 3, 1]);
        assert_eq!([col.matches("WARD_FOOTPRINT_RADIUS").count(), col.matches("ResMut<").count(), col.matches("add_systems").count(), col.matches("Collider").count()], [1, 1, 3, 5]);
        assert_eq!([hp.matches("ResMut<").count(), hp.matches("add_systems").count(), hp.matches("push_out_of_rock(").count(), col.matches("push_out_of_rock(").count()], [21, 4, 1, 3]); // PLAYER-BODY-1: 21st ResMut is the rig walk graph (Assets<AnimationGraph>); it touches no collision state
        assert!(col.contains("pub(crate) fn push_out_of_rock(pos: &mut Vec3, vel: &mut Vec3, spot: Vec3, stand: f32, feet: f32) {") && !col.contains("rapier") && !col.contains("avian"));
    }
        // END BASE collide_split_1_s7_one_helper_two_calls_no_new_writers

        // BEGIN BASE bef7b895:7914-7948 ground_snap_2_walk_height_matches_drawn_tread_every_preset
    #[test]
    fn ground_snap_2_walk_height_matches_drawn_tread_every_preset() {
        use crate::terrain::{rim_radius, terrace_mesh, terrain_plan};
        let (mut probes, mut bad) = (0, Vec::new());
        for arm in GraphicsPreset::ALL.into_iter().map(Some).chain([None]) {
            let plan = terrain_plan(arm.unwrap_or(GraphicsPreset::Medium));
            let mesh = terrace_mesh(plan);
            let mut app = gs2_app(arm);
            let n = plan.segments;
            for ix in 0..5 {
                for i in [0, n / 4, n / 2, 3 * n / 4] {
                    for f in [1e-4_f32, 0.5] {
                        let t = (i as f32 + f) * std::f32::consts::TAU / n as f32;
                        let rho = rim_radius(t.cos(), t.sin(), ix, plan);
                        for rr in [rho - 0.40, rho + 0.40] {
                            if (47.7..=66.3).contains(&rr) {
                                continue;
                            }
                            let (x, z) = (t.cos() * rr, t.sin() * rr);
                            let truth = gs2_hip(&mesh, x, z);
                            gs2_place(&mut app, Vec3::new(x, truth, z), Vec2::ZERO);
                            jb_step(&mut app);
                            let p = app.world().resource::<SoftPresence>();
                            probes += 1;
                            if (p.position.y - truth).abs() > 0.01 || !p.grounded {
                                bad.push(format!("{arm:?} ix {ix} i {i} f {f} r {rr:.2} y {:.3} truth {truth:.3} grounded {}", p.position.y, p.grounded));
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(probes, 72 + 4 * 80 + 80);
        assert!(bad.is_empty(), "{} off the drawn tread:\n{}", bad.len(), bad.join("\n"));
    }
        // END BASE ground_snap_2_walk_height_matches_drawn_tread_every_preset

        // BEGIN BASE bef7b895:7950-7971 ground_snap_2_inward_walk_stops_at_drawn_riser
    #[test]
    fn ground_snap_2_inward_walk_stops_at_drawn_riser() {
        use crate::terrain::{rim_radius, terrace_mesh, terrain_plan};
        for (p, ix, t) in gs2_cases() {
            let plan = terrain_plan(p);
            let mesh = terrace_mesh(plan);
            let (c, s) = (t.cos(), t.sin());
            let rho = rim_radius(c, s, ix, plan);
            let start = rho + 2.0;
            let lower = gs2_hip(&mesh, c * start, s * start);
            let mut app = gs2_app(Some(p));
            gs2_place(&mut app, Vec3::new(c * start, lower, s * start), gs2_stick(-c, -s));
            let mut min_r = f32::MAX;
            for tick in 0..150 {
                jb_step(&mut app);
                let at = app.world().resource::<SoftPresence>().position;
                min_r = min_r.min(at.xz().length());
                assert!(at.y <= lower + 1e-3, "{p:?} ix {ix} tick {tick} climbed y {} lower {lower}", at.y);
            }
            assert!((min_r - (rho + PLAYER_TRUNK_RADIUS)).abs() <= 0.06, "{p:?} ix {ix} min r {min_r} rho {rho}");
        }
    }
        // END BASE ground_snap_2_inward_walk_stops_at_drawn_riser

        // BEGIN BASE bef7b895:7973-7993 ground_snap_2_outward_walk_falls_at_drawn_edge
    #[test]
    fn ground_snap_2_outward_walk_falls_at_drawn_edge() {
        use crate::terrain::{rim_radius, terrace_mesh, terrain_plan};
        for (p, ix, t) in gs2_cases() {
            let plan = terrain_plan(p);
            let mesh = terrace_mesh(plan);
            let (c, s) = (t.cos(), t.sin());
            let rho = rim_radius(c, s, ix, plan);
            let start = rho - 2.0;
            let mut app = gs2_app(Some(p));
            gs2_place(&mut app, Vec3::new(c * start, gs2_hip(&mesh, c * start, s * start), s * start), gs2_stick(c, s));
            let fell = (0..150).find_map(|_| {
                jb_step(&mut app);
                let at = app.world().resource::<SoftPresence>();
                (!at.grounded).then(|| at.position.xz().length())
            });
            let r_f = fell.unwrap_or_else(|| panic!("{p:?} ix {ix} never left the tread"));
            // GROUND-SNAP-5: no gravity-sag lip shove; the body leaves the tread on its first tick past the rim.
            assert!((rho - 0.01..=rho + 0.06).contains(&r_f), "{p:?} ix {ix} fell at {r_f} rho {rho}");
        }
    }
        // END BASE ground_snap_2_outward_walk_falls_at_drawn_edge

        // BEGIN BASE bef7b895:8174-8201 ground_snap_5_airborne_lip_reads_feet_before_fall
    #[test]
    fn ground_snap_5_airborne_lip_reads_feet_before_fall() {
        use crate::terrain::{rim_radius, terrace_mesh, terrain_plan};
        let fly = |app: &mut App, at: Vec3, vy: f32| {
            gs2_place(app, at, Vec2::ZERO);
            let mut q = app.world_mut().resource_mut::<SoftPresence>();
            (q.velocity.y, q.grounded) = (vy, false);
        };
        for (p, ix, t) in gs2_cases() {
            let (plan, (c, s)) = (terrain_plan(p), (t.cos(), t.sin()));
            let (mesh, rho) = (terrace_mesh(plan), rim_radius(c, s, ix, plan));
            let up = gs2_hip(&mesh, c * (rho - 0.15), s * (rho - 0.15));
            let at = |r: f32, dy: f32| Vec3::new(c * r, up + dy, s * r);
            let mut app = gs2_app(Some(p));
            // (a) Landing 0.15 inside the rim stays on the upper tread.
            fly(&mut app, at(rho - 0.15, 0.5), 0.0);
            assert!((0..60).any(|_| { jb_step(&mut app); app.world().resource::<SoftPresence>().grounded }), "{p:?} ix {ix} never landed");
            let q = app.world().resource::<SoftPresence>().position;
            assert!((q.xz() - at(rho - 0.15, 0.0).xz()).length() <= 1e-4 && (q.y - up).abs() <= 0.01, "{p:?} ix {ix} landed at {q:?}");
            // (b) Rising past the lip top on this tick clears it; (c) feet under the lip top before and after are pushed to rho + trunk.
            for (dy, vy, want) in [(-0.02, 3.0, rho + 0.10), (-0.10, 0.0, rho + PLAYER_TRUNK_RADIUS)] {
                fly(&mut app, at(rho + 0.10, dy), vy);
                jb_step(&mut app);
                let r = app.world().resource::<SoftPresence>().position.xz().length();
                assert!((r - want).abs() <= 1e-3, "{p:?} ix {ix} dy {dy} r {r} want {want}");
            }
        }
    }
        // END BASE ground_snap_5_airborne_lip_reads_feet_before_fall

    }

    mod le1_head_ramps {
        use super::*;
        const HEAD_PLACEMENT: bool = true;
        le1_ramp_probes!();
    }

    // The probes below use the same Low ix 0 inputs as the five changed goldens.
    // Each BASE probe is also checked against the trace of the verbatim BASE
    // golden itself, tying these exact pins to that golden.
    fn le1_low_segment() -> usize {
        gs2_cases().iter().position(|(p, ix, _)| *p == GraphicsPreset::Low && *ix == 0).unwrap()
    }

    type Le1HeightPin = (u32, f32, f32, Vec3, bool);

    fn le1_height_pins(rows: Vec<(u32, [Vec3; 2], [Vec3; 2], [bool; 2])>) -> Vec<Le1HeightPin> {
        rows.into_iter().map(|(i, input, result, flags)| {
            assert!(flags[1]);
            assert_eq!(result[1], Vec3::ZERO);
            (i, input[0].y, input[1].y, result[0], flags[0])
        }).collect()
    }

    #[test]
    fn ledge_escape_1_pin_walk_height_base_and_head() {
        let base: Vec<Le1HeightPin> = vec![
            (74, 0.9, 0.9, Vec3::new(38.80016, 0.9, 10.396471), true),
            (75, -0.48, -0.48, Vec3::new(39.572903, -0.48000002, 10.603527), true),
            (78, 0.9, 0.9, Vec3::new(-10.396476, 0.9, 38.80016), true),
            (79, -0.48, -0.48, Vec3::new(-10.603532, -0.48000002, 39.572903), true),
            (82, 0.9, 0.9, Vec3::new(-38.80016, 0.9, -10.396472), true),
            (83, -0.48, -0.48, Vec3::new(-39.572903, -0.48000002, -10.603528), true),
            (86, 0.9, 0.9, Vec3::new(10.396471, 0.9, -38.800163), true),
            (87, -0.48, -0.48, Vec3::new(10.603527, -0.48000002, -39.572906), true),
        ];
        assert_eq!(le1_height_pins(le1_base_bef7b895::le1_walk_height()), base, "BASE");
        let head: Vec<Le1HeightPin> = vec![
            (74, 0.9, 0.9, Vec3::new(38.80016, 0.9, 10.396471), true),
            (75, -0.48, 0.9, Vec3::new(39.572903, 0.9, 10.603527), true),
            (78, 0.9, 0.9, Vec3::new(-10.396476, 0.9, 38.80016), true),
            (79, -0.48, 0.9, Vec3::new(-10.603532, 0.9, 39.572903), true),
            (82, 0.9, 0.9, Vec3::new(-38.80016, 0.9, -10.396472), true),
            (83, -0.48, 0.9, Vec3::new(-39.572903, 0.9, -10.603528), true),
            (86, 0.9, 0.9, Vec3::new(10.396471, 0.9, -38.800163), true),
            (87, -0.48, 0.9, Vec3::new(10.603527, 0.9, -39.572906), true),
        ];
        assert_eq!(le1_height_pins(le1_head_ramps::le1_walk_height()), head, "HEAD");
        let trace = le1_trace::capture(|| le1_base_bef7b895::call_goldens(0));
        assert_eq!(trace.len(), 72 + 4 * 80 + 80);
        for (i, _, start, at, grounded) in base {
            let segment = &trace[i as usize];
            assert_eq!(segment[0].0.y, start);
            assert_eq!(segment[1..], [(at, grounded)]);
        }
    }

    #[test]
    fn ledge_escape_1_pin_inward_walk_base_and_head() {
        let base = le1_base_bef7b895::le1_inward();
        let head = le1_head_ramps::le1_inward();
        assert_eq!((base.len(), head.len()), (150, 150));
        assert_eq!((base[149], head[149]), ((Vec3::new(39.476307, -0.48000002, 10.577649), true), (Vec3::new(33.08062, 0.9, 8.863955), true)));
        let min = |rows: &[(Vec3, bool)]| rows.iter().fold(f32::MAX, |m, (p, _)| m.min(p.xz().length()));
        assert_eq!((min(&base), min(&head)), (40.86888, 34.247585));
        let trace = le1_trace::capture(|| le1_base_bef7b895::call_goldens(1));
        assert_eq!(trace[le1_low_segment()][1..], base[..]);
    }

    #[test]
    fn ledge_escape_1_pin_outward_walk_base_and_head() {
        let base = le1_base_bef7b895::le1_outward();
        let head = le1_head_ramps::le1_outward();
        assert_eq!((base.len(), base[base.len()-1]), (39, (Vec3::new(39.21662, 0.895, 10.508056), false)));
        assert_eq!((head.len(), head[head.len()-1]), (80, (Vec3::new(41.460842, 0.895, 11.109385), false)));
        let trace = le1_trace::capture(|| le1_base_bef7b895::call_goldens(2));
        assert_eq!(trace[le1_low_segment()][1..], base[..]);
    }

    #[test]
    fn ledge_escape_1_pin_airborne_lip_base_and_head() {
        let base = le1_base_bef7b895::le1_airborne();
        let head = le1_head_ramps::le1_airborne();
        let ends = |rows: &[Vec<(Vec3, bool)>]| rows.iter().map(|r| (r.len(), r[r.len()-1])).collect::<Vec<_>>();
        assert_eq!(ends(&base), vec![(14, (Vec3::new(39.04164, 0.9, 10.461176), true)), (1, (Vec3::new(39.283123, 0.925, 10.525881), false)), (1, (Vec3::new(39.47631, 0.79499996, 10.577644), false))], "BASE");
        assert_eq!(ends(&head), vec![(14, (Vec3::new(39.04164, 0.9, 10.461176), true)), (1, (Vec3::new(39.283123, 0.925, 10.525881), false)), (1, (Vec3::new(39.283123, 0.9, 10.525881), true))], "HEAD");
        let trace = le1_trace::capture(|| le1_base_bef7b895::call_goldens(3));
        let first = le1_low_segment() * 3;
        for i in 0..3 {
            assert_eq!(trace[first + i][1..], base[i][..]);
        }
    }

    #[test]
    fn ledge_escape_1_pin_collide_split_base_and_head() {
        le1_base_bef7b895::call_goldens(4);
        collide_split_1_s7_one_helper_two_calls_no_new_writers();
        let base = le1_base_bef7b895::base_production_source();
        let src = std::include_str!("human_presence.rs");
        let nl = char::from(10);
        let marker = format!("{nl}#[cfg(test)]{nl}mod tests {{");
        let head = src.split(marker.as_str()).next().unwrap();
        let counts = |s: &str| [s.matches("ResMut<").count(), s.matches("add_systems").count()];
        assert_eq!(counts(base), [21, 4]);
        assert_eq!(counts(head), [24, 5]);
    }


    // WORLD-RULES-CHECK-1: sampled live-locomotion holds (test-only child module).
    mod world_rules_check;
}
