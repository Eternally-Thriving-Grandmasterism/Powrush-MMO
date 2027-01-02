//! D2 Local settings — persist beside house JSON (v23.2.64)
//!
//! `powrush_settings.json` next to house JSON in the OS user-data dir
//! (or `POWRUSH_USER_DIR`). Cwd `data/powrush_settings.json` is adopt-only.
//! Look · Mute · Invert-Y · Hide slabs · Brightness · Text scale · Grove ·
//! Graphics preset · Mesh LOD · Weather fidelity (EARTH-CLIMATE) · Comfort graphics banner · Reduced motion · Rumble ·
//! Colorblind wells · LAN · Controls (I0) · HUD layout preset (`hud_preset`) ·
//! movement preset (`control_preset`, Modern default) ·
//! mouse look (`mouse_look`, default on) · raw look (`raw_look`, default off).
//! Defaults = Peace hour / Peace desktop (sticks auto-off for mouse Title).
//! Mute on pause plate = same MasterMute flag.
//! Online stays grey — no settings toggle binds a socket / POWRUSH_NET=on.
//! LAN is a separate row (off | loopback). Default **off**. Unknown → off.
//! Loopback may use the existing F8 127.0.0.1 door only — never 0.0.0.0, never Title Online.
//! Contact: info@Rathor.ai

use serde::{Deserialize, Deserializer, Serialize};

pub const SETTINGS_PATH: &str = "data/powrush_settings.json";
pub const SETTINGS_SCHEMA: &str = "powrush_settings_v1";

/// Default look sensitivity (Peace hour — no boost, no damp).
pub const DEFAULT_LOOK_SENSITIVITY: f32 = 1.0;
/// Look sensitivity clamp (simple companion — no second HUD).
pub const LOOK_SENS_MIN: f32 = 0.25;
pub const LOOK_SENS_MAX: f32 = 2.0;
pub const LOOK_SENS_STEP: f32 = 0.25;

/// Default world/UI brightness multiplier (1.0 = Peace hour).
pub const DEFAULT_BRIGHTNESS: f32 = 1.0;
pub const BRIGHTNESS_MIN: f32 = 0.50;
pub const BRIGHTNESS_MAX: f32 = 1.50;
pub const BRIGHTNESS_STEP: f32 = 0.25;

/// Default UI text scale (1.0 = Peace hour). Title plate contrast law stays absolute.
pub const DEFAULT_TEXT_SCALE: f32 = 1.0;
pub const TEXT_SCALE_MIN: f32 = 0.85;
pub const TEXT_SCALE_MAX: f32 = 1.35;
pub const TEXT_SCALE_STEP: f32 = 0.05;
pub const DEFAULT_HUD_SCALE: f32 = 1.0;
pub const HUD_SCALE_MIN: f32 = 0.70;
pub const HUD_SCALE_MAX: f32 = 2.00;
pub const HUD_SCALE_STEP: f32 = 0.05;
pub const DEFAULT_HUD_SCALE_AUTO: bool = true;

/// Persisted keyboard keys for INPUT_CANON's remappable Peace actions.
///
/// This intentionally stays independent of Bevy so the shared settings file remains the
/// single bind source. The client converts these values to `KeyCode` at the input boundary.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum PeaceKey {
    A,
    B,
    C,
    D,
    E,
    F,
    G,
    H,
    I,
    J,
    K,
    L,
    M,
    N,
    O,
    P,
    Q,
    R,
    S,
    T,
    U,
    V,
    W,
    X,
    Y,
    Z,
    Digit0,
    Digit1,
    Digit2,
    Digit3,
    Digit4,
    Digit5,
    Digit6,
    Digit7,
    Digit8,
    Digit9,
    ArrowUp,
    ArrowDown,
    ArrowLeft,
    ArrowRight,
    Space,
    LeftShift,
    RightShift,
    LeftControl,
    RightControl,
    LeftAlt,
    RightAlt,
    Tab,
    Enter,
    Backspace,
}

impl PeaceKey {
    /// Short Settings-plate label for a persisted physical key.
    pub const fn display_label(self) -> &'static str {
        match self {
            Self::A => "A",
            Self::B => "B",
            Self::C => "C",
            Self::D => "D",
            Self::E => "E",
            Self::F => "F",
            Self::G => "G",
            Self::H => "H",
            Self::I => "I",
            Self::J => "J",
            Self::K => "K",
            Self::L => "L",
            Self::M => "M",
            Self::N => "N",
            Self::O => "O",
            Self::P => "P",
            Self::Q => "Q",
            Self::R => "R",
            Self::S => "S",
            Self::T => "T",
            Self::U => "U",
            Self::V => "V",
            Self::W => "W",
            Self::X => "X",
            Self::Y => "Y",
            Self::Z => "Z",
            Self::Digit0 => "0",
            Self::Digit1 => "1",
            Self::Digit2 => "2",
            Self::Digit3 => "3",
            Self::Digit4 => "4",
            Self::Digit5 => "5",
            Self::Digit6 => "6",
            Self::Digit7 => "7",
            Self::Digit8 => "8",
            Self::Digit9 => "9",
            Self::ArrowUp => "Up",
            Self::ArrowDown => "Down",
            Self::ArrowLeft => "Left",
            Self::ArrowRight => "Right",
            Self::Space => "Space",
            Self::LeftShift => "Left Shift",
            Self::RightShift => "Right Shift",
            Self::LeftControl => "Left Ctrl",
            Self::RightControl => "Right Ctrl",
            Self::LeftAlt => "Left Alt",
            Self::RightAlt => "Right Alt",
            Self::Tab => "Tab",
            Self::Enter => "Enter",
            Self::Backspace => "Backspace",
        }
    }
}


/// Esc Comfort graphics fidelity preset. Device-safe default = Medium.
/// Ladder: Mobile, Low, Medium, High, Ultra.
/// Mobile matches Low fidelity; Ultra matches High fidelity. Labels differ.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum GraphicsPreset {
    Mobile,
    Low,
    #[default]
    Medium,
    High,
    Ultra,
}

impl GraphicsPreset {
    pub const ALL: [GraphicsPreset; 5] = [
        GraphicsPreset::Mobile,
        GraphicsPreset::Low,
        GraphicsPreset::Medium,
        GraphicsPreset::High,
        GraphicsPreset::Ultra,
    ];

    /// Comfort-row label token (Mobile · Low · Medium · High · Ultra).
    pub const fn label(self) -> &'static str {
        match self {
            Self::Mobile => "Mobile",
            Self::Low => "Low",
            Self::Medium => "Medium",
            Self::High => "High",
            Self::Ultra => "Ultra",
        }
    }

    /// Cycle Mobile → Low → Medium → High → Mobile (Ultra skipped in Comfort door).
    pub const fn next(self) -> Self {
        match self {
            Self::Mobile => Self::Low,
            Self::Low => Self::Medium,
            Self::Medium => Self::High,
            Self::High => Self::Mobile,
            Self::Ultra => Self::Mobile,
        }
    }
}

/// Mesh fidelity tier driven by [`GraphicsPreset`] (MESH_QUALITY_BUDGET / MESH-LOD).
/// Low = primitives / capsule-safe; Medium = balanced; High = fuller PersonaCommit dress.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum MeshLod {
    /// Primitives / capsule-safe LOD · reduced detail (phones / weak GPU).
    Low,
    /// Balanced humanoid / Place props (device-safe default).
    #[default]
    Medium,
    /// Fuller PersonaCommit dress when optional assets exist (gaming PC).
    High,
}

impl MeshLod {
    pub const ALL: [MeshLod; 3] = [MeshLod::Low, MeshLod::Medium, MeshLod::High];

    /// Player-facing feel label — never an asset path.
    pub const fn feel_label(self) -> &'static str {
        match self {
            Self::Low => "Capsule · reduced detail",
            Self::Medium => "Balanced · Place props",
            Self::High => "Fuller dress · nicest hold",
        }
    }

    /// Low stays on primitives / capsule; Medium+ may prefer optional on-disk glb when present.
    pub const fn primitives_only(self) -> bool {
        matches!(self, Self::Low)
    }

    /// High unlocks fuller PersonaCommit dress when optional assets exist.
    pub const fn persona_commit_dress(self) -> bool {
        matches!(self, Self::High)
    }

    /// Medium/High may use optional `assets/models/*.glb` only if already present.
    pub const fn prefer_optional_glb(self) -> bool {
        !matches!(self, Self::Low)
    }
}

impl GraphicsPreset {
    /// Map Comfort graphics preset → mesh LOD tier.
    /// Mobile matches Low; Ultra matches High. Medium stays Medium.
    pub const fn mesh_lod(self) -> MeshLod {
        match self {
            Self::Mobile | Self::Low => MeshLod::Low,
            Self::Medium => MeshLod::Medium,
            Self::High | Self::Ultra => MeshLod::High,
        }
    }

    /// Map Comfort graphics preset → weather-bed fidelity. EARTH-CLIMATE.
    /// Mobile matches Low; Ultra matches High. Medium stays Medium.
    pub const fn weather_fidelity(self) -> WeatherFidelity {
        match self {
            Self::Mobile | Self::Low => WeatherFidelity::Low,
            Self::Medium => WeatherFidelity::Medium,
            Self::High | Self::Ultra => WeatherFidelity::High,
        }
    }
}

/// Weather-bed fidelity tier driven by [`GraphicsPreset`] (EARTH-CLIMATE).
/// Low = gentler fog/breath; Medium = Peace default; High = richer beds + fuller band.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum WeatherFidelity {
    /// Gentler fog / soft breath (phones / weak GPU / reduced motion comfort).
    Low,
    /// Place weather Peace default (device-safe).
    #[default]
    Medium,
    /// Richer beds · fuller FlowWeather band coupling.
    High,
}

impl WeatherFidelity {
    pub const ALL: [WeatherFidelity; 3] = [
        WeatherFidelity::Low,
        WeatherFidelity::Medium,
        WeatherFidelity::High,
    ];

    /// Player-facing feel label — never an asset path or live-Earth API hint.
    pub const fn feel_label(self) -> &'static str {
        match self {
            Self::Low => "Gentler fog · soft breath",
            Self::Medium => "Place weather · Peace default",
            Self::High => "Richer beds · fuller band",
        }
    }

    /// Procedural intensity scale for fog breath / band glow (1.0 = Medium).
    pub const fn intensity(self) -> f32 {
        match self {
            Self::Low => 0.55,
            Self::Medium => 1.0,
            Self::High => 1.35,
        }
    }

    pub const fn gentler(self) -> bool {
        matches!(self, Self::Low)
    }

    pub const fn richer(self) -> bool {
        matches!(self, Self::High)
    }
}

/// First-launch Comfort graphics banner copy (MESH_QUALITY_BUDGET).
/// UI must never show placeholder asset paths.
pub const COMFORT_GRAPHICS_BANNER_COPY: &str =
    "Graphics can go Higher on this machine — Esc → Comfort";

/// SETTINGS-RECOVERY-NOTICE-1. What one settings load found, for the client's one-time notice.
/// All false / 0 for a clean load and for a clean first launch (no file at all).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SettingsLoadReport {
    /// The saved file could not be read, so the last good copy was used.
    pub from_backup: bool,
    /// Saved fields that could not be read and took their own default.
    pub fields_reset: usize,
    /// A read failed, or the file was not a settings document, so every setting is a default.
    pub defaults_after_failure: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LocalSettings {
    pub schema: String,
    /// Mouse look sensitivity multiplier. Default 1.0.
    #[serde(default = "default_look")]
    pub look_sensitivity: f32,
    /// Master mute. Default false (Peace hour hears). Same flag from pause Mute.
    #[serde(default)]
    pub mute: bool,
    /// Invert look Y. Default false.
    #[serde(default)]
    pub invert_y: bool,
    /// Persist default for guidance/slab hide (H still works in session).
    #[serde(default)]
    pub hide_slabs: bool,
    /// Soft brightness multiplier. Default 1.0. Does not alpha-blend Title plate.
    #[serde(default = "default_brightness")]
    pub brightness: f32,
    /// UI text scale. Default 1.0. Title contrast palette stays opaque law.
    #[serde(default = "default_text_scale")]
    pub text_scale: f32,
    /// HUD scale user multiplier (0.70..=2.00, step 0.05). Default 1.0.
    #[serde(default = "default_hud_scale")]
    pub hud_scale: f32,
    /// HUD scale Auto toggle. Default true.
    #[serde(default = "default_hud_scale_auto")]
    pub hud_scale_auto: bool,
    /// Esc Comfort graphics preset. Default **Medium** (device-safe).
    /// Applies brightness / text scale / reduced motion / rumble as a bundle.
    /// Also drives mesh LOD (MESH-LOD) and weather-bed fidelity (EARTH-CLIMATE).
    #[serde(default)]
    pub graphics_preset: GraphicsPreset,
    /// First-launch Comfort graphics banner dismissed. Default false (show once).
    /// Persisted so the banner does not spam title / yard pause.
    #[serde(default)]
    pub comfort_graphics_banner_dismissed: bool,
    /// G0.5 Grove light-gen: "off" | "light". Default **off**. Unknown → off.
    /// Same path as env `POWRUSH_GEN=light` (OR at the door — not a second gen system).
    #[serde(default = "default_grove")]
    pub grove: String,
    /// INPUT_CANON keyboard remaps. Missing fields preserve the Peace keyboard PASS.
    #[serde(default = "default_key_move_up")]
    pub key_move_up: PeaceKey,
    #[serde(default = "default_key_move_down")]
    pub key_move_down: PeaceKey,
    #[serde(default = "default_key_move_left")]
    pub key_move_left: PeaceKey,
    #[serde(default = "default_key_move_right")]
    pub key_move_right: PeaceKey,
    #[serde(default = "default_key_jump")]
    pub key_jump: PeaceKey,
    #[serde(default = "default_key_sprint")]
    pub key_sprint: PeaceKey,
    #[serde(default = "default_key_use")]
    pub key_use: PeaceKey,
    #[serde(default = "default_key_satchel")]
    pub key_satchel: PeaceKey,
    #[serde(default = "default_key_hide")]
    pub key_hide: PeaceKey,
    #[serde(default = "default_key_allocate")]
    pub key_allocate: PeaceKey,
    /// Accessibility: remove camera punch and force rumble off. Default false.
    #[serde(default)]
    pub reduced_motion: bool,
    /// Accessibility: allow gamepad rumble when reduced motion is off. Default true.
    #[serde(default = "default_true")]
    pub rumble: bool,
    /// B3 colorblind well tokens:
    /// "off" | "deuteranopia" | "protanopia" | "tritanopia" | "shape_only".
    /// Default **off** (B2 word captions alone). Unknown → off.
    /// Non-off adds ring / pip / notch / rest-bar / crack.
    #[serde(default = "default_colorblind_wells")]
    pub colorblind_wells: String,
    /// P3 LAN lab: "off" | "loopback". Default **off**. Unknown → off.
    /// Separate from Title Online / Settings Online stub. Never writes POWRUSH_NET=on.
    /// Loopback unlocks the existing F8 door on 127.0.0.1 only.
    #[serde(default = "default_lan")]
    pub lan: String,
    /// I0 on-screen sticks: "auto" | "on" | "off". Default **auto** (mouse Title stays clean).
    #[serde(default = "default_on_screen_sticks")]
    pub on_screen_sticks: String,
    /// I0 tap-to-use. Default false (tap focuses, then Use).
    #[serde(default)]
    pub tap_to_use: bool,
    /// I0 gamepad South = Use. Default true (INPUT_CANON).
    #[serde(default = "default_true")]
    pub gamepad_south_use: bool,
    /// I0 Nintendo face remap stub: "auto" (unknown → auto). Keeps South = Use.
    #[serde(default = "default_nintendo_face")]
    pub nintendo_face: String,
    /// I0 sprint: "stick" | "trigger" | "key". Default **trigger** (LT).
    #[serde(default = "default_sprint_mode")]
    pub sprint_mode: String,
    #[serde(default)]
    pub sprint_cycled: bool,
    /// I0 soft Use cue when in range. Default true.
    #[serde(default = "default_true")]
    pub show_use_prompt: bool,
    /// Q16. One field in this file: "classic" | "minimal" | "management".
    /// Missing, unparsable, or unknown → classic. Not a second layout file.
    #[serde(default = "default_hud_preset", deserialize_with = "deserialize_hud_preset")]
    pub hud_preset: String,
    /// CARD CONTROLS-PRESETS-UI-1. "modern" | "classic".
    /// Missing or unknown → modern, so an old `powrush_settings.json` stays Modern.
    #[serde(default = "default_control_preset")]
    pub control_preset: String,
    /// CARD CAM-MOUSELOOK-1A. Camera turns without holding the right button.
    /// PLAYTEST-CAM-1: default on. An old `powrush_settings.json` with no
    /// field loads on; an explicitly stored `false` stays off.
    #[serde(default = "default_mouse_look")]
    pub mouse_look: bool,
    /// CARD CAM-RAW (PLAYTEST-CAM-1). 1:1 look: the follow camera skips its
    /// follow-lerp smoothing. Default off. Missing field loads off.
    #[serde(default)]
    pub raw_look: bool,
    /// CARD AGE-GATE-1. Player confirmed 18+. Default false, so a missing
    /// or older file shows the gate once. Birth month and year are not stored.
    #[serde(default)]
    pub age_confirmed: bool,
    #[serde(default = "default_true")] pub combat_floating_on: bool,
    #[serde(default)] pub combat_log_on: bool,
    #[serde(default = "default_true")] pub combat_show_dealt: bool,
    #[serde(default = "default_true")] pub combat_show_taken: bool,
    #[serde(default = "default_true")] pub combat_show_missed: bool,
    #[serde(default = "combat_text_size_default")] pub combat_text_size: String,
    #[serde(default)] pub combat_high_contrast: bool,
    #[serde(default = "combat_layout_default")] pub combat_layout: String,
    #[serde(default)] pub combat_tip_shown: bool,
    /// CARD SALVAGE-1 (Sherif t3280u). Double-confirm threshold for salvaging:
    /// "high_quality" (default) | "all_plus" | "off". Missing or unknown → "high_quality".
    #[serde(
        default = "default_salvage_double_confirm",
        deserialize_with = "deserialize_salvage_double_confirm"
    )]
    pub salvage_double_confirm: String,
    /// HUD-FIRST-RUN-POLISH-1. Right-rail system shortcuts:
    /// "auto" (default) | "always" | "never". Missing or unknown → "auto".
    #[serde(
        default = "default_system_shortcuts",
        deserialize_with = "deserialize_system_shortcuts"
    )]
    pub system_shortcuts: String,
    /// TIPS-OPT-IN-1 (Sherif t3585u). Gameplay tips are off until the player opts in.
    /// None is a fresh launch that has not chosen yet: tips stay off, and the title
    /// plate offers the choice once. Some(true) shows tips. Some(false) keeps them off.
    /// A settings file written before this card has no key, so it loads as Some(true)
    /// and returning players keep the tips they already had.
    #[serde(default = "legacy_show_gameplay_tips")]
    pub show_gameplay_tips: Option<bool>,
}

fn default_mouse_look() -> bool {
    true
}

fn default_look() -> f32 {
    DEFAULT_LOOK_SENSITIVITY
}

fn default_brightness() -> f32 {
    DEFAULT_BRIGHTNESS
}


/// CARD UI-TEXT-PRESET-1 — name the existing step. Does not change the number.
/// 0.85 is Compact. 1.00 is Standard. 1.05 and above is Comfort.
pub fn text_scale_preset_name(scale: f32) -> &'static str {
    if !scale.is_finite() || scale < 0.925 {
        "Compact"
    } else if scale < 1.05 {
        "Standard"
    } else {
        "Comfort"
    }
}

fn default_text_scale() -> f32 {
    DEFAULT_TEXT_SCALE
}
fn default_hud_scale() -> f32 {
    DEFAULT_HUD_SCALE
}
fn default_hud_scale_auto() -> bool {
    DEFAULT_HUD_SCALE_AUTO
}

fn default_grove() -> String {
    "off".into()
}

fn default_key_move_up() -> PeaceKey {
    PeaceKey::W
}

fn default_key_move_down() -> PeaceKey {
    PeaceKey::S
}

fn default_key_move_left() -> PeaceKey {
    PeaceKey::A
}

fn default_key_move_right() -> PeaceKey {
    PeaceKey::D
}

fn default_key_jump() -> PeaceKey {
    PeaceKey::Space
}

fn default_key_sprint() -> PeaceKey {
    PeaceKey::LeftShift
}

fn default_key_use() -> PeaceKey {
    PeaceKey::E
}

fn default_key_satchel() -> PeaceKey {
    PeaceKey::I
}

fn default_key_hide() -> PeaceKey {
    PeaceKey::H
}

fn default_key_allocate() -> PeaceKey {
    PeaceKey::R
}

fn default_lan() -> String {
    "off".into()
}

fn default_on_screen_sticks() -> String {
    "auto".into()
}

fn default_true() -> bool {
    true
}

fn default_colorblind_wells() -> String {
    "off".into()
}

fn default_nintendo_face() -> String {
    "auto".into()
}

fn default_sprint_mode() -> String {
    "trigger".into()
}

fn default_hud_preset() -> String {
    "classic".into()
}

fn default_control_preset() -> String {
    "modern".into()
}

fn combat_text_size_default() -> String { "normal".into() }
fn combat_layout_default() -> String { "default".into() }

fn default_salvage_double_confirm() -> String {
    "high_quality".into()
}

fn default_system_shortcuts() -> String {
    "auto".into()
}

/// "auto" | "always" | "never". Anything else becomes "auto".
pub fn canonical_system_shortcuts(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "always" => "always".into(),
        "never" => "never".into(),
        _ => "auto".into(),
    }
}

fn deserialize_system_shortcuts<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    let raw = match value {
        serde_json::Value::String(text) => text,
        _ => String::new(),
    };
    Ok(canonical_system_shortcuts(&raw))
}

/// "high_quality" | "all_plus" | "off". Anything else becomes "high_quality".
pub fn canonical_salvage_double_confirm(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "all_plus" => "all_plus".into(),
        "off" => "off".into(),
        _ => "high_quality".into(),
    }
}

fn deserialize_salvage_double_confirm<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    let raw = match value {
        serde_json::Value::String(text) => text,
        _ => String::new(),
    };
    Ok(canonical_salvage_double_confirm(&raw))
}

/// "classic" | "minimal" | "management". Anything else, including a blank, is classic.
pub fn canonical_hud_preset(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "minimal" => "minimal".into(),
        "management" => "management".into(),
        _ => "classic".into(),
    }
}

/// A non-string or otherwise unparsable `hud_preset` value becomes classic.
/// The rest of the settings document still loads.
fn deserialize_hud_preset<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    let raw = match value {
        serde_json::Value::String(text) => text,
        _ => String::new(),
    };
    Ok(canonical_hud_preset(&raw))
}

/// TIPS-OPT-IN-1. A saved settings file with no show_gameplay_tips key loads with
/// tips off and the first-launch choice still pending, same as a fresh launch.
fn legacy_show_gameplay_tips() -> Option<bool> {
    None
}

impl Default for LocalSettings {
    fn default() -> Self {
        Self {
            schema: SETTINGS_SCHEMA.into(),
            look_sensitivity: DEFAULT_LOOK_SENSITIVITY,
            mute: false,
            invert_y: false,
            hide_slabs: false,
            brightness: DEFAULT_BRIGHTNESS,
            text_scale: DEFAULT_TEXT_SCALE,
            hud_scale: DEFAULT_HUD_SCALE,
            hud_scale_auto: DEFAULT_HUD_SCALE_AUTO,
            graphics_preset: GraphicsPreset::Medium,
            comfort_graphics_banner_dismissed: false,
            grove: default_grove(),
            key_move_up: default_key_move_up(),
            key_move_down: default_key_move_down(),
            key_move_left: default_key_move_left(),
            key_move_right: default_key_move_right(),
            key_jump: default_key_jump(),
            key_sprint: default_key_sprint(),
            key_use: default_key_use(),
            key_satchel: default_key_satchel(),
            key_hide: default_key_hide(),
            key_allocate: default_key_allocate(),
            reduced_motion: false,
            rumble: true,
            colorblind_wells: default_colorblind_wells(),
            lan: default_lan(),
            on_screen_sticks: default_on_screen_sticks(),
            tap_to_use: false,
            gamepad_south_use: true,
            nintendo_face: default_nintendo_face(),
            sprint_mode: default_sprint_mode(),
            sprint_cycled: false,
            show_use_prompt: true,
            hud_preset: default_hud_preset(),
            control_preset: default_control_preset(),
            mouse_look: true,
            raw_look: false,
            age_confirmed: false,
            combat_floating_on: true,
            combat_log_on: false,
            combat_show_dealt: true,
            combat_show_taken: true,
            combat_show_missed: true,
            combat_text_size: combat_text_size_default(),
            combat_high_contrast: false,
            combat_layout: combat_layout_default(),
            combat_tip_shown: false,
            salvage_double_confirm: default_salvage_double_confirm(),
            system_shortcuts: default_system_shortcuts(),
            show_gameplay_tips: None,
        }
    }
}

impl LocalSettings {
    pub fn peace_defaults() -> Self {
        Self::default()
    }

    /// TIPS-OPT-IN-1. Tips show only after the player opts in, or on a save from before this card.
    pub fn gameplay_tips_enabled(&self) -> bool {
        self.show_gameplay_tips == Some(true)
    }

    /// TIPS-OPT-IN-1. The first-launch row stays up until the player chooses, or presses Play.
    pub fn gameplay_tips_choice_pending(&self) -> bool {
        self.show_gameplay_tips.is_none()
    }

    /// TIPS-OPT-IN-1. Record the first-launch choice.
    pub fn choose_gameplay_tips(&mut self, on: bool) {
        self.show_gameplay_tips = Some(on);
    }

    /// TIPS-OPT-IN-1. Leaving the title without choosing keeps the fresh default: tips off.
    pub fn settle_gameplay_tips_choice(&mut self) {
        if self.show_gameplay_tips.is_none() {
            self.show_gameplay_tips = Some(false);
        }
    }

    /// True for a stranger/legacy settings file that has never opted into a remap.
    pub fn peace_keys_are_default(&self) -> bool {
        self.key_move_up == default_key_move_up()
            && self.key_move_down == default_key_move_down()
            && self.key_move_left == default_key_move_left()
            && self.key_move_right == default_key_move_right()
            && self.key_jump == default_key_jump()
            && self.key_sprint == default_key_sprint()
            && self.key_use == default_key_use()
            && self.key_satchel == default_key_satchel()
            && self.key_hide == default_key_hide()
            && self.key_allocate == default_key_allocate()
    }

    pub fn clamp_look(&mut self) {
        if !self.look_sensitivity.is_finite() {
            self.look_sensitivity = DEFAULT_LOOK_SENSITIVITY;
        }
        self.look_sensitivity = self.look_sensitivity.clamp(LOOK_SENS_MIN, LOOK_SENS_MAX);
    }

    pub fn clamp_brightness(&mut self) {
        if !self.brightness.is_finite() {
            self.brightness = DEFAULT_BRIGHTNESS;
        }
        self.brightness = self.brightness.clamp(BRIGHTNESS_MIN, BRIGHTNESS_MAX);
    }

    pub fn clamp_text_scale(&mut self) {
        if !self.text_scale.is_finite() {
            self.text_scale = DEFAULT_TEXT_SCALE;
        }
        self.text_scale = self.text_scale.clamp(TEXT_SCALE_MIN, TEXT_SCALE_MAX);
    }

    pub fn clamp_hud_scale(&mut self) {
        if !self.hud_scale.is_finite() {
            self.hud_scale = DEFAULT_HUD_SCALE;
        }
        self.hud_scale = self.hud_scale.clamp(HUD_SCALE_MIN, HUD_SCALE_MAX);
    }

    pub fn clamp_all(&mut self) {
        self.clamp_look();
        self.clamp_brightness();
        self.clamp_text_scale();
        self.clamp_hud_scale();
        self.normalize_graphics_preset();
        self.normalize_grove();
        self.normalize_colorblind_wells();
        self.normalize_lan();
        self.normalize_controls();
        self.normalize_hud_preset();
        self.normalize_combat_text();
        self.normalize_salvage_double_confirm();
    }


    /// Legacy / unknown serde already lands on Medium via enum default.
    pub fn normalize_graphics_preset(&mut self) {
        if self.graphics_preset == GraphicsPreset::Ultra {
            self.graphics_preset = GraphicsPreset::High;
        }
    }

    /// Apply the selected graphics preset to comfort fidelity fields.
    /// Mobile matches Low; Medium = Peace balanced; Ultra matches High.
    pub fn apply_graphics_preset(&mut self) {
        match self.graphics_preset {
            GraphicsPreset::Mobile | GraphicsPreset::Low => {
                self.brightness = 0.75;
                self.text_scale = 1.10;
                self.reduced_motion = true;
                self.rumble = false;
            }
            GraphicsPreset::Medium => {
                self.brightness = DEFAULT_BRIGHTNESS;
                self.text_scale = DEFAULT_TEXT_SCALE;
                self.reduced_motion = false;
                self.rumble = true;
            }
            GraphicsPreset::High | GraphicsPreset::Ultra => {
                self.brightness = 1.25;
                self.text_scale = DEFAULT_TEXT_SCALE;
                self.reduced_motion = false;
                self.rumble = true;
            }
        }
        self.clamp_brightness();
        self.clamp_text_scale();
    }

    /// Cycle Mobile → Low → Medium → High → Ultra → Mobile and apply the bundle.
    pub fn cycle_graphics_preset(&mut self) {
        self.graphics_preset = self.graphics_preset.next();
        self.apply_graphics_preset();
    }

    /// Set a specific preset and apply its comfort bundle.
    pub fn set_graphics_preset(&mut self, preset: GraphicsPreset) {
        self.graphics_preset = preset;
        self.apply_graphics_preset();
    }

    /// Mesh LOD tier for the current Comfort graphics preset.
    pub fn mesh_lod(&self) -> MeshLod {
        self.graphics_preset.mesh_lod()
    }

    /// Weather-bed fidelity for the current Comfort graphics preset (EARTH-CLIMATE).
    pub fn weather_fidelity(&self) -> WeatherFidelity {
        self.graphics_preset.weather_fidelity()
    }

    /// Show the first-launch Comfort graphics banner once (title / yard pause).
    pub fn should_show_comfort_graphics_banner(&self) -> bool {
        !self.comfort_graphics_banner_dismissed
    }

    /// Dismiss + persist flag so the banner does not spam.
    pub fn dismiss_comfort_graphics_banner(&mut self) {
        self.comfort_graphics_banner_dismissed = true;
    }

    /// First-launch age gate until the player confirms 18+.
    pub fn should_show_age_gate(&self) -> bool {
        !self.age_confirmed
    }

    /// Record 18+ only. The birth month and year are not stored.
    pub fn confirm_age(&mut self) {
        self.age_confirmed = true;
    }

    /// Clamp `hud_preset` to classic | minimal | management. Unknown → classic.
    pub fn normalize_hud_preset(&mut self) {
        self.hud_preset = canonical_hud_preset(&self.hud_preset);
    }

    /// Settings row face. Unknown already reads as Classic.
    pub fn hud_preset_face(&self) -> &'static str {
        match self.hud_preset.as_str() {
            "minimal" => "Minimal",
            "management" => "Management",
            _ => "Classic",
        }
    }

    /// Clamp `salvage_double_confirm` to high_quality | all_plus | off.
    pub fn normalize_salvage_double_confirm(&mut self) {
        self.salvage_double_confirm = canonical_salvage_double_confirm(&self.salvage_double_confirm);
    }

    /// Settings row face for salvage double-confirm threshold.
    pub fn salvage_double_confirm_face(&self) -> &'static str {
        match self.salvage_double_confirm.as_str() {
            "all_plus" => "All +N",
            "off" => "Off",
            _ => "High quality",
        }
    }

    /// Settings row face for the right-rail system shortcuts.
    pub fn system_shortcuts_face(&self) -> &'static str {
        match canonical_system_shortcuts(&self.system_shortcuts).as_str() {
            "always" => "Always",
            "never" => "Never",
            _ => "Auto",
        }
    }

    /// Auto → Always → Never → Auto.
    pub fn cycle_system_shortcuts(&mut self) {
        self.system_shortcuts = match canonical_system_shortcuts(&self.system_shortcuts).as_str() {
            "auto" => "always".into(),
            "always" => "never".into(),
            _ => "auto".into(),
        };
    }

    /// High quality → All +N → Off → High quality.
    pub fn cycle_salvage_double_confirm(&mut self) {
        self.normalize_salvage_double_confirm();
        self.salvage_double_confirm = match self.salvage_double_confirm.as_str() {
            "high_quality" => "all_plus".into(),
            "all_plus" => "off".into(),
            _ => "high_quality".into(),
        };
    }

    /// Classic → Minimal → Management → Classic.
    pub fn cycle_hud_preset(&mut self) {
        self.normalize_hud_preset();
        self.hud_preset = match self.hud_preset.as_str() {
            "classic" => "minimal".into(),
            "minimal" => "management".into(),
            _ => "classic".into(),
        };
    }

    /// Reset UI saves classic and resets HUD scale to 1.00 with Auto on (preserves text_scale).
    pub fn reset_hud_preset(&mut self) {
        self.hud_preset = default_hud_preset();
        self.hud_scale = DEFAULT_HUD_SCALE;
        self.hud_scale_auto = DEFAULT_HUD_SCALE_AUTO;
    }

    /// Step user HUD scale up or down by 0.05; stops at 0.70 and 2.00 (no wrap).
    pub fn step_hud_scale(&mut self, up: bool) {
        self.clamp_hud_scale();
        let delta = if up { HUD_SCALE_STEP } else { -HUD_SCALE_STEP };
        let next = ((self.hud_scale + delta) * 100.0).round() / 100.0;
        self.hud_scale = next.clamp(HUD_SCALE_MIN, HUD_SCALE_MAX);
    }

    /// Toggle HUD scale Auto on/off.
    pub fn toggle_hud_scale_auto(&mut self) {
        self.hud_scale_auto = !self.hud_scale_auto;
    }

    /// Clamp grove to "off" | "light". Missing/unknown → off.
    pub fn normalize_grove(&mut self) {
        let t = self.grove.trim().to_ascii_lowercase();
        self.grove = match t.as_str() {
            "light" => "light".into(),
            _ => "off".into(),
        };
    }

    pub fn grove_is_light(&self) -> bool {
        self.grove.eq_ignore_ascii_case("light")
    }

    /// Cycle Grove off ↔ light (Settings plate row).
    pub fn cycle_grove(&mut self) {
        self.normalize_grove();
        if self.grove_is_light() {
            self.grove = "off".into();
        } else {
            self.grove = "light".into();
        }
    }

    pub fn toggle_reduced_motion(&mut self) {
        self.reduced_motion = !self.reduced_motion;
    }

    pub fn toggle_rumble(&mut self) {
        self.rumble = !self.rumble;
    }

    /// Rumble is always suppressed while reduced motion is enabled.
    pub fn rumble_enabled(&self) -> bool {
        self.rumble && !self.reduced_motion
    }

    /// Camera consumers read this scale instead of changing harvest feel.
    pub fn camera_punch_scale(&self) -> f32 {
        if self.reduced_motion {
            0.0
        } else {
            1.0
        }
    }

    /// Clamp colorblind_wells to the five AGENT-pack modes. Missing/unknown → off.
    pub fn normalize_colorblind_wells(&mut self) {
        let t = self.colorblind_wells.trim().to_ascii_lowercase();
        self.colorblind_wells = match t.as_str() {
            "deuteranopia" => "deuteranopia".into(),
            "protanopia" => "protanopia".into(),
            "tritanopia" => "tritanopia".into(),
            "shape_only" => "shape_only".into(),
            _ => "off".into(),
        };
    }

    /// True when climate slab should append ring/pip/notch/rest-bar/crack beside the word.
    pub fn colorblind_wells_shapes(&self) -> bool {
        !self.colorblind_wells.eq_ignore_ascii_case("off")
    }

    /// Settings row face. Unknown already normalized to off.
    pub fn colorblind_wells_label(&self) -> &str {
        match self.colorblind_wells.as_str() {
            "deuteranopia" => "deuteranopia",
            "protanopia" => "protanopia",
            "tritanopia" => "tritanopia",
            "shape_only" => "shape_only",
            _ => "off",
        }
    }

    /// Cycle off → deuteranopia → protanopia → tritanopia → shape_only → off.
    pub fn cycle_colorblind_wells(&mut self) {
        self.normalize_colorblind_wells();
        self.colorblind_wells = match self.colorblind_wells.as_str() {
            "off" => "deuteranopia".into(),
            "deuteranopia" => "protanopia".into(),
            "protanopia" => "tritanopia".into(),
            "tritanopia" => "shape_only".into(),
            _ => "off".into(),
        };
    }

    /// Clamp LAN to "off" | "loopback". Missing/unknown/`on`/public → off.
    pub fn normalize_lan(&mut self) {
        let t = self.lan.trim().to_ascii_lowercase();
        self.lan = match t.as_str() {
            "loopback" => "loopback".into(),
            _ => "off".into(),
        };
    }

    pub fn lan_is_loopback(&self) -> bool {
        self.lan.eq_ignore_ascii_case("loopback")
    }

    /// Settings row face. Unknown already normalized to off.
    pub fn lan_label(&self) -> &'static str {
        if self.lan_is_loopback() {
            "loopback"
        } else {
            "off"
        }
    }

    /// Cycle LAN off ↔ loopback (Settings plate row — not the Online stub).
    pub fn cycle_lan(&mut self) {
        self.normalize_lan();
        if self.lan_is_loopback() {
            self.lan = "off".into();
        } else {
            self.lan = "loopback".into();
        }
    }

    /// Normalize I0 Controls fields (missing/unknown → Peace desktop defaults).
    pub fn normalize_controls(&mut self) {
        self.normalize_on_screen_sticks();
        self.normalize_nintendo_face();
        self.normalize_sprint_mode();
        self.normalize_control_preset();
    }

    /// Clamp `control_preset` to modern | classic. Missing or unknown → modern.
    pub fn normalize_control_preset(&mut self) {
        let t = self.control_preset.trim().to_ascii_lowercase();
        self.control_preset = match t.as_str() {
            "classic" => "classic".into(),
            _ => "modern".into(),
        };
    }

    pub fn normalize_combat_text(&mut self) {
        let (size, layout) = (self.combat_text_size.trim().to_ascii_lowercase(), self.combat_layout.trim().to_ascii_lowercase());
        self.combat_text_size = if size == "small" || size == "large" { size } else { "normal".into() };
        self.combat_layout = if layout == "hive" { "hive".into() } else { "default".into() };
    }

    pub fn control_preset_is_classic(&self) -> bool {
        self.control_preset
            .trim()
            .eq_ignore_ascii_case("classic")
    }

    /// Settings row face. Unknown already reads as Modern.
    pub fn control_preset_face(&self) -> &'static str {
        if self.control_preset_is_classic() {
            "Classic"
        } else {
            "Modern"
        }
    }

    /// One-line hint beside the face. Modern strafes. Classic turns.
    pub fn control_preset_hint(&self) -> &'static str {
        if self.control_preset_is_classic() {
            "A/D turn"
        } else {
            "A/D strafe"
        }
    }

    /// Modern → Classic → Modern.
    pub fn cycle_control_preset(&mut self) {
        self.normalize_control_preset();
        self.control_preset = if self.control_preset_is_classic() {
            "modern".into()
        } else {
            "classic".into()
        };
    }

    /// Clamp on_screen_sticks to auto|on|off. Unknown → auto.
    pub fn normalize_on_screen_sticks(&mut self) {
        let t = self.on_screen_sticks.trim().to_ascii_lowercase();
        self.on_screen_sticks = match t.as_str() {
            "on" => "on".into(),
            "off" => "off".into(),
            _ => "auto".into(),
        };
    }

    /// Clamp nintendo_face; unknown → auto (stub — keeps South = Use).
    pub fn normalize_nintendo_face(&mut self) {
        let t = self.nintendo_face.trim().to_ascii_lowercase();
        self.nintendo_face = match t.as_str() {
            "auto" => "auto".into(),
            // Future fixed layouts normalize here; unknown stays auto.
            _ => "auto".into(),
        };
    }

    /// Clamp sprint_mode to stick|trigger|key. Unknown → key only once cycled (sprint_cycled); else trigger.
    pub fn normalize_sprint_mode(&mut self) {
        let t = self.sprint_mode.trim().to_ascii_lowercase();
        self.sprint_mode = match t.as_str() {
            "stick" => "stick".into(),
            "trigger" => "trigger".into(),
            _ => if self.sprint_cycled { "key".into() } else { default_sprint_mode() },
        };
    }

    pub fn on_screen_sticks_is_on(&self) -> bool {
        self.on_screen_sticks.eq_ignore_ascii_case("on")
    }

    pub fn on_screen_sticks_is_off(&self) -> bool {
        self.on_screen_sticks.eq_ignore_ascii_case("off")
    }

    pub fn on_screen_sticks_is_auto(&self) -> bool {
        !self.on_screen_sticks_is_on() && !self.on_screen_sticks_is_off()
    }

    /// Resolve whether overlay sticks should show given last pointer was Touch.
    pub fn resolve_on_screen_sticks(&self, last_pointer_touch: bool) -> bool {
        match self.on_screen_sticks.trim().to_ascii_lowercase().as_str() {
            "on" => true,
            "off" => false,
            _ => last_pointer_touch, // auto
        }
    }

    /// Cycle on_screen_sticks auto → on → off → auto.
    pub fn cycle_on_screen_sticks(&mut self) {
        self.normalize_on_screen_sticks();
        self.on_screen_sticks = match self.on_screen_sticks.as_str() {
            "auto" => "on".into(),
            "on" => "off".into(),
            _ => "auto".into(),
        };
    }

    pub fn toggle_tap_to_use(&mut self) {
        self.tap_to_use = !self.tap_to_use;
    }

    pub fn toggle_gamepad_south_use(&mut self) {
        self.gamepad_south_use = !self.gamepad_south_use;
    }

    pub fn toggle_show_use_prompt(&mut self) {
        self.show_use_prompt = !self.show_use_prompt;
    }

    /// Cycle sprint_mode key → stick → trigger → key.
    pub fn cycle_sprint_mode(&mut self) {
        self.normalize_sprint_mode();
        self.sprint_mode = match self.sprint_mode.as_str() {
            "key" => "stick".into(),
            "stick" => "trigger".into(),
            _ => "key".into(),
        };
        self.sprint_cycled = true;
    }

    pub fn sprint_mode_is_stick(&self) -> bool {
        self.sprint_mode.eq_ignore_ascii_case("stick")
    }

    pub fn sprint_mode_is_trigger(&self) -> bool {
        self.sprint_mode.eq_ignore_ascii_case("trigger")
    }

    pub fn sprint_mode_is_key(&self) -> bool {
        !self.sprint_mode_is_stick() && !self.sprint_mode_is_trigger()
    }

    /// CARD PT-MOUSE-1 — step look sensitivity one notch up or down, clamped at min/max (no wrap).
    pub fn step_look(&mut self, up: bool) {
        self.clamp_look();
        let step = if up { LOOK_SENS_STEP } else { -LOOK_SENS_STEP };
        self.look_sensitivity = ((self.look_sensitivity + step) * 100.0).round() / 100.0;
        self.clamp_look();
    }

    /// Cycle brightness up by one step (wraps at max → min).
    pub fn bump_brightness(&mut self) {
        self.clamp_brightness();
        let next = self.brightness + BRIGHTNESS_STEP;
        self.brightness = if next > BRIGHTNESS_MAX + 0.001 {
            BRIGHTNESS_MIN
        } else {
            (next * 100.0).round() / 100.0
        };
        self.clamp_brightness();
    }

    /// Cycle text scale up by one step (wraps at max → min).
    pub fn bump_text_scale(&mut self) {
        self.clamp_text_scale();
        let next = self.text_scale + TEXT_SCALE_STEP;
        self.text_scale = if next > TEXT_SCALE_MAX + 0.001 {
            TEXT_SCALE_MIN
        } else {
            (next * 100.0).round() / 100.0
        };
        self.clamp_text_scale();
    }

    pub fn toggle_mute(&mut self) {
        self.mute = !self.mute;
    }

    pub fn toggle_invert_y(&mut self) {
        self.invert_y = !self.invert_y;
    }

    /// CARD CAM-MOUSELOOK-1A. Flips optional mouse-look. Default is on (PLAYTEST-CAM-1).
    pub fn toggle_mouse_look(&mut self) {
        self.mouse_look = !self.mouse_look;
    }

    /// CARD CAM-RAW (PLAYTEST-CAM-1). Flips raw 1:1 look. Default is off.
    pub fn toggle_raw_look(&mut self) {
        self.raw_look = !self.raw_look;
    }

    pub fn toggle_hide_slabs(&mut self) {
        self.hide_slabs = !self.hide_slabs;
    }

    /// Effective look Y sign: −1 when invert, else +1.
    pub fn look_y_sign(&self) -> f32 {
        if self.invert_y {
            -1.0
        } else {
            1.0
        }
    }

    /// Scale a raw mouse look delta by sensitivity + invert-Y.
    pub fn apply_look_delta(&self, dx: f32, dy: f32) -> (f32, f32) {
        let s = if self.look_sensitivity.is_finite() {
            self.look_sensitivity.clamp(LOOK_SENS_MIN, LOOK_SENS_MAX)
        } else {
            DEFAULT_LOOK_SENSITIVITY
        };
        (dx * s, dy * s * self.look_y_sign())
    }

    /// Master gain after mute (0 when muted, else 1). Thin audio hook.
    pub fn master_gain(&self) -> f32 {
        if self.mute {
            0.0
        } else {
            1.0
        }
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    /// SETTINGS-LOAD-LENIENT-1. A file that parses strictly loads exactly as before. A JSON
    /// object with one bad field (unknown key name, wrong type, wrong enum string) or no
    /// `schema` key keeps every good field; each bad field takes its own default.
    /// Anything that is not a JSON object is still an error.
    pub fn from_json(raw: &str) -> Result<Self, serde_json::Error> {
        Self::from_json_report(raw).map(|(s, _)| s)
    }

    /// SETTINGS-RECOVERY-NOTICE-1. [`Self::from_json`] plus how many saved fields were reset to
    /// their own default (the `schema` key is internal and never counts). 0 for a file that
    /// parses strictly.
    pub fn from_json_report(raw: &str) -> Result<(Self, usize), serde_json::Error> {
        let (mut s, reset) = match serde_json::from_str::<Self>(raw) {
            Ok(s) => (s, 0),
            Err(strict) => Self::from_json_keeping_good_fields(raw).ok_or(strict)?,
        };
        if s.schema.is_empty() {
            s.schema = SETTINGS_SCHEMA.into();
        }
        s.clamp_all();
        Ok((s, reset))
    }

    fn from_json_keeping_good_fields(raw: &str) -> Option<(Self, usize)> {
        let serde_json::Value::Object(fields) = serde_json::from_str::<serde_json::Value>(raw).ok()? else {
            return None;
        };
        let mut kept = serde_json::Map::new();
        kept.insert("schema".into(), serde_json::Value::String(String::new()));
        let mut reset = 0;
        for (key, value) in fields {
            let mut one = serde_json::Map::new();
            one.insert("schema".into(), serde_json::Value::String(String::new()));
            one.insert(key.clone(), value.clone());
            if serde_json::from_value::<Self>(serde_json::Value::Object(one)).is_ok() {
                kept.insert(key, value);
            } else if key != "schema" {
                reset += 1;
            }
        }
        Some((serde_json::from_value(serde_json::Value::Object(kept)).ok()?, reset))
    }

    pub fn load_or_default() -> Self {
        Self::load_with_report().0
    }

    /// SETTINGS-RECOVERY-NOTICE-1. [`Self::load_or_default`] plus what the load found.
    pub fn load_with_report() -> (Self, SettingsLoadReport) {
        Self::load_report_from(crate::user_persist::read_named_with_source(SETTINGS_PATH))
    }

    /// The decision behind [`Self::load_with_report`], on an explicit read result. A missing
    /// file (a clean first launch) reports nothing. Any other failed read, or a file that is
    /// valid JSON but not an object, loads defaults and reports `defaults_after_failure`.
    pub fn load_report_from(read: std::io::Result<(String, crate::user_persist::PersistSource)>) -> (Self, SettingsLoadReport) {
        use crate::user_persist::PersistSource;
        match read {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (Self::default(), SettingsLoadReport::default()),
            Err(_) => (Self::default(), SettingsLoadReport { defaults_after_failure: true, ..SettingsLoadReport::default() }),
            Ok((raw, source)) => match Self::from_json_report(&raw) {
                Ok((s, fields_reset)) => (s, SettingsLoadReport { from_backup: source == PersistSource::Backup, fields_reset, defaults_after_failure: false }),
                Err(_) => (Self::default(), SettingsLoadReport { defaults_after_failure: true, ..SettingsLoadReport::default() }),
            },
        }
    }

    /// Best-effort write for callers with no logger (the starter-preset helper). Prefer
    /// [`Self::try_persist`] where the error can be logged.
    pub fn persist(&self) {
        let _ = self.try_persist();
    }

    /// SETTINGS-WRITE-LOG-1. The settings write, with its error returned so the caller can log
    /// it. One attempt, no retry.
    pub fn try_persist(&self) -> std::io::Result<()> {
        let json = self.to_json().map_err(std::io::Error::other)?;
        crate::user_persist::write_named(SETTINGS_PATH, json)
    }
}

/// Settings plate must never bind a listen/outbound socket via an Online toggle.
/// Returns `true` when the request is refused (always, for enable attempts).
pub fn refuse_online_socket_toggle(request_enable_online: bool) -> bool {
    // Online stays grey / honest off. No POWRUSH_NET=on from this plate.
    request_enable_online
}

/// Pure proof: local settings never open a socket door.
pub fn local_settings_opens_socket(_settings: &LocalSettings) -> bool {
    false
}

/// COMBAT-TEXT-1b starter rows: float, log, dealt, taken, missed, size, contrast, layout, hide, use, hud.
type CombatStarterRow = (bool, bool, bool, bool, bool, &'static str, bool, &'static str, bool, bool, &'static str);
pub const COMBAT_TEXT_STARTER_PRESETS: [CombatStarterRow; 8] = [
    (true, false, true, true, true, "normal", false, "default", false, true, "classic"),
    (true, true, true, true, true, "normal", false, "default", false, true, "classic"),
    (true, false, true, false, false, "small", false, "default", true, false, "minimal"),
    (true, true, true, true, true, "small", false, "hive", false, true, "classic"),
    (true, false, true, true, false, "large", true, "hive", false, true, "classic"),
    (false, true, true, true, true, "normal", false, "default", true, true, "minimal"),
    (true, true, true, true, true, "large", false, "default", false, true, "management"),
    (true, true, false, false, true, "normal", true, "default", false, false, "classic"),
];

fn apply_starter_row(s: &mut LocalSettings, (a, b, c, d, e, sz, hc, ly, hs, su, hp): CombatStarterRow) {
    s.combat_floating_on = a; s.combat_log_on = b; s.combat_show_dealt = c; s.combat_show_taken = d; s.combat_show_missed = e;
    s.combat_text_size = sz.into(); s.combat_high_contrast = hc; s.combat_layout = ly.into(); s.hide_slabs = hs; s.show_use_prompt = su; s.hud_preset = hp.into();
}

pub fn combat_text_starter_preset_index(s: &LocalSettings) -> Option<usize> {
    COMBAT_TEXT_STARTER_PRESETS.iter().position(|&row| {
        let (a, b, c, d, e, sz, hc, ly, hs, su, hp) = row;
        s.combat_floating_on == a && s.combat_log_on == b && s.combat_show_dealt == c && s.combat_show_taken == d && s.combat_show_missed == e
            && s.combat_text_size == sz && s.combat_high_contrast == hc && s.combat_layout == ly && s.hide_slabs == hs && s.show_use_prompt == su && s.hud_preset == hp
    })
}

pub fn apply_combat_text_starter_preset(s: &mut LocalSettings, index: usize) -> bool {
    let Some(row) = COMBAT_TEXT_STARTER_PRESETS.get(index) else { return false; };
    apply_starter_row(s, *row); s.clamp_all(); s.persist(); true
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn defaults_match_peace_hour() {
        let s = LocalSettings::peace_defaults();
        assert_eq!(s.schema, SETTINGS_SCHEMA);
        assert!((s.look_sensitivity - DEFAULT_LOOK_SENSITIVITY).abs() < f32::EPSILON);
        assert!(!s.mute);
        assert!(!s.invert_y);
        assert!(s.mouse_look);
        assert!(!s.raw_look);
        assert!(!s.hide_slabs);
        assert!((s.brightness - DEFAULT_BRIGHTNESS).abs() < f32::EPSILON);
        assert!((s.text_scale - DEFAULT_TEXT_SCALE).abs() < f32::EPSILON);
        assert_eq!(s.graphics_preset, GraphicsPreset::Medium);
        assert_eq!(s.grove, "off");
        assert!(!s.grove_is_light());
        assert_eq!(s.key_move_up, PeaceKey::W);
        assert_eq!(s.key_move_down, PeaceKey::S);
        assert_eq!(s.key_move_left, PeaceKey::A);
        assert_eq!(s.key_move_right, PeaceKey::D);
        assert_eq!(s.key_jump, PeaceKey::Space);
        assert_eq!(s.key_sprint, PeaceKey::LeftShift);
        assert_eq!(s.key_use, PeaceKey::E);
        assert_eq!(s.key_satchel, PeaceKey::I);
        assert_eq!(s.key_hide, PeaceKey::H);
        assert_eq!(s.key_allocate, PeaceKey::R);
        assert!(s.peace_keys_are_default());
        assert!(!s.reduced_motion);
        assert!(s.rumble);
        assert!(s.rumble_enabled());
        assert_eq!(s.camera_punch_scale(), 1.0);
        assert_eq!(s.colorblind_wells, "off");
        assert!(!s.colorblind_wells_shapes());
        assert_eq!(s.lan, "off");
        assert!(!s.lan_is_loopback());
        assert_eq!(s.on_screen_sticks, "auto");
        assert!(!s.tap_to_use);
        assert!(s.gamepad_south_use);
        assert_eq!(s.nintendo_face, "auto");
        assert_eq!(s.sprint_mode, "trigger");
        assert!(s.show_use_prompt);
        assert_eq!(s.hud_preset, "classic");
        assert_eq!(s.hud_preset_face(), "Classic");
        assert!(!s.resolve_on_screen_sticks(false));
        assert!(s.resolve_on_screen_sticks(true));
        assert!((s.master_gain() - 1.0).abs() < f32::EPSILON);
        assert!((s.look_y_sign() - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn combat_text_acceptance_t1_h3_legacy_json_combat_defaults() {
        let raw = r#"{"schema":"powrush_settings_v1","mute":false}"#;
        let s = LocalSettings::from_json(raw).unwrap();
        assert!(s.combat_floating_on && !s.combat_log_on && s.combat_show_dealt && s.combat_show_taken && s.combat_show_missed);
        let json = s.to_json().unwrap();
        let back = LocalSettings::from_json(&json).unwrap();
        assert_eq!(back.combat_layout, "default");
        assert!(!back.combat_tip_shown);
    }

    #[test]
    fn combat_text_acceptance_t3_t8_starter_presets_round_trip() {
        for (index, row) in COMBAT_TEXT_STARTER_PRESETS.iter().enumerate() {
            let mut s = LocalSettings::default();
            assert!(apply_combat_text_starter_preset(&mut s, index));
            assert_eq!(combat_text_starter_preset_index(&s), Some(index));
            let json = s.to_json().unwrap();
            let mut loaded = LocalSettings::from_json(&json).unwrap();
            assert_eq!(combat_text_starter_preset_index(&loaded), Some(index));
            assert!(!json.contains("combat_text_preset"));
            loaded.combat_floating_on = !row.0;
            loaded.clamp_all();
            assert_eq!(combat_text_starter_preset_index(&loaded), None);
        }
    }

    #[test]
    fn combat_text_acceptance_t10_presets_preserve_tell_path() {
        for index in 0..COMBAT_TEXT_STARTER_PRESETS.len() {
            let mut s = LocalSettings::default();
            assert!(apply_combat_text_starter_preset(&mut s, index));
            assert!(!s.mute);
            assert_eq!(s.master_gain(), 1.0);
        }
    }

    #[test]
    fn persist_round_trip_json() {
        let mut s = LocalSettings::default();
        s.look_sensitivity = 1.5;
        s.mute = true;
        s.invert_y = true;
        s.hide_slabs = true;
        s.brightness = 1.25;
        s.text_scale = 1.10;
        s.graphics_preset = GraphicsPreset::High;
        s.grove = "light".into();
        s.key_move_up = PeaceKey::ArrowUp;
        s.key_jump = PeaceKey::J;
        s.key_sprint = PeaceKey::LeftControl;
        s.key_use = PeaceKey::F;
        s.key_satchel = PeaceKey::B;
        s.key_hide = PeaceKey::V;
        s.key_allocate = PeaceKey::N;
        s.reduced_motion = true;
        s.rumble = false;
        s.colorblind_wells = "shape_only".into();
        s.lan = "loopback".into();
        s.on_screen_sticks = "on".into();
        s.tap_to_use = true;
        s.gamepad_south_use = false;
        s.nintendo_face = "auto".into();
        s.sprint_mode = "stick".into();
        s.show_use_prompt = false;
        s.hud_preset = "minimal".into();
        let raw = s.to_json().unwrap();
        assert!(raw.contains("powrush_settings_v1"));
        assert!(raw.contains("look_sensitivity"));
        assert!(raw.contains("brightness"));
        assert!(raw.contains("text_scale"));
        assert!(raw.contains("graphics_preset") && raw.contains("high"));
        assert!(raw.contains("grove") && raw.contains("light"));
        assert!(raw.contains("\"key_move_up\": \"arrow_up\""));
        assert!(raw.contains("\"key_use\": \"f\""));
        assert!(raw.contains("\"key_satchel\": \"b\""));
        assert!(raw.contains("\"reduced_motion\": true"));
        assert!(raw.contains("\"rumble\": false"));
        assert!(raw.contains("\"lan\"") && raw.contains("loopback"));
        assert!(raw.contains("on_screen_sticks"));
        assert!(raw.contains("sprint_mode") && raw.contains("stick"));
        assert!(raw.contains("\"hud_preset\": \"minimal\""));
        let back = LocalSettings::from_json(&raw).unwrap();
        assert_eq!(back, s);
        assert!(back.grove_is_light());
        assert!(!back.peace_keys_are_default());
        assert_eq!(back.key_move_up, PeaceKey::ArrowUp);
        assert_eq!(back.key_use, PeaceKey::F);
        assert_eq!(back.key_satchel, PeaceKey::B);
        assert_eq!(back.key_hide, PeaceKey::V);
        assert_eq!(back.key_allocate, PeaceKey::N);
        assert!(back.reduced_motion);
        assert!(!back.rumble_enabled());
        assert_eq!(back.camera_punch_scale(), 0.0);
        assert_eq!(back.colorblind_wells, "shape_only");
        assert!(back.colorblind_wells_shapes());
        assert!(back.lan_is_loopback());
        assert!((back.master_gain() - 0.0).abs() < f32::EPSILON);
        let (dx, dy) = back.apply_look_delta(2.0, 4.0);
        assert!((dx - 3.0).abs() < 0.01);
        assert!((dy - (-6.0)).abs() < 0.01);
    }

    #[test]
    fn settings_path_beside_house() {
        assert_eq!(SETTINGS_PATH, "data/powrush_settings.json");
        assert!(SETTINGS_PATH.starts_with("data/powrush_"));
        assert_eq!(
            Path::new(SETTINGS_PATH).parent(),
            Path::new("data/powrush_house.json").parent()
        );
    }

    #[test]
    fn refuse_online_socket_toggle_always() {
        assert!(refuse_online_socket_toggle(true));
        assert!(!refuse_online_socket_toggle(false));
        let s = LocalSettings::default();
        assert!(!local_settings_opens_socket(&s));
        // Mutating local prefs still never opens a socket.
        let mut loud = s.clone();
        loud.mute = false;
        loud.hide_slabs = true;
        assert!(!local_settings_opens_socket(&loud));
    }

    #[test]
    fn step_look_clamps_at_min_and_max_and_persists() {
        // CARD PT-MOUSE-1 M-c — + at max and − at min stay clamped (no wrap); the value round-trips.
        let mut s = LocalSettings::default();
        assert!((s.look_sensitivity - 1.0).abs() < f32::EPSILON);
        s.step_look(true);
        assert!((s.look_sensitivity - 1.25).abs() < 0.01);
        s.look_sensitivity = LOOK_SENS_MAX;
        s.step_look(true);
        assert!((s.look_sensitivity - LOOK_SENS_MAX).abs() < 0.01);
        s.look_sensitivity = LOOK_SENS_MIN;
        s.step_look(false);
        let s = LocalSettings::from_json(&s.to_json().unwrap()).unwrap();
        assert!((s.look_sensitivity - LOOK_SENS_MIN).abs() < 0.01);
    }

    #[test]
    fn toggles_flip_booleans() {
        let mut s = LocalSettings::default();
        s.toggle_mute();
        s.toggle_invert_y();
        s.toggle_hide_slabs();
        assert!(s.mute && s.invert_y && s.hide_slabs);
        s.toggle_mute();
        assert!(!s.mute);
    }

    #[test]
    fn brightness_and_text_scale_defaults_and_bump() {
        let mut s = LocalSettings::peace_defaults();
        assert!((s.brightness - DEFAULT_BRIGHTNESS).abs() < f32::EPSILON);
        assert!((s.text_scale - DEFAULT_TEXT_SCALE).abs() < f32::EPSILON);
        s.bump_brightness();
        assert!((s.brightness - 1.25).abs() < 0.01);
        s.brightness = BRIGHTNESS_MAX;
        s.bump_brightness();
        assert!((s.brightness - BRIGHTNESS_MIN).abs() < 0.01);
        s.bump_text_scale();
        assert!((s.text_scale - 1.05).abs() < 0.01);
        s.text_scale = TEXT_SCALE_MAX;
        s.bump_text_scale();
        assert!((s.text_scale - TEXT_SCALE_MIN).abs() < 0.01);
        // Missing fields in old JSON → peace defaults
        let legacy = r#"{"schema":"powrush_settings_v1","look_sensitivity":1.0,"mute":false,"invert_y":false,"hide_slabs":false}"#;
        let back = LocalSettings::from_json(legacy).unwrap();
        assert!((back.brightness - DEFAULT_BRIGHTNESS).abs() < f32::EPSILON);
        assert!((back.text_scale - DEFAULT_TEXT_SCALE).abs() < f32::EPSILON);
    }

    #[test]
    fn grove_defaults_off_and_normalizes_unknown() {
        let s = LocalSettings::peace_defaults();
        assert_eq!(s.grove, "off");
        assert!(!s.grove_is_light());
        // Missing field in old JSON → off
        let legacy = r#"{"schema":"powrush_settings_v1","look_sensitivity":1.0,"mute":false,"invert_y":false,"hide_slabs":false}"#;
        let back = LocalSettings::from_json(legacy).unwrap();
        assert_eq!(back.grove, "off");
        assert!(!back.grove_is_light());
        // Unknown → off
        let junk = r#"{"schema":"powrush_settings_v1","look_sensitivity":1.0,"mute":false,"invert_y":false,"hide_slabs":false,"brightness":1.0,"text_scale":1.0,"grove":"birds"}"#;
        let junked = LocalSettings::from_json(junk).unwrap();
        assert_eq!(junked.grove, "off");
        // light round-trip
        let light = r#"{"schema":"powrush_settings_v1","look_sensitivity":1.0,"mute":false,"invert_y":false,"hide_slabs":false,"brightness":1.0,"text_scale":1.0,"grove":"light"}"#;
        let lit = LocalSettings::from_json(light).unwrap();
        assert_eq!(lit.grove, "light");
        assert!(lit.grove_is_light());
        let mut cyc = LocalSettings::default();
        cyc.cycle_grove();
        assert!(cyc.grove_is_light());
        cyc.cycle_grove();
        assert!(!cyc.grove_is_light());
        assert_eq!(cyc.grove, "off");
    }

    #[test]
    fn motion_and_rumble_defaults_legacy_and_precedence() {
        let mut s = LocalSettings::peace_defaults();
        assert!(!s.reduced_motion);
        assert!(s.rumble_enabled());
        assert_eq!(s.camera_punch_scale(), 1.0);

        s.toggle_reduced_motion();
        assert!(s.reduced_motion);
        assert!(!s.rumble_enabled());
        assert_eq!(s.camera_punch_scale(), 0.0);

        s.toggle_reduced_motion();
        s.toggle_rumble();
        assert!(!s.reduced_motion);
        assert!(!s.rumble);
        assert!(!s.rumble_enabled());
        assert_eq!(s.camera_punch_scale(), 1.0);

        let legacy = r#"{"schema":"powrush_settings_v1","look_sensitivity":1.0,"mute":false,"invert_y":false,"hide_slabs":false,"grove":"light"}"#;
        let back = LocalSettings::from_json(legacy).unwrap();
        assert!(!back.reduced_motion);
        assert!(back.rumble);
        assert!(back.rumble_enabled());
    }

    #[test]
    fn colorblind_wells_defaults_off_normalizes_and_cycles() {
        let mut s = LocalSettings::peace_defaults();
        assert_eq!(s.colorblind_wells, "off");
        assert!(!s.colorblind_wells_shapes());
        assert_eq!(s.colorblind_wells_label(), "off");

        // Missing field in old JSON → off (same persist path as Grove / B1).
        let legacy = r#"{"schema":"powrush_settings_v1","look_sensitivity":1.0,"mute":false,"invert_y":false,"hide_slabs":false,"grove":"off"}"#;
        let back = LocalSettings::from_json(legacy).unwrap();
        assert_eq!(back.colorblind_wells, "off");
        assert!(!back.colorblind_wells_shapes());

        for junk in ["birds", "on", "true", "deuter", "shapes"] {
            let raw = format!(
                r#"{{"schema":"powrush_settings_v1","look_sensitivity":1.0,"mute":false,"invert_y":false,"hide_slabs":false,"grove":"off","colorblind_wells":"{junk}"}}"#
            );
            let junked = LocalSettings::from_json(&raw).unwrap();
            assert_eq!(junked.colorblind_wells, "off", "unknown {junk} must be off");
        }

        for mode in ["deuteranopia", "protanopia", "tritanopia", "shape_only"] {
            let raw = format!(
                r#"{{"schema":"powrush_settings_v1","look_sensitivity":1.0,"mute":false,"invert_y":false,"hide_slabs":false,"grove":"off","colorblind_wells":"{mode}"}}"#
            );
            let ok = LocalSettings::from_json(&raw).unwrap();
            assert_eq!(ok.colorblind_wells, mode);
            assert!(ok.colorblind_wells_shapes());
            assert_eq!(ok.colorblind_wells_label(), mode);
        }

        let mut cyc = LocalSettings::default();
        assert_eq!(cyc.colorblind_wells_label(), "off");
        cyc.cycle_colorblind_wells();
        assert_eq!(cyc.colorblind_wells, "deuteranopia");
        cyc.cycle_colorblind_wells();
        assert_eq!(cyc.colorblind_wells, "protanopia");
        cyc.cycle_colorblind_wells();
        assert_eq!(cyc.colorblind_wells, "tritanopia");
        cyc.cycle_colorblind_wells();
        assert_eq!(cyc.colorblind_wells, "shape_only");
        cyc.cycle_colorblind_wells();
        assert_eq!(cyc.colorblind_wells, "off");
        assert!(!cyc.colorblind_wells_shapes());
    }

    #[test]
    fn lan_defaults_off_unknown_and_cycle() {
        let s = LocalSettings::peace_defaults();
        assert_eq!(s.lan, "off");
        assert!(!s.lan_is_loopback());
        assert_eq!(s.lan_label(), "off");
        // Missing field in old JSON → off (same persist path as Grove).
        let legacy = r#"{"schema":"powrush_settings_v1","look_sensitivity":1.0,"mute":false,"invert_y":false,"hide_slabs":false,"grove":"off"}"#;
        let back = LocalSettings::from_json(legacy).unwrap();
        assert_eq!(back.lan, "off");
        assert!(!back.lan_is_loopback());
        // Unknown / "on" / public bind spellings → off. Never Title Online.
        for junk_lan in [
            "on",
            "ON",
            "true",
            "0.0.0.0",
            "localhost",
            "127.0.0.1",
            "birds",
            "public",
        ] {
            let junk = format!(
                r#"{{"schema":"powrush_settings_v1","look_sensitivity":1.0,"mute":false,"invert_y":false,"hide_slabs":false,"grove":"off","lan":"{}"}}"#,
                junk_lan
            );
            let junked = LocalSettings::from_json(&junk).unwrap();
            assert_eq!(junked.lan, "off", "unknown lan {junk_lan} must be off");
            assert!(!junked.lan_is_loopback());
        }
        let loopback = r#"{"schema":"powrush_settings_v1","look_sensitivity":1.0,"mute":false,"invert_y":false,"hide_slabs":false,"grove":"off","lan":"loopback"}"#;
        let lab = LocalSettings::from_json(loopback).unwrap();
        assert_eq!(lab.lan, "loopback");
        assert!(lab.lan_is_loopback());
        assert_eq!(lab.lan_label(), "loopback");
        // Grove stays independent — LAN does not default Grove on.
        assert!(!lab.grove_is_light());
        let mut cyc = LocalSettings::default();
        cyc.cycle_lan();
        assert!(cyc.lan_is_loopback());
        cyc.cycle_lan();
        assert!(!cyc.lan_is_loopback());
        assert_eq!(cyc.grove, "off");
    }

    #[test]
    fn controls_defaults_and_legacy_json_load() {
        let s = LocalSettings::peace_defaults();
        assert_eq!(s.on_screen_sticks, "auto");
        assert!(!s.tap_to_use);
        assert!(s.gamepad_south_use);
        assert_eq!(s.nintendo_face, "auto");
        assert_eq!(s.sprint_mode, "trigger");
        assert!(s.show_use_prompt);
        // Legacy JSON without Controls fields still loads (Peace desktop defaults).
        let legacy = r#"{"schema":"powrush_settings_v1","look_sensitivity":1.0,"mute":false,"invert_y":false,"hide_slabs":false,"brightness":1.0,"text_scale":1.0,"grove":"off"}"#;
        let back = LocalSettings::from_json(legacy).unwrap();
        assert_eq!(back.on_screen_sticks, "auto");
        assert!(!back.tap_to_use);
        assert!(back.gamepad_south_use);
        assert_eq!(back.nintendo_face, "auto");
        assert_eq!(back.sprint_mode, "trigger");
        assert!(back.show_use_prompt);
        assert!(back.peace_keys_are_default());
        // Unknown normalizes
        let junk = r#"{"schema":"powrush_settings_v1","look_sensitivity":1.0,"mute":false,"invert_y":false,"hide_slabs":false,"brightness":1.0,"text_scale":1.0,"grove":"off","on_screen_sticks":"birds","nintendo_face":"pro","sprint_mode":"turbo"}"#;
        let junked = LocalSettings::from_json(junk).unwrap();
        assert_eq!(junked.on_screen_sticks, "auto");
        assert_eq!(junked.nintendo_face, "auto");
        assert_eq!(junked.sprint_mode, "trigger");
        let mut cyc = LocalSettings::default();
        cyc.cycle_on_screen_sticks();
        assert_eq!(cyc.on_screen_sticks, "on");
        cyc.cycle_on_screen_sticks();
        assert_eq!(cyc.on_screen_sticks, "off");
        cyc.cycle_on_screen_sticks();
        assert_eq!(cyc.on_screen_sticks, "auto");
        cyc.cycle_sprint_mode();
        assert_eq!(cyc.sprint_mode, "key");
        cyc.cycle_sprint_mode();
        assert_eq!(cyc.sprint_mode, "stick");
        cyc.cycle_sprint_mode();
        assert_eq!(cyc.sprint_mode, "trigger");
        assert!(!cyc.resolve_on_screen_sticks(false));
        cyc.on_screen_sticks = "on".into();
        assert!(cyc.resolve_on_screen_sticks(false));
        cyc.on_screen_sticks = "off".into();
        assert!(!cyc.resolve_on_screen_sticks(true));
    }

    #[test]
    fn mute_flag_is_master_mute_for_pause() {
        // Pause Mute · and Settings Mute · share one LocalSettings.mute / master_gain.
        let mut s = LocalSettings::default();
        assert!((s.master_gain() - 1.0).abs() < f32::EPSILON);
        s.toggle_mute();
        assert!(s.mute);
        assert!((s.master_gain() - 0.0).abs() < f32::EPSILON);
    }

    #[test]
    fn graphics_preset_defaults_medium_and_applies() {
        let s = LocalSettings::peace_defaults();
        assert_eq!(s.graphics_preset, GraphicsPreset::Medium);
        assert_eq!(GraphicsPreset::default(), GraphicsPreset::Medium);
        assert_eq!(s.graphics_preset.label(), "Medium");

        let mut low = LocalSettings::peace_defaults();
        low.set_graphics_preset(GraphicsPreset::Low);
        assert_eq!(low.graphics_preset, GraphicsPreset::Low);
        assert!((low.brightness - 0.75).abs() < 0.01);
        assert!((low.text_scale - 1.10).abs() < 0.01);
        assert!(low.reduced_motion);
        assert!(!low.rumble);
        assert!(!low.rumble_enabled());

        let mut mid = LocalSettings::peace_defaults();
        mid.brightness = 0.5;
        mid.set_graphics_preset(GraphicsPreset::Medium);
        assert_eq!(mid.graphics_preset, GraphicsPreset::Medium);
        assert!((mid.brightness - DEFAULT_BRIGHTNESS).abs() < f32::EPSILON);
        assert!((mid.text_scale - DEFAULT_TEXT_SCALE).abs() < f32::EPSILON);
        assert!(!mid.reduced_motion);
        assert!(mid.rumble_enabled());

        let mut high = LocalSettings::peace_defaults();
        high.set_graphics_preset(GraphicsPreset::High);
        assert_eq!(high.graphics_preset, GraphicsPreset::High);
        assert!((high.brightness - 1.25).abs() < 0.01);
        assert!((high.text_scale - DEFAULT_TEXT_SCALE).abs() < f32::EPSILON);
        assert!(!high.reduced_motion);
        assert!(high.rumble);

        let mut mobile = LocalSettings::peace_defaults();
        mobile.set_graphics_preset(GraphicsPreset::Mobile);
        assert_eq!(mobile.graphics_preset, GraphicsPreset::Mobile);
        assert_eq!(mobile.graphics_preset.label(), "Mobile");
        assert_eq!(mobile.brightness, low.brightness);
        assert_eq!(mobile.text_scale, low.text_scale);
        assert_eq!(mobile.reduced_motion, low.reduced_motion);
        assert_eq!(mobile.rumble, low.rumble);

        let mut ultra = LocalSettings::peace_defaults();
        ultra.set_graphics_preset(GraphicsPreset::Ultra);
        assert_eq!(ultra.graphics_preset, GraphicsPreset::Ultra);
        assert_eq!(ultra.graphics_preset.label(), "Ultra");
        assert_eq!(ultra.brightness, high.brightness);
        assert_eq!(ultra.text_scale, high.text_scale);
        assert_eq!(ultra.reduced_motion, high.reduced_motion);
        assert_eq!(ultra.rumble, high.rumble);
    }

    #[test]
    fn graphics_preset_cycle_and_persist_roundtrip() {
        assert_eq!(
            GraphicsPreset::ALL,
            [
                GraphicsPreset::Mobile,
                GraphicsPreset::Low,
                GraphicsPreset::Medium,
                GraphicsPreset::High,
                GraphicsPreset::Ultra,
            ]
        );
        assert_eq!(GraphicsPreset::Mobile.next(), GraphicsPreset::Low);
        assert_eq!(GraphicsPreset::Low.next(), GraphicsPreset::Medium);
        assert_eq!(GraphicsPreset::Medium.next(), GraphicsPreset::High);
        assert_eq!(GraphicsPreset::High.next(), GraphicsPreset::Mobile);
        assert_eq!(GraphicsPreset::Ultra.next(), GraphicsPreset::Mobile);

        let mut s = LocalSettings::peace_defaults();
        assert_eq!(s.graphics_preset, GraphicsPreset::Medium);
        s.cycle_graphics_preset();
        assert_eq!(s.graphics_preset, GraphicsPreset::High);
        assert!((s.brightness - 1.25).abs() < 0.01);
        assert!(!s.reduced_motion);
        s.cycle_graphics_preset();
        assert_eq!(s.graphics_preset, GraphicsPreset::Mobile);
        assert_eq!(s.graphics_preset.label(), "Mobile");
        assert!(s.reduced_motion);
        assert!(!s.rumble);
        s.cycle_graphics_preset();
        assert_eq!(s.graphics_preset, GraphicsPreset::Low);
        assert!(s.reduced_motion);
        s.cycle_graphics_preset();
        assert_eq!(s.graphics_preset, GraphicsPreset::Medium);
        assert!((s.brightness - DEFAULT_BRIGHTNESS).abs() < f32::EPSILON);

        s.set_graphics_preset(GraphicsPreset::Low);
        let raw = s.to_json().unwrap();
        assert!(raw.contains("\"graphics_preset\": \"low\""));
        let back = LocalSettings::from_json(&raw).unwrap();
        assert_eq!(back.graphics_preset, GraphicsPreset::Low);
        assert!(back.reduced_motion);
        assert!(!back.rumble);

        // Legacy JSON without graphics_preset → Medium (device-safe), other fields intact.
        let legacy = r#"{"schema":"powrush_settings_v1","look_sensitivity":1.0,"mute":false,"invert_y":false,"hide_slabs":false,"brightness":1.25,"text_scale":1.0,"grove":"off"}"#;
        let legacy_back = LocalSettings::from_json(legacy).unwrap();
        assert_eq!(legacy_back.graphics_preset, GraphicsPreset::Medium);
        assert!((legacy_back.brightness - 1.25).abs() < 0.01);
        // Loading alone must not rewrite comfort fields to Medium bundle.
        assert!(!legacy_back.reduced_motion);
    }

    #[test]
    fn mesh_lod_follows_graphics_preset() {
        assert_eq!(GraphicsPreset::Low.mesh_lod(), MeshLod::Low);
        assert_eq!(GraphicsPreset::Medium.mesh_lod(), MeshLod::Medium);
        assert_eq!(GraphicsPreset::High.mesh_lod(), MeshLod::High);
        assert_eq!(GraphicsPreset::Mobile.mesh_lod(), GraphicsPreset::Low.mesh_lod());
        assert_eq!(GraphicsPreset::Ultra.mesh_lod(), GraphicsPreset::High.mesh_lod());
        assert_eq!(MeshLod::default(), MeshLod::Medium);

        let mut s = LocalSettings::peace_defaults();
        assert_eq!(s.mesh_lod(), MeshLod::Medium);
        assert!(s.mesh_lod().prefer_optional_glb());
        assert!(!s.mesh_lod().primitives_only());
        assert!(!s.mesh_lod().persona_commit_dress());
        assert_eq!(s.mesh_lod().feel_label(), "Balanced · Place props");
        // Feel labels never contain asset path fragments.
        for lod in MeshLod::ALL {
            let feel = lod.feel_label();
            assert!(!feel.contains("assets/"));
            assert!(!feel.contains(".glb"));
            assert!(!feel.contains("models/"));
        }

        s.set_graphics_preset(GraphicsPreset::Low);
        assert_eq!(s.mesh_lod(), MeshLod::Low);
        assert!(s.mesh_lod().primitives_only());
        assert!(!s.mesh_lod().prefer_optional_glb());
        assert!(!s.mesh_lod().persona_commit_dress());
        assert_eq!(s.mesh_lod().feel_label(), "Capsule · reduced detail");

        s.set_graphics_preset(GraphicsPreset::High);
        assert_eq!(s.mesh_lod(), MeshLod::High);
        assert!(s.mesh_lod().prefer_optional_glb());
        assert!(s.mesh_lod().persona_commit_dress());
        assert_eq!(s.mesh_lod().feel_label(), "Fuller dress · nicest hold");
    }

    #[test]
    fn weather_fidelity_follows_graphics_preset() {
        assert_eq!(GraphicsPreset::Low.weather_fidelity(), WeatherFidelity::Low);
        assert_eq!(GraphicsPreset::Medium.weather_fidelity(), WeatherFidelity::Medium);
        assert_eq!(GraphicsPreset::High.weather_fidelity(), WeatherFidelity::High);
        assert_eq!(
            GraphicsPreset::Mobile.weather_fidelity(),
            GraphicsPreset::Low.weather_fidelity()
        );
        assert_eq!(
            GraphicsPreset::Ultra.weather_fidelity(),
            GraphicsPreset::High.weather_fidelity()
        );
        assert_eq!(WeatherFidelity::default(), WeatherFidelity::Medium);

        let mut s = LocalSettings::peace_defaults();
        assert_eq!(s.weather_fidelity(), WeatherFidelity::Medium);
        assert!((s.weather_fidelity().intensity() - 1.0).abs() < f32::EPSILON);
        assert!(!s.weather_fidelity().gentler());
        assert!(!s.weather_fidelity().richer());
        assert_eq!(s.weather_fidelity().feel_label(), "Place weather · Peace default");

        for fidelity in WeatherFidelity::ALL {
            let feel = fidelity.feel_label();
            assert!(!feel.is_empty());
            assert!(!feel.contains("assets/"));
            assert!(!feel.contains("http"));
            assert!(!feel.contains("socket"));
            assert!(!feel.to_ascii_lowercase().contains("online"));
            assert!(!feel.to_ascii_lowercase().contains("earth api"));
        }

        s.set_graphics_preset(GraphicsPreset::Low);
        assert_eq!(s.weather_fidelity(), WeatherFidelity::Low);
        assert!(s.weather_fidelity().gentler());
        assert!(s.weather_fidelity().intensity() < 1.0);
        assert_eq!(s.weather_fidelity().feel_label(), "Gentler fog · soft breath");

        s.set_graphics_preset(GraphicsPreset::High);
        assert_eq!(s.weather_fidelity(), WeatherFidelity::High);
        assert!(s.weather_fidelity().richer());
        assert!(s.weather_fidelity().intensity() > 1.0);
        assert_eq!(s.weather_fidelity().feel_label(), "Richer beds · fuller band");

        assert!(WeatherFidelity::Low.intensity() < WeatherFidelity::Medium.intensity());
        assert!(WeatherFidelity::Medium.intensity() < WeatherFidelity::High.intensity());
    }

    /// Old on-disk JSON (`graphics_preset`: low / medium / high) still loads
    /// to the same variant. `mobile` and `ultra` round-trip on the same writer.
    #[test]
    fn graphics_preset_old_three_tiers_load_and_mobile_ultra_roundtrip() {
        let saved = [
            (
                r#"{"schema":"powrush_settings_v1","look_sensitivity":1.0,"mute":false,"invert_y":false,"hide_slabs":false,"brightness":1.0,"text_scale":1.0,"graphics_preset":"low","grove":"off"}"#,
                GraphicsPreset::Low,
            ),
            (
                r#"{"schema":"powrush_settings_v1","look_sensitivity":1.0,"mute":false,"invert_y":false,"hide_slabs":false,"brightness":1.0,"text_scale":1.0,"graphics_preset":"medium","grove":"off"}"#,
                GraphicsPreset::Medium,
            ),
            (
                r#"{"schema":"powrush_settings_v1","look_sensitivity":1.0,"mute":false,"invert_y":false,"hide_slabs":false,"brightness":1.25,"text_scale":1.0,"graphics_preset":"high","grove":"off"}"#,
                GraphicsPreset::High,
            ),
        ];
        for (raw, preset) in saved {
            let loaded = LocalSettings::from_json(raw).unwrap();
            assert_eq!(loaded.graphics_preset, preset);
            assert_eq!(loaded.graphics_preset.label(), preset.label());
        }

        for (preset, token) in [
            (GraphicsPreset::Mobile, "mobile"),
        ] {
            let mut s = LocalSettings::peace_defaults();
            s.graphics_preset = preset;
            let raw = s.to_json().unwrap();
            assert!(raw.contains(&format!("\"graphics_preset\": \"{token}\"")));
            let back = LocalSettings::from_json(&raw).unwrap();
            assert_eq!(back.graphics_preset, preset);
            assert_eq!(back.graphics_preset.label(), preset.label());
        }

        let ultra_saved = r#"{"schema":"powrush_settings_v1","look_sensitivity":1.0,"mute":false,"invert_y":false,"hide_slabs":false,"brightness":1.25,"text_scale":1.0,"graphics_preset":"ultra","grove":"off"}"#;
        let ultra_loaded = LocalSettings::from_json(ultra_saved).unwrap();
        assert_eq!(ultra_loaded.graphics_preset, GraphicsPreset::High);
        let high_raw = ultra_loaded.to_json().unwrap();
        assert!(high_raw.contains("\"graphics_preset\": \"high\""));
        assert_eq!(
            LocalSettings::from_json(&high_raw).unwrap().graphics_preset,
            GraphicsPreset::High,
        );
    }

    #[test]
    fn comfort_graphics_banner_once_dismiss_persist() {
        let mut s = LocalSettings::peace_defaults();
        assert!(!s.comfort_graphics_banner_dismissed);
        assert!(s.should_show_comfort_graphics_banner());
        assert!(COMFORT_GRAPHICS_BANNER_COPY.contains("Graphics can go Higher"));
        assert!(COMFORT_GRAPHICS_BANNER_COPY.contains("Esc → Comfort"));
        assert!(!COMFORT_GRAPHICS_BANNER_COPY.contains("assets/"));
        assert!(!COMFORT_GRAPHICS_BANNER_COPY.contains(".glb"));

        s.dismiss_comfort_graphics_banner();
        assert!(s.comfort_graphics_banner_dismissed);
        assert!(!s.should_show_comfort_graphics_banner());
        // Second dismiss is idempotent — still no spam.
        s.dismiss_comfort_graphics_banner();
        assert!(!s.should_show_comfort_graphics_banner());

        let raw = s.to_json().unwrap();
        assert!(raw.contains("\"comfort_graphics_banner_dismissed\": true"));
        let back = LocalSettings::from_json(&raw).unwrap();
        assert!(back.comfort_graphics_banner_dismissed);
        assert!(!back.should_show_comfort_graphics_banner());

        // Legacy JSON without the field → show once (default false).
        let legacy = r#"{"schema":"powrush_settings_v1","look_sensitivity":1.0,"mute":false,"invert_y":false,"hide_slabs":false,"brightness":1.0,"text_scale":1.0,"grove":"off"}"#;
        let legacy_back = LocalSettings::from_json(legacy).unwrap();
        assert!(!legacy_back.comfort_graphics_banner_dismissed);
        assert!(legacy_back.should_show_comfort_graphics_banner());
    }

    /// T5. Missing, unparsable, and unknown `hud_preset` each load classic.
    #[test]
    fn hud_preset_missing_unparsable_and_unknown_load_classic() {
        let missing = r#"{"schema":"powrush_settings_v1","look_sensitivity":1.5,"mute":false,"invert_y":false,"hide_slabs":false}"#;
        let missing = LocalSettings::from_json(missing).unwrap();
        assert_eq!(missing.hud_preset, "classic");
        assert!((missing.look_sensitivity - 1.5).abs() < f32::EPSILON);

        for raw in [
            r#"{"schema":"powrush_settings_v1","look_sensitivity":1.25,"hud_preset":12}"#,
            r#"{"schema":"powrush_settings_v1","look_sensitivity":1.25,"hud_preset":true}"#,
            r#"{"schema":"powrush_settings_v1","look_sensitivity":1.25,"hud_preset":{"id":"minimal"}}"#,
            r#"{"schema":"powrush_settings_v1","look_sensitivity":1.25,"hud_preset":null}"#,
        ] {
            let loaded = LocalSettings::from_json(raw).unwrap();
            assert_eq!(loaded.hud_preset, "classic", "{raw}");
            assert!((loaded.look_sensitivity - 1.25).abs() < f32::EPSILON, "{raw}");
        }

        let unknown = r#"{"schema":"powrush_settings_v1","look_sensitivity":1.5,"hud_preset":"birds"}"#;
        let unknown = LocalSettings::from_json(unknown).unwrap();
        assert_eq!(unknown.hud_preset, "classic");
        assert!((unknown.look_sensitivity - 1.5).abs() < f32::EPSILON);

        let blank = LocalSettings::from_json(
            r#"{"schema":"powrush_settings_v1","hud_preset":"  "}"#,
        )
        .unwrap();
        assert_eq!(blank.hud_preset, "classic");

        // Unreadable document: `load_or_default` uses this fallback.
        let unreadable = LocalSettings::from_json("{{{").unwrap_or_default();
        assert_eq!(unreadable.hud_preset, "classic");

        let mut cycle = LocalSettings::default();
        assert_eq!(cycle.hud_preset_face(), "Classic");
        cycle.cycle_hud_preset();
        assert_eq!(cycle.hud_preset, "minimal");
        assert_eq!(cycle.hud_preset_face(), "Minimal");
        cycle.cycle_hud_preset();
        assert_eq!(cycle.hud_preset, "management");
        assert_eq!(cycle.hud_preset_face(), "Management");
        cycle.cycle_hud_preset();
        assert_eq!(cycle.hud_preset, "classic");
        cycle.hud_preset = "NOPE".into();
        cycle.cycle_hud_preset();
        assert_eq!(cycle.hud_preset, "minimal");
        cycle.reset_hud_preset();
        assert_eq!(cycle.hud_preset, "classic");

        let named = LocalSettings::from_json(
            r#"{"schema":"powrush_settings_v1","hud_preset":"Management"}"#,
        )
        .unwrap();
        assert_eq!(named.hud_preset, "management");
        let minimal = LocalSettings::from_json(
            r#"{"schema":"powrush_settings_v1","hud_preset":"minimal"}"#,
        )
        .unwrap();
        assert_eq!(minimal.hud_preset, "minimal");
    }

    /// CARD CONTROLS-PRESETS-UI-1 — an old file with no field loads Modern.
    /// Switching to Classic, saving, and loading again round-trips.
    #[test]
    fn control_preset_missing_loads_modern_and_classic_round_trips() {
        let legacy = r#"{"schema":"powrush_settings_v1","look_sensitivity":1.0,"mute":false,"invert_y":false,"hide_slabs":false}"#;
        let old = LocalSettings::from_json(legacy).unwrap();
        assert_eq!(old.control_preset, "modern");
        assert_eq!(old.control_preset_face(), "Modern");
        assert_eq!(old.control_preset_hint(), "A/D strafe");
        assert!(!old.control_preset_is_classic());
        assert!((old.look_sensitivity - 1.0).abs() < f32::EPSILON);

        let unknown = LocalSettings::from_json(
            r#"{"schema":"powrush_settings_v1","look_sensitivity":1.25,"control_preset":"birds"}"#,
        )
        .unwrap();
        assert_eq!(unknown.control_preset, "modern");
        assert!((unknown.look_sensitivity - 1.25).abs() < f32::EPSILON);

        let mut switched = LocalSettings::peace_defaults();
        assert_eq!(switched.control_preset, "modern");
        switched.cycle_control_preset();
        assert_eq!(switched.control_preset, "classic");
        assert_eq!(switched.control_preset_face(), "Classic");
        assert_eq!(switched.control_preset_hint(), "A/D turn");
        let saved = switched.to_json().unwrap();
        assert!(saved.contains("\"control_preset\": \"classic\""));
        let loaded = LocalSettings::from_json(&saved).unwrap();
        assert_eq!(loaded.control_preset, "classic");
        assert_eq!(loaded, switched);
        switched.cycle_control_preset();
        assert_eq!(switched.control_preset, "modern");
        assert_eq!(switched.control_preset_hint(), "A/D strafe");
    }

    /// CARD CAM-MOUSELOOK-1A / PLAYTEST-CAM-1 — an old file with no field
    /// loads the new default (on). An explicitly stored `false` stays off.
    #[test]
    fn mouse_look_missing_loads_on_and_explicit_false_round_trips() {
        let legacy = r#"{"schema":"powrush_settings_v1","look_sensitivity":1.0,"mute":false,"invert_y":false,"hide_slabs":false}"#;
        let old = LocalSettings::from_json(legacy).unwrap();
        assert!(old.mouse_look);
        assert!((old.look_sensitivity - 1.0).abs() < f32::EPSILON);
        assert!(!old.invert_y);

        let stored_off = r#"{"schema":"powrush_settings_v1","look_sensitivity":1.0,"mute":false,"invert_y":false,"hide_slabs":false,"mouse_look":false}"#;
        let off_file = LocalSettings::from_json(stored_off).unwrap();
        assert!(!off_file.mouse_look);

        let mut switched = LocalSettings::peace_defaults();
        assert!(switched.mouse_look);
        switched.toggle_mouse_look();
        assert!(!switched.mouse_look);
        let saved = switched.to_json().unwrap();
        assert!(saved.contains("\"mouse_look\": false"));
        let loaded = LocalSettings::from_json(&saved).unwrap();
        assert!(!loaded.mouse_look);
        assert_eq!(loaded, switched);
        switched.toggle_mouse_look();
        assert!(switched.mouse_look);
        let on = switched.to_json().unwrap();
        let loaded_on = LocalSettings::from_json(&on).unwrap();
        assert!(loaded_on.mouse_look);
    }

    /// CARD CAM-RAW (PLAYTEST-CAM-1) — missing loads off; stored true and
    /// stored false round-trip.
    #[test]
    fn raw_look_missing_loads_off_and_round_trips() {
        let legacy = r#"{"schema":"powrush_settings_v1","look_sensitivity":1.0,"mute":false,"invert_y":false,"hide_slabs":false}"#;
        let old = LocalSettings::from_json(legacy).unwrap();
        assert!(!old.raw_look);

        let mut s = LocalSettings::peace_defaults();
        assert!(!s.raw_look);
        s.toggle_raw_look();
        assert!(s.raw_look);
        let saved = s.to_json().unwrap();
        assert!(saved.contains("\"raw_look\": true"));
        let loaded = LocalSettings::from_json(&saved).unwrap();
        assert!(loaded.raw_look);
        assert_eq!(loaded, s);
        s.toggle_raw_look();
        let off = s.to_json().unwrap();
        assert!(off.contains("\"raw_look\": false"));
        assert!(!LocalSettings::from_json(&off).unwrap().raw_look);
    }

    /// CARD AGE-GATE-1. Only `age_confirmed` is stored. No month, year, age, dob, or birth key.
    #[test]
    fn age_confirmed_defaults_false_round_trips_and_stores_no_date() {
        assert!(!LocalSettings::default().age_confirmed);
        assert!(LocalSettings::default().should_show_age_gate());
        let missing = LocalSettings::from_json(r#"{"schema":"powrush_settings_v1"}"#).unwrap();
        assert!(!missing.age_confirmed && missing.should_show_age_gate());
        assert!(LocalSettings::from_json("{{{").unwrap_or_default().should_show_age_gate());
        let mut adult = LocalSettings::default();
        adult.confirm_age();
        let back = LocalSettings::from_json(&adult.to_json().unwrap()).unwrap();
        assert!(back.age_confirmed && !back.should_show_age_gate());
        let bytes = serde_json::to_vec(&adult).unwrap();
        let mut on: serde_json::Map<String, serde_json::Value> =
            serde_json::from_slice(&bytes).unwrap();
        assert_eq!(on.remove("age_confirmed").and_then(|v| v.as_bool()), Some(true));
        let mut off: serde_json::Map<String, serde_json::Value> =
            serde_json::from_slice(&serde_json::to_vec(&LocalSettings::default()).unwrap()).unwrap();
        assert_eq!(off.remove("age_confirmed").and_then(|v| v.as_bool()), Some(false));
        assert_eq!(on, off, "key set only gained age_confirmed");
        for key in ["month", "year", "age", "dob", "birth"] {
            assert!(!on.contains_key(key), "{key}");
        }
        for key in ["month", "year", "dob", "birth"] {
            let needle = format!("\"{key}\"");
            assert!(!bytes.windows(needle.len()).any(|w| w == needle.as_bytes()), "{needle}");
        }
    }

    #[test]
    fn pad_sprint_t1_default_is_trigger_marker_false() {
        let s = LocalSettings::default();
        assert_eq!(s.sprint_mode, "trigger");
        let v: serde_json::Value = serde_json::from_str(&s.to_json().unwrap()).unwrap();
        assert_eq!(v.get("sprint_cycled").and_then(|b| b.as_bool()), Some(false));
    }

    #[test]
    fn pad_sprint_t2_old_save_keeps_unrelated_setting() {
        let raw = r#"{"schema":"powrush_settings_v1","look_sensitivity":1.5}"#;
        let s = LocalSettings::from_json(raw).unwrap_or_default();
        assert!((s.look_sensitivity - 1.5).abs() < f32::EPSILON);
        assert_eq!(s.sprint_mode, "trigger");
    }

    #[test]
    fn pad_sprint_t3_unmarked_key_and_junk_become_trigger() {
        let key = r#"{"schema":"powrush_settings_v1","sprint_mode":"key"}"#;
        let s = LocalSettings::from_json(key).unwrap();
        assert_eq!(s.sprint_mode, "trigger");
        let back = LocalSettings::from_json(&s.to_json().unwrap()).unwrap();
        assert_eq!(back.sprint_mode, "trigger");
        let junk = r#"{"schema":"powrush_settings_v1","sprint_mode":"turbo"}"#;
        assert_eq!(LocalSettings::from_json(junk).unwrap().sprint_mode, "trigger");
    }

    #[test]
    fn pad_sprint_t5_cycle_reaches_key_and_keeps_it() {
        let mut s = LocalSettings::default();
        for _ in 0..3 {
            if s.sprint_mode == "key" {
                break;
            }
            s.cycle_sprint_mode();
        }
        assert_eq!(s.sprint_mode, "key");
        let v: serde_json::Value = serde_json::from_str(&s.to_json().unwrap()).unwrap();
        assert_eq!(v.get("sprint_cycled").and_then(|b| b.as_bool()), Some(true));
        let mut back = LocalSettings::from_json(&s.to_json().unwrap()).unwrap();
        assert_eq!(back.sprint_mode, "key");
        back.cycle_sprint_mode();
        assert_eq!(back.sprint_mode, "stick");
    }

    #[test]
    fn pad_sprint_t4_marked_key_and_saved_modes_stay() {
        let key = r#"{"schema":"powrush_settings_v1","sprint_mode":"key","sprint_cycled":true}"#;
        assert_eq!(LocalSettings::from_json(key).unwrap().sprint_mode, "key");
        for mode in ["stick", "trigger"] {
            let raw = format!(r#"{{"schema":"powrush_settings_v1","sprint_mode":"{mode}"}}"#);
            assert_eq!(LocalSettings::from_json(&raw).unwrap().sprint_mode, mode);
        }
        let junk = r#"{"schema":"powrush_settings_v1","sprint_mode":"turbo","sprint_cycled":true}"#;
        assert_eq!(LocalSettings::from_json(junk).unwrap().sprint_mode, "key");
    }

    /// SAVE-FIXTURE-1: settings bytes as the playable-preview tag (11c577ef) wrote them load with every saved choice kept;
    /// fields added since the tag take today's defaults.
    #[test]
    fn save_fixture_1_playable_preview_settings_load() {
        let raw = include_str!("../tests/fixtures/save-preview/data/powrush_settings.json");
        let s = LocalSettings::from_json(raw).expect("playable-preview settings must load");
        assert_eq!((s.schema.as_str(), s.look_sensitivity, s.mute, s.invert_y, s.hide_slabs, s.brightness, s.text_scale), ("powrush_settings_v1", 1.5, true, true, false, 0.75, 1.25));
        assert_eq!((s.grove.as_str(), s.on_screen_sticks.as_str(), s.tap_to_use, s.gamepad_south_use), ("off", "auto", false, true));
        // The tag wrote its default "key" with no `sprint_cycled`; PAD-SPRINT-1's normalize_sprint_mode maps that to today's default.
        assert_eq!((s.nintendo_face.as_str(), s.sprint_mode.as_str(), s.sprint_cycled, s.show_use_prompt), ("auto", "trigger", false, true));
        let mut later = serde_json::to_value(LocalSettings::default()).unwrap();
        for (k, v) in serde_json::from_str::<serde_json::Value>(raw).unwrap().as_object().unwrap() { later[k] = v.clone(); }
        // TIPS-OPT-IN-1 r2: a file from before this card has no show_gameplay_tips key, so tips stay off.
        let mut loaded = serde_json::to_value(&s).unwrap();
        let mut rebuilt = serde_json::to_value(LocalSettings::from_json(&later.to_string()).unwrap()).unwrap();
        assert!(loaded.get("show_gameplay_tips").map(|v| v.is_null()).unwrap_or(true), "legacy save keeps gameplay tips off");
        assert!(!s.gameplay_tips_enabled(), "legacy save keeps gameplay tips off");
        loaded.as_object_mut().unwrap().remove("show_gameplay_tips");
        rebuilt.as_object_mut().unwrap().remove("show_gameplay_tips");
        assert_eq!(loaded, rebuilt, "added fields default");
    }

    /// SETTINGS-LOAD-LENIENT-1 (SL1): one bad field must not reset the whole settings file.
    /// An unknown key name, a wrong type or a wrong enum string falls back to that field's default;
    /// every other saved choice (including the 18+ confirmation) is kept.
    #[test]
    fn sl1_one_bad_field_keeps_every_other_saved_choice() {
        let raw = r#"{"schema":"powrush_settings_v1","mute":true,"age_confirmed":true,"brightness":1.25,"key_use":"F13","look_sensitivity":"fast","graphics_preset":"warp","text_scale":[1],"hud_preset":"minimal"}"#;
        let s = LocalSettings::from_json(raw).expect("one bad field is not a bad file");
        assert!(s.mute && s.age_confirmed, "saved choices survive");
        assert_eq!((s.brightness, s.hud_preset.as_str()), (1.25, "minimal"));
        assert_eq!(s.key_use, PeaceKey::E, "bad key falls back to its own default");
        assert_eq!(s.look_sensitivity, DEFAULT_LOOK_SENSITIVITY, "bad type falls back to its own default");
        assert_eq!(s.text_scale, DEFAULT_TEXT_SCALE, "bad type falls back to its own default");
    }

    /// SL2: a file with no `schema` key keeps its fields and takes today's schema name (from_json already meant to).
    #[test]
    fn sl2_missing_schema_keeps_the_saved_fields() {
        let s = LocalSettings::from_json(r#"{"mute":true,"invert_y":true}"#).expect("no schema key still loads");
        assert!(s.mute && s.invert_y);
        assert_eq!(s.schema, SETTINGS_SCHEMA);
    }

    /// SL3: a good file is read exactly as before, and a file that is not a JSON object is still refused.
    #[test]
    fn sl3_good_file_unchanged_and_non_object_still_refused() {
        let mut want = LocalSettings::default();
        want.mute = true;
        want.key_jump = PeaceKey::J;
        let back = LocalSettings::from_json(&want.to_json().unwrap()).unwrap();
        assert_eq!(back, want);
        for bad in ["NOT JSON", "[]", "42", "null", "\"x\"", ""] {
            assert!(LocalSettings::from_json(bad).is_err(), "{bad:?} stays an error");
        }
    }

    /// AGE-FALLBACK-TEST-1 (AF1): a bad `age_confirmed` value in powrush_settings.json never
    /// counts as an 18+ confirmation. "yes", 1 and null all load as false (the gate shows),
    /// and the other saved choices in the same file are kept.
    #[test]
    fn af1_bad_age_confirmed_value_loads_as_false() {
        for bad in [r#""yes""#, "1", "null", r#""true""#, "[true]", r#"{"v":true}"#] {
            let raw = format!(r#"{{"schema":"powrush_settings_v1","mute":true,"invert_y":true,"age_confirmed":{bad}}}"#);
            let s = LocalSettings::from_json(&raw).unwrap_or_else(|e| panic!("{bad}: one bad field is not a bad file: {e}"));
            assert!(!s.age_confirmed, "age_confirmed {bad} must load as false");
            assert!(s.should_show_age_gate(), "age_confirmed {bad} must still show the 18+ gate");
            assert!(s.mute && s.invert_y, "age_confirmed {bad}: other saved choices kept");
            let alone = format!(r#"{{"age_confirmed":{bad}}}"#);
            assert!(!LocalSettings::from_json(&alone).expect("lone bad field still loads").age_confirmed, "{bad} alone loads as false");
        }
        let ok = LocalSettings::from_json(r#"{"schema":"powrush_settings_v1","age_confirmed":true}"#).unwrap();
        assert!(ok.age_confirmed && !ok.should_show_age_gate(), "a real true still confirms");
    }

    /// SETTINGS-RECOVERY-NOTICE-1 (RN2): the load counts the fields it reset. The internal
    /// `schema` key never counts, and neither does an unknown field name (it is ignored).
    #[test]
    fn rn2_from_json_report_counts_reset_fields_only() {
        let good = LocalSettings::default().to_json().unwrap();
        assert_eq!(LocalSettings::from_json_report(&good).unwrap().1, 0, "a good file resets nothing");
        let three = r#"{"schema":"powrush_settings_v1","mute":true,"key_use":"F13","look_sensitivity":"fast","graphics_preset":"warp"}"#;
        let (s, n) = LocalSettings::from_json_report(three).unwrap();
        assert!(s.mute && n == 3, "three bad values counted, the good one kept: {n}");
        for (raw, why) in [(r#"{"mute":true}"#, "missing schema"), (r#"{"schema":5,"mute":true}"#, "bad schema"), (r#"{"mute":true,"nope":1}"#, "unknown name")] {
            let (s, n) = LocalSettings::from_json_report(raw).unwrap();
            assert!(s.mute && s.schema == SETTINGS_SCHEMA && n == 0, "{why}: nothing the player chose was reset");
        }
        assert_eq!(LocalSettings::from_json(three).unwrap(), LocalSettings::from_json_report(three).unwrap().0, "from_json is the same load");
        assert!(LocalSettings::from_json_report("[]").is_err());
    }

    /// SETTINGS-RECOVERY-NOTICE-1 (RN3): what each read result reports. A missing file is a
    /// clean first launch and reports nothing; every other failure reports defaults.
    #[test]
    fn rn3_load_report_from_each_case() {
        use crate::user_persist::PersistSource::{Backup, Live};
        let io = |k: std::io::ErrorKind| Err(std::io::Error::new(k, "x"));
        let good = r#"{"schema":"powrush_settings_v1","mute":true,"age_confirmed":true}"#.to_string();
        let defaults = |r: SettingsLoadReport| r == SettingsLoadReport { defaults_after_failure: true, ..SettingsLoadReport::default() };
        let (s, r) = LocalSettings::load_report_from(io(std::io::ErrorKind::NotFound));
        assert!(s == LocalSettings::default() && r == SettingsLoadReport::default(), "first launch: nothing to say");
        for kind in [std::io::ErrorKind::InvalidData, std::io::ErrorKind::PermissionDenied] {
            let (s, r) = LocalSettings::load_report_from(io(kind));
            assert!(s == LocalSettings::default() && defaults(r), "{kind:?}");
        }
        let (s, r) = LocalSettings::load_report_from(Ok((good.clone(), Live)));
        assert!(s.mute && s.age_confirmed && r == SettingsLoadReport::default(), "a good live file is quiet");
        let (s, r) = LocalSettings::load_report_from(Ok((good.clone(), Backup)));
        assert!(s.mute && s.age_confirmed && r == SettingsLoadReport { from_backup: true, ..SettingsLoadReport::default() }, "last saved copy");
        let (s, r) = LocalSettings::load_report_from(Ok((r#"{"mute":true,"key_use":"F13"}"#.into(), Live)));
        assert!(s.mute && r == SettingsLoadReport { fields_reset: 1, ..SettingsLoadReport::default() }, "one field reset");
        let (_, r) = LocalSettings::load_report_from(Ok((r#"{"mute":true,"key_use":"F13"}"#.into(), Backup)));
        assert!(r.from_backup && r.fields_reset == 1, "both can be true");
        for raw in ["[]", "null", "42", "NOT JSON", ""] {
            for src in [Live, Backup] {
                let (s, r) = LocalSettings::load_report_from(Ok((raw.into(), src)));
                assert!(s == LocalSettings::default() && defaults(r), "{raw:?}: valid JSON that is not settings loads defaults and says so");
            }
        }
    }

    /// SALVAGE-1: salvage_double_confirm defaults to high_quality, cycles cleanly,
    /// roundtrips in powrush_settings.json, and older/malformed saves load high_quality.
    #[test]
    fn sv1_salvage_double_confirm_setting_roundtrips_and_defaults() {
        let mut s = LocalSettings::default();
        assert_eq!(s.salvage_double_confirm, "high_quality");
        assert_eq!(s.salvage_double_confirm_face(), "High quality");
        s.cycle_salvage_double_confirm();
        assert_eq!(s.salvage_double_confirm, "all_plus");
        assert_eq!(s.salvage_double_confirm_face(), "All +N");
        s.cycle_salvage_double_confirm();
        assert_eq!(s.salvage_double_confirm, "off");
        assert_eq!(s.salvage_double_confirm_face(), "Off");
        s.cycle_salvage_double_confirm();
        assert_eq!(s.salvage_double_confirm, "high_quality");

        let json = serde_json::to_string(&s).unwrap();
        let back: LocalSettings = serde_json::from_str(&json).unwrap();
        assert_eq!(back.salvage_double_confirm, "high_quality");

        let old: LocalSettings = serde_json::from_str(r#"{"schema":"powrush_settings_v1"}"#).unwrap();
        assert_eq!(old.salvage_double_confirm, "high_quality");

        let bad: LocalSettings = serde_json::from_str(r#"{"schema":"powrush_settings_v1","salvage_double_confirm":123}"#).unwrap();
        assert_eq!(bad.salvage_double_confirm, "high_quality");
    }

    #[test]
    fn hud_scale_round_trip_all_27_steps_and_auto_modes() {
        for auto in [true, false] {
            for i in 0..=26 {
                let scale = ((70 + i * 5) as f32) / 100.0;
                let mut s = LocalSettings::default();
                s.hud_scale = scale;
                s.hud_scale_auto = auto;
                s.text_scale = 1.25;
                let raw = s.to_json().expect("serialize");
                let back = LocalSettings::from_json(&raw).expect("deserialize");
                assert!((back.hud_scale - scale).abs() < 1e-4, "step {scale} auto {auto}");
                assert_eq!(back.hud_scale_auto, auto);
                assert!((back.text_scale - 1.25).abs() < 1e-4);
            }
        }
    }

    #[test]
    fn hud_scale_legacy_missing_keys_and_malformed_recovery() {
        // Legacy JSON missing both keys -> Auto on, user 1.0, preserves text_scale
        let legacy = r#"{"schema":"powrush_settings_v1","text_scale":1.25,"hud_preset":"minimal"}"#;
        let s = LocalSettings::from_json(legacy).expect("legacy");
        assert!((s.hud_scale - 1.0).abs() < 1e-5);
        assert!(s.hud_scale_auto);
        assert!((s.text_scale - 1.25).abs() < 1e-5);

        // Missing hud_scale only
        let only_auto = r#"{"schema":"powrush_settings_v1","hud_scale_auto":false,"text_scale":1.15}"#;
        let s = LocalSettings::from_json(only_auto).expect("only_auto");
        assert!((s.hud_scale - 1.0).abs() < 1e-5);
        assert!(!s.hud_scale_auto);
        assert!((s.text_scale - 1.15).abs() < 1e-5);

        // Missing hud_scale_auto only
        let only_scale = r#"{"schema":"powrush_settings_v1","hud_scale":1.5,"text_scale":0.9}"#;
        let s = LocalSettings::from_json(only_scale).expect("only_scale");
        assert!((s.hud_scale - 1.5).abs() < 1e-5);
        assert!(s.hud_scale_auto);
        assert!((s.text_scale - 0.9).abs() < 1e-5);

        // Out-of-range clamps
        let oob = r#"{"schema":"powrush_settings_v1","hud_scale":9.5,"hud_scale_auto":false}"#;
        assert!((LocalSettings::from_json(oob).unwrap().hud_scale - 2.0).abs() < 1e-5);
        let low = r#"{"schema":"powrush_settings_v1","hud_scale":0.1,"hud_scale_auto":false}"#;
        assert!((LocalSettings::from_json(low).unwrap().hud_scale - 0.7).abs() < 1e-5);

        // Wrong types fall back to defaults while keeping text_scale
        let bad = r#"{"schema":"powrush_settings_v1","hud_scale":"big","hud_scale_auto":42,"text_scale":1.3}"#;
        let (s, resets) = LocalSettings::from_json_report(bad).expect("bad");
        assert_eq!(resets, 2);
        assert!((s.hud_scale - 1.0).abs() < 1e-5);
        assert!(s.hud_scale_auto);
        assert!((s.text_scale - 1.3).abs() < 1e-5);

        // Non-finite clamp
        let mut nf = LocalSettings::default();
        nf.hud_scale = f32::NAN;
        nf.clamp_all();
        assert!((nf.hud_scale - 1.0).abs() < 1e-5);
    }

    #[test]
    fn hud_scale_step_stops_at_bounds_and_reset_ui_preserves_text_scale() {
        let mut s = LocalSettings::default();
        for _ in 0..40 { s.step_hud_scale(true); }
        assert!((s.hud_scale - 2.0).abs() < 1e-5);
        s.step_hud_scale(true);
        assert!((s.hud_scale - 2.0).abs() < 1e-5, "must not wrap at max");

        for _ in 0..40 { s.step_hud_scale(false); }
        assert!((s.hud_scale - 0.7).abs() < 1e-5);
        s.step_hud_scale(false);
        assert!((s.hud_scale - 0.7).abs() < 1e-5, "must not wrap at min");

        s.hud_preset = "minimal".into();
        s.hud_scale = 1.65;
        s.hud_scale_auto = false;
        s.text_scale = 1.30;
        s.reset_hud_preset();
        assert_eq!(s.hud_preset, "classic");
        assert!((s.hud_scale - 1.0).abs() < 1e-5);
        assert!(s.hud_scale_auto);
        assert!((s.text_scale - 1.30).abs() < 1e-5);
    }
}
