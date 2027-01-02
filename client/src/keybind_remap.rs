//! KEYBIND-REMAP-1 — regal Keybinds panel with live, persisted key remapping.
//!
//! Design doc: serves docs/GDD.md section 6 (Inventory / UI) and the modern-UI direction in
//! docs/UI_AND_VFX_DIRECTION.md (Core UI Principles: accessibility + readable overlays), plus the
//! Phase B card list in docs/design/WORLD_BIOMES_INSTANCES_AND_WARS.md. docs/INPUT_CANON.md stays the
//! bind canon: defaults are unchanged 1:1, Esc stays pause, no new verbs.
//!
//! - [`KeybindMap`] is the typed action-to-key registry. The ten Peace actions (move, jump, sprint,
//!   Use, Inventory, hide guidance, allocate) mirror the existing persisted `key_*` settings fields,
//!   so the Controls tab and this panel always agree and the existing Peace remap layer routes them.
//! - Ability slots 1-4, Combine (5), Salvage (6), Bandage (B) and the Keybinds toggle (O) are routed
//!   live by [`route_extended_keys`] in `PreUpdate`, after the Peace remap: each action's canonical
//!   key carries the state of its bound physical key, so every existing reader keeps working.
//! - Extended binds persist in `powrush_settings.json` under an optional `keybinds` object. The
//!   shared settings writer rewrites the file from known fields, so the object is re-merged after
//!   every settings write; legacy files without it load the defaults.
//! - Rebinding onto a key another listed action holds swaps the two. Esc cancels a capture, and Esc
//!   closes the panel, without opening pause. Reset Defaults restores every default.

use std::collections::{BTreeMap, HashSet};

use bevy::input::keyboard::KeyboardInput;
use bevy::input::ButtonState;
use bevy::prelude::*;
use bevy::ui::Pressed;
use serde::{Deserialize, Serialize};
use shared::local_settings::{LocalSettings, PeaceKey, SETTINGS_PATH};

use crate::human_inventory::SatchelLegend;
use crate::input::PeaceRemapSet;
use crate::local_settings::LocalSettingsState;
use crate::soft_play_bindings::peace_key_code;
use crate::title_screen::{HouseLabel, LaunchDoor, PersonaCreatorState};
use crate::ui_above_world::LIVED_UI_Z_PAUSE;
use crate::ui_kit;

// --- Palette: obsidian / slate with gold and royal-purple trim (never brown / beige / mud). --------
const PANEL_BG: Color = Color::srgb(0.045, 0.035, 0.075);
const ROW_BG: Color = Color::srgb(0.075, 0.07, 0.115);
const BADGE_BG: Color = Color::srgb(0.12, 0.11, 0.19);
const BADGE_CHANGED_BG: Color = Color::srgb(0.26, 0.13, 0.40);
const LISTEN_BG: Color = Color::srgb(0.40, 0.20, 0.62);
const BTN_BG: Color = Color::srgb(0.19, 0.08, 0.30);
const PURPLE_TRIM: Color = Color::srgb(0.55, 0.36, 0.86);
const NOTICE: Color = Color::srgb(0.90, 0.82, 0.62);
const SWAPPED: Color = Color::srgb(0.55, 0.92, 0.62);

/// JSON object key inside `powrush_settings.json` holding the extended binds.
pub const KEYBINDS_FIELD: &str = "keybinds";
/// Default hotkey that opens and closes the Keybinds panel (O had no live reader).
pub const TOGGLE_DEFAULT: KeyCode = KeyCode::KeyO;

/// Every action the Keybinds panel lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KeybindAction {
    MoveForward,
    MoveBack,
    MoveLeft,
    MoveRight,
    Jump,
    Sprint,
    Interact,
    Inventory,
    HideGuidance,
    Allocate,
    Ability1,
    Ability2,
    Ability3,
    Ability4,
    Combine,
    Salvage,
    Bandage,
    ToggleKeybinds,
}

/// Panel categories, in display order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeybindCategory {
    Movement,
    Interaction,
    Combat,
    Inventory,
    Panels,
}

impl KeybindCategory {
    pub const ALL: [Self; 5] = [
        Self::Movement,
        Self::Interaction,
        Self::Combat,
        Self::Inventory,
        Self::Panels,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Movement => "MOVEMENT",
            Self::Interaction => "INTERACTION",
            Self::Combat => "COMBAT",
            Self::Inventory => "INVENTORY",
            Self::Panels => "PANELS",
        }
    }
}

impl KeybindAction {
    /// Display order.
    pub const ALL: [Self; 18] = [
        Self::MoveForward,
        Self::MoveBack,
        Self::MoveLeft,
        Self::MoveRight,
        Self::Jump,
        Self::Sprint,
        Self::Interact,
        Self::HideGuidance,
        Self::Allocate,
        Self::Ability1,
        Self::Ability2,
        Self::Ability3,
        Self::Ability4,
        Self::Inventory,
        Self::Combine,
        Self::Salvage,
        Self::Bandage,
        Self::ToggleKeybinds,
    ];

    /// Actions routed by this module (the others are the persisted Peace actions).
    pub const EXTENDED: [Self; 8] = [
        Self::Ability1,
        Self::Ability2,
        Self::Ability3,
        Self::Ability4,
        Self::Combine,
        Self::Salvage,
        Self::Bandage,
        Self::ToggleKeybinds,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::MoveForward => "Move Forward",
            Self::MoveBack => "Move Back",
            Self::MoveLeft => "Move Left",
            Self::MoveRight => "Move Right",
            Self::Jump => "Jump",
            Self::Sprint => "Sprint",
            Self::Interact => "Interact / Tend",
            Self::Inventory => "Inventory",
            Self::HideGuidance => "Hide Guidance",
            Self::Allocate => "Allocate",
            Self::Ability1 => "Ability 1",
            Self::Ability2 => "Ability 2",
            Self::Ability3 => "Ability 3",
            Self::Ability4 => "Ability 4 / Equip",
            Self::Combine => "Combine +N",
            Self::Salvage => "Salvage",
            Self::Bandage => "Use Bandage",
            Self::ToggleKeybinds => "Keybinds Panel",
        }
    }

    pub const fn category(self) -> KeybindCategory {
        match self {
            Self::MoveForward
            | Self::MoveBack
            | Self::MoveLeft
            | Self::MoveRight
            | Self::Jump
            | Self::Sprint => KeybindCategory::Movement,
            Self::Interact | Self::HideGuidance | Self::Allocate => KeybindCategory::Interaction,
            Self::Ability1 | Self::Ability2 | Self::Ability3 | Self::Ability4 => {
                KeybindCategory::Combat
            }
            Self::Inventory | Self::Combine | Self::Salvage | Self::Bandage => {
                KeybindCategory::Inventory
            }
            Self::ToggleKeybinds => KeybindCategory::Panels,
        }
    }

    /// The current default key, identical to the live control on `main`.
    pub const fn default_key(self) -> KeyCode {
        match self {
            Self::MoveForward => KeyCode::KeyW,
            Self::MoveBack => KeyCode::KeyS,
            Self::MoveLeft => KeyCode::KeyA,
            Self::MoveRight => KeyCode::KeyD,
            Self::Jump => KeyCode::Space,
            Self::Sprint => KeyCode::ShiftLeft,
            Self::Interact => KeyCode::KeyE,
            Self::Inventory => KeyCode::KeyI,
            Self::HideGuidance => KeyCode::KeyH,
            Self::Allocate => KeyCode::KeyR,
            Self::Ability1 => KeyCode::Digit1,
            Self::Ability2 => KeyCode::Digit2,
            Self::Ability3 => KeyCode::Digit3,
            Self::Ability4 => KeyCode::Digit4,
            Self::Combine => KeyCode::Digit5,
            Self::Salvage => KeyCode::Digit6,
            Self::Bandage => KeyCode::KeyB,
            Self::ToggleKeybinds => TOGGLE_DEFAULT,
        }
    }

    /// True for the ten Peace actions stored in the existing `key_*` settings fields.
    pub const fn is_peace(self) -> bool {
        matches!(
            self,
            Self::MoveForward
                | Self::MoveBack
                | Self::MoveLeft
                | Self::MoveRight
                | Self::Jump
                | Self::Sprint
                | Self::Interact
                | Self::Inventory
                | Self::HideGuidance
                | Self::Allocate
        )
    }

    fn peace_get(self, s: &LocalSettings) -> Option<PeaceKey> {
        Some(match self {
            Self::MoveForward => s.key_move_up,
            Self::MoveBack => s.key_move_down,
            Self::MoveLeft => s.key_move_left,
            Self::MoveRight => s.key_move_right,
            Self::Jump => s.key_jump,
            Self::Sprint => s.key_sprint,
            Self::Interact => s.key_use,
            Self::Inventory => s.key_satchel,
            Self::HideGuidance => s.key_hide,
            Self::Allocate => s.key_allocate,
            _ => return None,
        })
    }

    fn peace_set(self, s: &mut LocalSettings, key: PeaceKey) {
        match self {
            Self::MoveForward => s.key_move_up = key,
            Self::MoveBack => s.key_move_down = key,
            Self::MoveLeft => s.key_move_left = key,
            Self::MoveRight => s.key_move_right = key,
            Self::Jump => s.key_jump = key,
            Self::Sprint => s.key_sprint = key,
            Self::Interact => s.key_use = key,
            Self::Inventory => s.key_satchel = key,
            Self::HideGuidance => s.key_hide = key,
            Self::Allocate => s.key_allocate = key,
            _ => {}
        }
    }
}

/// Keys that keep a fixed job outside this panel and are refused as new binds.
pub const FIXED_KEYS: [KeyCode; 9] = [
    KeyCode::Escape,
    KeyCode::Enter,
    KeyCode::Backspace,
    KeyCode::Tab,
    KeyCode::KeyL,
    KeyCode::KeyQ,
    KeyCode::KeyG,
    KeyCode::KeyC,
    KeyCode::KeyP,
];

/// Keys a live reader outside the 18 listed actions owns. Binding one would make the routing
/// layer swallow it, so a rebind refuses it with a notice and a saved bind on it is dropped.
/// Census of `client/src/**` keyboard readers (Peace rebinds of the listed actions aside).
pub const RESERVED_LIVE_KEYS: [(KeyCode, &str); 21] = [
    (KeyCode::KeyK, "Close-Up"),
    (KeyCode::KeyV, "worker droid panel"),
    (KeyCode::Digit7, "salvage cancel"),
    (KeyCode::ShiftRight, "sprint"),
    (KeyCode::ArrowUp, "movement and menus"),
    (KeyCode::ArrowDown, "movement and menus"),
    (KeyCode::ArrowLeft, "movement and menus"),
    (KeyCode::ArrowRight, "movement and menus"),
    (KeyCode::KeyN, "Controls"),
    (KeyCode::KeyJ, "journey echo"),
    (KeyCode::KeyM, "My Mercy Journey"),
    (KeyCode::KeyZ, "realm travel"),
    (KeyCode::KeyT, "mercy transporters"),
    (KeyCode::KeyU, "peer ingest"),
    (KeyCode::Comma, "tooltip inspect"),
    (KeyCode::Period, "tooltip inspect"),
    (KeyCode::BracketLeft, "settings tabs"),
    (KeyCode::BracketRight, "settings tabs"),
    (KeyCode::F2, "My Mercy Journey"),
    (KeyCode::F3, "realm travel"),
    (KeyCode::F12, "reserved"),
];

/// Why `key` is reserved by a live reader outside the listed actions, if it is.
pub fn reserved_live_reason(key: KeyCode) -> Option<&'static str> {
    RESERVED_LIVE_KEYS
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, why)| *why)
}

/// Convert a Bevy key to the persisted Peace key, when one exists.
pub fn peace_from_code(key: KeyCode) -> Option<PeaceKey> {
    Some(match key {
        KeyCode::KeyA => PeaceKey::A,
        KeyCode::KeyB => PeaceKey::B,
        KeyCode::KeyC => PeaceKey::C,
        KeyCode::KeyD => PeaceKey::D,
        KeyCode::KeyE => PeaceKey::E,
        KeyCode::KeyF => PeaceKey::F,
        KeyCode::KeyG => PeaceKey::G,
        KeyCode::KeyH => PeaceKey::H,
        KeyCode::KeyI => PeaceKey::I,
        KeyCode::KeyJ => PeaceKey::J,
        KeyCode::KeyK => PeaceKey::K,
        KeyCode::KeyL => PeaceKey::L,
        KeyCode::KeyM => PeaceKey::M,
        KeyCode::KeyN => PeaceKey::N,
        KeyCode::KeyO => PeaceKey::O,
        KeyCode::KeyP => PeaceKey::P,
        KeyCode::KeyQ => PeaceKey::Q,
        KeyCode::KeyR => PeaceKey::R,
        KeyCode::KeyS => PeaceKey::S,
        KeyCode::KeyT => PeaceKey::T,
        KeyCode::KeyU => PeaceKey::U,
        KeyCode::KeyV => PeaceKey::V,
        KeyCode::KeyW => PeaceKey::W,
        KeyCode::KeyX => PeaceKey::X,
        KeyCode::KeyY => PeaceKey::Y,
        KeyCode::KeyZ => PeaceKey::Z,
        KeyCode::Digit0 => PeaceKey::Digit0,
        KeyCode::Digit1 => PeaceKey::Digit1,
        KeyCode::Digit2 => PeaceKey::Digit2,
        KeyCode::Digit3 => PeaceKey::Digit3,
        KeyCode::Digit4 => PeaceKey::Digit4,
        KeyCode::Digit5 => PeaceKey::Digit5,
        KeyCode::Digit6 => PeaceKey::Digit6,
        KeyCode::Digit7 => PeaceKey::Digit7,
        KeyCode::Digit8 => PeaceKey::Digit8,
        KeyCode::Digit9 => PeaceKey::Digit9,
        KeyCode::ArrowUp => PeaceKey::ArrowUp,
        KeyCode::ArrowDown => PeaceKey::ArrowDown,
        KeyCode::ArrowLeft => PeaceKey::ArrowLeft,
        KeyCode::ArrowRight => PeaceKey::ArrowRight,
        KeyCode::Space => PeaceKey::Space,
        KeyCode::ShiftLeft => PeaceKey::LeftShift,
        KeyCode::ShiftRight => PeaceKey::RightShift,
        KeyCode::ControlLeft => PeaceKey::LeftControl,
        KeyCode::ControlRight => PeaceKey::RightControl,
        KeyCode::AltLeft => PeaceKey::LeftAlt,
        KeyCode::AltRight => PeaceKey::RightAlt,
        KeyCode::Tab => PeaceKey::Tab,
        KeyCode::Enter => PeaceKey::Enter,
        KeyCode::Backspace => PeaceKey::Backspace,
        _ => return None,
    })
}

/// Short badge label for a key.
pub fn key_label(key: KeyCode) -> String {
    if let Some(p) = peace_from_code(key) {
        return p.display_label().to_string();
    }
    let dbg = format!("{key:?}");
    dbg.strip_prefix("Key").map(str::to_string).unwrap_or(dbg)
}

fn key_id(key: KeyCode) -> String {
    format!("{key:?}")
}

fn key_from_id(id: &str) -> Option<KeyCode> {
    SUPPORTED_KEYS.iter().copied().find(|k| key_id(*k) == id)
}

/// Keys a capture accepts.
pub const SUPPORTED_KEYS: [KeyCode; 44] = [
    KeyCode::KeyA,
    KeyCode::KeyB,
    KeyCode::KeyC,
    KeyCode::KeyD,
    KeyCode::KeyE,
    KeyCode::KeyF,
    KeyCode::KeyG,
    KeyCode::KeyH,
    KeyCode::KeyI,
    KeyCode::KeyL,
    KeyCode::KeyO,
    KeyCode::KeyP,
    KeyCode::KeyQ,
    KeyCode::KeyR,
    KeyCode::KeyS,
    KeyCode::KeyW,
    KeyCode::KeyX,
    KeyCode::KeyY,
    KeyCode::Digit0,
    KeyCode::Digit1,
    KeyCode::Digit2,
    KeyCode::Digit3,
    KeyCode::Digit4,
    KeyCode::Digit5,
    KeyCode::Digit6,
    KeyCode::Digit8,
    KeyCode::Digit9,
    KeyCode::Space,
    KeyCode::ShiftLeft,
    KeyCode::ControlLeft,
    KeyCode::ControlRight,
    KeyCode::AltLeft,
    KeyCode::AltRight,
    KeyCode::Tab,
    KeyCode::Enter,
    KeyCode::Backspace,
    KeyCode::F1,
    KeyCode::F4,
    KeyCode::F5,
    KeyCode::F6,
    KeyCode::F7,
    KeyCode::F8,
    KeyCode::F9,
    KeyCode::F10,
];

/// Typed action-to-key registry.
#[derive(Resource, Debug, Clone, PartialEq, Eq)]
pub struct KeybindMap {
    keys: BTreeMap<KeybindAction, KeyCode>,
}

impl Default for KeybindMap {
    fn default() -> Self {
        let keys = KeybindAction::ALL
            .iter()
            .map(|a| (*a, a.default_key()))
            .collect();
        Self { keys }
    }
}

/// Outcome of one rebind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RebindOutcome {
    Unchanged,
    Bound,
    Swapped(KeybindAction),
    Refused(String),
}

impl KeybindMap {
    pub fn key(&self, action: KeybindAction) -> KeyCode {
        self.keys
            .get(&action)
            .copied()
            .unwrap_or_else(|| action.default_key())
    }

    /// Badge label for the action's current key.
    pub fn label_for(&self, action: KeybindAction) -> String {
        key_label(self.key(action))
    }

    pub fn is_default(&self) -> bool {
        KeybindAction::ALL
            .iter()
            .all(|a| self.key(*a) == a.default_key())
    }

    pub fn extended_is_default(&self) -> bool {
        KeybindAction::EXTENDED
            .iter()
            .all(|a| self.key(*a) == a.default_key())
    }

    /// The listed action (other than `except`) currently holding `key`.
    pub fn holder_of(&self, key: KeyCode, except: KeybindAction) -> Option<KeybindAction> {
        KeybindAction::ALL
            .iter()
            .copied()
            .find(|a| *a != except && self.key(*a) == key)
    }

    /// Bind `action` to `key`. A key held by another listed action swaps the two binds, unless the
    /// swap would hand a Peace action a key it cannot store. Fixed keys are refused unless they are
    /// the action's own default.
    pub fn rebind(&mut self, action: KeybindAction, key: KeyCode) -> RebindOutcome {
        let old = self.key(action);
        if key == old {
            return RebindOutcome::Unchanged;
        }
        if !SUPPORTED_KEYS.contains(&key) {
            if let Some(why) = reserved_live_reason(key) {
                return RebindOutcome::Refused(format!("{} is reserved ({why})", key_label(key)));
            }
            return RebindOutcome::Refused(format!("{} can't be bound", key_label(key)));
        }
        if FIXED_KEYS.contains(&key) && key != action.default_key() {
            return RebindOutcome::Refused(format!("{} is reserved", key_label(key)));
        }
        if action.is_peace() && peace_from_code(key).is_none() {
            return RebindOutcome::Refused(format!(
                "{} can't bind {}",
                action.label(),
                key_label(key)
            ));
        }
        match self.holder_of(key, action) {
            None => {
                self.keys.insert(action, key);
                RebindOutcome::Bound
            }
            Some(other) => {
                if other.is_peace() && peace_from_code(old).is_none() {
                    return RebindOutcome::Refused(format!(
                        "{} is bound to {}; {} can't take {}",
                        key_label(key),
                        other.label(),
                        other.label(),
                        key_label(old)
                    ));
                }
                self.keys.insert(action, key);
                self.keys.insert(other, old);
                RebindOutcome::Swapped(other)
            }
        }
    }

    pub fn reset_defaults(&mut self) {
        *self = Self::default();
    }

    /// Copy the ten Peace binds from settings (the Controls tab may change them).
    pub fn sync_peace_from(&mut self, s: &LocalSettings) {
        for a in KeybindAction::ALL.into_iter().filter(|a| a.is_peace()) {
            if let Some(p) = a.peace_get(s) {
                self.keys.insert(a, peace_key_code(p));
            }
        }
    }

    /// Write the ten Peace binds back into settings.
    pub fn write_peace_to(&self, s: &mut LocalSettings) {
        for a in KeybindAction::ALL.into_iter().filter(|a| a.is_peace()) {
            if let Some(p) = peace_from_code(self.key(a)) {
                a.peace_set(s, p);
            }
        }
    }

    /// Extended binds that differ from default, as persisted ids.
    pub fn extended_to_saved(&self) -> BTreeMap<String, String> {
        KeybindAction::EXTENDED
            .iter()
            .filter(|a| self.key(**a) != a.default_key())
            .map(|a| {
                let name = serde_json::to_value(a)
                    .ok()
                    .and_then(|v| v.as_str().map(str::to_string))
                    .unwrap_or_default();
                (name, key_id(self.key(*a)))
            })
            .collect()
    }

    /// Load extended binds from the saved object; unknown actions or keys are ignored, and a load
    /// that would duplicate a key falls back to defaults for the extended actions.
    pub fn load_extended(&mut self, saved: &BTreeMap<String, String>) {
        for a in KeybindAction::EXTENDED {
            self.keys.insert(a, a.default_key());
        }
        for (name, id) in saved {
            let action =
                serde_json::from_value::<KeybindAction>(serde_json::Value::String(name.clone()))
                    .ok();
            let (Some(action), Some(key)) = (action, key_from_id(id)) else {
                continue;
            };
            let fixed = FIXED_KEYS.contains(&key) && key != action.default_key();
            if !action.is_peace() && reserved_live_reason(key).is_none() && !fixed {
                self.keys.insert(action, key);
            }
        }
        let mut seen = HashSet::new();
        let dup = KeybindAction::ALL
            .iter()
            .any(|a| !seen.insert(self.key(*a)));
        if dup {
            for a in KeybindAction::EXTENDED {
                self.keys.insert(a, a.default_key());
            }
        }
    }

    pub fn pressed(&self, keys: &ButtonInput<KeyCode>, action: KeybindAction) -> bool {
        keys.pressed(self.key(action))
    }

    pub fn just_pressed(&self, keys: &ButtonInput<KeyCode>, action: KeybindAction) -> bool {
        keys.just_pressed(self.key(action))
    }
}

// --- Persistence ---------------------------------------------------------------------------------

/// Where the `keybinds` object lives on disk.
///
/// - `UserDir`: the normal `powrush_settings.json` in the user dir (the running client).
/// - `File(path)`: one explicit file, used only by that `App`.
/// - `Disabled`: no disk reads or writes at all.
///
/// Unit-test builds default to `Disabled`, so no test reads or writes `$HOME` or races on
/// `POWRUSH_USER_DIR`. A test that wants disk I/O inserts its own unique temp `File`.
#[derive(Resource, Debug, Clone, PartialEq, Eq)]
pub struct KeybindStore(pub KeybindStoreTarget);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeybindStoreTarget {
    UserDir,
    File(std::path::PathBuf),
    Disabled,
}

impl Default for KeybindStore {
    fn default() -> Self {
        if cfg!(test) {
            Self(KeybindStoreTarget::Disabled)
        } else {
            Self(KeybindStoreTarget::UserDir)
        }
    }
}

impl KeybindStore {
    fn read_raw(&self) -> Option<String> {
        match &self.0 {
            KeybindStoreTarget::UserDir => shared::user_persist::read_named(SETTINGS_PATH).ok(),
            KeybindStoreTarget::File(path) => std::fs::read_to_string(path).ok(),
            KeybindStoreTarget::Disabled => None,
        }
    }

    fn write_raw(&self, raw: String) -> std::io::Result<()> {
        match &self.0 {
            KeybindStoreTarget::UserDir => shared::user_persist::write_named(SETTINGS_PATH, raw),
            KeybindStoreTarget::File(path) => std::fs::write(path, raw),
            KeybindStoreTarget::Disabled => Ok(()),
        }
    }

    fn enabled(&self) -> bool {
        self.0 != KeybindStoreTarget::Disabled
    }
}

/// Read the saved `keybinds` object from raw settings JSON (missing or malformed -> empty).
pub fn saved_keybinds_from_json(raw: &str) -> BTreeMap<String, String> {
    serde_json::from_str::<serde_json::Value>(raw)
        .ok()
        .and_then(|v| v.get(KEYBINDS_FIELD).cloned())
        .and_then(|v| serde_json::from_value::<BTreeMap<String, String>>(v).ok())
        .unwrap_or_default()
}

/// Merge (or, when empty, drop) the `keybinds` object in raw settings JSON. Returns `None` when the
/// file already matches, so callers never rewrite an unchanged file.
pub fn merge_keybinds_into_json(raw: &str, saved: &BTreeMap<String, String>) -> Option<String> {
    let mut v: serde_json::Value = serde_json::from_str(raw).ok()?;
    let obj = v.as_object_mut()?;
    let current = obj.get(KEYBINDS_FIELD).cloned();
    if saved.is_empty() {
        current.as_ref()?;
        obj.remove(KEYBINDS_FIELD);
    } else {
        let want = serde_json::to_value(saved).ok()?;
        if current.as_ref() == Some(&want) {
            return None;
        }
        obj.insert(KEYBINDS_FIELD.into(), want);
    }
    serde_json::to_string_pretty(&v).ok()
}

fn read_saved_keybinds(store: &KeybindStore) -> BTreeMap<String, String> {
    store
        .read_raw()
        .map(|raw| saved_keybinds_from_json(&raw))
        .unwrap_or_default()
}

/// Keep the `keybinds` object in the store's `powrush_settings.json` equal to `map`.
pub fn persist_extended(map: &KeybindMap, store: &KeybindStore) -> std::io::Result<bool> {
    if !store.enabled() {
        return Ok(false);
    }
    let saved = map.extended_to_saved();
    let raw = match store.read_raw() {
        Some(raw) => raw,
        None => {
            if saved.is_empty() {
                return Ok(false);
            }
            match &store.0 {
                KeybindStoreTarget::UserDir => LocalSettings::load_or_default()
                    .to_json()
                    .map_err(std::io::Error::other)?,
                _ => LocalSettings::peace_defaults()
                    .to_json()
                    .map_err(std::io::Error::other)?,
            }
        }
    };
    match merge_keybinds_into_json(&raw, &saved) {
        Some(next) => store.write_raw(next).map(|()| true),
        None => Ok(false),
    }
}

// --- Physical key tracking ------------------------------------------------------------------------

#[derive(Resource, Default, Debug)]
struct KrPhysical {
    pressed: HashSet<KeyCode>,
    just_pressed: Vec<KeyCode>,
    just_released: Vec<KeyCode>,
}

#[derive(Clone, Copy, Default)]
struct KeyState {
    pressed: bool,
    just_pressed: bool,
    just_released: bool,
}

impl KrPhysical {
    fn state(&self, key: KeyCode) -> KeyState {
        KeyState {
            pressed: self.pressed.contains(&key),
            just_pressed: self.just_pressed.contains(&key),
            just_released: self.just_released.contains(&key),
        }
    }
}

fn capture_physical(mut events: MessageReader<KeyboardInput>, mut phys: ResMut<KrPhysical>) {
    phys.just_pressed.clear();
    phys.just_released.clear();
    for e in events.read() {
        if e.repeat {
            continue;
        }
        match e.state {
            ButtonState::Pressed => {
                if phys.pressed.insert(e.key_code) {
                    phys.just_pressed.push(e.key_code);
                }
            }
            ButtonState::Released => {
                phys.pressed.remove(&e.key_code);
                phys.just_released.push(e.key_code);
            }
        }
    }
}

fn write_key_state(kb: &mut ButtonInput<KeyCode>, key: KeyCode, st: KeyState) {
    kb.reset(key);
    if st.pressed {
        kb.press(key);
        if !st.just_pressed {
            kb.clear_just_pressed(key);
        }
    } else if st.just_released {
        kb.press(key);
        kb.clear_just_pressed(key);
        kb.release(key);
    }
}

/// Pure routing step: canonical key of each extended action <- its bound physical key.
pub fn apply_extended_routing(
    map: &KeybindMap,
    settings: &LocalSettings,
    phys_state: &dyn Fn(KeyCode) -> (bool, bool, bool),
    kb: &mut ButtonInput<KeyCode>,
) {
    if map.extended_is_default() {
        return;
    }
    let peace_custom = !settings.peace_keys_are_default();
    let mut plan: Vec<(KeyCode, KeyState)> = Vec::new();
    for a in KeybindAction::EXTENDED {
        let src = map.key(a);
        let canon = a.default_key();
        let (pressed, just_pressed, just_released) = phys_state(src);
        let mut st = KeyState {
            pressed,
            just_pressed,
            just_released,
        };
        if src == canon && peace_custom {
            // The Peace layer may already have redirected this canonical key; keep that result.
            st.pressed |= kb.pressed(canon);
            st.just_pressed |= kb.just_pressed(canon);
            st.just_released |= kb.just_released(canon);
        }
        plan.push((canon, st));
    }
    for (canon, _) in &plan {
        kb.reset(*canon);
    }
    // A bound physical key that is itself an extended canonical key must not double-fire.
    for a in KeybindAction::EXTENDED {
        let src = map.key(a);
        if src != a.default_key()
            && KeybindAction::EXTENDED
                .iter()
                .any(|b| b.default_key() == src)
        {
            kb.reset(src);
        }
        if src != a.default_key() {
            // Custom sources never leak to fixed readers of that physical key.
            let peace_canon = [
                KeyCode::KeyW,
                KeyCode::KeyS,
                KeyCode::KeyA,
                KeyCode::KeyD,
                KeyCode::Space,
                KeyCode::ShiftLeft,
                KeyCode::KeyE,
                KeyCode::KeyI,
                KeyCode::KeyH,
                KeyCode::KeyR,
            ];
            if !peace_canon.contains(&src)
                && !KeybindAction::EXTENDED
                    .iter()
                    .any(|b| b.default_key() == src)
            {
                kb.reset(src);
            }
        }
    }
    for (canon, st) in plan {
        write_key_state(kb, canon, st);
    }
}

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct KeybindRouteSet;

// --- Panel state ----------------------------------------------------------------------------------

/// Interactive capture state of the panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CaptureState {
    #[default]
    Idle,
    Listening(KeybindAction),
}

#[derive(Resource, Debug, Default)]
pub struct KeybindPanel {
    pub open: bool,
    pub capture: CaptureState,
    pub notice: String,
    pub notice_good: bool,
}

impl KeybindPanel {
    /// Feed one captured key press. Returns true when binds changed.
    pub fn feed_key(&mut self, map: &mut KeybindMap, key: KeyCode) -> bool {
        let CaptureState::Listening(action) = self.capture else {
            return false;
        };
        if key == KeyCode::Escape {
            self.capture = CaptureState::Idle;
            self.notice = format!(
                "Rebind cancelled · {} stays {}",
                action.label(),
                map.label_for(action)
            );
            self.notice_good = false;
            return false;
        }
        match map.rebind(action, key) {
            RebindOutcome::Unchanged => {
                self.capture = CaptureState::Idle;
                self.notice = format!("{} stays {}", action.label(), key_label(key));
                self.notice_good = false;
                false
            }
            RebindOutcome::Bound => {
                self.capture = CaptureState::Idle;
                self.notice = format!("{} bound to {}", action.label(), key_label(key));
                self.notice_good = true;
                true
            }
            RebindOutcome::Swapped(other) => {
                self.capture = CaptureState::Idle;
                self.notice = format!(
                    "Swapped · {} ← {} · {} ← {}",
                    action.label(),
                    key_label(key),
                    other.label(),
                    map.label_for(other)
                );
                self.notice_good = true;
                true
            }
            RebindOutcome::Refused(why) => {
                self.notice = format!("{why} · press another key or Esc to cancel");
                self.notice_good = false;
                false
            }
        }
    }
}

#[derive(Component)]
struct KeybindsRoot;
#[derive(Component)]
struct KeybindRowBtn(KeybindAction);
#[derive(Component)]
struct KeybindBadge(KeybindAction);
#[derive(Component)]
struct KeybindBadgeText(KeybindAction);
#[derive(Component)]
struct KeybindNoticeText;
#[derive(Component)]
struct KeybindResetBtn;
#[derive(Component)]
struct KeybindCloseBtn;
#[derive(Component)]
struct KeybindFooterHint;

fn load_boot_keybinds(
    settings: Option<Res<LocalSettingsState>>,
    store: Res<KeybindStore>,
    mut map: ResMut<KeybindMap>,
) {
    map.load_extended(&read_saved_keybinds(&store));
    if let Some(s) = settings.as_deref() {
        map.sync_peace_from(&s.inner);
    }
}

#[derive(bevy::ecs::system::SystemParam)]
struct Gates<'w> {
    door: Option<Res<'w, LaunchDoor>>,
    label: Option<Res<'w, HouseLabel>>,
    persona: Option<Res<'w, PersonaCreatorState>>,
    licences: Option<Res<'w, crate::licences_screen::LicencesScreen>>,
    places: Option<Res<'w, crate::hex_travel::PlacesPlate>>,
    edit: Option<Res<'w, crate::hud_edit_mode::HudEditMode>>,
}

impl Gates<'_> {
    fn blocked(&self) -> bool {
        crate::title_screen::keys_captured(
            self.door.as_deref(),
            self.label.as_deref(),
            self.licences.as_deref(),
            self.places.as_deref(),
        ) || self.persona.as_deref().is_some_and(|p| p.open)
            || self.edit.as_deref().is_some_and(|e| e.active)
            || self
                .door
                .as_deref()
                .is_some_and(|d| *d != LaunchDoor::InYard)
    }
}

/// While the panel listens, no key reaches gameplay; the toggle key never reaches gameplay either.
fn panel_preupdate_keys(
    phys: Res<KrPhysical>,
    gates: Gates,
    map: Res<KeybindMap>,
    mut panel: ResMut<KeybindPanel>,
    mut kb: ResMut<ButtonInput<KeyCode>>,
    mut pending: ResMut<PendingKeys>,
) {
    pending.0.clear();
    if panel.open && gates.blocked() && !gates.label.as_deref().is_some_and(|l| l.settings_open) {
        panel.open = false;
        panel.capture = CaptureState::Idle;
    }
    let listening = matches!(panel.capture, CaptureState::Listening(_)) && panel.open;
    if listening {
        for k in phys.just_pressed.iter().copied() {
            pending.0.push(k);
        }
        let held: Vec<KeyCode> = kb.get_pressed().copied().collect();
        for k in held {
            kb.reset(k);
        }
        kb.reset(KeyCode::Escape);
        return;
    }
    if panel.open {
        if kb.just_pressed(KeyCode::Escape) || phys.just_pressed.contains(&KeyCode::Escape) {
            panel.open = false;
            kb.reset(KeyCode::Escape);
            return;
        }
        let toggle = map.key(KeybindAction::ToggleKeybinds);
        if phys.just_pressed.contains(&toggle) {
            panel.open = false;
            kb.reset(toggle);
        }
        return;
    }
    let toggle = map.key(KeybindAction::ToggleKeybinds);
    if phys.just_pressed.contains(&toggle) && !gates.blocked() {
        panel.open = true;
        panel.notice.clear();
        kb.reset(toggle);
    }
}

#[derive(Resource, Default)]
struct PendingKeys(Vec<KeyCode>);

#[derive(bevy::ecs::system::SystemParam)]
struct PersistCtx<'w> {
    settings: Option<ResMut<'w, LocalSettingsState>>,
    store: Res<'w, KeybindStore>,
}

/// Apply captured keys and panel button clicks.
fn panel_update(
    mut panel: ResMut<KeybindPanel>,
    mut map: ResMut<KeybindMap>,
    pending: Res<PendingKeys>,
    mut persist: PersistCtx,
    rows: Query<&KeybindRowBtn, Added<Pressed>>,
    reset: Query<(), (Added<Pressed>, With<KeybindResetBtn>)>,
    close: Query<(), (Added<Pressed>, With<KeybindCloseBtn>)>,
) {
    let mut changed = false;
    if panel.open {
        for row in &rows {
            panel.capture = CaptureState::Listening(row.0);
            panel.notice = format!("Press any key for {} · Esc cancels", row.0.label());
            panel.notice_good = false;
        }
        for k in pending.0.iter().copied() {
            if matches!(panel.capture, CaptureState::Listening(_)) {
                changed |= panel.feed_key(&mut map, k);
            }
        }
        if !reset.is_empty() {
            map.reset_defaults();
            if let Some(s) = persist.settings.as_deref_mut() {
                let d = LocalSettings::peace_defaults();
                for a in KeybindAction::ALL.into_iter().filter(|a| a.is_peace()) {
                    if let Some(p) = a.peace_get(&d) {
                        a.peace_set(&mut s.inner, p);
                    }
                }
                s.dirty = true;
            }
            panel.capture = CaptureState::Idle;
            panel.notice = "Defaults restored".into();
            panel.notice_good = true;
            changed = true;
        }
        if !close.is_empty() {
            panel.open = false;
            panel.capture = CaptureState::Idle;
        }
    }
    if changed {
        if let Some(s) = persist.settings.as_deref_mut() {
            let before = s.inner.clone();
            map.write_peace_to(&mut s.inner);
            if before != s.inner {
                s.dirty = true;
            }
        }
        if let Err(e) = persist_extended(&map, &persist.store) {
            warn!(target: "powrush::settings", "keybinds write failed: {e}");
        }
    }
}

/// After the settings writer, put the `keybinds` object back if a settings write dropped it.
fn keep_keybinds_saved(
    map: Res<KeybindMap>,
    store: Res<KeybindStore>,
    settings: Option<Res<LocalSettingsState>>,
    mut last: Local<u32>,
) {
    let _ = settings;
    *last = last.wrapping_add(1);
    if !last.is_multiple_of(15) && !map.is_changed() {
        return;
    }
    if let Err(e) = persist_extended(&map, &store) {
        warn!(target: "powrush::settings", "keybinds write failed: {e}");
    }
}

/// The window-close frame may write settings after `Last`; re-merge the `keybinds` object once
/// the app has left its run loop (see [`KeybindExitGuard`]).
fn keep_keybinds_on_close(
    mut close: MessageReader<bevy::window::WindowCloseRequested>,
    mut exit: MessageReader<AppExit>,
    map: Res<KeybindMap>,
    store: Res<KeybindStore>,
) {
    let closing = close.read().count() > 0;
    let exiting = exit.read().count() > 0;
    if closing || exiting {
        let _ = persist_extended(&map, &store);
    }
}

fn sync_peace_changes(settings: Option<Res<LocalSettingsState>>, mut map: ResMut<KeybindMap>) {
    if let Some(s) = settings.as_ref() {
        if s.is_changed() {
            let mut probe = map.clone();
            probe.sync_peace_from(&s.inner);
            if probe != *map {
                map.sync_peace_from(&s.inner);
            }
        }
    }
}

fn route_extended_keys(
    panel: Res<KeybindPanel>,
    map: Res<KeybindMap>,
    settings: Option<Res<LocalSettingsState>>,
    phys: Res<KrPhysical>,
    mut kb: ResMut<ButtonInput<KeyCode>>,
) {
    let owned = LocalSettings::default();
    let s = settings.as_deref().map(|s| &s.inner).unwrap_or(&owned);
    if panel.open && matches!(panel.capture, CaptureState::Listening(_)) {
        // Capture owns the keyboard this frame: no gameplay key fires while listening.
        let held: Vec<KeyCode> = kb.get_pressed().copied().collect();
        for k in held {
            kb.reset(k);
        }
        return;
    }
    apply_extended_routing(
        &map,
        s,
        &|k| {
            let st = phys.state(k);
            (st.pressed, st.just_pressed, st.just_released)
        },
        &mut kb,
    );
}

// --- UI -------------------------------------------------------------------------------------------

fn spawn_panel(mut commands: Commands) {
    commands
        .spawn((
            KeybindsRoot,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(50.0),
                top: Val::Px(54.0),
                width: Val::Px(560.0),
                margin: UiRect::left(Val::Px(-280.0)),
                flex_direction: FlexDirection::Column,
                padding: UiRect::all(Val::Px(16.0)),
                border: UiRect::all(Val::Px(2.0)),
                row_gap: Val::Px(6.0),
                border_radius: BorderRadius::all(Val::Px(10.0)),
                ..default()
            },
            BackgroundColor(PANEL_BG),
            BorderColor::all(ui_kit::TITLE_BORDER),
            GlobalZIndex(LIVED_UI_Z_PAUSE + 5),
            Visibility::Hidden,
        ))
        .with_children(|p| {
            p.spawn((Node {
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            },))
                .with_children(|h| {
                    h.spawn((
                        Text::new("KEYBINDS"),
                        ui_kit::font(24.0),
                        TextColor(ui_kit::TITLE_TEXT_PRIMARY),
                    ));
                    h.spawn((
                        bevy::ui_widgets::Button,
                        KeybindCloseBtn,
                        Node {
                            padding: UiRect::axes(Val::Px(10.0), Val::Px(3.0)),
                            border: UiRect::all(Val::Px(1.0)),
                            border_radius: BorderRadius::all(Val::Px(5.0)),
                            ..default()
                        },
                        BackgroundColor(BTN_BG),
                        BorderColor::all(PURPLE_TRIM),
                    ))
                    .with_children(|b| {
                        b.spawn((
                            Text::new("Close · Esc"),
                            ui_kit::font(13.0),
                            TextColor(ui_kit::TITLE_BTN_FG),
                        ));
                    });
                });
            p.spawn((
                Text::new("Click a key badge, then press the new key. A taken key swaps."),
                ui_kit::font(13.0),
                TextColor(ui_kit::TITLE_TEXT_SECONDARY),
            ));
            for cat in KeybindCategory::ALL {
                p.spawn((
                    Text::new(cat.label()),
                    ui_kit::font(12.5),
                    TextColor(PURPLE_TRIM),
                    Node {
                        margin: UiRect::top(Val::Px(4.0)),
                        ..default()
                    },
                ));
                p.spawn((Node {
                    display: Display::Grid,
                    grid_template_columns: RepeatedGridTrack::flex(2, 1.0),
                    column_gap: Val::Px(10.0),
                    row_gap: Val::Px(4.0),
                    ..default()
                },))
                    .with_children(|g| {
                        for a in KeybindAction::ALL
                            .into_iter()
                            .filter(|a| a.category() == cat)
                        {
                            g.spawn((
                                bevy::ui_widgets::Button,
                                KeybindRowBtn(a),
                                Node {
                                    flex_direction: FlexDirection::Row,
                                    justify_content: JustifyContent::SpaceBetween,
                                    align_items: AlignItems::Center,
                                    padding: UiRect::axes(Val::Px(10.0), Val::Px(3.0)),
                                    border: UiRect::all(Val::Px(1.0)),
                                    border_radius: BorderRadius::all(Val::Px(5.0)),
                                    ..default()
                                },
                                BackgroundColor(ROW_BG),
                                BorderColor::all(Color::srgb(0.20, 0.18, 0.30)),
                            ))
                            .with_children(|r| {
                                r.spawn((
                                    Text::new(a.label()),
                                    ui_kit::font(14.0),
                                    TextColor(ui_kit::TITLE_TEXT_PRIMARY),
                                ));
                                r.spawn((
                                    KeybindBadge(a),
                                    Node {
                                        min_width: Val::Px(64.0),
                                        justify_content: JustifyContent::Center,
                                        padding: UiRect::axes(Val::Px(8.0), Val::Px(1.0)),
                                        border: UiRect::all(Val::Px(1.0)),
                                        border_radius: BorderRadius::all(Val::Px(4.0)),
                                        ..default()
                                    },
                                    BackgroundColor(BADGE_BG),
                                    BorderColor::all(ui_kit::TITLE_BORDER),
                                ))
                                .with_children(|b| {
                                    b.spawn((
                                        KeybindBadgeText(a),
                                        Text::new(key_label(a.default_key())),
                                        ui_kit::font(13.5),
                                        TextColor(ui_kit::TITLE_TEXT_PRIMARY),
                                    ));
                                });
                            });
                        }
                    });
            }
            p.spawn((
                KeybindNoticeText,
                Text::new(" "),
                ui_kit::font(13.5),
                TextColor(NOTICE),
                Node {
                    margin: UiRect::top(Val::Px(4.0)),
                    min_height: Val::Px(18.0),
                    ..default()
                },
            ));
            p.spawn((Node {
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            },))
                .with_children(|f| {
                    f.spawn((
                        bevy::ui_widgets::Button,
                        KeybindResetBtn,
                        Node {
                            padding: UiRect::axes(Val::Px(14.0), Val::Px(5.0)),
                            border: UiRect::all(Val::Px(1.5)),
                            border_radius: BorderRadius::all(Val::Px(6.0)),
                            ..default()
                        },
                        BackgroundColor(BTN_BG),
                        BorderColor::all(ui_kit::TITLE_BORDER),
                    ))
                    .with_children(|b| {
                        b.spawn((
                            Text::new("Reset Defaults"),
                            ui_kit::font(14.0),
                            TextColor(ui_kit::TITLE_BTN_FG),
                        ));
                    });
                    f.spawn((
                        KeybindFooterHint,
                        Text::new("O · open / close Keybinds"),
                        ui_kit::font(12.5),
                        TextColor(ui_kit::TITLE_TEXT_SECONDARY),
                    ));
                });
        });
}

type PanelLine<'a> = (
    &'a mut Text,
    &'a mut TextColor,
    Has<KeybindNoticeText>,
    Has<KeybindFooterHint>,
);
type PanelLineFilter = Without<KeybindBadgeText>;

fn sync_panel_view(
    panel: Res<KeybindPanel>,
    map: Res<KeybindMap>,
    mut root: Query<&mut Visibility, With<KeybindsRoot>>,
    mut badges: Query<(&KeybindBadge, &mut BackgroundColor, &mut BorderColor)>,
    mut texts: Query<(&KeybindBadgeText, &mut Text, &mut TextColor)>,
    mut lines: Query<PanelLine, PanelLineFilter>,
) {
    for mut v in &mut root {
        let want = if panel.open {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if *v != want {
            *v = want;
        }
    }
    if !panel.open {
        return;
    }
    let listening = match panel.capture {
        CaptureState::Listening(a) => Some(a),
        CaptureState::Idle => None,
    };
    for (b, mut bg, mut border) in &mut badges {
        let (c, bc) = if listening == Some(b.0) {
            (LISTEN_BG, ui_kit::TITLE_TEXT_PRIMARY)
        } else if map.key(b.0) != b.0.default_key() {
            (BADGE_CHANGED_BG, PURPLE_TRIM)
        } else {
            (BADGE_BG, ui_kit::TITLE_BORDER)
        };
        bg.set_if_neq(BackgroundColor(c));
        border.set_if_neq(BorderColor::all(bc));
    }
    for (t, mut text, mut color) in &mut texts {
        let want = if listening == Some(t.0) {
            "Press key…".to_string()
        } else {
            map.label_for(t.0)
        };
        if text.as_str() != want {
            **text = want;
        }
        color.set_if_neq(TextColor(ui_kit::TITLE_TEXT_PRIMARY));
    }
    for (mut text, mut color, is_notice, _) in &mut lines {
        if !is_notice {
            continue;
        }
        let want = if panel.notice.is_empty() {
            " ".to_string()
        } else {
            panel.notice.clone()
        };
        if text.as_str() != want {
            **text = want;
        }
        color.set_if_neq(TextColor(if panel.notice_good { SWAPPED } else { NOTICE }));
    }
    for (mut text, _, _, is_footer) in &mut lines {
        if !is_footer {
            continue;
        }
        let want = format!(
            "{} · open / close Keybinds",
            map.label_for(KeybindAction::ToggleKeybinds)
        );
        if text.as_str() != want {
            **text = want;
        }
    }
}

/// Dynamic Inventory legend: key tokens follow the live binds; default binds keep the exact text.
fn sync_inventory_legend(map: Res<KeybindMap>, mut legend: Query<&mut Text, With<SatchelLegend>>) {
    for mut text in &mut legend {
        let want = legend_with_binds(text.as_str(), &map);
        if text.as_str() != want {
            **text = want;
        }
    }
}

/// Replace legend key tokens (`I close`, `4 equip`, `5 combine`, `6 salvage`, `B bandage`,
/// `R allocate`, `R share with the yard`)
/// with the current labels. Idempotent: works from default or already-relabelled text.
pub fn legend_with_binds(line: &str, map: &KeybindMap) -> String {
    let parts: Vec<String> = line
        .split(" · ")
        .map(|part| {
            let repl = |suffix: &str, a: KeybindAction| -> Option<String> {
                part.strip_suffix(suffix)
                    .filter(|k| !k.is_empty() && !k.contains(' '))
                    .map(|_| format!("{}{suffix}", map.label_for(a)))
            };
            repl(" close", KeybindAction::Inventory)
                .filter(|_| !part.starts_with("D-pad"))
                .or_else(|| repl(" equip", KeybindAction::Ability4))
                .or_else(|| repl(" combine", KeybindAction::Combine))
                .or_else(|| repl(" salvage", KeybindAction::Salvage))
                .or_else(|| repl(" bandage", KeybindAction::Bandage))
                .or_else(|| {
                    repl(" allocate", KeybindAction::Allocate)
                        .or_else(|| repl(" share with the yard", KeybindAction::Allocate))
                        .filter(|_| !part.starts_with("D-pad"))
                })
                .unwrap_or_else(|| part.to_string())
        })
        .collect();
    parts.join(" · ")
}

/// Holds the latest map so the `keybinds` object can be re-merged when the app shuts down,
/// after any close-time settings write that drops unknown fields.
#[derive(Resource, Default)]
struct KeybindExitGuard {
    saved: BTreeMap<String, String>,
    armed: bool,
    store: KeybindStore,
}

impl Drop for KeybindExitGuard {
    fn drop(&mut self) {
        if self.armed && !self.saved.is_empty() && self.store.enabled() {
            if let Some(raw) = self.store.read_raw() {
                if let Some(next) = merge_keybinds_into_json(&raw, &self.saved) {
                    let _ = self.store.write_raw(next);
                }
            }
        }
    }
}

fn arm_exit_guard(
    map: Res<KeybindMap>,
    store: Res<KeybindStore>,
    mut guard: ResMut<KeybindExitGuard>,
) {
    if guard.store != *store {
        guard.store = store.clone();
    }
    if map.is_changed() || !guard.armed {
        guard.saved = map.extended_to_saved();
        guard.armed = true;
    }
}

pub struct KeybindRemapPlugin;

impl Plugin for KeybindRemapPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<KeybindMap>()
            .init_resource::<KeybindStore>()
            .init_resource::<KeybindExitGuard>()
            .init_resource::<KeybindPanel>()
            .init_resource::<KrPhysical>()
            .init_resource::<PendingKeys>()
            .configure_sets(PreUpdate, KeybindRouteSet.after(PeaceRemapSet))
            .add_systems(Startup, (load_boot_keybinds, spawn_panel))
            .add_systems(
                PreUpdate,
                (capture_physical, panel_preupdate_keys, route_extended_keys)
                    .chain()
                    .after(bevy::input::InputSystems)
                    .in_set(KeybindRouteSet),
            )
            .add_systems(
                Update,
                (sync_peace_changes, panel_update, sync_panel_view).chain(),
            )
            .add_systems(PostUpdate, sync_inventory_legend)
            .add_systems(
                Last,
                (keep_keybinds_saved, keep_keybinds_on_close, arm_exit_guard).chain(),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(test)] mod menu_harness;
    use bevy::input::keyboard::Key;

    fn tap(app: &mut App, key: KeyCode) {
        for state in [ButtonState::Pressed, ButtonState::Released] {
            app.world_mut().write_message(KeyboardInput {
                key_code: key,
                logical_key: Key::Unidentified(bevy::input::keyboard::NativeKey::Unidentified),
                state,
                repeat: false,
                text: None,
                window: Entity::PLACEHOLDER,
            });
            app.update();
        }
    }

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<KeyboardInput>()
            .add_message::<bevy::input::mouse::MouseButtonInput>()
            .add_message::<bevy::input::touch::TouchInput>()
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(LocalSettingsState {
                inner: LocalSettings::peace_defaults(),
                dirty: false,
            })
            .add_plugins((
                bevy::input::InputPlugin,
                crate::input::InputPlugin,
                KeybindRemapPlugin,
            ))
            .insert_resource(LaunchDoor::InYard);
        app.update();
        app
    }

    fn map(app: &App) -> KeybindMap {
        app.world().resource::<KeybindMap>().clone()
    }

    #[test]
    fn kr1_defaults_match_every_existing_control_one_to_one() {
        let m = KeybindMap::default();
        let want = [
            (
                KeybindAction::MoveForward,
                crate::soft_play_bindings::MOVE_UP,
            ),
            (
                KeybindAction::MoveBack,
                crate::soft_play_bindings::MOVE_DOWN,
            ),
            (
                KeybindAction::MoveLeft,
                crate::soft_play_bindings::MOVE_LEFT,
            ),
            (
                KeybindAction::MoveRight,
                crate::soft_play_bindings::MOVE_RIGHT,
            ),
            (KeybindAction::Jump, crate::soft_play_bindings::JUMP),
            (
                KeybindAction::Sprint,
                crate::soft_play_bindings::SPRINT_LEFT,
            ),
            (KeybindAction::Interact, crate::soft_play_bindings::INTERACT),
            (
                KeybindAction::Inventory,
                crate::soft_play_bindings::INVENTORY,
            ),
            (
                KeybindAction::HideGuidance,
                crate::soft_play_bindings::HIDE_GUIDANCE,
            ),
            (KeybindAction::Allocate, crate::soft_play_bindings::ALLOCATE),
            (KeybindAction::Ability1, KeyCode::Digit1),
            (KeybindAction::Ability2, KeyCode::Digit2),
            (KeybindAction::Ability3, KeyCode::Digit3),
            (KeybindAction::Ability4, KeyCode::Digit4),
            (KeybindAction::Combine, KeyCode::Digit5),
            (KeybindAction::Salvage, KeyCode::Digit6),
            (KeybindAction::Bandage, KeyCode::KeyB),
            (KeybindAction::ToggleKeybinds, KeyCode::KeyO),
        ];
        assert_eq!(want.len(), KeybindAction::ALL.len());
        for (a, k) in want {
            assert_eq!(m.key(a), k, "{a:?}");
        }
        assert!(m.is_default());
        let mut seen = HashSet::new();
        assert!(
            KeybindAction::ALL.iter().all(|a| seen.insert(m.key(*a))),
            "no duplicate defaults"
        );
        assert_eq!(m.label_for(KeybindAction::Interact), "E");
        assert_eq!(
            m.label_for(KeybindAction::Sprint),
            PeaceKey::LeftShift.display_label()
        );
    }

    #[test]
    fn kr1_rebind_swaps_deterministically_without_duplicate_keys() {
        let mut m = KeybindMap::default();
        assert_eq!(
            m.rebind(KeybindAction::Bandage, KeyCode::KeyX),
            RebindOutcome::Bound
        );
        assert_eq!(m.key(KeybindAction::Bandage), KeyCode::KeyX);
        // Bandage (N) onto Interact (E): swap, Interact takes N.
        assert_eq!(
            m.rebind(KeybindAction::Bandage, KeyCode::KeyE),
            RebindOutcome::Swapped(KeybindAction::Interact)
        );
        assert_eq!(m.key(KeybindAction::Bandage), KeyCode::KeyE);
        assert_eq!(m.key(KeybindAction::Interact), KeyCode::KeyX);
        // Extended onto extended.
        assert_eq!(
            m.rebind(KeybindAction::Combine, KeyCode::Digit6),
            RebindOutcome::Swapped(KeybindAction::Salvage)
        );
        assert_eq!(
            (m.key(KeybindAction::Combine), m.key(KeybindAction::Salvage)),
            (KeyCode::Digit6, KeyCode::Digit5)
        );
        let mut seen = HashSet::new();
        assert!(
            KeybindAction::ALL.iter().all(|a| seen.insert(m.key(*a))),
            "never two actions on one key"
        );
        // Fixed keys refused, binding unchanged.
        let before = m.clone();
        assert!(matches!(
            m.rebind(KeybindAction::Jump, KeyCode::Tab),
            RebindOutcome::Refused(_)
        ));
        assert!(matches!(
            m.rebind(KeybindAction::Jump, KeyCode::Escape),
            RebindOutcome::Refused(_)
        ));
        assert_eq!(m, before);
        assert_eq!(
            m.rebind(KeybindAction::Jump, m.key(KeybindAction::Jump)),
            RebindOutcome::Unchanged
        );
    }

    #[test]
    fn kr1_reset_defaults_restores_exact_default_map() {
        let mut m = KeybindMap::default();
        m.rebind(KeybindAction::Jump, KeyCode::KeyX);
        m.rebind(KeybindAction::Bandage, KeyCode::KeyE);
        m.rebind(KeybindAction::Ability2, KeyCode::Digit8);
        assert!(!m.is_default());
        m.reset_defaults();
        assert_eq!(m, KeybindMap::default());
        assert!(m.is_default());
    }

    #[test]
    fn kr1_capture_listening_commits_on_key_and_escape_cancels() {
        let mut m = KeybindMap::default();
        let mut p = KeybindPanel {
            open: true,
            capture: CaptureState::Listening(KeybindAction::Bandage),
            ..default()
        };
        assert!(p.feed_key(&mut m, KeyCode::KeyX));
        assert_eq!(p.capture, CaptureState::Idle);
        assert_eq!(m.key(KeybindAction::Bandage), KeyCode::KeyX);
        let bound = m.clone();
        p.capture = CaptureState::Listening(KeybindAction::Combine);
        assert!(!p.feed_key(&mut m, KeyCode::Escape));
        assert_eq!(p.capture, CaptureState::Idle);
        assert_eq!(m, bound, "Esc leaves the bind unchanged");
        assert!(p.notice.contains("cancelled"));
        // Swap notice names both actions.
        p.capture = CaptureState::Listening(KeybindAction::Salvage);
        assert!(p.feed_key(&mut m, KeyCode::Digit5));
        assert!(p.notice.starts_with("Swapped"), "{}", p.notice);
        assert_eq!(
            (m.key(KeybindAction::Salvage), m.key(KeybindAction::Combine)),
            (KeyCode::Digit5, KeyCode::Digit6)
        );
    }

    #[test]
    fn kr1_settings_json_round_trip_and_legacy_without_keybinds() {
        let legacy = r#"{"schema":"powrush_settings_v1"}"#;
        assert!(saved_keybinds_from_json(legacy).is_empty());
        let mut m = KeybindMap::default();
        m.load_extended(&saved_keybinds_from_json(legacy));
        assert!(m.is_default(), "legacy powrush_settings_v1 loads defaults");
        let legacy_settings = LocalSettings::from_json(legacy).unwrap();
        assert!(legacy_settings.peace_keys_are_default());

        m.rebind(KeybindAction::Bandage, KeyCode::KeyX);
        m.rebind(KeybindAction::Ability1, KeyCode::Digit9);
        let saved = m.extended_to_saved();
        assert_eq!(saved.len(), 2);
        let merged = merge_keybinds_into_json(legacy, &saved).expect("adds keybinds");
        assert!(
            LocalSettings::from_json(&merged).is_ok(),
            "shared settings still parse strictly"
        );
        assert!(
            merge_keybinds_into_json(&merged, &saved).is_none(),
            "unchanged file is not rewritten"
        );
        let mut back = KeybindMap::default();
        back.load_extended(&saved_keybinds_from_json(&merged));
        assert_eq!(back, m, "round trip");
        // A later shared settings write drops the object; re-merge restores it.
        let rewritten = LocalSettings::from_json(&merged)
            .unwrap()
            .to_json()
            .unwrap();
        assert!(saved_keybinds_from_json(&rewritten).is_empty());
        let restored = merge_keybinds_into_json(&rewritten, &saved).unwrap();
        assert_eq!(saved_keybinds_from_json(&restored), saved);
        // Reset drops the object again.
        let cleared = merge_keybinds_into_json(&restored, &BTreeMap::new()).unwrap();
        assert!(saved_keybinds_from_json(&cleared).is_empty());
        assert!(merge_keybinds_into_json(&cleared, &BTreeMap::new()).is_none());
    }

    #[test]
    fn kr1_peace_binds_mirror_existing_settings_fields() {
        let mut s = LocalSettings::peace_defaults();
        s.key_use = PeaceKey::F;
        s.key_jump = PeaceKey::K;
        let mut m = KeybindMap::default();
        m.sync_peace_from(&s);
        assert_eq!(m.key(KeybindAction::Interact), KeyCode::KeyF);
        assert_eq!(m.key(KeybindAction::Jump), KeyCode::KeyK);
        m.rebind(KeybindAction::Inventory, KeyCode::KeyX);
        let mut out = LocalSettings::peace_defaults();
        m.write_peace_to(&mut out);
        assert_eq!(out.key_satchel, PeaceKey::X);
        assert_eq!(out.key_use, PeaceKey::F);
    }

    #[test]
    fn kr1_live_routing_default_is_passthrough_and_remaps_route_live() {
        let mut app = app();
        // Defaults: Digit2 stays Digit2, B stays B.
        app.world_mut().write_message(KeyboardInput {
            key_code: KeyCode::Digit2,
            logical_key: Key::Unidentified(bevy::input::keyboard::NativeKey::Unidentified),
            state: ButtonState::Pressed,
            repeat: false,
            text: None,
            window: Entity::PLACEHOLDER,
        });
        app.update();
        assert!(app
            .world()
            .resource::<ButtonInput<KeyCode>>()
            .just_pressed(KeyCode::Digit2));
        tap(&mut app, KeyCode::KeyB);

        // Remap Ability 2 -> Digit8 and Bandage -> X.
        {
            let mut m = app.world_mut().resource_mut::<KeybindMap>();
            assert_eq!(
                m.rebind(KeybindAction::Ability2, KeyCode::Digit8),
                RebindOutcome::Bound
            );
            assert_eq!(
                m.rebind(KeybindAction::Bandage, KeyCode::KeyX),
                RebindOutcome::Bound
            );
        }
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .release(KeyCode::Digit2);
        app.update();
        app.world_mut().write_message(KeyboardInput {
            key_code: KeyCode::Digit8,
            logical_key: Key::Unidentified(bevy::input::keyboard::NativeKey::Unidentified),
            state: ButtonState::Pressed,
            repeat: false,
            text: None,
            window: Entity::PLACEHOLDER,
        });
        app.update();
        let kb = app.world().resource::<ButtonInput<KeyCode>>();
        assert!(
            kb.pressed(KeyCode::Digit2),
            "Digit8 now drives Ability 2's canonical Digit2"
        );
        assert!(!kb.pressed(KeyCode::Digit8));
        app.world_mut().write_message(KeyboardInput {
            key_code: KeyCode::Digit8,
            logical_key: Key::Unidentified(bevy::input::keyboard::NativeKey::Unidentified),
            state: ButtonState::Released,
            repeat: false,
            text: None,
            window: Entity::PLACEHOLDER,
        });
        app.update();
        // Old key no longer fires the action.
        app.world_mut().write_message(KeyboardInput {
            key_code: KeyCode::Digit2,
            logical_key: Key::Unidentified(bevy::input::keyboard::NativeKey::Unidentified),
            state: ButtonState::Pressed,
            repeat: false,
            text: None,
            window: Entity::PLACEHOLDER,
        });
        app.update();
        assert!(
            !app.world()
                .resource::<ButtonInput<KeyCode>>()
                .pressed(KeyCode::Digit2),
            "old Digit2 unbound after remap"
        );
        app.world_mut().write_message(KeyboardInput {
            key_code: KeyCode::Digit2,
            logical_key: Key::Unidentified(bevy::input::keyboard::NativeKey::Unidentified),
            state: ButtonState::Released,
            repeat: false,
            text: None,
            window: Entity::PLACEHOLDER,
        });
        app.update();
        app.world_mut().write_message(KeyboardInput {
            key_code: KeyCode::KeyX,
            logical_key: Key::Unidentified(bevy::input::keyboard::NativeKey::Unidentified),
            state: ButtonState::Pressed,
            repeat: false,
            text: None,
            window: Entity::PLACEHOLDER,
        });
        app.update();
        let kb = app.world().resource::<ButtonInput<KeyCode>>();
        assert!(kb.pressed(KeyCode::KeyB), "X drives Bandage");
        assert!(!kb.pressed(KeyCode::KeyX));
    }

    #[test]
    fn kr1_panel_toggle_capture_escape_and_live_capture_keys_do_not_leak() {
        let mut app = app();
        assert!(!app.world().resource::<KeybindPanel>().open);
        tap(&mut app, KeyCode::KeyO);
        assert!(
            app.world().resource::<KeybindPanel>().open,
            "O opens the Keybinds panel"
        );
        // Start listening for Bandage, then press N.
        app.world_mut().resource_mut::<KeybindPanel>().capture =
            CaptureState::Listening(KeybindAction::Bandage);
        tap(&mut app, KeyCode::KeyX);
        assert_eq!(map(&app).key(KeybindAction::Bandage), KeyCode::KeyX);
        assert_eq!(
            app.world().resource::<KeybindPanel>().capture,
            CaptureState::Idle
        );
        // Esc while listening cancels and keeps the panel open.
        app.world_mut().resource_mut::<KeybindPanel>().capture =
            CaptureState::Listening(KeybindAction::Combine);
        tap(&mut app, KeyCode::Escape);
        let p = app.world().resource::<KeybindPanel>();
        assert!(p.open && p.capture == CaptureState::Idle);
        assert_eq!(map(&app).key(KeybindAction::Combine), KeyCode::Digit5);
        // Esc closes the panel.
        tap(&mut app, KeyCode::Escape);
        assert!(!app.world().resource::<KeybindPanel>().open);
        // X now drives Bandage live.
        app.world_mut().write_message(KeyboardInput {
            key_code: KeyCode::KeyX,
            logical_key: Key::Unidentified(bevy::input::keyboard::NativeKey::Unidentified),
            state: ButtonState::Pressed,
            repeat: false,
            text: None,
            window: Entity::PLACEHOLDER,
        });
        app.update();
        assert!(app
            .world()
            .resource::<ButtonInput<KeyCode>>()
            .pressed(KeyCode::KeyB));
    }

    #[test]
    fn kr1_dynamic_hint_formatting_follows_binds_and_keeps_default_text() {
        let legend =
            "I close · 1–3 highlight · R allocate · 4 equip · 5 combine · 6 salvage · B bandage";
        let mut m = KeybindMap::default();
        assert_eq!(
            legend_with_binds(legend, &m),
            legend,
            "defaults keep the exact legend"
        );
        let pad = "D-pad Down close · 1–3 highlight · D-pad Up allocate · 4 equip · 5 combine · 6 salvage · B bandage";
        assert_eq!(legend_with_binds(pad, &m), pad);
        m.rebind(KeybindAction::Bandage, KeyCode::KeyX);
        m.rebind(KeybindAction::Combine, KeyCode::Digit8);
        let want =
            "I close · 1–3 highlight · R allocate · 4 equip · 8 combine · 6 salvage · X bandage";
        assert_eq!(legend_with_binds(legend, &m), want);
        assert_eq!(legend_with_binds(want, &m), want, "idempotent");
        assert_eq!(legend_with_binds(pad, &m), "D-pad Down close · 1–3 highlight · D-pad Up allocate · 4 equip · 8 combine · 6 salvage · X bandage");
        m.rebind(KeybindAction::Inventory, KeyCode::KeyY);
        assert!(legend_with_binds(legend, &m).starts_with("Y close"));
    }

    #[test]
    fn hfr1_inventory_footer_share_wording_follows_remapped_allocate() {
        let legend =
            "I close · 1–3 choose · R share with the yard · 4 equip · 5 combine · 6 salvage · B bandage";
        let pad = "D-pad Down close · 1–3 choose · D-pad Up share with the yard · 4 equip · 5 combine · 6 salvage · B bandage";
        let mut m = KeybindMap::default();
        assert_eq!(
            legend_with_binds(legend, &m),
            legend,
            "defaults keep the exact legend"
        );
        assert_eq!(legend_with_binds(pad, &m), pad);
        m.rebind(KeybindAction::Allocate, KeyCode::KeyX);
        let want =
            "I close · 1–3 choose · X share with the yard · 4 equip · 5 combine · 6 salvage · B bandage";
        assert_eq!(legend_with_binds(legend, &m), want);
        assert_eq!(legend_with_binds(want, &m), want, "idempotent");
        assert_eq!(
            legend_with_binds(pad, &m),
            pad,
            "controller legend keeps D-pad Up"
        );
    }

    #[test]
    fn kr1_inventory_legend_entity_follows_live_binds() {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::input::InputPlugin,
            crate::input::InputPlugin,
            KeybindRemapPlugin,
        ))
        .insert_resource(LocalSettingsState {
            inner: LocalSettings::peace_defaults(),
            dirty: false,
        })
        .insert_resource(LaunchDoor::InYard)
        .add_message::<bevy::window::WindowCloseRequested>()
        .add_message::<AppExit>();
        let e = app.world_mut().spawn((Text::new("I close · 1–3 highlight · R allocate · 4 equip · 5 combine · 6 salvage · B bandage"), SatchelLegend)).id();
        app.update();
        app.update();
        assert_eq!(
            app.world().get::<Text>(e).unwrap().as_str(),
            "I close · 1–3 highlight · R allocate · 4 equip · 5 combine · 6 salvage · B bandage"
        );
        app.world_mut()
            .resource_mut::<KeybindMap>()
            .rebind(KeybindAction::Bandage, KeyCode::KeyX);
        app.update();
        app.update();
        assert_eq!(
            app.world().get::<Text>(e).unwrap().as_str(),
            "I close · 1–3 highlight · R allocate · 4 equip · 5 combine · 6 salvage · X bandage"
        );
    }

    const CLERK_RESERVED: [(KeyCode, &str); 9] = [
        (KeyCode::KeyK, "K is reserved (Close-Up)"),
        (KeyCode::KeyV, "V is reserved (worker droid panel)"),
        (KeyCode::Digit7, "7 is reserved (salvage cancel)"),
        (KeyCode::ShiftRight, "Right Shift is reserved (sprint)"),
        (KeyCode::ArrowUp, "Up is reserved (movement and menus)"),
        (KeyCode::ArrowDown, "Down is reserved (movement and menus)"),
        (KeyCode::ArrowLeft, "Left is reserved (movement and menus)"),
        (
            KeyCode::ArrowRight,
            "Right is reserved (movement and menus)",
        ),
        (KeyCode::KeyN, "N is reserved (Controls)"),
    ];

    #[test]
    fn kr1_reserved_live_keys_are_refused_with_notice_and_leave_binds_unchanged() {
        for (key, notice) in CLERK_RESERVED {
            assert!(!SUPPORTED_KEYS.contains(&key), "{key:?} not bindable");
            for action in [
                KeybindAction::Bandage,
                KeybindAction::Ability1,
                KeybindAction::Jump,
                KeybindAction::Inventory,
            ] {
                let mut m = KeybindMap::default();
                let before = m.clone();
                assert_eq!(
                    m.rebind(action, key),
                    RebindOutcome::Refused(notice.to_string()),
                    "{action:?} -> {key:?}"
                );
                assert_eq!(m, before, "{action:?} -> {key:?} leaves binds unchanged");
            }
        }
        // Every reserved live key is refused for every listed action, and none is a default.
        for (key, _) in RESERVED_LIVE_KEYS {
            assert!(
                !KeybindAction::ALL.iter().any(|a| a.default_key() == key),
                "{key:?}"
            );
            for action in KeybindAction::ALL {
                let mut m = KeybindMap::default();
                assert!(
                    matches!(m.rebind(action, key), RebindOutcome::Refused(_)),
                    "{action:?} {key:?}"
                );
                assert!(m.is_default());
            }
        }
        // No reserved live key sneaks in through a swap either.
        let mut m = KeybindMap::default();
        m.rebind(KeybindAction::Bandage, KeyCode::KeyX);
        assert!(matches!(
            m.rebind(KeybindAction::Interact, KeyCode::KeyK),
            RebindOutcome::Refused(_)
        ));
        assert_eq!(m.key(KeybindAction::Bandage), KeyCode::KeyX);
    }

    #[test]
    fn kr1_capture_refuses_reserved_live_keys_with_notice_and_keeps_listening() {
        for (key, notice) in CLERK_RESERVED {
            let mut m = KeybindMap::default();
            let mut p = KeybindPanel {
                open: true,
                capture: CaptureState::Listening(KeybindAction::Bandage),
                ..Default::default()
            };
            assert!(!p.feed_key(&mut m, key));
            assert_eq!(p.capture, CaptureState::Listening(KeybindAction::Bandage));
            assert!(p.notice.starts_with(notice), "{}", p.notice);
            assert!(!p.notice_good);
            assert!(m.is_default());
            // Esc still cancels afterwards, and a free key still binds.
            assert!(p.feed_key(&mut m, KeyCode::KeyX));
            assert_eq!(m.key(KeybindAction::Bandage), KeyCode::KeyX);
        }
    }

    #[test]
    fn kr1_saved_reserved_live_keys_are_dropped_on_load() {
        let raw = r#"{"schema":"powrush_settings_v1","keybinds":{"bandage":"KeyN","ability1":"Digit7","combine":"KeyK","salvage":"KeyV","ability2":"ArrowUp","ability3":"ShiftRight","ability4":"KeyX"}}"#;
        let saved = saved_keybinds_from_json(raw);
        assert_eq!(saved.len(), 7, "the saved object is read as written");
        let mut m = KeybindMap::default();
        m.load_extended(&saved);
        for a in [
            KeybindAction::Bandage,
            KeybindAction::Ability1,
            KeybindAction::Combine,
            KeybindAction::Salvage,
            KeybindAction::Ability2,
            KeybindAction::Ability3,
        ] {
            assert_eq!(
                m.key(a),
                a.default_key(),
                "{a:?} drops its reserved saved key"
            );
        }
        assert_eq!(
            m.key(KeybindAction::Ability4),
            KeyCode::KeyX,
            "free saved key still loads"
        );
        // Corrupted ids are ignored too.
        let mut c = KeybindMap::default();
        c.load_extended(&saved_keybinds_from_json(
            r#"{"keybinds":{"bandage":"NotAKey","salvage":7}}"#,
        ));
        assert!(c.is_default());
        // Hand-edited fixed keys (Esc, Tab, Enter, L, Q, G, C, P) are dropped too.
        let fixed_saved = saved_keybinds_from_json(
            r#"{"keybinds":{"bandage":"Escape","combine":"Tab","salvage":"Enter","ability1":"KeyL","ability2":"KeyQ","ability3":"KeyG","ability4":"KeyP","toggle_keybinds":"KeyC"}}"#,
        );
        assert_eq!(fixed_saved.len(), 8, "fixed-key ids are read as written");
        let mut f = KeybindMap::default();
        f.load_extended(&fixed_saved);
        for a in KeybindAction::EXTENDED {
            assert_eq!(f.key(a), a.default_key(), "{a:?} drops its fixed saved key");
        }
    }

    fn temp_settings(tag: &str) -> std::path::PathBuf {
        static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "kr1-test-{}-{tag}-{n}-{}.json",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or_default()
        ))
    }

    #[test]
    fn kr1_test_apps_never_touch_shared_settings_and_file_store_round_trips() {
        // Unit-test builds default to no disk I/O: no $HOME, no POWRUSH_USER_DIR.
        assert_eq!(
            KeybindStore::default(),
            KeybindStore(KeybindStoreTarget::Disabled)
        );
        let probe = app();
        assert_eq!(
            probe.world().resource::<KeybindStore>().0,
            KeybindStoreTarget::Disabled
        );
        let mut m = KeybindMap::default();
        assert_eq!(
            m.rebind(KeybindAction::Bandage, KeyCode::KeyX),
            RebindOutcome::Bound
        );
        assert!(!persist_extended(&m, &KeybindStore::default()).unwrap());

        // An explicit per-test file round-trips boot load, save and the exit guard.
        let path = temp_settings("store");
        std::fs::write(
            &path,
            r#"{"schema":"powrush_settings_v1","age_confirmed":true}"#,
        )
        .unwrap();
        let store = KeybindStore(KeybindStoreTarget::File(path.clone()));
        {
            let mut app = App::new();
            app.add_plugins(MinimalPlugins)
                .add_message::<KeyboardInput>()
                .add_message::<bevy::input::mouse::MouseButtonInput>()
                .add_message::<bevy::input::touch::TouchInput>()
                .init_resource::<ButtonInput<KeyCode>>()
                .insert_resource(store.clone())
                .insert_resource(LocalSettingsState {
                    inner: LocalSettings::peace_defaults(),
                    dirty: false,
                })
                .add_plugins((
                    bevy::input::InputPlugin,
                    crate::input::InputPlugin,
                    KeybindRemapPlugin,
                ))
                .insert_resource(LaunchDoor::InYard);
            app.update();
            assert!(map(&app).is_default());
            app.world_mut()
                .resource_mut::<KeybindMap>()
                .rebind(KeybindAction::Bandage, KeyCode::KeyX);
            for _ in 0..16 {
                app.update();
            }
            // Dropping the world runs the exit guard.
        }
        let raw = std::fs::read_to_string(&path).unwrap();
        assert_eq!(
            saved_keybinds_from_json(&raw)
                .get("bandage")
                .map(String::as_str),
            Some("KeyX")
        );
        let mut boot = App::new();
        boot.add_plugins(MinimalPlugins)
            .add_message::<KeyboardInput>()
            .add_message::<bevy::input::mouse::MouseButtonInput>()
            .add_message::<bevy::input::touch::TouchInput>()
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(store)
            .insert_resource(LocalSettingsState {
                inner: LocalSettings::peace_defaults(),
                dirty: false,
            })
            .add_plugins((
                bevy::input::InputPlugin,
                crate::input::InputPlugin,
                KeybindRemapPlugin,
            ))
            .insert_resource(LaunchDoor::InYard);
        boot.update();
        assert_eq!(map(&boot).key(KeybindAction::Bandage), KeyCode::KeyX);
        let _ = std::fs::remove_file(&path);

        // A sibling App with the default store still boots the defaults.
        let fresh = app();
        assert!(
            map(&fresh).is_default(),
            "default store never reads another test's file"
        );
    }

    #[test]
    fn kr1_tooltip_hints_follow_combine_and_salvage_binds() {
        use crate::ui_tooltip_compare::hint_with_binds;
        let mut m = KeybindMap::default();
        for hint in [
            "Equipped now · 5 combine · 6 salvage",
            "5 combines onto equipped gear · 6 salvages",
        ] {
            assert_eq!(
                hint_with_binds(hint, &m),
                hint,
                "defaults keep the hint identical"
            );
        }
        assert_eq!(
            m.rebind(KeybindAction::Combine, KeyCode::Digit8),
            RebindOutcome::Bound
        );
        assert_eq!(
            m.rebind(KeybindAction::Salvage, KeyCode::KeyY),
            RebindOutcome::Bound
        );
        assert_eq!(
            hint_with_binds("Equipped now · 5 combine · 6 salvage", &m),
            "Equipped now · 8 combine · Y salvage"
        );
        assert_eq!(
            hint_with_binds("5 combines onto equipped gear · 6 salvages", &m),
            "8 combines onto equipped gear · Y salvages"
        );
        assert_eq!(hint_with_binds("4 equips", &m), "4 equips");
    }
}
