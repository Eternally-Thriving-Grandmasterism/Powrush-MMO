//! ANIM-PIPELINE-1 -- unified glTF & procedural skeletal/articulated animation
//! pipeline and locomotion/combat state machine.
//!
//! Pure client-side module (`client/src/**`, 0 external crates, 0 `Mesh3d`
//! entities, 0 new `#[allow]` attributes). Drives live character and creature
//! animation across two clean lanes:
//! 1. **Live Procedural Pose Lane (`ProceduralAnimRig`):** Automatically
//!    attaches `AnimLocomotionMachine` + `ProceduralAnimRig` onto the live
//!    player (`HumanPresence`), live Sanctuary combat foe (`Predator`), and
//!    live Heartwood grazers (`Grazer`). Applies reversible bounded pose
//!    accents (pitch, yaw twist, roll, vertical bob, and scale-preserving
//!    squash/stretch) in `PostUpdate` before `TransformSystems::Propagate`
//!    and cleanly undoes the previous frame's delta in `PreUpdate` before
//!    `cam_move_polish::undo_body_footing` and `human_presence::sync_body`,
//!    guaranteeing zero transform drift over arbitrary frame counts.
//! 2. **glTF Clip Lane (`GltfAnimSource` -> `GltfBoundRig`):** Ready for
//!    any glTF character, NPC, or creature rig that spawns with an
//!    `AnimationPlayer`: resolves canonical clip names (`Idle`, `Walk`,
//!    `Run`, `Jump`, `Attack`, `Gather`, `HitReact`, `EmoteWave`)
//!    via case-insensitive alias matching (including armature prefixes such as
//!    `CharacterArmature|Walk`), builds a Bevy `AnimationGraph` +
//!    `AnimationTransitions`, and drives smooth crossfades + velocity-coupled
//!    playback rates.
//!
//! Includes asset-manifest validation (`validate_gltf_clip_manifest`),
//! distance-based LOD cadence throttling (`AnimLodTier` / `AnimLodState`),
//! and reduced-motion comfort scaling (`LocalFeedbackFeel::camera_punch_scale <= 0.0`).
//! Online stays grey.

use std::collections::HashSet;
use std::f32::consts::TAU;
use std::time::Duration;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::transform::TransformSystems;

use crate::combat_core::{CombatState, Predator};
use crate::grazer::Grazer;
use crate::harvest_feel::SoftRbePool;
use crate::human_presence::{HumanPresence, SoftPresence, STRIDE_SPEED};
use crate::local_settings::LocalFeedbackFeel;
use crate::title_screen::LaunchDoor;

/// Total number of canonical animation clips in [`AnimClipId`].
pub const ANIM_CLIP_COUNT: usize = 8;

/// Ground speed (m/s) above which locomotion enters [`AnimClipId::Run`].
pub const RUN_SPEED_THRESHOLD: f32 = 3.8;
/// Hysteresis margin (m/s) preventing Walk/Run or Idle/Walk chatter near thresholds.
pub const SPEED_HYSTERESIS: f32 = 0.15;
/// Reference Walk clip ground speed (m/s) at playback rate 1.0 (matches `local_human_sim`).
pub const WALK_CLIP_REF_SPEED: f32 = 1.35;
/// Reference Run clip ground speed (m/s) at playback rate 1.0.
pub const RUN_CLIP_REF_SPEED: f32 = 4.8;
/// Minimum playback rate for locomotion clips so strides never stall awkwardly.
pub const MIN_LOCOMOTION_RATE: f32 = 0.55;
/// Maximum playback rate for locomotion clips so feet never blur/skate.
pub const MAX_LOCOMOTION_RATE: f32 = 2.20;
/// Reduced-motion scale factor applied to procedural secondary sway/bob/lean.
pub const REDUCED_MOTION_POSE_SCALE: f32 = 0.25;

/// Distance thresholds (metres) for animation update LOD throttling.
pub const LOD_FULL_MAX_M: f32 = 20.0;
pub const LOD_MEDIUM_MAX_M: f32 = 48.0;
pub const LOD_LOW_MAX_M: f32 = 90.0;

/// Maximum valid crossfade blend time (seconds) accepted by manifest validation.
pub const MAX_MANIFEST_BLEND_SECS: f32 = 5.0;
/// Valid playback scale bounds accepted by manifest validation.
pub const MIN_MANIFEST_PLAYBACK_SCALE: f32 = 0.05;
pub const MAX_MANIFEST_PLAYBACK_SCALE: f32 = 5.0;

/// Canonical clip vocabulary shared across player, NPC, and creature rigs.
#[repr(usize)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AnimClipId {
    #[default]
    Idle = 0,
    Walk = 1,
    Run = 2,
    Jump = 3,
    Attack = 4,
    Gather = 5,
    HitReact = 6,
    EmoteWave = 7,
}

impl AnimClipId {
    /// All canonical clips in enum discriminant order.
    pub const ALL: [AnimClipId; ANIM_CLIP_COUNT] = [
        AnimClipId::Idle,
        AnimClipId::Walk,
        AnimClipId::Run,
        AnimClipId::Jump,
        AnimClipId::Attack,
        AnimClipId::Gather,
        AnimClipId::HitReact,
        AnimClipId::EmoteWave,
    ];

    /// Array index corresponding to this clip (`0..ANIM_CLIP_COUNT`).
    pub const fn index(self) -> usize {
        self as usize
    }

    /// Canonical glTF clip name.
    pub const fn canonical_name(self) -> &'static str {
        match self {
            AnimClipId::Idle => "Idle",
            AnimClipId::Walk => "Walk",
            AnimClipId::Run => "Run",
            AnimClipId::Jump => "Jump",
            AnimClipId::Attack => "Attack",
            AnimClipId::Gather => "Gather",
            AnimClipId::HitReact => "HitReact",
            AnimClipId::EmoteWave => "EmoteWave",
        }
    }

    /// Ordered case-insensitive aliases accepted when resolving glTF named clips.
    pub const fn aliases(self) -> &'static [&'static str] {
        match self {
            AnimClipId::Idle => &["idle", "idle_loop", "stand", "breath", "rest"],
            AnimClipId::Walk => &["walk", "walk_loop", "walk_fwd", "stride"],
            AnimClipId::Run => &[
                "run",
                "run_loop",
                "sprint",
                "sprint_loop",
                "jog",
                "jog_fwd_loop",
            ],
            AnimClipId::Jump => &["jump", "jump_start", "jump_loop", "leap", "air"],
            AnimClipId::Attack => &["attack", "slash", "strike", "swing", "melee", "punch"],
            AnimClipId::Gather => &["gather", "harvest", "tend", "interact", "mine", "pickup"],
            AnimClipId::HitReact => &["hitreact", "hit_react", "hit", "hurt", "flinch", "damage"],
            AnimClipId::EmoteWave => &["emotewave", "emote_wave", "wave", "greet", "emote"],
        }
    }

    /// Whether this clip belongs to base locomotion (`Idle`, `Walk`, `Run`).
    pub const fn is_locomotion(self) -> bool {
        matches!(self, AnimClipId::Idle | AnimClipId::Walk | AnimClipId::Run)
    }
}

/// Priority, crossfade, and looping contract for a canonical clip.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnimTransitionSpec {
    pub blend_secs: f32,
    pub calm_blend_secs: f32,
    pub priority: u8,
    pub looping: bool,
    pub default_duration_secs: f32,
    pub interruptible_by_same_or_higher: bool,
}

/// Canonical transition specification for each [`AnimClipId`].
pub const fn transition_spec(clip: AnimClipId) -> AnimTransitionSpec {
    match clip {
        AnimClipId::Idle => AnimTransitionSpec {
            blend_secs: 0.20,
            calm_blend_secs: 0.34,
            priority: 0,
            looping: true,
            default_duration_secs: 0.0,
            interruptible_by_same_or_higher: true,
        },
        AnimClipId::Walk => AnimTransitionSpec {
            blend_secs: 0.16,
            calm_blend_secs: 0.28,
            priority: 1,
            looping: true,
            default_duration_secs: 0.0,
            interruptible_by_same_or_higher: true,
        },
        AnimClipId::Run => AnimTransitionSpec {
            blend_secs: 0.14,
            calm_blend_secs: 0.26,
            priority: 2,
            looping: true,
            default_duration_secs: 0.0,
            interruptible_by_same_or_higher: true,
        },
        AnimClipId::EmoteWave => AnimTransitionSpec {
            blend_secs: 0.18,
            calm_blend_secs: 0.30,
            priority: 2,
            looping: false,
            default_duration_secs: 1.20,
            interruptible_by_same_or_higher: true,
        },
        AnimClipId::Gather => AnimTransitionSpec {
            blend_secs: 0.15,
            calm_blend_secs: 0.26,
            priority: 3,
            looping: false,
            default_duration_secs: 0.72,
            interruptible_by_same_or_higher: true,
        },
        AnimClipId::Jump => AnimTransitionSpec {
            blend_secs: 0.10,
            calm_blend_secs: 0.20,
            priority: 4,
            looping: false,
            default_duration_secs: 0.48,
            interruptible_by_same_or_higher: true,
        },
        AnimClipId::Attack => AnimTransitionSpec {
            blend_secs: 0.08,
            calm_blend_secs: 0.18,
            priority: 5,
            looping: false,
            default_duration_secs: 0.42,
            interruptible_by_same_or_higher: true,
        },
        AnimClipId::HitReact => AnimTransitionSpec {
            blend_secs: 0.06,
            calm_blend_secs: 0.16,
            priority: 6,
            looping: false,
            default_duration_secs: 0.32,
            interruptible_by_same_or_higher: true,
        },
    }
}

/// Normalized blend weights across all [`AnimClipId`] entries (`[0.0, 1.0]`, sum = 1.0).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnimBlendWeights {
    pub weights: [f32; ANIM_CLIP_COUNT],
}

impl Default for AnimBlendWeights {
    fn default() -> Self {
        let mut weights = [0.0; ANIM_CLIP_COUNT];
        weights[AnimClipId::Idle.index()] = 1.0;
        Self { weights }
    }
}

impl AnimBlendWeights {
    /// Weight for a specific clip.
    pub fn get(&self, clip: AnimClipId) -> f32 {
        self.weights[clip.index()]
    }

    /// Sum of all weights (always ~1.0 after normalization).
    pub fn sum(&self) -> f32 {
        self.weights.iter().copied().sum()
    }

    /// Advance blend weights smoothly toward `target` over `blend_secs`.
    /// Guarantees every weight stays finite in `[0.0, 1.0]` and normalized to sum `1.0`.
    pub fn step_toward(&mut self, target: AnimClipId, blend_secs: f32, dt: f32) {
        let safe_dt = if dt.is_finite() && dt > 0.0 { dt } else { 0.0 };
        let alpha = if !blend_secs.is_finite() || blend_secs <= 1e-4 {
            1.0
        } else {
            (safe_dt / blend_secs).clamp(0.0, 1.0)
        };

        let target_idx = target.index();
        for (i, w) in self.weights.iter_mut().enumerate() {
            let cur = if w.is_finite() {
                w.clamp(0.0, 1.0)
            } else {
                0.0
            };
            let goal = if i == target_idx { 1.0 } else { 0.0 };
            *w = (cur + (goal - cur) * alpha).clamp(0.0, 1.0);
        }
        self.normalize(target);
    }

    /// Normalize weights to sum `1.0`, falling back to `fallback` if total is degenerate.
    pub fn normalize(&mut self, fallback: AnimClipId) {
        let mut total = 0.0_f32;
        for w in &mut self.weights {
            if !w.is_finite() || *w < 0.0 {
                *w = 0.0;
            } else if *w > 1.0 {
                *w = 1.0;
            }
            total += *w;
        }
        if !total.is_finite() || total <= 1e-6 {
            self.weights = [0.0; ANIM_CLIP_COUNT];
            self.weights[fallback.index()] = 1.0;
            return;
        }
        let inv = 1.0 / total;
        for w in &mut self.weights {
            *w = (*w * inv).clamp(0.0, 1.0);
        }
    }
}

/// Deterministic velocity-coupled playback rate so footsteps never skate.
pub fn stride_playback_speed(clip: AnimClipId, ground_speed: f32) -> f32 {
    let speed = if ground_speed.is_finite() && ground_speed > 0.0 {
        ground_speed
    } else {
        0.0
    };
    match clip {
        AnimClipId::Walk => {
            if speed < STRIDE_SPEED * 0.5 {
                MIN_LOCOMOTION_RATE
            } else {
                (speed / WALK_CLIP_REF_SPEED).clamp(MIN_LOCOMOTION_RATE, MAX_LOCOMOTION_RATE)
            }
        }
        AnimClipId::Run => {
            (speed / RUN_CLIP_REF_SPEED).clamp(MIN_LOCOMOTION_RATE, MAX_LOCOMOTION_RATE)
        }
        _ => 1.0,
    }
}

/// Per-frame locomotion & action signals fed into [`AnimLocomotionMachine`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AnimLocomotionInput {
    pub ground_speed: f32,
    pub grounded: bool,
    pub vertical_vel: f32,
    pub attack_triggered: bool,
    pub gather_triggered: bool,
    pub hit_react_triggered: bool,
    pub emote_wave_triggered: bool,
    pub reduced_motion: bool,
}

/// Unified locomotion + combat/action animation state machine.
#[derive(Component, Clone, Debug, PartialEq)]
pub struct AnimLocomotionMachine {
    pub current: AnimClipId,
    pub previous: AnimClipId,
    pub state_time: f32,
    pub one_shot_remaining: f32,
    pub playback_speed: f32,
    pub weights: AnimBlendWeights,
    pub transition_count: u64,
    last_grounded: bool,
}

impl Default for AnimLocomotionMachine {
    fn default() -> Self {
        Self {
            current: AnimClipId::Idle,
            previous: AnimClipId::Idle,
            state_time: 0.0,
            one_shot_remaining: 0.0,
            playback_speed: 1.0,
            weights: AnimBlendWeights::default(),
            transition_count: 0,
            last_grounded: true,
        }
    }
}

impl AnimLocomotionMachine {
    /// Determine base locomotion clip (`Idle` / `Walk` / `Run`) with hysteresis.
    pub fn desired_locomotion(&self, ground_speed: f32) -> AnimClipId {
        let speed = if ground_speed.is_finite() && ground_speed > 0.0 {
            ground_speed
        } else {
            0.0
        };
        let walk_enter = STRIDE_SPEED;
        let walk_exit = (STRIDE_SPEED - SPEED_HYSTERESIS).max(0.05);
        let run_enter = RUN_SPEED_THRESHOLD;
        let run_exit = (RUN_SPEED_THRESHOLD - SPEED_HYSTERESIS).max(walk_enter + 0.1);

        match self.current {
            AnimClipId::Run => {
                if speed >= run_exit {
                    AnimClipId::Run
                } else if speed >= walk_exit {
                    AnimClipId::Walk
                } else {
                    AnimClipId::Idle
                }
            }
            AnimClipId::Walk => {
                if speed >= run_enter {
                    AnimClipId::Run
                } else if speed >= walk_exit {
                    AnimClipId::Walk
                } else {
                    AnimClipId::Idle
                }
            }
            _ => {
                if speed >= run_enter {
                    AnimClipId::Run
                } else if speed >= walk_enter {
                    AnimClipId::Walk
                } else {
                    AnimClipId::Idle
                }
            }
        }
    }

    /// Advance the state machine by `dt` seconds. Returns `Some(new_clip)` when
    /// a transition to a different clip occurs (or a high-priority one-shot retriggers).
    pub fn step(&mut self, input: &AnimLocomotionInput, dt: f32) -> Option<AnimClipId> {
        let safe_dt = if dt.is_finite() && dt > 0.0 { dt } else { 0.0 };
        self.state_time += safe_dt;

        let cur_spec = transition_spec(self.current);
        if !cur_spec.looping && self.one_shot_remaining > 0.0 {
            self.one_shot_remaining = (self.one_shot_remaining - safe_dt).max(0.0);
        }

        let requested_action = if input.hit_react_triggered {
            Some(AnimClipId::HitReact)
        } else if input.attack_triggered {
            Some(AnimClipId::Attack)
        } else if !input.grounded && (self.last_grounded || input.vertical_vel > 0.25) {
            Some(AnimClipId::Jump)
        } else if input.gather_triggered {
            Some(AnimClipId::Gather)
        } else if input.emote_wave_triggered {
            Some(AnimClipId::EmoteWave)
        } else {
            None
        };

        let mut next_clip = self.current;
        let mut retriggered = false;

        if let Some(req) = requested_action {
            let req_spec = transition_spec(req);
            let can_interrupt = if req == self.current {
                req_spec.interruptible_by_same_or_higher
                    && !req_spec.looping
                    && req != AnimClipId::Jump
            } else {
                req_spec.priority > cur_spec.priority
                    || (req_spec.priority == cur_spec.priority
                        && cur_spec.interruptible_by_same_or_higher)
                    || cur_spec.looping
                    || self.one_shot_remaining <= 0.0
            };
            if can_interrupt {
                next_clip = req;
                retriggered = req == self.current;
            }
        } else if self.current == AnimClipId::Jump {
            if input.grounded && self.one_shot_remaining <= 0.0 {
                next_clip = self.desired_locomotion(input.ground_speed);
            } else if input.grounded && !self.last_grounded {
                self.one_shot_remaining = self.one_shot_remaining.min(0.10);
            }
        } else if !cur_spec.looping {
            let emote_cancelled = self.current == AnimClipId::EmoteWave
                && input.ground_speed.is_finite()
                && input.ground_speed >= STRIDE_SPEED;
            if self.one_shot_remaining <= 0.0 || emote_cancelled {
                next_clip = self.desired_locomotion(input.ground_speed);
            }
        } else if !input.grounded {
            next_clip = AnimClipId::Jump;
        } else {
            next_clip = self.desired_locomotion(input.ground_speed);
        }

        self.last_grounded = input.grounded;

        let transitioned = if next_clip != self.current || retriggered {
            self.previous = self.current;
            self.current = next_clip;
            self.state_time = 0.0;
            let spec = transition_spec(next_clip);
            self.one_shot_remaining = if spec.looping {
                0.0
            } else {
                spec.default_duration_secs
            };
            self.transition_count = self.transition_count.saturating_add(1);
            Some(next_clip)
        } else {
            None
        };

        let active_spec = transition_spec(self.current);
        let blend_secs = if input.reduced_motion {
            active_spec.calm_blend_secs
        } else {
            active_spec.blend_secs
        };
        self.weights.step_toward(self.current, blend_secs, safe_dt);
        self.playback_speed = stride_playback_speed(self.current, input.ground_speed);
        transitioned
    }
}

/// Resolve a canonical [`AnimClipId`] against a glTF asset's named animation clip list.
///
/// Matches exact canonical names, armature-prefixed names (`Armature|Walk`,
/// `CharacterArmature|Idle`), and case-insensitive aliases.
pub fn resolve_gltf_clip_name(named_clips: &[&str], target: AnimClipId) -> Option<String> {
    if named_clips.is_empty() {
        return None;
    }

    let normalized_tail = |raw: &str| -> String {
        raw.rsplit(['|', '/'])
            .next()
            .unwrap_or(raw)
            .trim()
            .to_ascii_lowercase()
    };

    for &alias in target.aliases() {
        for &raw in named_clips {
            let trimmed = raw.trim();
            if trimmed.eq_ignore_ascii_case(alias) || normalized_tail(trimmed) == alias {
                return Some(raw.to_string());
            }
        }
    }

    for &alias in target.aliases() {
        for &raw in named_clips {
            let tail = normalized_tail(raw);
            if tail.starts_with(alias) || tail.contains(alias) {
                return Some(raw.to_string());
            }
        }
    }

    None
}

/// Explicit binding between a canonical [`AnimClipId`] and a glTF clip name.
#[derive(Clone, Debug, PartialEq)]
pub struct GltfClipBinding {
    pub clip_id: AnimClipId,
    pub gltf_clip_name: String,
    pub blend_secs: f32,
    pub playback_scale: f32,
}

/// Asset-manifest descriptor for a glTF character/NPC/creature rig.
#[derive(Clone, Debug, PartialEq)]
pub struct GltfAnimManifest {
    pub asset_path: String,
    pub required_clips: Vec<AnimClipId>,
    pub bindings: Vec<GltfClipBinding>,
}

impl GltfAnimManifest {
    /// Build a standard character manifest requiring `Idle`, `Walk`, `Run`, `Attack`.
    pub fn default_character(asset_path: impl Into<String>) -> Self {
        let bindings = AnimClipId::ALL
            .iter()
            .map(|&clip_id| GltfClipBinding {
                clip_id,
                gltf_clip_name: clip_id.canonical_name().to_string(),
                blend_secs: transition_spec(clip_id).blend_secs,
                playback_scale: 1.0,
            })
            .collect();
        Self {
            asset_path: asset_path.into(),
            required_clips: vec![
                AnimClipId::Idle,
                AnimClipId::Walk,
                AnimClipId::Run,
                AnimClipId::Attack,
            ],
            bindings,
        }
    }

    /// Look up an explicit clip binding for `clip`.
    pub fn binding_for(&self, clip: AnimClipId) -> Option<&GltfClipBinding> {
        self.bindings.iter().find(|b| b.clip_id == clip)
    }
}

/// Validation failure reasons returned by [`validate_gltf_clip_manifest`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ManifestValidationError {
    EmptyAssetPath,
    EmptyClipName(AnimClipId),
    DuplicateBinding(AnimClipId),
    InvalidBlendTime(AnimClipId),
    InvalidPlaybackScale(AnimClipId),
    MissingRequiredClip(AnimClipId),
}

/// Validate a [`GltfAnimManifest`] for CI/runtime asset-manifest enforcement.
pub fn validate_gltf_clip_manifest(
    manifest: &GltfAnimManifest,
) -> Result<(), Vec<ManifestValidationError>> {
    let mut errors = Vec::new();
    if manifest.asset_path.trim().is_empty() {
        errors.push(ManifestValidationError::EmptyAssetPath);
    }

    let mut seen = HashSet::new();
    for binding in &manifest.bindings {
        if !seen.insert(binding.clip_id) {
            errors.push(ManifestValidationError::DuplicateBinding(binding.clip_id));
        }
        if binding.gltf_clip_name.trim().is_empty() {
            errors.push(ManifestValidationError::EmptyClipName(binding.clip_id));
        }
        if !binding.blend_secs.is_finite()
            || binding.blend_secs < 0.0
            || binding.blend_secs > MAX_MANIFEST_BLEND_SECS
        {
            errors.push(ManifestValidationError::InvalidBlendTime(binding.clip_id));
        }
        if !binding.playback_scale.is_finite()
            || binding.playback_scale < MIN_MANIFEST_PLAYBACK_SCALE
            || binding.playback_scale > MAX_MANIFEST_PLAYBACK_SCALE
        {
            errors.push(ManifestValidationError::InvalidPlaybackScale(
                binding.clip_id,
            ));
        }
    }

    for &req in &manifest.required_clips {
        if !seen.contains(&req) {
            errors.push(ManifestValidationError::MissingRequiredClip(req));
        }
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

/// Distance-based animation LOD tier for NPC/creature hub scalability.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AnimLodTier {
    #[default]
    Full,
    Medium,
    Low,
    Culled,
}

impl AnimLodTier {
    /// Update cadence stride in frames (`0` = paused/culled).
    pub const fn frame_stride(self) -> u32 {
        match self {
            AnimLodTier::Full => 1,
            AnimLodTier::Medium => 2,
            AnimLodTier::Low => 4,
            AnimLodTier::Culled => 0,
        }
    }

    /// Whether secondary procedural sway/bob accents run at this tier.
    pub const fn secondary_motion_enabled(self) -> bool {
        matches!(self, AnimLodTier::Full | AnimLodTier::Medium)
    }
}

/// Compute the [`AnimLodTier`] for a given distance (metres) from the local viewer.
pub fn lod_tier_for_distance(distance_m: f32) -> AnimLodTier {
    let d = if distance_m.is_finite() && distance_m >= 0.0 {
        distance_m
    } else {
        0.0
    };
    if d <= LOD_FULL_MAX_M {
        AnimLodTier::Full
    } else if d <= LOD_MEDIUM_MAX_M {
        AnimLodTier::Medium
    } else if d <= LOD_LOW_MAX_M {
        AnimLodTier::Low
    } else {
        AnimLodTier::Culled
    }
}

/// Per-entity distance LOD tracker throttling far-off NPC/creature updates.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AnimLodState {
    pub tier: AnimLodTier,
    pub frame_counter: u32,
}

impl AnimLodState {
    /// Update the LOD tier for `distance_m` and return whether this frame should tick.
    pub fn should_tick(&mut self, distance_m: f32) -> bool {
        self.tier = lod_tier_for_distance(distance_m);
        let stride = self.tier.frame_stride();
        if stride == 0 {
            return false;
        }
        let tick = self.frame_counter.is_multiple_of(stride);
        self.frame_counter = self.frame_counter.wrapping_add(1);
        tick
    }
}

/// Component attached to any entity whose animation clips come from a loaded `Gltf`.
#[derive(Component, Clone, Debug)]
pub struct GltfAnimSource {
    pub handle: Handle<Gltf>,
    pub manifest: Option<GltfAnimManifest>,
}

/// Component inserted once [`bind_gltf_anim_players`] builds an `AnimationGraph`
/// and binds an entity's descendant (or own) `AnimationPlayer`.
#[derive(Component, Clone, Debug)]
pub struct GltfBoundRig {
    pub graph: Handle<AnimationGraph>,
    pub nodes: [Option<AnimationNodeIndex>; ANIM_CLIP_COUNT],
    pub active_clip: AnimClipId,
}

impl GltfBoundRig {
    /// Resolve the best available `AnimationNodeIndex` for `clip` (falling back to
    /// `Walk` for `Run`, or `Idle`, or the first bound clip so rigs never freeze).
    pub fn node_for(&self, clip: AnimClipId) -> Option<AnimationNodeIndex> {
        if let Some(node) = self.nodes[clip.index()] {
            return Some(node);
        }
        if clip == AnimClipId::Run {
            if let Some(walk) = self.nodes[AnimClipId::Walk.index()] {
                return Some(walk);
            }
        }
        if let Some(idle) = self.nodes[AnimClipId::Idle.index()] {
            return Some(idle);
        }
        self.nodes.iter().copied().flatten().next()
    }
}

/// Bounded procedural pose accent computed for live player & creature rigs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProceduralPoseOffset {
    pub pitch_rad: f32,
    pub yaw_twist_rad: f32,
    pub roll_rad: f32,
    pub bob_y_m: f32,
    pub scale_y: f32,
    pub scale_xz: f32,
}

impl Default for ProceduralPoseOffset {
    fn default() -> Self {
        Self {
            pitch_rad: 0.0,
            yaw_twist_rad: 0.0,
            roll_rad: 0.0,
            bob_y_m: 0.0,
            scale_y: 1.0,
            scale_xz: 1.0,
        }
    }
}

/// Compute smooth, clearly readable, bounded procedural pose offsets from an
/// [`AnimLocomotionMachine`].
///
/// Honors `reduced_motion` by scaling sway/lean/twist/bob amplitudes by
/// [`REDUCED_MOTION_POSE_SCALE`], and clamps all outputs to finite, safe ranges.
pub fn compute_procedural_pose_accent(
    machine: &AnimLocomotionMachine,
    phase: f32,
    reduced_motion: bool,
) -> ProceduralPoseOffset {
    let p = if phase.is_finite() { phase } else { 0.0 };
    let scale = if reduced_motion {
        REDUCED_MOTION_POSE_SCALE
    } else {
        1.0
    };

    let w_idle = machine.weights.get(AnimClipId::Idle);
    let w_walk = machine.weights.get(AnimClipId::Walk);
    let w_run = machine.weights.get(AnimClipId::Run);
    let w_jump = machine.weights.get(AnimClipId::Jump);
    let w_attack = machine.weights.get(AnimClipId::Attack);
    let w_gather = machine.weights.get(AnimClipId::Gather);
    let w_hit = machine.weights.get(AnimClipId::HitReact);
    let w_wave = machine.weights.get(AnimClipId::EmoteWave);

    let spec = transition_spec(machine.current);
    let prog = if spec.default_duration_secs > 1e-4 {
        (machine.state_time / spec.default_duration_secs).clamp(0.0, 1.0)
    } else {
        0.0
    };

    // Idle: calm breathing rise & gentle torso sway.
    let idle_bob = (p * 1.4).sin() * 0.015;
    let idle_roll = (p * 0.7).sin() * 0.018;

    // Walk: clear forward stride lean, stride bob, and counter-sway.
    let walk_bob = (p * 6.2).sin().abs() * 0.040;
    let walk_pitch = 0.12;
    let walk_roll = (p * 3.1).sin() * 0.055;

    // Run: unmistakable athletic forward sprint lean, energetic bob, and drive twist.
    let run_bob = (p * 9.6).sin().abs() * 0.075;
    let run_pitch = 0.28;
    let run_yaw = (p * 4.8).sin() * 0.11;
    let run_roll = (p * 4.8).sin() * 0.085;

    // Jump: upward tuck pitch + vertical stretch.
    let jump_pitch = -0.14 * (prog * std::f32::consts::PI).sin();
    let jump_stretch = 0.05 * (prog * std::f32::consts::PI).sin();

    // Attack: crisp combat slash windup -> forward lunge pitch + torso slash yaw twist + shoulder roll.
    let (attack_pitch, attack_yaw, attack_roll, attack_bob) = if prog < 0.25 {
        let t = (prog / 0.25).clamp(0.0, 1.0);
        (-0.16 * t, -0.34 * t, -0.14 * t, -0.025 * t)
    } else {
        let f = ((prog - 0.25) / 0.75).clamp(0.0, 1.0);
        let peak = (1.0 - f * 0.55).clamp(0.0, 1.0);
        (0.34 * peak, 0.42 * peak, 0.18 * peak, -0.05 * peak)
    };

    // Gather: clear forward work-beat bend & dip.
    let gather_env = (prog * std::f32::consts::PI).sin();
    let gather_pitch = gather_env * 0.24;
    let gather_bob = -gather_env * 0.05;

    // HitReact: backward recoil pitch + brief squash.
    let hit_env = (1.0 - prog).clamp(0.0, 1.0);
    let hit_pitch = -0.28 * hit_env;
    let hit_squash = -0.06 * hit_env;

    // EmoteWave: cheerful side-to-side wave sway.
    let wave_roll = (p * 5.2).sin() * 0.14;
    let wave_yaw = (p * 2.6).sin() * 0.10;

    let pitch = (w_walk * walk_pitch
        + w_run * run_pitch
        + w_jump * jump_pitch
        + w_attack * attack_pitch
        + w_gather * gather_pitch
        + w_hit * hit_pitch)
        * scale;
    let yaw_twist = (w_run * run_yaw + w_attack * attack_yaw + w_wave * wave_yaw) * scale;
    let roll = (w_idle * idle_roll
        + w_walk * walk_roll
        + w_run * run_roll
        + w_attack * attack_roll
        + w_wave * wave_roll)
        * scale;
    let bob = (w_idle * idle_bob
        + w_walk * walk_bob
        + w_run * run_bob
        + w_attack * attack_bob
        + w_gather * gather_bob)
        * scale;
    let stretch = (w_jump * jump_stretch + w_hit * hit_squash) * scale;

    let scale_y = (1.0 + stretch).clamp(0.90, 1.10);
    let scale_xz = (1.0 - stretch * 0.5).clamp(0.92, 1.08);

    ProceduralPoseOffset {
        pitch_rad: pitch.clamp(-0.42, 0.42),
        yaw_twist_rad: yaw_twist.clamp(-0.50, 0.50),
        roll_rad: roll.clamp(-0.28, 0.28),
        bob_y_m: bob.clamp(-0.09, 0.09),
        scale_y,
        scale_xz,
    }
}

/// Marker + strictly reversible delta state for procedural/articulated rig entities.
///
/// Applied in `PostUpdate` before `TransformSystems::Propagate` and undone in
/// `PreUpdate` before `cam_move_polish::undo_body_footing` and
/// `human_presence::sync_body`, guaranteeing zero accumulated transform drift.
#[derive(Component, Clone, Copy, Debug)]
pub struct ProceduralAnimRig {
    pub phase: f32,
    pub last_offset: ProceduralPoseOffset,
    last_rot: Quat,
    base_scale: Vec3,
    applied: bool,
    last_world_pos: Option<Vec3>,
}

impl Default for ProceduralAnimRig {
    fn default() -> Self {
        Self {
            phase: 0.0,
            last_offset: ProceduralPoseOffset::default(),
            last_rot: Quat::IDENTITY,
            base_scale: Vec3::ONE,
            applied: false,
            last_world_pos: None,
        }
    }
}

/// Optional QA/capture pose override (`POWRUSH_AP1_POSE=idle|walk|run|jump|attack|gather|hit|wave`).
fn parse_pose_override_env() -> Option<AnimClipId> {
    let raw = std::env::var("POWRUSH_AP1_POSE").ok()?;
    match raw.trim().to_ascii_lowercase().as_str() {
        "idle" => Some(AnimClipId::Idle),
        "walk" => Some(AnimClipId::Walk),
        "run" => Some(AnimClipId::Run),
        "jump" => Some(AnimClipId::Jump),
        "attack" | "combat" => Some(AnimClipId::Attack),
        "gather" | "tend" => Some(AnimClipId::Gather),
        "hit" | "hitreact" => Some(AnimClipId::HitReact),
        "wave" | "emote" => Some(AnimClipId::EmoteWave),
        _ => None,
    }
}

/// Local player animation pipeline state mirrored from live gameplay resources.
#[derive(Resource, Debug)]
pub struct PlayerAnimPipelineState {
    pub machine: AnimLocomotionMachine,
    pub pose: ProceduralPoseOffset,
    pub phase: f32,
    pub pose_override: Option<AnimClipId>,
    initialized: bool,
    last_strikes: u32,
    last_hurt: u32,
    last_gather_total: u32,
    last_predator_taken: u32,
}

impl Default for PlayerAnimPipelineState {
    fn default() -> Self {
        Self {
            machine: AnimLocomotionMachine::default(),
            pose: ProceduralPoseOffset::default(),
            phase: 0.0,
            pose_override: parse_pose_override_env(),
            initialized: false,
            last_strikes: 0,
            last_hurt: 0,
            last_gather_total: 0,
            last_predator_taken: 0,
        }
    }
}

/// Plugin registering the unified glTF & procedural animation pipeline.
pub struct AnimPipelinePlugin;

impl Plugin for AnimPipelinePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerAnimPipelineState>()
            .add_systems(PreUpdate, undo_live_anim_accents)
            .add_systems(
                Update,
                (
                    attach_live_anim_pipelines,
                    sync_player_anim_pipeline.after(attach_live_anim_pipelines),
                    sync_creature_anim_machines.after(attach_live_anim_pipelines),
                    bind_gltf_anim_players,
                    drive_gltf_anim_players.after(bind_gltf_anim_players),
                ),
            )
            .add_systems(
                PostUpdate,
                // ANIM-PIPELINE-1 r3: run strictly AFTER CAM-MOVE-POLISH-1's
                // `apply_body_footing`, so footing always reads the exact clean,
                // un-accented root (true yaw + true base `y`) that this frame's
                // `PreUpdate` `undo_live_anim_accents` restored, and the accent is
                // layered reversibly on top of the footing result.
                apply_live_anim_accents
                    .after(crate::cam_move_polish::apply_body_footing)
                    .before(TransformSystems::Propagate),
            );
    }
}

/// Automatically attach [`AnimLocomotionMachine`] and [`ProceduralAnimRig`]
/// onto live player, Sanctuary combat foe (`Predator`), and Heartwood wildlife (`Grazer`) entities.
fn attach_live_anim_pipelines(
    mut commands: Commands,
    players: Query<Entity, (With<HumanPresence>, Without<AnimLocomotionMachine>)>,
    predators: Query<Entity, (With<Predator>, Without<AnimLocomotionMachine>)>,
    grazers: Query<Entity, (With<Grazer>, Without<AnimLocomotionMachine>)>,
) {
    for entity in &players {
        commands.entity(entity).insert((
            AnimLocomotionMachine::default(),
            ProceduralAnimRig::default(),
        ));
    }
    for entity in &predators {
        commands.entity(entity).insert((
            AnimLocomotionMachine::default(),
            ProceduralAnimRig::default(),
            AnimLodState::default(),
        ));
    }
    for entity in &grazers {
        commands.entity(entity).insert((
            AnimLocomotionMachine::default(),
            ProceduralAnimRig::default(),
            AnimLodState::default(),
        ));
    }
}

/// Undo last frame's reversible procedural accent delta in `PreUpdate` before
/// `cam_move_polish::undo_body_footing`, `human_presence::sync_body`, or creature AI runs.
fn undo_live_anim_accents(
    mut q: Query<(&mut ProceduralAnimRig, &mut Transform), Without<GltfBoundRig>>,
) {
    for (mut rig, mut tf) in &mut q {
        if !rig.applied {
            continue;
        }
        tf.translation.y -= rig.last_offset.bob_y_m;
        tf.rotation = (tf.rotation * rig.last_rot.inverse()).normalize();
        tf.scale = rig.base_scale;
        rig.last_offset = ProceduralPoseOffset::default();
        rig.last_rot = Quat::IDENTITY;
        rig.applied = false;
    }
}

#[derive(SystemParam)]
struct PlayerAnimSignals<'w> {
    presence: Option<Res<'w, SoftPresence>>,
    combat: Option<Res<'w, CombatState>>,
    pool: Option<Res<'w, SoftRbePool>>,
    feedback: Option<Res<'w, LocalFeedbackFeel>>,
    door: Option<Res<'w, LaunchDoor>>,
}

/// Sync the local player's [`PlayerAnimPipelineState`] and [`HumanPresence`]
/// entity [`AnimLocomotionMachine`] from live gameplay signals.
fn sync_player_anim_pipeline(
    time: Res<Time>,
    signals: PlayerAnimSignals,
    mut state: ResMut<PlayerAnimPipelineState>,
    mut player_machines: Query<&mut AnimLocomotionMachine, With<HumanPresence>>,
) {
    let in_yard = signals.door.is_none_or(|d| *d == LaunchDoor::InYard);
    let strikes = signals.combat.as_ref().map_or(0, |c| c.strikes);
    let hurt = signals.combat.as_ref().map_or(0, |c| c.hurt);
    let gather_total = signals
        .pool
        .as_ref()
        .map_or(0, |p| p.harvests.wrapping_add(p.tends));

    if !state.initialized {
        state.initialized = true;
        state.last_strikes = strikes;
        state.last_hurt = hurt;
        state.last_gather_total = gather_total;
        state.last_predator_taken = signals.combat.as_ref().map_or(0, |c| c.predator_taken);
    }

    let attack_triggered = in_yard && strikes != state.last_strikes;
    let hit_react_triggered = in_yard && hurt != state.last_hurt;
    let gather_triggered = in_yard && gather_total != state.last_gather_total;

    state.last_strikes = strikes;
    state.last_hurt = hurt;
    state.last_gather_total = gather_total;

    let dt = time.delta_secs();
    let reduced_motion = signals
        .feedback
        .is_some_and(|f| f.camera_punch_scale <= 0.0);

    let (ground_speed, grounded, vertical_vel) = if let Some(p) = signals.presence {
        (
            Vec2::new(p.velocity.x, p.velocity.z).length(),
            p.grounded,
            p.velocity.y,
        )
    } else {
        (0.0, true, 0.0)
    };

    let mut input = AnimLocomotionInput {
        ground_speed: if in_yard { ground_speed } else { 0.0 },
        grounded: !in_yard || grounded,
        vertical_vel: if in_yard { vertical_vel } else { 0.0 },
        attack_triggered,
        gather_triggered,
        hit_react_triggered,
        emote_wave_triggered: false,
        reduced_motion,
    };

    if in_yard {
        if let Some(override_clip) = state.pose_override {
            match override_clip {
                AnimClipId::Idle => {
                    input.ground_speed = 0.0;
                    input.grounded = true;
                }
                AnimClipId::Walk => {
                    input.ground_speed = WALK_CLIP_REF_SPEED;
                    input.grounded = true;
                }
                AnimClipId::Run => {
                    input.ground_speed = RUN_CLIP_REF_SPEED;
                    input.grounded = true;
                }
                AnimClipId::Jump => {
                    input.grounded = false;
                    input.vertical_vel = 3.0;
                }
                AnimClipId::Attack => {
                    if state.machine.current != AnimClipId::Attack
                        || state.machine.one_shot_remaining <= 0.14
                    {
                        input.attack_triggered = true;
                    }
                }
                AnimClipId::Gather => {
                    if state.machine.current != AnimClipId::Gather
                        || state.machine.one_shot_remaining <= 0.14
                    {
                        input.gather_triggered = true;
                    }
                }
                AnimClipId::HitReact => {
                    if state.machine.current != AnimClipId::HitReact
                        || state.machine.one_shot_remaining <= 0.10
                    {
                        input.hit_react_triggered = true;
                    }
                }
                AnimClipId::EmoteWave => {
                    if state.machine.current != AnimClipId::EmoteWave
                        || state.machine.one_shot_remaining <= 0.14
                    {
                        input.emote_wave_triggered = true;
                    }
                }
            }
        }
    }

    state.machine.step(&input, dt);
    state.phase = (state.phase + dt * state.machine.playback_speed) % (TAU * 16.0);
    state.pose = compute_procedural_pose_accent(&state.machine, state.phase, reduced_motion);

    for mut machine in &mut player_machines {
        *machine = state.machine.clone();
    }
}

type CreatureSyncItem<'a> = (
    &'a Transform,
    &'a mut AnimLocomotionMachine,
    &'a mut ProceduralAnimRig,
    Has<Predator>,
);
type CreatureSyncFilter = (Or<(With<Predator>, With<Grazer>)>, Without<HumanPresence>);

/// Drive live creatures (Sanctuary `Predator`, Heartwood `Grazer`) from their world-space
/// horizontal velocity deltas and combat hit-react signals.
fn sync_creature_anim_machines(
    time: Res<Time>,
    combat: Option<Res<CombatState>>,
    feedback: Option<Res<LocalFeedbackFeel>>,
    mut state: ResMut<PlayerAnimPipelineState>,
    mut creatures: Query<CreatureSyncItem, CreatureSyncFilter>,
) {
    let dt = time.delta_secs();
    let reduced_motion = feedback.is_some_and(|f| f.camera_punch_scale <= 0.0);
    let predator_taken = combat.as_ref().map_or(0, |c| c.predator_taken);
    let predator_hit = predator_taken > state.last_predator_taken;
    state.last_predator_taken = predator_taken;

    for (tf, mut machine, mut rig, is_predator) in &mut creatures {
        let speed = if let Some(prev) = rig.last_world_pos {
            if dt > 1e-4 {
                Vec2::new(tf.translation.x - prev.x, tf.translation.z - prev.z).length() / dt
            } else {
                0.0
            }
        } else {
            0.0
        };
        rig.last_world_pos = Some(tf.translation);

        let input = AnimLocomotionInput {
            ground_speed: speed,
            grounded: true,
            vertical_vel: 0.0,
            attack_triggered: false,
            gather_triggered: false,
            hit_react_triggered: is_predator && predator_hit,
            emote_wave_triggered: false,
            reduced_motion,
        };
        machine.step(&input, dt);
    }
}

/// Bind any entity carrying [`GltfAnimSource`] to an `AnimationGraph` +
/// `AnimationTransitions` as soon as its `Gltf` asset and `AnimationPlayer` are ready.
fn bind_gltf_anim_players(
    mut commands: Commands,
    pending: Query<(Entity, &GltfAnimSource), Without<GltfBoundRig>>,
    gltfs: Option<Res<Assets<Gltf>>>,
    graphs: Option<ResMut<Assets<AnimationGraph>>>,
    children: Query<&Children>,
    mut players: Query<(Entity, &mut AnimationPlayer), Without<AnimationGraphHandle>>,
) {
    let (Some(gltfs), Some(mut graphs)) = (gltfs, graphs) else {
        return;
    };

    for (root, source) in &pending {
        let Some(gltf) = gltfs.get(&source.handle) else {
            continue;
        };
        if gltf.named_animations.is_empty() {
            continue;
        }

        let named_keys: Vec<&str> = gltf.named_animations.keys().map(AsRef::as_ref).collect();
        let mut handles: Vec<Handle<AnimationClip>> = Vec::new();
        let mut slot_map: [Option<usize>; ANIM_CLIP_COUNT] = [None; ANIM_CLIP_COUNT];

        for clip_id in AnimClipId::ALL {
            let explicit_name = source
                .manifest
                .as_ref()
                .and_then(|m| m.binding_for(clip_id))
                .map(|b| b.gltf_clip_name.as_str());

            let resolved_name = explicit_name
                .and_then(|name| {
                    if gltf.named_animations.contains_key(name) {
                        Some(name.to_string())
                    } else {
                        None
                    }
                })
                .or_else(|| resolve_gltf_clip_name(&named_keys, clip_id));

            if let Some(name) = resolved_name {
                if let Some(handle) = gltf.named_animations.get(name.as_str()) {
                    slot_map[clip_id.index()] = Some(handles.len());
                    handles.push(handle.clone());
                }
            }
        }

        if handles.is_empty() {
            continue;
        }

        let (graph, indices) = AnimationGraph::from_clips(handles);
        let mut nodes: [Option<AnimationNodeIndex>; ANIM_CLIP_COUNT] = [None; ANIM_CLIP_COUNT];
        for clip_id in AnimClipId::ALL {
            if let Some(pos) = slot_map[clip_id.index()] {
                nodes[clip_id.index()] = indices.get(pos).copied();
            }
        }

        let start_clip = if nodes[AnimClipId::Idle.index()].is_some() {
            AnimClipId::Idle
        } else {
            AnimClipId::ALL
                .iter()
                .copied()
                .find(|c| nodes[c.index()].is_some())
                .unwrap_or(AnimClipId::Idle)
        };
        let Some(start_node) = nodes[start_clip.index()] else {
            continue;
        };

        let graph_handle = graphs.add(graph);
        let mut attached = false;

        let mut candidates = vec![root];
        candidates.extend(children.iter_descendants(root));

        for entity in candidates {
            let Ok((player_entity, mut player)) = players.get_mut(entity) else {
                continue;
            };
            let mut transitions = AnimationTransitions::new();
            let active = transitions.play(&mut player, start_node, Duration::ZERO);
            if transition_spec(start_clip).looping {
                active.repeat();
            }
            commands
                .entity(player_entity)
                .insert((AnimationGraphHandle(graph_handle.clone()), transitions));
            attached = true;
        }

        if attached {
            commands.entity(root).insert(GltfBoundRig {
                graph: graph_handle,
                nodes,
                active_clip: start_clip,
            });
        }
    }
}

type GltfRigItem<'a> = (
    Entity,
    &'a AnimLocomotionMachine,
    &'a mut GltfBoundRig,
    Option<&'a GlobalTransform>,
    Option<&'a mut AnimLodState>,
);

/// Drive glTF-backed entities' `AnimationTransitions` and `AnimationPlayer` from
/// their [`AnimLocomotionMachine`], honoring distance LOD and reduced motion.
fn drive_gltf_anim_players(
    presence: Option<Res<SoftPresence>>,
    feedback: Option<Res<LocalFeedbackFeel>>,
    mut rigs: Query<GltfRigItem>,
    children: Query<&Children>,
    mut players: Query<(&mut AnimationTransitions, &mut AnimationPlayer)>,
) {
    let viewer_pos = presence.as_ref().map_or(Vec3::ZERO, |p| p.position);
    let reduced_motion = feedback.is_some_and(|f| f.camera_punch_scale <= 0.0);

    for (root, machine, mut rig, gtf, mut lod) in &mut rigs {
        if let Some(lod_state) = lod.as_deref_mut() {
            let dist = gtf.map_or(0.0, |t| t.translation().distance(viewer_pos));
            if !lod_state.should_tick(dist) {
                continue;
            }
        }

        let target_clip = machine.current;
        let Some(target_node) = rig.node_for(target_clip) else {
            continue;
        };
        let spec = transition_spec(target_clip);
        let blend_secs = if reduced_motion {
            spec.calm_blend_secs
        } else {
            spec.blend_secs
        };

        let mut candidates = vec![root];
        candidates.extend(children.iter_descendants(root));

        let mut changed = false;
        for entity in candidates {
            let Ok((mut transitions, mut player)) = players.get_mut(entity) else {
                continue;
            };
            if rig.active_clip != target_clip {
                let anim = transitions.play(
                    &mut player,
                    target_node,
                    Duration::from_secs_f32(blend_secs.max(0.0)),
                );
                if spec.looping {
                    anim.repeat();
                }
                anim.set_speed(machine.playback_speed);
                changed = true;
            } else if let Some(active) = transitions
                .get_main_animation()
                .and_then(|n| player.animation_mut(n))
            {
                active.set_speed(machine.playback_speed);
            }
        }

        if changed {
            rig.active_clip = target_clip;
        }
    }
}

type LiveAccentItem<'a> = (
    &'a AnimLocomotionMachine,
    &'a mut ProceduralAnimRig,
    &'a mut Transform,
    Option<&'a GlobalTransform>,
    Option<&'a mut AnimLodState>,
    Has<HumanPresence>,
);

/// Apply reversible pose accents (pitch, yaw twist, roll, vertical bob, and
/// scale-preserving squash/stretch) in `PostUpdate` after
/// `cam_move_polish::apply_body_footing` and before `TransformSystems::Propagate`.
fn apply_live_anim_accents(
    time: Res<Time>,
    presence: Option<Res<SoftPresence>>,
    feedback: Option<Res<LocalFeedbackFeel>>,
    door: Option<Res<LaunchDoor>>,
    mut q: Query<LiveAccentItem, Without<GltfBoundRig>>,
) {
    let dt = time.delta_secs();
    let viewer_pos = presence.as_ref().map_or(Vec3::ZERO, |p| p.position);
    let reduced_motion = feedback.is_some_and(|f| f.camera_punch_scale <= 0.0);
    let in_yard = door.is_none_or(|d| *d == LaunchDoor::InYard);

    for (machine, mut rig, mut tf, gtf, mut lod, is_player) in &mut q {
        if is_player && !in_yard {
            continue;
        }

        let mut secondary_enabled = true;
        if let Some(lod_state) = lod.as_deref_mut() {
            let dist = gtf.map_or(0.0, |t| t.translation().distance(viewer_pos));
            if !lod_state.should_tick(dist) {
                continue;
            }
            secondary_enabled = lod_state.tier.secondary_motion_enabled();
        }

        rig.phase = (rig.phase + dt * machine.playback_speed) % (TAU * 16.0);
        let offset = if secondary_enabled {
            compute_procedural_pose_accent(machine, rig.phase, reduced_motion)
        } else {
            ProceduralPoseOffset::default()
        };

        let delta_rot = Quat::from_euler(
            EulerRot::YXZ,
            offset.yaw_twist_rad,
            offset.pitch_rad,
            offset.roll_rad,
        );

        rig.base_scale = tf.scale;
        tf.translation.y += offset.bob_y_m;
        tf.rotation = (tf.rotation * delta_rot).normalize();
        tf.scale = rig.base_scale * Vec3::new(offset.scale_xz, offset.scale_y, offset.scale_xz);

        rig.last_offset = offset;
        rig.last_rot = delta_rot;
        rig.applied = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ap1_state_machine_transitions_and_one_shot_return() {
        let mut m = AnimLocomotionMachine::default();
        assert_eq!(m.current, AnimClipId::Idle);

        let walk_in = AnimLocomotionInput {
            ground_speed: 1.5,
            grounded: true,
            ..default()
        };
        assert_eq!(m.step(&walk_in, 0.05), Some(AnimClipId::Walk));
        assert_eq!(m.current, AnimClipId::Walk);

        let run_in = AnimLocomotionInput {
            ground_speed: 5.0,
            grounded: true,
            ..default()
        };
        assert_eq!(m.step(&run_in, 0.05), Some(AnimClipId::Run));
        assert_eq!(m.current, AnimClipId::Run);

        let jump_in = AnimLocomotionInput {
            ground_speed: 4.5,
            grounded: false,
            vertical_vel: 5.5,
            ..default()
        };
        assert_eq!(m.step(&jump_in, 0.05), Some(AnimClipId::Jump));
        assert_eq!(m.current, AnimClipId::Jump);

        let atk_in = AnimLocomotionInput {
            ground_speed: 0.0,
            grounded: true,
            attack_triggered: true,
            ..default()
        };
        assert_eq!(m.step(&atk_in, 0.05), Some(AnimClipId::Attack));
        assert_eq!(m.current, AnimClipId::Attack);

        let gather_mid = AnimLocomotionInput {
            ground_speed: 0.0,
            grounded: true,
            gather_triggered: true,
            ..default()
        };
        assert_eq!(m.step(&gather_mid, 0.10), None);
        assert_eq!(m.current, AnimClipId::Attack);

        let hit_in = AnimLocomotionInput {
            ground_speed: 0.0,
            grounded: true,
            hit_react_triggered: true,
            ..default()
        };
        assert_eq!(m.step(&hit_in, 0.05), Some(AnimClipId::HitReact));
        assert_eq!(m.current, AnimClipId::HitReact);

        let idle_in = AnimLocomotionInput {
            ground_speed: 0.0,
            grounded: true,
            ..default()
        };
        assert_eq!(m.step(&idle_in, 0.50), Some(AnimClipId::Idle));
        assert_eq!(m.current, AnimClipId::Idle);
    }

    #[test]
    fn ap1_blend_weights_normalized_and_nan_safe() {
        let mut w = AnimBlendWeights::default();
        assert!((w.sum() - 1.0).abs() < 1e-5);
        assert_eq!(w.get(AnimClipId::Idle), 1.0);

        w.weights[0] = f32::NAN;
        w.weights[1] = f32::INFINITY;
        w.weights[2] = -3.0;
        w.step_toward(AnimClipId::Walk, 0.2, 0.05);
        assert!(w
            .weights
            .iter()
            .all(|v| v.is_finite() && (0.0..=1.0).contains(v)));
        assert!((w.sum() - 1.0).abs() < 1e-5);

        for _ in 0..20 {
            w.step_toward(AnimClipId::Run, 0.14, 0.05);
            assert!(w
                .weights
                .iter()
                .all(|v| v.is_finite() && (0.0..=1.0).contains(v)));
            assert!((w.sum() - 1.0).abs() < 1e-5);
        }
        assert!(w.get(AnimClipId::Run) > 0.99);
    }

    #[test]
    fn ap1_stride_playback_speed_prevents_skating() {
        assert!((stride_playback_speed(AnimClipId::Walk, WALK_CLIP_REF_SPEED) - 1.0).abs() < 1e-4);
        assert!((stride_playback_speed(AnimClipId::Run, RUN_CLIP_REF_SPEED) - 1.0).abs() < 1e-4);
        assert_eq!(
            stride_playback_speed(AnimClipId::Walk, 0.0),
            MIN_LOCOMOTION_RATE
        );
        assert_eq!(
            stride_playback_speed(AnimClipId::Walk, 100.0),
            MAX_LOCOMOTION_RATE
        );
        assert_eq!(
            stride_playback_speed(AnimClipId::Walk, f32::NAN),
            MIN_LOCOMOTION_RATE
        );
        assert_eq!(stride_playback_speed(AnimClipId::Attack, 5.0), 1.0);
    }

    #[test]
    fn ap1_gltf_clip_alias_resolution() {
        let quaternius_clips = [
            "CharacterArmature|Idle",
            "CharacterArmature|Walk",
            "CharacterArmature|Sprint_Loop",
            "CharacterArmature|Slash",
            "CharacterArmature|Jump_Start",
            "CharacterArmature|Harvest",
            "CharacterArmature|Flinch",
            "CharacterArmature|Greet",
        ];

        assert_eq!(
            resolve_gltf_clip_name(&quaternius_clips, AnimClipId::Idle).as_deref(),
            Some("CharacterArmature|Idle")
        );
        assert_eq!(
            resolve_gltf_clip_name(&quaternius_clips, AnimClipId::Walk).as_deref(),
            Some("CharacterArmature|Walk")
        );
        assert_eq!(
            resolve_gltf_clip_name(&quaternius_clips, AnimClipId::Run).as_deref(),
            Some("CharacterArmature|Sprint_Loop")
        );
        assert_eq!(
            resolve_gltf_clip_name(&quaternius_clips, AnimClipId::Attack).as_deref(),
            Some("CharacterArmature|Slash")
        );
        assert_eq!(
            resolve_gltf_clip_name(&quaternius_clips, AnimClipId::Jump).as_deref(),
            Some("CharacterArmature|Jump_Start")
        );
        assert_eq!(
            resolve_gltf_clip_name(&quaternius_clips, AnimClipId::Gather).as_deref(),
            Some("CharacterArmature|Harvest")
        );
        assert_eq!(
            resolve_gltf_clip_name(&quaternius_clips, AnimClipId::HitReact).as_deref(),
            Some("CharacterArmature|Flinch")
        );
        assert_eq!(
            resolve_gltf_clip_name(&quaternius_clips, AnimClipId::EmoteWave).as_deref(),
            Some("CharacterArmature|Greet")
        );
        assert_eq!(resolve_gltf_clip_name(&[], AnimClipId::Idle), None);
    }

    #[test]
    fn ap1_manifest_validation_passes_and_rejects_errors() {
        let valid = GltfAnimManifest::default_character("models/hero.glb");
        assert!(validate_gltf_clip_manifest(&valid).is_ok());

        let invalid = GltfAnimManifest {
            asset_path: "   ".to_string(),
            required_clips: vec![AnimClipId::Idle, AnimClipId::Attack],
            bindings: vec![
                GltfClipBinding {
                    clip_id: AnimClipId::Idle,
                    gltf_clip_name: "".to_string(),
                    blend_secs: -0.2,
                    playback_scale: 0.0,
                },
                GltfClipBinding {
                    clip_id: AnimClipId::Idle,
                    gltf_clip_name: "Idle".to_string(),
                    blend_secs: 0.2,
                    playback_scale: 1.0,
                },
            ],
        };
        let errs = validate_gltf_clip_manifest(&invalid).expect_err("invalid manifest must fail");
        assert!(errs.contains(&ManifestValidationError::EmptyAssetPath));
        assert!(errs.contains(&ManifestValidationError::EmptyClipName(AnimClipId::Idle)));
        assert!(errs.contains(&ManifestValidationError::DuplicateBinding(AnimClipId::Idle)));
        assert!(errs.contains(&ManifestValidationError::InvalidBlendTime(AnimClipId::Idle)));
        assert!(
            errs.contains(&ManifestValidationError::InvalidPlaybackScale(
                AnimClipId::Idle
            ))
        );
        assert!(errs.contains(&ManifestValidationError::MissingRequiredClip(
            AnimClipId::Attack
        )));
    }

    #[test]
    fn ap1_lod_tiering_and_reduced_motion_scaling() {
        assert_eq!(lod_tier_for_distance(5.0), AnimLodTier::Full);
        assert_eq!(lod_tier_for_distance(30.0), AnimLodTier::Medium);
        assert_eq!(lod_tier_for_distance(70.0), AnimLodTier::Low);
        assert_eq!(lod_tier_for_distance(120.0), AnimLodTier::Culled);

        let mut lod = AnimLodState::default();
        assert!(lod.should_tick(30.0));
        assert!(!lod.should_tick(30.0));
        assert!(lod.should_tick(30.0));
        assert!(!lod.should_tick(30.0));
        assert!(!lod.should_tick(120.0));

        let mut m = AnimLocomotionMachine::default();
        let run_in = AnimLocomotionInput {
            ground_speed: 5.0,
            grounded: true,
            ..default()
        };
        m.step(&run_in, 0.20);
        let full = compute_procedural_pose_accent(&m, 1.1, false);
        let calm = compute_procedural_pose_accent(&m, 1.1, true);
        assert!(calm.pitch_rad.abs() < full.pitch_rad.abs());
        assert!(calm.bob_y_m.abs() <= full.bob_y_m.abs());
        assert!((calm.pitch_rad - full.pitch_rad * REDUCED_MOTION_POSE_SCALE).abs() < 1e-5);
    }

    #[test]
    fn ap1_emote_movement_cancel_and_gltf_fallback_node() {
        let mut m = AnimLocomotionMachine::default();
        let wave_in = AnimLocomotionInput {
            ground_speed: 0.0,
            grounded: true,
            emote_wave_triggered: true,
            ..default()
        };
        assert_eq!(m.step(&wave_in, 0.05), Some(AnimClipId::EmoteWave));
        assert_eq!(m.current, AnimClipId::EmoteWave);

        let walk_in = AnimLocomotionInput {
            ground_speed: 1.6,
            grounded: true,
            ..default()
        };
        assert_eq!(m.step(&walk_in, 0.05), Some(AnimClipId::Walk));
        assert_eq!(m.current, AnimClipId::Walk);

        let mut nodes = [None; ANIM_CLIP_COUNT];
        let idle_idx = AnimationNodeIndex::new(1);
        let walk_idx = AnimationNodeIndex::new(2);
        nodes[AnimClipId::Idle.index()] = Some(idle_idx);
        nodes[AnimClipId::Walk.index()] = Some(walk_idx);
        let rig = GltfBoundRig {
            graph: Handle::default(),
            nodes,
            active_clip: AnimClipId::Idle,
        };
        assert_eq!(rig.node_for(AnimClipId::Run), Some(walk_idx));
        assert_eq!(rig.node_for(AnimClipId::Attack), Some(idle_idx));
    }

    #[test]
    fn ap1_bevy_app_ticks_gltf_and_procedural_rigs_cleanly() {
        let mut app = App::new();
        crate::test_env::single_thread(&mut app);
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            bevy::animation::AnimationPlugin,
        ))
        .init_asset::<Gltf>()
        .insert_resource(SoftPresence::default())
        .insert_resource(CombatState::default())
        .insert_resource(SoftRbePool::default())
        .insert_resource(LocalFeedbackFeel::default())
        .insert_resource(LaunchDoor::InYard)
        .add_plugins(AnimPipelinePlugin);

        let idle_clip = app
            .world_mut()
            .resource_mut::<Assets<AnimationClip>>()
            .add(AnimationClip::default());
        let walk_clip = app
            .world_mut()
            .resource_mut::<Assets<AnimationClip>>()
            .add(AnimationClip::default());
        let attack_clip = app
            .world_mut()
            .resource_mut::<Assets<AnimationClip>>()
            .add(AnimationClip::default());

        let mut named = bevy::platform::collections::HashMap::default();
        named.insert(Box::from("CharacterArmature|Idle"), idle_clip);
        named.insert(Box::from("CharacterArmature|Walk"), walk_clip);
        named.insert(Box::from("CharacterArmature|Slash"), attack_clip);

        let gltf_handle = app.world_mut().resource_mut::<Assets<Gltf>>().add(Gltf {
            scenes: vec![],
            named_scenes: default(),
            meshes: vec![],
            named_meshes: default(),
            materials: vec![],
            named_materials: default(),
            nodes: vec![],
            named_nodes: default(),
            skins: vec![],
            named_skins: default(),
            default_scene: None,
            animations: vec![],
            named_animations: named,
            source: None,
        });

        let gltf_entity = app
            .world_mut()
            .spawn((
                Transform::default(),
                GlobalTransform::default(),
                GltfAnimSource {
                    handle: gltf_handle,
                    manifest: None,
                },
                AnimLocomotionMachine::default(),
                AnimationPlayer::default(),
            ))
            .id();

        app.update();

        let bound = app
            .world()
            .get::<GltfBoundRig>(gltf_entity)
            .expect("glTF entity should be bound to an AnimationGraph");
        assert!(bound.nodes[AnimClipId::Idle.index()].is_some());
        assert!(bound.nodes[AnimClipId::Walk.index()].is_some());
        assert!(bound.nodes[AnimClipId::Attack.index()].is_some());
        assert!(app
            .world()
            .get::<AnimationGraphHandle>(gltf_entity)
            .is_some());
        assert!(app
            .world()
            .get::<AnimationTransitions>(gltf_entity)
            .is_some());

        app.world_mut()
            .get_mut::<AnimLocomotionMachine>(gltf_entity)
            .unwrap()
            .step(
                &AnimLocomotionInput {
                    ground_speed: 0.0,
                    grounded: true,
                    attack_triggered: true,
                    ..default()
                },
                0.05,
            );
        app.update();

        assert_eq!(
            app.world()
                .get::<GltfBoundRig>(gltf_entity)
                .unwrap()
                .active_clip,
            AnimClipId::Attack
        );
    }

    #[test]
    fn ap1_live_entities_auto_attach_and_zero_drift_over_120_frames() {
        let mut app = App::new();
        crate::test_env::single_thread(&mut app);
        app.add_plugins((MinimalPlugins, bevy::transform::TransformPlugin))
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                Duration::from_millis(33),
            ))
            .insert_resource(SoftPresence::default())
            .insert_resource(CombatState::default())
            .insert_resource(SoftRbePool::default())
            .insert_resource(LocalFeedbackFeel::default())
            .insert_resource(LaunchDoor::InYard)
            .add_plugins(AnimPipelinePlugin);

        let base_pos = Vec3::new(1.5, 0.90, -2.0);
        let base_rot = Quat::from_rotation_y(0.6);
        let base_scale = Vec3::new(1.2, 1.15, 1.2);

        let player = app
            .world_mut()
            .spawn((
                HumanPresence,
                Transform {
                    translation: base_pos,
                    rotation: base_rot,
                    scale: base_scale,
                },
                GlobalTransform::default(),
            ))
            .id();
        let predator = app
            .world_mut()
            .spawn((
                Predator,
                Transform::from_xyz(0.0, 0.8, -10.0),
                GlobalTransform::default(),
            ))
            .id();
        let grazer = app
            .world_mut()
            .spawn((
                Grazer,
                Transform::from_xyz(4.0, 0.0, 3.0),
                GlobalTransform::default(),
            ))
            .id();

        // First tick attaches AnimLocomotionMachine + ProceduralAnimRig onto all 3 live entities.
        app.update();
        assert!(app.world().get::<AnimLocomotionMachine>(player).is_some());
        assert!(app.world().get::<ProceduralAnimRig>(player).is_some());
        assert!(app.world().get::<AnimLocomotionMachine>(predator).is_some());
        assert!(app.world().get::<AnimLodState>(predator).is_some());
        assert!(app.world().get::<AnimLocomotionMachine>(grazer).is_some());

        let step_frame = |app: &mut App| {
            app.update();
        };

        // 30 frames Idle
        for _ in 0..30 {
            step_frame(&mut app);
        }

        // 30 frames Run -> must visibly pitch/bob the live player Transform
        app.world_mut().resource_mut::<SoftPresence>().velocity = Vec3::new(0.0, 0.0, 5.2);
        let mut saw_run_pose = false;
        for _ in 0..30 {
            step_frame(&mut app);
            let rig = app.world().get::<ProceduralAnimRig>(player).unwrap();
            let tf = app.world().get::<Transform>(player).unwrap();
            if rig.last_offset.pitch_rad > 0.15 && tf.rotation.angle_between(base_rot) > 0.15 {
                saw_run_pose = true;
            }
        }
        assert!(
            saw_run_pose,
            "live player Transform must visibly pitch during Run"
        );

        // 30 frames Attack -> must visibly twist/pitch the live player Transform
        app.world_mut().resource_mut::<SoftPresence>().velocity = Vec3::ZERO;
        app.world_mut().resource_mut::<CombatState>().strikes = 1;
        let mut saw_attack_pose = false;
        for _ in 0..30 {
            step_frame(&mut app);
            let rig = app.world().get::<ProceduralAnimRig>(player).unwrap();
            let tf = app.world().get::<Transform>(player).unwrap();
            if rig.last_offset.yaw_twist_rad.abs() > 0.10
                && tf.rotation.angle_between(base_rot) > 0.15
            {
                saw_attack_pose = true;
            }
        }
        assert!(
            saw_attack_pose,
            "live player Transform must visibly twist/pitch during Attack"
        );

        // 30 frames back in Idle, then trigger PreUpdate undo via LaunchDoor::Title to inspect exact clean base
        for _ in 0..30 {
            step_frame(&mut app);
        }
        *app.world_mut().resource_mut::<LaunchDoor>() = LaunchDoor::Title;
        step_frame(&mut app);

        let final_tf = app.world().get::<Transform>(player).unwrap();
        assert!(
            (final_tf.translation - base_pos).length() < 1e-4,
            "expected zero translation drift, got {:?} vs {:?}",
            final_tf.translation,
            base_pos
        );
        assert!(
            final_tf.rotation.angle_between(base_rot) < 1e-4,
            "expected zero rotation drift, angle={}",
            final_tf.rotation.angle_between(base_rot)
        );
        assert!(
            (final_tf.scale - base_scale).length() < 1e-4,
            "expected exact custom base scale preserved, got {:?} vs {:?}",
            final_tf.scale,
            base_scale
        );
    }

    #[test]
    fn ap1_predator_hit_react_and_grazer_locomotion() {
        let mut app = App::new();
        crate::test_env::single_thread(&mut app);
        app.add_plugins((MinimalPlugins, bevy::transform::TransformPlugin))
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                Duration::from_millis(50),
            ))
            .insert_resource(SoftPresence::default())
            .insert_resource(CombatState::default())
            .insert_resource(SoftRbePool::default())
            .insert_resource(LocalFeedbackFeel::default())
            .insert_resource(LaunchDoor::InYard)
            .add_plugins(AnimPipelinePlugin);

        let predator = app
            .world_mut()
            .spawn((
                Predator,
                Transform::from_xyz(0.0, 0.8, -5.0),
                GlobalTransform::default(),
            ))
            .id();
        let grazer = app
            .world_mut()
            .spawn((
                Grazer,
                Transform::from_xyz(2.0, 0.0, 2.0),
                GlobalTransform::default(),
            ))
            .id();

        app.update();
        app.update();

        // Deal damage to predator and move grazer by 0.10 m in 50 ms (2.0 m/s -> Walk)
        app.world_mut().resource_mut::<CombatState>().predator_taken = 10;
        app.world_mut()
            .get_mut::<Transform>(grazer)
            .unwrap()
            .translation
            .x += 0.10;
        app.update();

        assert_eq!(
            app.world()
                .get::<AnimLocomotionMachine>(predator)
                .unwrap()
                .current,
            AnimClipId::HitReact
        );
        assert_eq!(
            app.world()
                .get::<AnimLocomotionMachine>(grazer)
                .unwrap()
                .current,
            AnimClipId::Walk
        );
    }

    /// Minimal stand-in for human_presence::sync_body (Classic preset): writes the
    /// root translation and, while moving, a pure-yaw rotation facing the velocity.
    fn ap1_test_sync_body(
        presence: Res<SoftPresence>,
        mut q: Query<&mut Transform, With<HumanPresence>>,
    ) {
        let horiz = Vec3::new(presence.velocity.x, 0.0, presence.velocity.z);
        for mut tf in &mut q {
            tf.translation = presence.position;
            if horiz.length_squared() > 0.04 {
                let dir = horiz.normalize();
                tf.rotation = Quat::from_rotation_y(dir.x.atan2(dir.z));
            }
        }
    }

    fn ap1_test_footing_app(with_anim: bool) -> (App, Entity) {
        let mut app = App::new();
        crate::test_env::single_thread(&mut app);
        app.add_plugins((
            MinimalPlugins,
            bevy::transform::TransformPlugin,
            bevy::asset::AssetPlugin::default(),
        ))
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            Duration::from_millis(16),
        ))
        .insert_resource(SoftPresence {
            grounded: true,
            ..default()
        })
        .insert_resource(CombatState::default())
        .insert_resource(SoftRbePool::default())
        .insert_resource(LocalFeedbackFeel::default())
        .insert_resource(LaunchDoor::InYard)
        .add_plugins(crate::cam_move_polish::CamMovePolishPlugin)
        .add_systems(
            Update,
            (
                crate::cam_move_polish::undo_body_footing,
                ap1_test_sync_body,
            )
                .chain(),
        );
        if with_anim {
            app.add_plugins(AnimPipelinePlugin);
        }
        let player = app
            .world_mut()
            .spawn((
                HumanPresence,
                Transform {
                    translation: Vec3::new(0.0, 0.9, 0.0),
                    rotation: Quat::IDENTITY,
                    scale: Vec3::new(1.1, 1.05, 1.1),
                },
                GlobalTransform::default(),
            ))
            .id();
        (app, player)
    }

    /// Undo this frame's animation accent and footing from the rendered root, recovering
    /// the exact clean root (true position, true yaw, base scale) both systems started from.
    fn ap1_test_clean_root(app: &App, player: Entity) -> Transform {
        let mut tf = *app.world().get::<Transform>(player).unwrap();
        if let Some(rig) = app.world().get::<ProceduralAnimRig>(player) {
            if rig.applied {
                tf.translation.y -= rig.last_offset.bob_y_m;
                tf.rotation = (tf.rotation * rig.last_rot.inverse()).normalize();
                tf.scale = rig.base_scale;
            }
        }
        let state = app
            .world()
            .resource::<crate::cam_move_polish::CamMovePolish>()
            .lock();
        tf.translation.y -= state.applied_bob;
        tf.rotation = (tf.rotation * state.applied_tilt.inverse()).normalize();
        tf
    }

    fn ap1_test_wrap(a: f32) -> f32 {
        let mut a = a % TAU;
        if a > TAU / 2.0 {
            a -= TAU;
        } else if a < -TAU / 2.0 {
            a += TAU;
        }
        a
    }

    /// ANIM-PIPELINE-1 r3 (Clerk RETURN 7915490643 item 1): with BOTH
    /// CamMovePolishPlugin and AnimPipelinePlugin live, the per-frame order is
    /// undo anim (PreUpdate) -> undo footing + sync_body (Update) -> footing
    /// (PostUpdate) -> anim accent (PostUpdate). Compares against a footing-only
    /// reference app driven by the identical input script.
    #[test]
    fn ap1_live_accents_never_corrupt_cam_move_polish_footing_over_160_frames() {
        let (mut reference, ref_player) = ap1_test_footing_app(false);
        let (mut combined, player) = ap1_test_footing_app(true);

        // (frames, velocity, attack?) script: idle, forward sprint, turn left,
        // turn right while sprinting, attack mid-sprint, stop, idle.
        let script: [(usize, Vec3, bool); 7] = [
            (20, Vec3::ZERO, false),
            (30, Vec3::new(0.0, 0.0, 5.2), false),
            (25, Vec3::new(-5.2, 0.0, 0.0), false),
            (25, Vec3::new(3.6, 0.0, 3.6), false),
            (20, Vec3::new(3.6, 0.0, 3.6), true),
            (10, Vec3::ZERO, false),
            (30, Vec3::ZERO, false),
        ];
        let total: usize = script.iter().map(|s| s.0).sum();
        assert!(total >= 120);

        let base_scale = Vec3::new(1.1, 1.05, 1.1);
        let mut frame = 0usize;
        let mut saw_accent = false;
        let mut saw_footing = false;
        let mut saw_turn = false;
        let mut pos = Vec3::new(0.0, 0.9, 0.0);
        let mut last_target_yaw: Option<f32> = None;

        for (frames, vel, attack) in script {
            for _ in 0..frames {
                pos += vel * 0.016;
                for app in [&mut reference, &mut combined] {
                    let mut p = app.world_mut().resource_mut::<SoftPresence>();
                    p.velocity = vel;
                    p.position = pos;
                    p.grounded = true;
                    if attack && frame.is_multiple_of(10) {
                        app.world_mut().resource_mut::<CombatState>().strikes += 1;
                    }
                }
                reference.update();
                combined.update();
                frame += 1;

                let ref_state = reference
                    .world()
                    .resource::<crate::cam_move_polish::CamMovePolish>()
                    .lock()
                    .clone();
                let comb_state = combined
                    .world()
                    .resource::<crate::cam_move_polish::CamMovePolish>()
                    .lock()
                    .clone();

                // Footing yaw tracking is bit-for-bit the same with anim accents live.
                assert_eq!(
                    ref_state.shown_yaw.map(f32::to_bits),
                    comb_state.shown_yaw.map(f32::to_bits),
                    "frame {frame}: footing shown_yaw corrupted by anim accents"
                );
                assert_eq!(
                    ref_state.target_yaw.map(f32::to_bits),
                    comb_state.target_yaw.map(f32::to_bits),
                    "frame {frame}: footing target_yaw corrupted by anim accents"
                );
                assert_eq!(
                    ref_state.applied_bob.to_bits(),
                    comb_state.applied_bob.to_bits(),
                    "frame {frame}: footing bob differs"
                );
                assert!(
                    (ref_state.applied_tilt.dot(comb_state.applied_tilt).abs() > 1.0 - 1e-6),
                    "frame {frame}: footing tilt differs"
                );

                // Clean root recovered from the rendered root equals the reference's.
                let clean_ref = ap1_test_clean_root(&reference, ref_player);
                let clean = ap1_test_clean_root(&combined, player);
                assert!(
                    (clean.translation - clean_ref.translation).length() < 1e-5,
                    "frame {frame}: clean translation drift {:?} vs {:?}",
                    clean.translation,
                    clean_ref.translation
                );
                assert!(
                    1.0 - clean.rotation.dot(clean_ref.rotation).abs() < 1e-6,
                    "frame {frame}: clean rotation drift {}",
                    clean.rotation.angle_between(clean_ref.rotation)
                );
                assert!(
                    (clean.scale - base_scale).length() < 1e-6,
                    "frame {frame}: base scale drift {:?}",
                    clean.scale
                );
                assert!(
                    (clean.translation.y - 0.9).abs() < 1e-5,
                    "frame {frame}: base y drift {}",
                    clean.translation.y
                );
                // The clean root is a pure yaw (no residual pitch/roll leaking in).
                let up = clean.rotation * Vec3::Y;
                assert!(
                    up.distance(Vec3::Y) < 1e-4,
                    "frame {frame}: clean root not upright, up={up:?}"
                );

                if vel.length() > 0.5 {
                    // While moving, footing's target yaw is the true velocity yaw.
                    let dir = vel.normalize();
                    let true_yaw = dir.x.atan2(dir.z);
                    let target = comb_state.target_yaw.unwrap();
                    assert!(
                        ap1_test_wrap(target - true_yaw).abs() < 1e-4,
                        "frame {frame}: footing target {target} != true yaw {true_yaw}"
                    );
                    if let Some(prev) = last_target_yaw {
                        if ap1_test_wrap(prev - target).abs() > 0.5 {
                            saw_turn = true;
                        }
                    }
                    last_target_yaw = Some(target);
                }

                if comb_state.applied_tilt != Quat::IDENTITY || comb_state.applied_bob != 0.0 {
                    saw_footing = true;
                }
                if let Some(rig) = combined.world().get::<ProceduralAnimRig>(player) {
                    if rig.applied && rig.last_rot.angle_between(Quat::IDENTITY) > 0.05 {
                        saw_accent = true;
                    }
                }
            }
        }

        assert!(
            saw_accent,
            "anim accents must be visibly applied during the run"
        );
        assert!(saw_footing, "footing must be active while moving");
        assert!(saw_turn, "script must include real turns");

        // Returning to idle converges: footing tilt/bob settle to identity/zero and the
        // rendered root differs from the clean yaw only by the small idle breath accent.
        let end_state = combined
            .world()
            .resource::<crate::cam_move_polish::CamMovePolish>()
            .lock()
            .clone();
        assert_eq!(end_state.applied_bob, 0.0);
        assert!(1.0 - end_state.applied_tilt.dot(Quat::IDENTITY).abs() < 1e-6);
        let machine = combined
            .world()
            .get::<AnimLocomotionMachine>(player)
            .unwrap();
        assert_eq!(machine.current, AnimClipId::Idle);
        let tf = *combined.world().get::<Transform>(player).unwrap();
        let clean = ap1_test_clean_root(&combined, player);
        assert!(tf.rotation.angle_between(clean.rotation) < 0.05);
        assert!((tf.translation - clean.translation).length() < 0.02);

        // Leaving the yard stops accents: PreUpdate undo restores the exact clean root.
        *combined.world_mut().resource_mut::<LaunchDoor>() = LaunchDoor::Title;
        combined.update();
        let tf = *combined.world().get::<Transform>(player).unwrap();
        let clean = ap1_test_clean_root(&combined, player);
        assert!(1.0 - tf.rotation.dot(clean.rotation).abs() < 1e-6);
        assert!((tf.scale - base_scale).length() < 1e-6);
        assert!((tf.translation.y - 0.9).abs() < 1e-6);
    }
}
