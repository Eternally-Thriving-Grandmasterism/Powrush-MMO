//! D2 Local settings resource + runtime apply (v23.2.63)
//!
//! Persist: shared::local_settings → data/powrush_settings.json.
//! Apply hide_slabs → guidance_hidden; look/invert → LocalLookFeel;
//! mute → MasterMuteGain (thin audio hook — pause Mute uses same flag);
//! brightness / text_scale → LocalUiFeel (Title plate contrast stays law).
//! reduced motion / rumble → LocalFeedbackFeel (camera punch scale + rumble gate).
//! colorblind_wells → LocalColorblindWells (shape tokens beside B2 word captions).
//! Comfort Graphics L/M/H → LocalMeshLodFeel (MESH-PERSONA-HANDS + PLACE-LOD; one plate).
//! CARD VP-AA-1 — the same preset picks FXAA (Mobile/Low) or SMAA (Medium+) on the world camera.
//! CARD VP-WATER-1 — High and Ultra add Bevy's `ScreenSpaceReflections` on that camera.
//! Mobile, Low, and Medium do not. The water mesh and its fresnel live in `water`.
//! No Online socket toggle. LAN off (default) opens nothing; loopback is 127.0.0.1 only.
//! `hud_preset` in the same `powrush_settings.json` seeds [`crate::hud_presets::ActiveHudPreset`]
//! at boot. Missing, unreadable, or unknown loads classic. HUD-tab rows save that field.
//! Cite [`docs/MESH_PERSONA_COURT.md`] · [`docs/PLACE_DRESS_SPEC.md`]
//! · [`docs/ART_BIBLE.md`] · [`docs/ASSET_BUDGET_COURT.md`] @ `5eff19c`.
//! Contact: info@Rathor.ai

use bevy::anti_alias::fxaa::Fxaa;
use bevy::anti_alias::smaa::{Smaa, SmaaPreset};
use bevy::anti_alias::taa::TemporalAntiAliasing;
use bevy::core_pipeline::prepass::MotionVectorPrepass;
use bevy::render::camera::{MipBias, TemporalJitter};
use bevy::core_pipeline::prepass::{DeferredPrepass, DepthPrepass};
use bevy::input::gamepad::GamepadRumbleRequest;
use bevy::pbr::ScreenSpaceReflections;
use bevy::prelude::*;

use shared::local_settings::{GraphicsPreset, LocalSettings, MeshLod, SettingsLoadReport};

use crate::hud_presets::{ActiveHudPreset, HudLayoutCommand, HudPresetId};
use crate::lived_hour_bind::LivedHourBind;
use crate::title_screen::{
    HouseLabel, SettingsHudLayoutBtn, SettingsHudResetBtn, SettingsSalvageConfirmBtn,
    SettingsSystemShortcutsBtn,
};

/// Bevy resource — same fields as shared LocalSettings.
#[derive(Resource, Debug, Clone, PartialEq)]
pub struct LocalSettingsState {
    pub inner: LocalSettings,
    /// Dirty flag so UI clicks persist once.
    pub dirty: bool,
}

impl Default for LocalSettingsState {
    fn default() -> Self {
        Self {
            inner: LocalSettings::load_or_default(),
            dirty: false,
        }
    }
}

impl LocalSettingsState {
    /// SETTINGS-WRITE-LOG-1. Writes once when dirty. A failed write logs one warn line and
    /// returns false; `dirty` clears either way, so a broken user dir never loops a retry.
    pub fn persist_if_dirty(&mut self) -> bool {
        if !self.dirty {
            return true;
        }
        self.mark_and_persist()
    }

    pub fn mark_and_persist(&mut self) -> bool {
        self.dirty = false;
        match self.inner.try_persist() {
            Ok(()) => true,
            Err(e) => {
                warn!(target: "powrush::settings", "{}", settings_write_warning(&e));
                SETTINGS_SAVE_FAILURES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                false
            }
        }
    }
}

/// SETTINGS-WRITE-LOG-1. The warn line for a failed settings write.
pub(crate) fn settings_write_warning(e: &std::io::Error) -> String {
    format!("local settings write failed: {e} (change kept in memory for this session)")
}

/// SETTINGS-RECOVERY-NOTICE-1. Count of failed settings writes this run (bumped where the warn
/// line is logged). The notice compares it with the count it saw at boot.
static SETTINGS_SAVE_FAILURES: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

pub(crate) fn settings_save_failures() -> u32 {
    SETTINGS_SAVE_FAILURES.load(std::sync::atomic::Ordering::Relaxed)
}

/// Test hook: count one failed save, as `mark_and_persist`'s error arm does. Callers hold
/// `crate::test_env::lock()`, like every other test that moves or reads the count.
#[cfg(test)]
pub(crate) fn note_settings_save_failure_for_test() {
    SETTINGS_SAVE_FAILURES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

/// SETTINGS-RECOVERY-NOTICE-1. The four things worth telling the player, most serious first.
/// The order is the order they are shown in (one at a time, each once per session).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsNoticeKind {
    /// Nothing could be read, so every setting is a default.
    DefaultsAfterFailure,
    /// The saved settings could not be read, so the last saved copy was used.
    FromBackup,
    /// Some saved settings could not be read and are back to their defaults.
    FieldsReset,
    /// A change could not be saved this session.
    SaveFailed,
}

impl SettingsNoticeKind {
    pub const ALL: [Self; 4] = [Self::DefaultsAfterFailure, Self::FromBackup, Self::FieldsReset, Self::SaveFailed];

    const fn bit(self) -> u8 {
        1 << self as u8
    }

    /// True for the three notices about the load at boot (shown on the title plate only).
    pub const fn is_load_time(self) -> bool {
        !matches!(self, Self::SaveFailed)
    }
}

// COUNCIL CHOICE (Sherif veto): the player-facing words. Four lines plus two age sentences.
// SETTINGS-AGE-CLARITY-1 (Sherif t2905u: "Make everything clear like 18+ if regarding age"): every age
// sentence says "your age (18 or older)", never a bare "18+". Wording proposed to him; his veto stands.
// These six constants are the only place the words live: tests and the UI read the constants,
// never the literal text, so a reword is a one-line edit here and needs no test edit.
pub const SETTINGS_NOTICE_DEFAULTS: &str = "We couldn't read your saved settings, so they're back to their usual choices.";
pub const SETTINGS_NOTICE_BACKUP: &str = "We couldn't read your latest settings, so we brought back an earlier saved copy.";
pub const SETTINGS_NOTICE_FIELDS: &str = "Some of your settings couldn't be read, so they're back to their usual choices. The rest are kept.";
pub const SETTINGS_NOTICE_SAVE: &str = "We couldn't save your last change. It stays for this session, but may not be there next time. You may be asked to confirm your age (18 or older) again.";
pub const SETTINGS_NOTICE_AGE_KEPT: &str = "Your age confirmation (18 or older) is kept.";
pub const SETTINGS_NOTICE_AGE_ASK: &str = "That's why you were asked to confirm your age (18 or older) again.";

/// The words for one notice. `age_kept` is whether the 18+ confirmation was in the settings
/// that loaded; the save-failed line carries its own, fixed 18+ sentence.
pub fn settings_notice_line(kind: SettingsNoticeKind, age_kept: bool) -> String {
    let age = if age_kept { SETTINGS_NOTICE_AGE_KEPT } else { SETTINGS_NOTICE_AGE_ASK };
    match kind {
        SettingsNoticeKind::DefaultsAfterFailure => format!("{SETTINGS_NOTICE_DEFAULTS} {age}"),
        SettingsNoticeKind::FromBackup => format!("{SETTINGS_NOTICE_BACKUP} {age}"),
        SettingsNoticeKind::FieldsReset => format!("{SETTINGS_NOTICE_FIELDS} {age}"),
        SettingsNoticeKind::SaveFailed => SETTINGS_NOTICE_SAVE.to_string(),
    }
}

/// SETTINGS-RECOVERY-NOTICE-1. What the settings load found, and which notices the player has
/// dismissed. Session only: nothing here is saved.
#[derive(Resource, Clone, Debug, PartialEq, Eq)]
pub struct SettingsNotice {
    pub report: SettingsLoadReport,
    /// Whether the 18+ confirmation was in the settings that loaded (fixed at boot).
    pub age_kept: bool,
    pub save_failures_seen: u32,
    dismissed: u8,
}

impl Default for SettingsNotice {
    fn default() -> Self {
        let (settings, report) = LocalSettings::load_with_report();
        Self::from_load(report, settings.age_confirmed)
    }
}

impl SettingsNotice {
    pub fn from_load(report: SettingsLoadReport, age_kept: bool) -> Self {
        Self { report, age_kept, save_failures_seen: settings_save_failures(), dismissed: 0 }
    }

    fn is_active(&self, kind: SettingsNoticeKind) -> bool {
        match kind {
            SettingsNoticeKind::DefaultsAfterFailure => self.report.defaults_after_failure,
            SettingsNoticeKind::FromBackup => self.report.from_backup,
            SettingsNoticeKind::FieldsReset => self.report.fields_reset > 0,
            SettingsNoticeKind::SaveFailed => settings_save_failures() > self.save_failures_seen,
        }
    }

    /// The notice to show now: the first active one the player has not dismissed.
    pub fn current(&self) -> Option<SettingsNoticeKind> {
        self.current_for(false)
    }

    /// The notice for one row. The title row shows the first active, undismissed notice; the
    /// pause row only ever shows save-failed, so it skips the load notices and an undismissed
    /// load notice can never hide a failed save there.
    pub fn current_for(&self, in_pause: bool) -> Option<SettingsNoticeKind> {
        SettingsNoticeKind::ALL
            .into_iter()
            .find(|k| !(in_pause && k.is_load_time()) && self.is_active(*k) && self.dismissed & k.bit() == 0)
    }

    pub fn dismiss(&mut self, kind: SettingsNoticeKind) {
        self.dismissed |= kind.bit();
    }

    pub fn line(&self, kind: SettingsNoticeKind) -> String {
        settings_notice_line(kind, self.age_kept)
    }
}

/// Thin look feel — sensitivity, invert, and the mouse-look flag.
#[derive(Resource, Debug, Clone, Copy)]
pub struct LocalLookFeel {
    pub sensitivity: f32,
    pub invert_y: bool,
    /// CARD CAM-MOUSELOOK-1A. Default on (PLAYTEST-CAM-1). Filled from `LocalSettings`.
    pub mouse_look: bool,
    /// CARD CAM-RAW. Default off. Filled from `LocalSettings`.
    pub raw_look: bool,
}

impl Default for LocalLookFeel {
    fn default() -> Self {
        let s = LocalSettings::peace_defaults();
        Self::from_settings(&s)
    }
}

impl LocalLookFeel {
    pub fn from_settings(s: &LocalSettings) -> Self {
        Self {
            sensitivity: s.look_sensitivity,
            invert_y: s.invert_y,
            mouse_look: s.mouse_look,
            raw_look: s.raw_look,
        }
    }

    pub fn apply_delta(&self, dx: f32, dy: f32) -> (f32, f32) {
        let y_sign = if self.invert_y { -1.0 } else { 1.0 };
        (dx * self.sensitivity, dy * self.sensitivity * y_sign)
    }
}

/// Master mute gain for thin audio paths (0 muted, 1 audible).
#[derive(Resource, Debug, Clone, Copy)]
pub struct MasterMuteGain {
    pub gain: f32,
    pub muted: bool,
}

impl Default for MasterMuteGain {
    fn default() -> Self {
        Self {
            gain: 1.0,
            muted: false,
        }
    }
}

/// Thin UI feel — brightness + text scale (does not mutate Title plate colors).
#[derive(Resource, Debug, Clone, Copy)]
pub struct LocalUiFeel {
    pub brightness: f32,
    pub text_scale: f32,
}

impl Default for LocalUiFeel {
    fn default() -> Self {
        let s = LocalSettings::peace_defaults();
        Self {
            brightness: s.brightness,
            text_scale: s.text_scale,
        }
    }
}

impl LocalUiFeel {
    pub fn from_settings(s: &LocalSettings) -> Self {
        Self {
            brightness: s.brightness,
            text_scale: s.text_scale,
        }
    }

    /// Scaled font size for pause/settings rows (base * text_scale).
    pub fn scaled_font(&self, base: f32) -> f32 {
        crate::ui_kit::scaled_px(base, self.text_scale)
    }
}

/// Runtime accessibility feel read by camera and rumble paths.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct LocalFeedbackFeel {
    pub camera_punch_scale: f32,
    pub rumble_enabled: bool,
}

impl Default for LocalFeedbackFeel {
    fn default() -> Self {
        Self::from_settings(&LocalSettings::peace_defaults())
    }
}

impl LocalFeedbackFeel {
    pub fn from_settings(s: &LocalSettings) -> Self {
        Self {
            camera_punch_scale: s.camera_punch_scale(),
            rumble_enabled: s.rumble_enabled(),
        }
    }
}

/// Runtime B3 colorblind-well flag read by the climate slab (shapes beside words).
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalColorblindWells {
    pub show_shapes: bool,
}

impl Default for LocalColorblindWells {
    fn default() -> Self {
        Self::from_settings(&LocalSettings::peace_defaults())
    }
}

impl LocalColorblindWells {
    pub fn from_settings(s: &LocalSettings) -> Self {
        Self {
            show_shapes: s.colorblind_wells_shapes(),
        }
    }
}

/// Runtime Comfort mesh LOD feel — one graphics plate, no second HUD.
/// Lived stacked-capsule presence **and** Place dress (climate_plane path
/// stones) read this → MeshLodPlan. Four Places stay four. No Ultra till.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct LocalMeshLodFeel {
    pub preset: GraphicsPreset,
}

impl Default for LocalMeshLodFeel {
    fn default() -> Self {
        Self::from_settings(&LocalSettings::peace_defaults())
    }
}

impl LocalMeshLodFeel {
    pub fn from_settings(s: &LocalSettings) -> Self {
        Self {
            preset: s.graphics_preset,
        }
    }

    pub fn mesh_lod(self) -> MeshLod {
        self.preset.mesh_lod()
    }

    /// Low stays primitives / capsule-readable.
    pub fn primitives_only(self) -> bool {
        self.mesh_lod().primitives_only()
    }

    /// High may ask for PersonaCommit dress — presence still gates on assets.
    pub fn persona_commit_dress(self) -> bool {
        self.mesh_lod().persona_commit_dress()
    }

    /// Place-dress LOD — same Comfort plate as stacked-capsule. Never Ultra.
    /// Buildings / Astra Medium stay refs; this never dumps a `.glb`.
    pub fn place_dress_lod(self) -> MeshLod {
        self.mesh_lod()
    }
}

/// CARD VP-AA-1 — post-process anti-aliasing baseline on the world camera.
/// Bevy's bundled FXAA / SMAA only; both need `Msaa::Off`, which the world
/// camera already sets. TAA stays with VP-ULTRA-1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AntiAliasKind {
    Fxaa,
    Smaa,
    /// CARD VP-ULTRA-1 — Ultra swaps SMAA for TAA. Never both on one camera.
    Taa,
}

/// CARD VP-ULTRA-1 — the AA kind Ultra runs instead of High's SMAA. One AA
/// path per camera: Ultra picks TAA and SMAA stays off (no stacking).
pub const ULTRA_ANTI_ALIAS: AntiAliasKind = AntiAliasKind::Taa;

/// Mobile matches Low (FXAA); Medium and High are SMAA; Ultra is
/// [`ULTRA_ANTI_ALIAS`] (TAA, VP-ULTRA-1). The lived UI is a separate
/// `Camera2d`, so TAA never touches type.
pub const fn anti_alias_for(preset: GraphicsPreset) -> AntiAliasKind {
    match preset {
        GraphicsPreset::Mobile | GraphicsPreset::Low => AntiAliasKind::Fxaa,
        GraphicsPreset::Medium | GraphicsPreset::High => AntiAliasKind::Smaa,
        GraphicsPreset::Ultra => ULTRA_ANTI_ALIAS,
    }
}

/// The one SMAA quality used on every tier that runs SMAA.
const SMAA_PRESET: SmaaPreset = SmaaPreset::Medium;

/// CARD VP-WATER-1 — screen-space reflections on High and Ultra only.
///
/// Mobile, Low, and Medium stay off, so they grow no depth or deferred
/// prepass from this card. The component is Bevy's built-in
/// [`ScreenSpaceReflections`]. `ssr_render_node` is left alone.
pub const fn ssr_enabled(preset: GraphicsPreset) -> bool {
    matches!(preset, GraphicsPreset::High | GraphicsPreset::Ultra)
}

/// Settings for the tiers that run SSR. High marches fewer steps than Ultra.
/// `None` on Mobile, Low, and Medium.
pub fn ssr_for(preset: GraphicsPreset) -> Option<ScreenSpaceReflections> {
    match preset {
        GraphicsPreset::High => Some(ScreenSpaceReflections {
            min_perceptual_roughness: 0.08..0.12,
            max_perceptual_roughness: 0.55..0.6,
            thickness: 0.25,
            linear_steps: 6,
            linear_march_exponent: 1.0,
            edge_fadeout: 0.0..0.08,
            bisection_steps: 2,
            use_secant: false,
        }),
        GraphicsPreset::Ultra => Some(ScreenSpaceReflections {
            min_perceptual_roughness: 0.08..0.12,
            max_perceptual_roughness: 0.55..0.6,
            thickness: 0.25,
            linear_steps: 10,
            linear_march_exponent: 1.0,
            edge_fadeout: 0.0..0.08,
            bisection_steps: 4,
            use_secant: true,
        }),
        GraphicsPreset::Mobile | GraphicsPreset::Low | GraphicsPreset::Medium => None,
    }
}

fn ssr_same(have: &ScreenSpaceReflections, want: &ScreenSpaceReflections) -> bool {
    have.linear_steps == want.linear_steps
        && have.bisection_steps == want.bisection_steps
        && have.use_secant == want.use_secant
        && have.thickness == want.thickness
        && have.linear_march_exponent == want.linear_march_exponent
        && have.min_perceptual_roughness == want.min_perceptual_roughness
        && have.max_perceptual_roughness == want.max_perceptual_roughness
        && have.edge_fadeout == want.edge_fadeout
}

/// High and Ultra insert [`ScreenSpaceReflections`] on every [`Camera3d`],
/// plus the depth and deferred prepasses that pass needs. Mobile, Low, and
/// Medium remove the component and those prepasses. A camera already on the
/// plan is left alone. The lived UI camera is a `Camera2d` and is never
/// touched. Missing settings stay Medium (SSR off).
fn sync_screen_space_reflections(
    mut commands: Commands,
    settings: Option<Res<LocalSettingsState>>,
    cameras: Query<
        (
            Entity,
            Option<&ScreenSpaceReflections>,
            Has<DeferredPrepass>,
            Has<DepthPrepass>,
            Has<bevy::core_pipeline::prepass::NormalPrepass>,
        ),
        With<Camera3d>,
    >,
) {
    let preset = settings
        .as_ref()
        .map(|state| state.inner.graphics_preset)
        .unwrap_or(GraphicsPreset::Medium);
    if let Some(want) = ssr_for(preset) {
        for (entity, have, deferred, _depth, _normal) in &cameras {
            let fresh = have.is_none_or(|have| !ssr_same(have, &want));
            if fresh {
                commands
                    .entity(entity)
                    .insert((want.clone(), DeferredPrepass, DepthPrepass));
            } else if !deferred {
                commands.entity(entity).insert(DeferredPrepass);
            }
        }
    } else {
        for (entity, have, deferred, depth, normal) in &cameras {
            if have.is_none() && !deferred && !depth {
                continue;
            }
            let mut cmds = commands.entity(entity);
            if have.is_some() {
                cmds.remove::<ScreenSpaceReflections>();
            }
            if deferred {
                cmds.remove::<DeferredPrepass>();
            }
            // VP-AO-1 owns the depth prepass while its normal prepass is on.
            // With that pair absent, a leftover depth buffer is this card's.
            if depth && !normal {
                cmds.remove::<DepthPrepass>();
            }
        }
    }
}

/// Keeps every [`Camera3d`] on the AA kind of the active graphics preset.
/// The other kind is removed on a preset change; a camera already in the
/// right state is left alone. The lived UI camera is a `Camera2d` and is
/// never touched. Missing settings stay Medium.
fn sync_anti_alias(
    mut commands: Commands,
    settings: Option<Res<LocalSettingsState>>,
    cameras: Query<
        (Entity, Option<&Fxaa>, Option<&Smaa>, Has<TemporalAntiAliasing>),
        With<Camera3d>,
    >,
) {
    let preset = settings
        .as_ref()
        .map(|state| state.inner.graphics_preset)
        .unwrap_or(GraphicsPreset::Medium);
    let kind = anti_alias_for(preset);
    for (entity, fxaa, smaa, taa) in &cameras {
        if kind != AntiAliasKind::Taa && taa {
            // TAA's required jitter / mip bias / motion vectors go with it.
            // The depth prepass belongs to VP-AO-1 / VP-WATER-1 and stays theirs.
            commands.entity(entity).remove::<(
                TemporalAntiAliasing,
                TemporalJitter,
                MipBias,
                MotionVectorPrepass,
            )>();
        }
        match kind {
            AntiAliasKind::Fxaa => {
                if fxaa.is_none() {
                    commands.entity(entity).insert(Fxaa::default());
                }
                if smaa.is_some() {
                    commands.entity(entity).remove::<Smaa>();
                }
            }
            AntiAliasKind::Smaa => {
                if smaa.map_or(true, |have| have.preset != SMAA_PRESET) {
                    commands.entity(entity).insert(Smaa {
                        preset: SMAA_PRESET,
                    });
                }
                if fxaa.is_some() {
                    commands.entity(entity).remove::<Fxaa>();
                }
            }
            AntiAliasKind::Taa => {
                if !taa {
                    commands.entity(entity).insert(TemporalAntiAliasing::default());
                }
                if fxaa.is_some() {
                    commands.entity(entity).remove::<Fxaa>();
                }
                if smaa.is_some() {
                    commands.entity(entity).remove::<Smaa>();
                }
            }
        }
    }
}

pub struct LocalSettingsPlugin;

impl Plugin for LocalSettingsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LocalSettingsState>()
            .init_resource::<SettingsNotice>()
            .init_resource::<LocalLookFeel>()
            .init_resource::<MasterMuteGain>()
            .init_resource::<LocalUiFeel>()
            .init_resource::<LocalFeedbackFeel>()
            .init_resource::<LocalColorblindWells>()
            .init_resource::<LocalMeshLodFeel>()
            .init_resource::<crate::hud_scale::LastValidAutoScale>()
            .init_resource::<bevy::ui::UiScale>()
            .add_message::<HudLayoutCommand>()
            .add_systems(Startup, (seed_runtime_from_settings, crate::hud_scale::sync_hud_ui_scale).chain())
            .add_systems(
                Update,
                (
                    apply_local_settings_runtime,
                    crate::hud_scale::sync_hud_ui_scale,
                    persist_dirty_settings,
                    sync_anti_alias,
                    sync_screen_space_reflections,
                ),
            )
            .add_systems(
                Update,
                (hud_preset_row_clicks, system_shortcuts_row_clicks)
                    .before(crate::hud_presets::apply_hud_layout_commands),
            )
            // Harvest producers stay unchanged (all write in Update); disabled accessibility feel
            // removes their requests in PostUpdate, before gilrs plays them (RumbleSystems).
            .add_systems(PostUpdate, suppress_disabled_rumble.before(bevy::gilrs::RumbleSystems));
    }
}

fn seed_runtime_from_settings(
    settings: Res<LocalSettingsState>,
    mut look: ResMut<LocalLookFeel>,
    mut mute: ResMut<MasterMuteGain>,
    mut ui: ResMut<LocalUiFeel>,
    mut feedback: ResMut<LocalFeedbackFeel>,
    mut colorblind: ResMut<LocalColorblindWells>,
    mut mesh_lod: ResMut<LocalMeshLodFeel>,
    mut bind: ResMut<LivedHourBind>,
    mut active: ResMut<ActiveHudPreset>,
) {
    *look = LocalLookFeel::from_settings(&settings.inner);
    mute.muted = settings.inner.mute;
    mute.gain = settings.inner.master_gain();
    *ui = LocalUiFeel::from_settings(&settings.inner);
    *feedback = LocalFeedbackFeel::from_settings(&settings.inner);
    *colorblind = LocalColorblindWells::from_settings(&settings.inner);
    *mesh_lod = LocalMeshLodFeel::from_settings(&settings.inner);
    // Persist default for Hide slabs — H still works in session after this.
    bind.guidance_hidden = settings.inner.hide_slabs;
    let id = hud_preset_id(&settings.inner);
    if active.id != Some(id) {
        active.id = Some(id);
    }
}

pub(crate) fn hud_preset_id(settings: &LocalSettings) -> HudPresetId {
    match settings.hud_preset.as_str() {
        "minimal" => HudPresetId::Minimal,
        "management" => HudPresetId::Management,
        _ => HudPresetId::Classic,
    }
}

fn hud_preset_row_clicks(
    label: Res<HouseLabel>,
    mut settings: ResMut<LocalSettingsState>,
    mut commands: MessageWriter<HudLayoutCommand>,
    layout: Query<&Interaction, (Changed<Interaction>, With<SettingsHudLayoutBtn>)>,
    reset: Query<
        &Interaction,
        (
            Changed<Interaction>,
            With<SettingsHudResetBtn>,
            Without<SettingsHudLayoutBtn>,
            Without<SettingsSalvageConfirmBtn>,
        ),
    >,
    salvage_confirm: Query<
        &Interaction,
        (
            Changed<Interaction>,
            With<SettingsSalvageConfirmBtn>,
            Without<SettingsHudLayoutBtn>,
            Without<SettingsHudResetBtn>,
        ),
    >,
) {
    if !label.settings_open {
        return;
    }
    let mut changed = false;
    for interaction in &layout {
        if *interaction == Interaction::Pressed {
            settings.inner.cycle_hud_preset();
            commands.write(HudLayoutCommand::Apply(hud_preset_id(&settings.inner)));
            changed = true;
        }
    }
    for interaction in &reset {
        if *interaction == Interaction::Pressed {
            settings.inner.reset_hud_preset();
            commands.write(HudLayoutCommand::Reset);
            changed = true;
        }
    }
    for interaction in &salvage_confirm {
        if *interaction == Interaction::Pressed {
            settings.inner.cycle_salvage_double_confirm();
            changed = true;
        }
    }
    if changed {
        settings.mark_and_persist();
    }
}

/// HUD-FIRST-RUN-POLISH-1: HUD tab "System shortcuts · Auto / Always / Never".
fn system_shortcuts_row_clicks(
    label: Res<HouseLabel>,
    mut settings: ResMut<LocalSettingsState>,
    shortcuts: Query<(), (Added<bevy::ui::Pressed>, With<SettingsSystemShortcutsBtn>)>,
) {
    if !label.settings_open {
        return;
    }
    let mut changed = false;
    for () in &shortcuts {
        settings.inner.cycle_system_shortcuts();
        changed = true;
    }
    if changed {
        settings.mark_and_persist();
    }
}

fn apply_local_settings_runtime(
    settings: Res<LocalSettingsState>,
    mut look: ResMut<LocalLookFeel>,
    mut mute: ResMut<MasterMuteGain>,
    mut ui: ResMut<LocalUiFeel>,
    mut feedback: ResMut<LocalFeedbackFeel>,
    mut colorblind: ResMut<LocalColorblindWells>,
    mut mesh_lod: ResMut<LocalMeshLodFeel>,
    mut bind: ResMut<LivedHourBind>,
    mut last_hide: Local<Option<bool>>,
) {
    if !settings.is_changed() {
        return;
    }
    *look = LocalLookFeel::from_settings(&settings.inner);
    mute.muted = settings.inner.mute;
    mute.gain = settings.inner.master_gain();
    *ui = LocalUiFeel::from_settings(&settings.inner);
    *feedback = LocalFeedbackFeel::from_settings(&settings.inner);
    *colorblind = LocalColorblindWells::from_settings(&settings.inner);
    *mesh_lod = LocalMeshLodFeel::from_settings(&settings.inner);
    // Only when the Hide setting itself changes (UI) — H session toggles are not overwritten every frame.
    // GOALS-ALWAYS-1: `persist_dirty_settings` marks the settings changed every frame, so this gate must be the value, not the tick.
    if last_hide.replace(settings.inner.hide_slabs) != Some(settings.inner.hide_slabs) {
        bind.guidance_hidden = settings.inner.hide_slabs;
    }
}

fn persist_dirty_settings(mut settings: ResMut<LocalSettingsState>) {
    settings.persist_if_dirty();
}

fn suppress_disabled_rumble(
    feedback: Res<LocalFeedbackFeel>,
    gamepads: Query<Entity, With<Gamepad>>,
    mut requests: ResMut<Messages<GamepadRumbleRequest>>,
    mut was_enabled: Local<Option<bool>>,
) {
    let previously_enabled = was_enabled.replace(feedback.rumble_enabled) == Some(true);
    if feedback.rumble_enabled {
        return;
    }

    requests.clear();
    if previously_enabled {
        for gamepad in &gamepads {
            requests.write(GamepadRumbleRequest::Stop { gamepad });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::local_settings::{
        local_settings_opens_socket, refuse_online_socket_toggle, DEFAULT_LOOK_SENSITIVITY,
        SETTINGS_PATH,
    };

    use crate::hud_presets::{ActiveHudPreset, HudLayoutCommand, HudPresetId};
    use crate::title_screen::{SettingsHudLayoutBtn, SettingsHudResetBtn};

    #[test]
    fn look_feel_respects_invert_and_sensitivity() {
        let feel = LocalLookFeel {
            sensitivity: 2.0,
            invert_y: true,
            mouse_look: false,
            raw_look: false,
        };
        let (dx, dy) = feel.apply_delta(1.0, 3.0);
        assert!((dx - 2.0).abs() < f32::EPSILON);
        assert!((dy - (-6.0)).abs() < f32::EPSILON);
    }

    /// CARD CAM-MOUSELOOK-1A — `from_settings` copies the flag. Default is on (PLAYTEST-CAM-1).
    #[test]
    fn look_feel_copies_mouse_look_from_settings() {
        let on = LocalLookFeel::from_settings(&LocalSettings::peace_defaults());
        assert!(on.mouse_look);
        assert!(LocalLookFeel::default().mouse_look);
        let mut off = LocalSettings::peace_defaults();
        off.toggle_mouse_look();
        let feel = LocalLookFeel::from_settings(&off);
        assert!(!feel.mouse_look);
        assert!((feel.sensitivity - on.sensitivity).abs() < f32::EPSILON);
        assert_eq!(feel.invert_y, on.invert_y);
    }

    /// CARD CAM-RAW — `from_settings` copies `raw_look`. Default stays off.
    #[test]
    fn look_feel_copies_raw_look_from_settings() {
        let base = LocalLookFeel::from_settings(&LocalSettings::peace_defaults());
        assert!(!base.raw_look);
        assert!(!LocalLookFeel::default().raw_look);
        let mut raw = LocalSettings::peace_defaults();
        raw.toggle_raw_look();
        let feel = LocalLookFeel::from_settings(&raw);
        assert!(feel.raw_look);
        assert_eq!(feel.mouse_look, base.mouse_look);
        assert_eq!(feel.invert_y, base.invert_y);
    }

    #[test]
    fn defaults_do_not_open_socket() {
        let state = LocalSettingsState {
            inner: LocalSettings::peace_defaults(),
            dirty: false,
        };
        assert!((state.inner.look_sensitivity - DEFAULT_LOOK_SENSITIVITY).abs() < f32::EPSILON);
        assert!(!local_settings_opens_socket(&state.inner));
        assert!(refuse_online_socket_toggle(true));
        assert_eq!(SETTINGS_PATH, "data/powrush_settings.json");
    }

    #[test]
    fn mute_maps_to_zero_gain() {
        let mut s = LocalSettings::default();
        assert!((s.master_gain() - 1.0).abs() < f32::EPSILON);
        s.mute = true;
        assert!((s.master_gain() - 0.0).abs() < f32::EPSILON);
        let mut g = MasterMuteGain::default();
        g.muted = s.mute;
        g.gain = s.master_gain();
        assert!(g.muted);
        assert!((g.gain - 0.0).abs() < f32::EPSILON);
    }

    #[test]
    fn ui_feel_brightness_and_text_scale() {
        let mut s = LocalSettings::peace_defaults();
        assert!((s.brightness - 1.0).abs() < f32::EPSILON);
        assert!((s.text_scale - 1.0).abs() < f32::EPSILON);
        s.brightness = 1.25;
        s.text_scale = 1.10;
        let ui = LocalUiFeel::from_settings(&s);
        assert!((ui.brightness - 1.25).abs() < 0.01);
        assert!((ui.scaled_font(15.0) - 16.5).abs() < 0.01);
        // Pause mute shares MasterMuteGain with settings.mute
        s.toggle_mute();
        let mut g = MasterMuteGain::default();
        g.muted = s.mute;
        g.gain = s.master_gain();
        assert!(g.muted && g.gain == 0.0);
    }

    #[test]
    fn feedback_feel_reads_motion_and_rumble_precedence() {
        let mut s = LocalSettings::peace_defaults();
        let feel = LocalFeedbackFeel::from_settings(&s);
        assert_eq!(feel.camera_punch_scale, 1.0);
        assert!(feel.rumble_enabled);

        s.reduced_motion = true;
        let feel = LocalFeedbackFeel::from_settings(&s);
        assert_eq!(feel.camera_punch_scale, 0.0);
        assert!(!feel.rumble_enabled);

        s.reduced_motion = false;
        s.rumble = false;
        let feel = LocalFeedbackFeel::from_settings(&s);
        assert_eq!(feel.camera_punch_scale, 1.0);
        assert!(!feel.rumble_enabled);
    }

    #[test]
    fn colorblind_wells_feel_follows_persist_modes() {
        let mut s = LocalSettings::peace_defaults();
        let feel = LocalColorblindWells::from_settings(&s);
        assert!(!feel.show_shapes);

        s.colorblind_wells = "shape_only".into();
        let feel = LocalColorblindWells::from_settings(&s);
        assert!(feel.show_shapes);

        s.colorblind_wells = "deuteranopia".into();
        assert!(LocalColorblindWells::from_settings(&s).show_shapes);

        s.cycle_colorblind_wells(); // deuteranopia → protanopia
        assert_eq!(s.colorblind_wells, "protanopia");
        assert!(LocalColorblindWells::from_settings(&s).show_shapes);

        s.colorblind_wells = "off".into();
        assert!(!LocalColorblindWells::from_settings(&s).show_shapes);
    }

    #[test]
    fn anti_alias_kind_follows_graphics_preset() {
        assert_eq!(anti_alias_for(GraphicsPreset::Mobile), AntiAliasKind::Fxaa);
        assert_eq!(anti_alias_for(GraphicsPreset::Low), AntiAliasKind::Fxaa);
        assert_eq!(anti_alias_for(GraphicsPreset::Medium), AntiAliasKind::Smaa);
        assert_eq!(anti_alias_for(GraphicsPreset::High), AntiAliasKind::Smaa);
        assert_eq!(anti_alias_for(GraphicsPreset::Ultra), AntiAliasKind::Taa);
    }

    #[test]
    fn sync_anti_alias_swaps_kind_on_world_camera_only() {
        let mut app = App::new();
        let mut state = LocalSettingsState {
            inner: LocalSettings::peace_defaults(),
            dirty: false,
        };
        state.inner.set_graphics_preset(GraphicsPreset::Medium);
        app.insert_resource(state)
            .add_systems(Update, sync_anti_alias);
        let world_cam = app.world_mut().spawn(Camera3d::default()).id();
        let ui_cam = app.world_mut().spawn(Camera2d).id();

        let kinds = |app: &App, e: Entity| {
            let e = app.world().entity(e);
            (e.contains::<Fxaa>(), e.contains::<Smaa>())
        };
        let taa = |app: &App, e: Entity| app.world().entity(e).contains::<TemporalAntiAliasing>();

        app.update();
        assert_eq!(kinds(&app, world_cam), (false, true));
        assert!(app.world().entity(world_cam).get::<Smaa>().unwrap().preset == SmaaPreset::Medium);
        assert_eq!(kinds(&app, ui_cam), (false, false));

        for (preset, want) in [
            (GraphicsPreset::Low, (true, false)),
            (GraphicsPreset::Mobile, (true, false)),
            (GraphicsPreset::High, (false, true)),
            (GraphicsPreset::Low, (true, false)),
            (GraphicsPreset::Ultra, (false, false)),
            (GraphicsPreset::High, (false, true)),
            (GraphicsPreset::Ultra, (false, false)),
            (GraphicsPreset::Medium, (false, true)),
        ] {
            app.world_mut()
                .resource_mut::<LocalSettingsState>()
                .inner
                .set_graphics_preset(preset);
            app.update();
            assert_eq!(kinds(&app, world_cam), want, "{preset:?}");
            assert_eq!(taa(&app, world_cam), preset == GraphicsPreset::Ultra, "{preset:?} TAA");
            assert!(!taa(&app, ui_cam), "{preset:?} UI camera never gets TAA");
            if preset != GraphicsPreset::Ultra {
                let e = app.world().entity(world_cam);
                assert!(!e.contains::<MotionVectorPrepass>() && !e.contains::<TemporalJitter>());
            }
            assert_eq!(kinds(&app, ui_cam), (false, false), "{preset:?}");
        }
    }

    #[test]
    fn ssr_camera_follows_preset_and_skips_the_ui_camera() {
        let mut app = App::new();
        let mut state = LocalSettingsState {
            inner: LocalSettings::peace_defaults(),
            dirty: false,
        };
        state.inner.set_graphics_preset(GraphicsPreset::Medium);
        app.insert_resource(state)
            .add_systems(Update, sync_screen_space_reflections);
        let world_cam = app.world_mut().spawn(Camera3d::default()).id();
        let ui_cam = app.world_mut().spawn(Camera2d).id();

        let flags = |app: &App, entity: Entity| {
            let entity = app.world().entity(entity);
            (
                entity.get::<ScreenSpaceReflections>().map(|ssr| ssr.linear_steps),
                entity.contains::<DeferredPrepass>(),
                entity.contains::<DepthPrepass>(),
            )
        };

        app.update();
        assert_eq!(flags(&app, world_cam), (None, false, false));
        assert_eq!(flags(&app, ui_cam), (None, false, false));
        let mut cameras = app.world_mut().query::<&Camera3d>();
        assert_eq!(cameras.iter(app.world()).count(), 1);

        for (preset, steps) in [
            (GraphicsPreset::Low, None),
            (GraphicsPreset::Mobile, None),
            (GraphicsPreset::High, Some(6)),
            (GraphicsPreset::Medium, None),
            (GraphicsPreset::Ultra, Some(10)),
            (GraphicsPreset::High, Some(6)),
            (GraphicsPreset::Low, None),
        ] {
            app.world_mut()
                .resource_mut::<LocalSettingsState>()
                .inner
                .set_graphics_preset(preset);
            app.update();
            assert_eq!(
                flags(&app, world_cam),
                (steps, steps.is_some(), steps.is_some()),
                "{preset:?}"
            );
            assert_eq!(flags(&app, ui_cam), (None, false, false), "{preset:?}");
            let mut cameras = app.world_mut().query::<&Camera3d>();
            assert_eq!(cameras.iter(app.world()).count(), 1, "{preset:?}");
        }
    }

    #[test]
    fn sync_anti_alias_without_settings_defaults_to_medium_smaa() {
        let mut app = App::new();
        app.add_systems(Update, sync_anti_alias);
        let cam = app.world_mut().spawn(Camera3d::default()).id();
        app.update();
        let cam = app.world().entity(cam);
        assert!(cam.contains::<Smaa>());
        assert!(!cam.contains::<Fxaa>());
    }

    #[test]
    fn comfort_mesh_lod_feel_follows_graphics_preset_no_ultra_no_socket() {
        let mut s = LocalSettings::peace_defaults();
        let feel = LocalMeshLodFeel::from_settings(&s);
        assert_eq!(feel.preset, GraphicsPreset::Medium);
        assert_eq!(feel.mesh_lod(), MeshLod::Medium);
        assert!(!feel.primitives_only());
        assert!(!feel.persona_commit_dress());

        s.set_graphics_preset(GraphicsPreset::Low);
        let low = LocalMeshLodFeel::from_settings(&s);
        assert!(low.primitives_only());
        assert!(!low.persona_commit_dress());
        assert_eq!(low.mesh_lod(), MeshLod::Low);
        assert_eq!(low.place_dress_lod(), MeshLod::Low);

        s.set_graphics_preset(GraphicsPreset::High);
        let high = LocalMeshLodFeel::from_settings(&s);
        assert!(!high.primitives_only());
        assert!(high.persona_commit_dress());
        assert_eq!(high.mesh_lod(), MeshLod::High);
        assert_eq!(high.place_dress_lod(), MeshLod::High);

        assert_eq!(feel.place_dress_lod(), MeshLod::Medium);
        assert_eq!(GraphicsPreset::ALL.len(), 5);
        assert_eq!(GraphicsPreset::Low.label(), "Low");
        assert_eq!(GraphicsPreset::Medium.label(), "Medium");
        assert_eq!(GraphicsPreset::High.label(), "High");
        assert_eq!(GraphicsPreset::Mobile.mesh_lod(), MeshLod::Low);
        assert_eq!(GraphicsPreset::Ultra.mesh_lod(), MeshLod::High);
        for preset in [
            GraphicsPreset::Low,
            GraphicsPreset::Medium,
            GraphicsPreset::High,
        ] {
            assert!(!preset.label().contains("Ultra"));
        }
        for preset in GraphicsPreset::ALL {
            let row = LocalMeshLodFeel { preset };
            assert_eq!(row.place_dress_lod(), row.mesh_lod());
        }
        assert!(!local_settings_opens_socket(&s));
        assert!(refuse_online_socket_toggle(true));
    }

    #[derive(Resource, Default)]
    struct HudCmdTape(Vec<HudLayoutCommand>);

    fn tape_hud_cmds(mut reader: MessageReader<HudLayoutCommand>, mut tape: ResMut<HudCmdTape>) {
        for command in reader.read() {
            tape.0.push(*command);
        }
    }

    fn open_label() -> crate::title_screen::HouseLabel {
        crate::title_screen::HouseLabel {
            house: shared::house_name::HouseName::default(),
            persist_present: false,
            hour_two_held: false,
            book_held: false,
            settings_open: true,
            draft: String::new(),
            naming_offered: false,
            seals_offered: false,
        }
    }

    struct ScratchDir(std::path::PathBuf);

    impl ScratchDir {
        fn new(tag: &str) -> Self {
            let dir = std::env::temp_dir().join(format!(
                "powrush-hud-preset-{tag}-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_nanos())
                    .unwrap_or(0)
            ));
            std::fs::create_dir_all(&dir).expect("temp user dir");
            Self(dir)
        }

        fn path(&self) -> &std::path::Path {
            &self.0
        }
    }

    impl Drop for ScratchDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn with_user_dir<R>(dir: &std::path::Path, body: impl FnOnce() -> R) -> R {
        let _guard = crate::test_env::lock();
        let prev = std::env::var(shared::user_persist::USER_DIR_OVERRIDE_ENV).ok();
        std::env::set_var(shared::user_persist::USER_DIR_OVERRIDE_ENV, dir);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(body));
        match &prev {
            Some(value) => std::env::set_var(shared::user_persist::USER_DIR_OVERRIDE_ENV, value),
            None => std::env::remove_var(shared::user_persist::USER_DIR_OVERRIDE_ENV),
        }
        match result {
            Ok(value) => value,
            Err(payload) => std::panic::resume_unwind(payload),
        }
    }

    fn settings_file(dir: &std::path::Path) -> std::path::PathBuf {
        dir.join(shared::user_persist::persist_file_name(SETTINGS_PATH))
    }

    fn boot_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(crate::lived_hour_bind::LivedHourBind::default())
            .insert_resource(open_label())
            .add_message::<bevy::input::gamepad::GamepadRumbleRequest>()
            .add_plugins(LocalSettingsPlugin)
            .add_plugins(crate::hud_presets::HudLayoutPlugin)
            .init_resource::<HudCmdTape>()
            .add_systems(PostUpdate, tape_hud_cmds);
        crate::test_env::single_thread(&mut app);
        app
    }

    fn take_cmds(app: &mut App) -> Vec<HudLayoutCommand> {
        std::mem::take(&mut app.world_mut().resource_mut::<HudCmdTape>().0)
    }

    #[test]
    fn boot_saved_hud_preset_applies_classic_when_missing_unreadable_or_unknown() {
        let missing = ScratchDir::new("missing");
        std::fs::write(missing.path().join("powrush_house.json"), "{}").expect("house");
        with_user_dir(missing.path(), || {
            let mut app = boot_app();
            app.update();
            assert_eq!(
                app.world().resource::<ActiveHudPreset>().id,
                Some(HudPresetId::Classic)
            );
            assert_eq!(
                app.world().resource::<LocalSettingsState>().inner.hud_preset,
                "classic"
            );
        });

        let unread = ScratchDir::new("unread");
        std::fs::write(unread.path().join("powrush_house.json"), "{}").expect("house");
        std::fs::write(settings_file(unread.path()), "NOT JSON").expect("bad settings");
        with_user_dir(unread.path(), || {
            let mut app = boot_app();
            app.update();
            assert_eq!(
                app.world().resource::<ActiveHudPreset>().id,
                Some(HudPresetId::Classic)
            );
        });

        let unknown = ScratchDir::new("unknown");
        std::fs::write(
            settings_file(unknown.path()),
            r#"{"schema":"powrush_settings_v1","look_sensitivity":1.5,"hud_preset":"birds"}"#,
        )
        .expect("unknown settings");
        with_user_dir(unknown.path(), || {
            let mut app = boot_app();
            app.update();
            assert_eq!(
                app.world().resource::<LocalSettingsState>().inner.hud_preset,
                "classic"
            );
            assert_eq!(
                app.world().resource::<ActiveHudPreset>().id,
                Some(HudPresetId::Classic)
            );
            assert!(
                (app.world().resource::<LocalSettingsState>().inner.look_sensitivity - 1.5).abs()
                    < f32::EPSILON
            );
        });

        let saved = ScratchDir::new("saved");
        std::fs::write(
            settings_file(saved.path()),
            r#"{"schema":"powrush_settings_v1","hud_preset":"management"}"#,
        )
        .expect("saved settings");
        with_user_dir(saved.path(), || {
            let mut app = boot_app();
            app.update();
            assert_eq!(
                app.world().resource::<ActiveHudPreset>().id,
                Some(HudPresetId::Management)
            );
        });
    }

    #[test]
    fn hud_tab_rows_send_layout_commands_and_save() {
        let dir = ScratchDir::new("rows");
        let raw = LocalSettings::default().to_json().expect("settings json");
        std::fs::write(settings_file(dir.path()), raw).expect("write settings");
        with_user_dir(dir.path(), || {
            let mut app = boot_app();
            let layout = app
                .world_mut()
                .spawn((
                    bevy::ui_widgets::Button,
                    Node::default(),
                    bevy::ui::FocusPolicy::Block,
                    Interaction::default(),
                    SettingsHudLayoutBtn,
                ))
                .id();
            let reset = app
                .world_mut()
                .spawn((
                    bevy::ui_widgets::Button,
                    Node::default(),
                    bevy::ui::FocusPolicy::Block,
                    Interaction::default(),
                    SettingsHudResetBtn,
                ))
                .id();
            app.update();
            assert!(take_cmds(&mut app).is_empty());
            assert_eq!(
                app.world().resource::<ActiveHudPreset>().id,
                Some(HudPresetId::Classic)
            );

            let press = |app: &mut App, entity: Entity| {
                *app.world_mut().get_mut::<Interaction>(entity).unwrap() = Interaction::Pressed;
                app.update();
                *app.world_mut().get_mut::<Interaction>(entity).unwrap() = Interaction::None;
            };
            press(&mut app, layout);
            assert_eq!(take_cmds(&mut app), vec![HudLayoutCommand::Apply(HudPresetId::Minimal)]);
            assert_eq!(
                app.world().resource::<ActiveHudPreset>().id,
                Some(HudPresetId::Minimal)
            );
            assert_eq!(
                LocalSettings::load_or_default().hud_preset,
                "minimal"
            );

            press(&mut app, layout);
            assert_eq!(
                take_cmds(&mut app),
                vec![HudLayoutCommand::Apply(HudPresetId::Management)]
            );
            assert_eq!(
                app.world().resource::<ActiveHudPreset>().id,
                Some(HudPresetId::Management)
            );
            assert_eq!(
                LocalSettings::load_or_default().hud_preset,
                "management"
            );

            press(&mut app, layout);
            assert_eq!(take_cmds(&mut app), vec![HudLayoutCommand::Apply(HudPresetId::Classic)]);
            assert_eq!(
                LocalSettings::load_or_default().hud_preset,
                "classic"
            );

            press(&mut app, layout);
            assert_eq!(take_cmds(&mut app), vec![HudLayoutCommand::Apply(HudPresetId::Minimal)]);
            press(&mut app, reset);
            assert_eq!(take_cmds(&mut app), vec![HudLayoutCommand::Reset]);
            assert_eq!(
                app.world().resource::<ActiveHudPreset>().id,
                Some(HudPresetId::Classic)
            );
            assert_eq!(
                LocalSettings::load_or_default().hud_preset,
                "classic"
            );
            assert_eq!(
                app.world().resource::<LocalSettingsState>().inner.hud_preset,
                "classic"
            );
        });
    }

    // RUMBLE-OFF-1 — CUT 7059762191: disabled rumble is dropped in PostUpdate, after every Update writer and before gilrs
    // plays requests (`bevy::gilrs::RumbleSystems`). The reader below stands in for gilrs inside that set; no GilrsPlugin.
    type RumbleRow = (Entity, Option<(f32, f32, u128)>); // (pad, Add strengths and ms) or (pad, None) for Stop
    #[derive(Resource, Default)]
    struct RumbleTape(Vec<RumbleRow>);
    #[derive(Resource)]
    struct RumbleWriterOn(bool);
    fn rumble_writer(on: Res<RumbleWriterOn>, mut w: MessageWriter<GamepadRumbleRequest>, pads: Query<Entity, With<Gamepad>>) {
        if on.0 { crate::harvest_feel::rumble_harvest(&mut w, pads.iter(), false); }
    }
    fn tape_rumble(mut reader: MessageReader<GamepadRumbleRequest>, mut tape: ResMut<RumbleTape>) {
        tape.0.extend(reader.read().map(|q| match q {
            GamepadRumbleRequest::Add { gamepad, intensity, duration } => (*gamepad, Some((intensity.strong_motor, intensity.weak_motor, duration.as_millis()))),
            GamepadRumbleRequest::Stop { gamepad } => (*gamepad, None),
        }));
    }
    /// boot_app in a scratch user dir, an Update writer through `rumble_harvest`, a stand-in reader in RumbleSystems, `pad` spawned.
    fn rumble_run<R>(tag: &str, pad: bool, body: impl FnOnce(&mut App, Option<Entity>) -> R) -> R {
        let dir = ScratchDir::new(tag);
        with_user_dir(dir.path(), || {
            let mut app = boot_app();
            app.init_resource::<RumbleTape>().insert_resource(RumbleWriterOn(true)).add_systems(Update, rumble_writer).add_systems(PostUpdate, tape_rumble.in_set(bevy::gilrs::RumbleSystems));
            let pad = pad.then(|| app.world_mut().spawn(Gamepad::default()).id());
            body(&mut app, pad)
        })
    }
    fn rumble_set(app: &mut App, edit: impl FnOnce(&mut LocalSettings)) { edit(&mut app.world_mut().resource_mut::<LocalSettingsState>().inner); }
    /// One update; what the stand-in gilrs reader saw that frame.
    fn rumble_frame(app: &mut App) -> Vec<RumbleRow> { app.update(); std::mem::take(&mut app.world_mut().resource_mut::<RumbleTape>().0) }
    fn rumble_adds(rows: &[RumbleRow]) -> usize { rows.iter().filter(|r| r.1.is_some()).count() }

    #[test]
    fn ro1_r1_rumble_off_reaches_no_reader() {
        rumble_run("ro1r1", true, |app, _| { rumble_set(app, |s| s.rumble = false); assert_eq!((0..3).map(|_| rumble_adds(&rumble_frame(app))).sum::<usize>(), 0); });
    }
    #[test]
    fn ro1_r2_reduced_motion_reaches_no_reader() {
        rumble_run("ro1r2", true, |app, _| { rumble_set(app, |s| s.reduced_motion = true); assert_eq!((0..3).map(|_| rumble_adds(&rumble_frame(app))).sum::<usize>(), 0); });
    }
    #[test]
    fn ro1_r3_low_preset_reaches_no_reader() {
        rumble_run("ro1r3", true, |app, _| {
            rumble_set(app, |s| { s.graphics_preset = GraphicsPreset::Low; s.apply_graphics_preset(); });
            assert!(app.world().resource::<LocalSettingsState>().inner.reduced_motion && !app.world().resource::<LocalSettingsState>().inner.rumble);
            assert_eq!((0..3).map(|_| rumble_adds(&rumble_frame(app))).sum::<usize>(), 0);
        });
    }
    #[test]
    fn ro1_r4_defaults_pass_one_harvest_add_a_frame() {
        rumble_run("ro1r4", true, |app, pad| { for _ in 0..3 { assert_eq!(rumble_frame(app), vec![(pad.unwrap(), Some((0.12, 0.28, 90)))]); } });
    }
    #[test]
    fn ro1_r5_turning_rumble_off_stops_the_pad_on_that_frame() {
        rumble_run("ro1r5", true, |app, pad| {
            assert_eq!(rumble_adds(&rumble_frame(app)), 1);
            rumble_set(app, |s| s.rumble = false);
            assert_eq!(rumble_frame(app), vec![(pad.unwrap(), None)], "one Stop and no Add on the edge frame");
            assert_eq!(rumble_frame(app), vec![], "nothing after the edge");
        });
    }
    #[test]
    fn ro1_r6_no_pad_edge_writes_nothing() {
        rumble_run("ro1r6", false, |app, _| { rumble_frame(app); rumble_set(app, |s| s.rumble = false); assert_eq!(rumble_frame(app), vec![]); });
    }
    #[test]
    fn ro1_r7_turning_rumble_back_on_passes_the_flip_frame_add() {
        rumble_run("ro1r7", true, |app, pad| {
            rumble_set(app, |s| s.rumble = false); rumble_frame(app); rumble_frame(app);
            rumble_set(app, |s| s.rumble = true);
            assert_eq!(rumble_frame(app), vec![(pad.unwrap(), Some((0.12, 0.28, 90)))]);
        });
    }
    #[test]
    fn ro1_r8_one_stop_writer_one_suppressor_and_harvest_strengths_unchanged() {
        let prod = include_str!("local_settings.rs").split("\n#[cfg(test)]\nmod tests {").next().unwrap();
        assert!(prod.matches("GamepadRumbleRequest::Stop").count() == 1 && prod.matches("suppress_disabled_rumble").count() == 2);
        let feel = include_str!("harvest_feel.rs").split("\n#[cfg(test)]").next().unwrap();
        assert!(feel.contains("(0.28, 0.52, 160)") && feel.contains("(0.12, 0.28, 90)") && feel.matches("GamepadRumbleRequest::Add").count() == 1);
    }
    /// SETTINGS-WRITE-LOG-1 (SW1, FINDINGS-4 S1b): a settings write that fails reports it (the caller
    /// logs a warn line) instead of dropping the error, and the dirty flag still clears, so a broken
    /// user dir costs one warn per change and never a retry loop. A good dir still writes and reports ok.
    #[test]
    fn sw1_settings_write_error_is_reported_once_and_not_retried() {
        let scratch = ScratchDir::new("write-log");
        let blocker = scratch.path().join("not-a-dir");
        std::fs::write(&blocker, b"x").expect("blocker file");
        let broken = blocker.join("user");
        with_user_dir(&broken, || {
            let mut state = LocalSettingsState { inner: LocalSettings::default(), dirty: true };
            assert!(state.inner.try_persist().is_err(), "write into a file-as-dir must surface an error");
            assert!(!state.persist_if_dirty(), "failed write reports false");
            assert!(!state.dirty, "dirty clears even on failure: no retry loop");
            assert!(state.persist_if_dirty(), "clean state does not try again");
            assert!(!state.mark_and_persist(), "mark_and_persist reports the failure too");
            assert!(!state.dirty);
        });
        let e = std::io::Error::new(std::io::ErrorKind::PermissionDenied, "denied");
        let line = settings_write_warning(&e);
        assert!(line.contains("settings write failed") && line.contains("denied"), "{line}");
        let good = ScratchDir::new("write-ok");
        with_user_dir(good.path(), || {
            let mut state = LocalSettingsState { inner: LocalSettings::default(), dirty: true };
            assert!(state.persist_if_dirty(), "good dir writes and reports ok");
            assert!(!state.dirty && settings_file(good.path()).exists());
            assert!(state.mark_and_persist());
        });
    }

    fn report(from_backup: bool, fields_reset: usize, defaults_after_failure: bool) -> SettingsLoadReport {
        SettingsLoadReport { from_backup, fields_reset, defaults_after_failure }
    }
    /// SETTINGS-RECOVERY-NOTICE-1 (RN4): nothing to say on a clean load; each report raises its own
    /// notice; several are shown one at a time, most serious first, each once.
    #[test]
    fn rn4_notice_is_quiet_when_clean_and_ordered_and_once_each() {
        let _guard = crate::test_env::lock(); // the save-failure count is process-wide (sw1, rn7)
        assert_eq!(SettingsNotice::from_load(report(false, 0, false), false).current(), None, "clean load, or clean first launch");
        for (r, kind) in [
            (report(false, 0, true), SettingsNoticeKind::DefaultsAfterFailure),
            (report(true, 0, false), SettingsNoticeKind::FromBackup),
            (report(false, 2, false), SettingsNoticeKind::FieldsReset),
        ] {
            let mut n = SettingsNotice::from_load(r, true);
            assert_eq!(n.current(), Some(kind));
            n.dismiss(kind);
            assert_eq!(n.current(), None, "{kind:?} once");
        }
        let mut n = SettingsNotice::from_load(report(true, 3, true), true);
        let mut seen = Vec::new();
        while let Some(k) = n.current() {
            seen.push(k);
            n.dismiss(k);
        }
        assert_eq!(seen, [SettingsNoticeKind::DefaultsAfterFailure, SettingsNoticeKind::FromBackup, SettingsNoticeKind::FieldsReset]);
        assert!(SettingsNoticeKind::ALL.iter().filter(|k| !k.is_load_time()).count() == 1 && !SettingsNoticeKind::SaveFailed.is_load_time());
    }
    /// RN5: the words are plain, short and true to the 18+ state, and carry no file jargon.
    #[test]
    fn rn5_lines_are_plain_and_say_the_right_thing_about_18_plus() {
        for kind in SettingsNoticeKind::ALL {
            for age_kept in [true, false] {
                let line = settings_notice_line(kind, age_kept);
                let lower = line.to_lowercase();
                for jargon in ["json", "bak", "schema", "file", "error", "corrupt", "invalid", "parse", "serde", "backup"] {
                    assert!(!lower.contains(jargon), "{kind:?}: {jargon} in {line:?}");
                }
                assert!(line.len() <= 170 && line == line.trim() && line.ends_with('.'), "{kind:?}: {line:?}");
                if kind.is_load_time() {
                    assert_eq!(line.contains(SETTINGS_NOTICE_AGE_KEPT), age_kept, "{kind:?} {age_kept}");
                    assert_eq!(line.contains(SETTINGS_NOTICE_AGE_ASK), !age_kept, "{kind:?} {age_kept}");
                } else {
                    assert!(line.contains("your age (18 or older)") && line.contains("may be asked"), "the save line only says may: {line:?}");
                }
            }
        }
    }
    /// SAC1 (SETTINGS-AGE-CLARITY-1, Sherif t2905u): every notice line that mentions age says what it is about, "your age"
    /// with "(18 or older)" beside it, and no line a player can see here carries a bare "18+".
    #[test]
    fn sac1_every_age_sentence_names_age_and_18_or_older_never_a_bare_18_plus() {
        for (name, s) in [("SAVE", SETTINGS_NOTICE_SAVE), ("AGE_KEPT", SETTINGS_NOTICE_AGE_KEPT), ("AGE_ASK", SETTINGS_NOTICE_AGE_ASK)] {
            assert!(s.contains("(18 or older)") && s.to_lowercase().contains("your age"), "{name}: {s:?}");
        }
        for kind in SettingsNoticeKind::ALL {
            for age_kept in [true, false] {
                let line = settings_notice_line(kind, age_kept);
                assert!(!line.contains("18+"), "{kind:?} {age_kept}: {line:?}");
                assert_eq!(line.matches("(18 or older)").count(), 1, "{kind:?} {age_kept}: one age sentence per line: {line:?}");
            }
        }
    }
    /// RN6: the real boot read, one case at a time, through the user dir.
    #[test]
    fn rn6_boot_load_raises_the_right_notice_for_each_file_state() {
        let dir = ScratchDir::new("notice-boot");
        std::fs::write(dir.path().join("powrush_seal.json"), b"{}\n").expect("sibling keeps the dir from adopting cwd data");
        let file = settings_file(dir.path());
        let bak = file.with_file_name(format!("{}.bak", file.file_name().unwrap().to_string_lossy()));
        with_user_dir(dir.path(), || {
            let n = SettingsNotice::default();
            assert!((n.report, n.current()) == (SettingsLoadReport::default(), None), "clean first launch says nothing");
            let confirmed = LocalSettings { mute: true, ..LocalSettings::default() };
            let mut confirmed = confirmed;
            confirmed.confirm_age();
            confirmed.try_persist().unwrap();
            confirmed.try_persist().unwrap();
            assert!(bak.exists());
            let n = SettingsNotice::default();
            assert_eq!((n.report, n.current()), (SettingsLoadReport::default(), None), "a good file says nothing");
            std::fs::write(&file, b"{ half a fi").unwrap();
            let n = SettingsNotice::default();
            assert_eq!((n.report, n.current(), n.age_kept), (report(true, 0, false), Some(SettingsNoticeKind::FromBackup), true), "last saved copy, 18+ kept");
            assert!(n.line(SettingsNoticeKind::FromBackup).contains(SETTINGS_NOTICE_AGE_KEPT));
            std::fs::write(&file, br#"{"mute":true,"age_confirmed":true,"key_use":"F13"}"#).unwrap();
            let n = SettingsNotice::default();
            assert_eq!((n.report, n.current(), n.age_kept), (report(false, 1, false), Some(SettingsNoticeKind::FieldsReset), true), "one field reset, 18+ kept");
            std::fs::write(&file, br#"{"mute":true,"age_confirmed":"yes"}"#).unwrap();
            let n = SettingsNotice::default();
            assert_eq!((n.report, n.age_kept), (report(false, 1, false), false), "a damaged 18+ entry is not kept");
            assert!(n.line(SettingsNoticeKind::FieldsReset).contains(SETTINGS_NOTICE_AGE_ASK));
            std::fs::write(&file, b"[]").unwrap();
            let n = SettingsNotice::default();
            assert_eq!((n.report, n.current(), n.age_kept), (report(false, 0, true), Some(SettingsNoticeKind::DefaultsAfterFailure), false), "valid JSON that is not settings: defaults (the saved copy is not tried)");
            std::fs::write(&file, b"junk").unwrap();
            std::fs::write(&bak, b"junk").unwrap();
            let n = SettingsNotice::default();
            assert_eq!((n.report, n.current(), n.age_kept), (report(false, 0, true), Some(SettingsNoticeKind::DefaultsAfterFailure), false), "nothing readable: defaults, 18+ asked");
            assert!(n.line(SettingsNoticeKind::DefaultsAfterFailure).contains(SETTINGS_NOTICE_AGE_ASK));
        });
    }
    /// RN7: a failed save raises the notice once; a good save does not.
    #[test]
    fn rn7_failed_save_raises_the_notice_once() {
        let scratch = ScratchDir::new("notice-save");
        let blocker = scratch.path().join("not-a-dir");
        std::fs::write(&blocker, b"x").expect("blocker file");
        with_user_dir(&blocker.join("user"), || {
            let mut n = SettingsNotice::from_load(SettingsLoadReport::default(), true);
            let mut state = LocalSettingsState { inner: LocalSettings::default(), dirty: true };
            assert_eq!(n.current(), None);
            assert!(!state.mark_and_persist());
            assert_eq!(n.current(), Some(SettingsNoticeKind::SaveFailed));
            n.dismiss(SettingsNoticeKind::SaveFailed);
            assert!(!state.mark_and_persist());
            assert_eq!(n.current(), None, "once per session");
        });
        let good = ScratchDir::new("notice-save-ok");
        with_user_dir(good.path(), || {
            let n = SettingsNotice::from_load(SettingsLoadReport::default(), true);
            let mut state = LocalSettingsState { inner: LocalSettings::default(), dirty: true };
            assert!(state.mark_and_persist());
            assert_eq!(n.current(), None, "a good save says nothing");
        });
    }

    /// GA6 — GOALS-ALWAYS-1: the real apply and persist systems, run every frame as in the client, leave an H toggle alone, and the Hide setting still wins when it changes.
    #[test]
    fn ga6_h_survives_the_settings_apply_every_frame() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(LocalSettingsState { inner: LocalSettings::default(), dirty: false })
            .init_resource::<LocalLookFeel>().init_resource::<MasterMuteGain>().init_resource::<LocalUiFeel>().init_resource::<LocalFeedbackFeel>()
            .init_resource::<LocalColorblindWells>().init_resource::<LocalMeshLodFeel>().init_resource::<ActiveHudPreset>()
            .insert_resource(LivedHourBind { hour: shared::climate_node::LivedHour::new_demo(), climate: Default::default(), standing: Default::default(), week: Default::default(), last_line: String::new(), guidance_hidden: false, focus_id: None, climate_slab: None })
            .add_systems(Update, (apply_local_settings_runtime, persist_dirty_settings).chain());
        for _ in 0..3 { app.update(); }
        app.world_mut().resource_mut::<LivedHourBind>().toggle_guidance();
        for _ in 0..5 { app.update(); }
        assert!(app.world().resource::<LivedHourBind>().guidance_hidden, "an H toggle is not wiped by the next frame");
        app.world_mut().resource_mut::<LocalSettingsState>().inner.hide_slabs = true;
        app.update();
        assert!(app.world().resource::<LivedHourBind>().guidance_hidden, "Hide guidance on");
        app.world_mut().resource_mut::<LivedHourBind>().toggle_guidance();
        for _ in 0..3 { app.update(); }
        assert!(!app.world().resource::<LivedHourBind>().guidance_hidden, "a second H still shows it");
        app.world_mut().resource_mut::<LocalSettingsState>().inner.hide_slabs = false;
        app.world_mut().resource_mut::<LivedHourBind>().guidance_hidden = true;
        app.update();
        assert!(!app.world().resource::<LivedHourBind>().guidance_hidden, "turning Hide guidance off in settings shows it");
    }
}
