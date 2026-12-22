//! client/src/input.rs
//! Player input — INPUT_CANON one Use verb (I0 / v23.2.64)
//!
//! Layers: Pointer · Move · Use · Menu · Sheets · Look.
//! Keyboard+mouse Peace: WASD · Shift sprint · Space jump · **E = Use**.
//! Gamepad: **South = Use** (when `gamepad_south_use`); Jump = LB / LeftTrigger
//! (not South); Sprint per `sprint_mode`; Start = Pause (wired in title_screen).
//! Device changes *how you point*, never *what Use means*.
//!
//! No second Use verb. No combat face. Soft GPU first-class.
//! Contact: info@Rathor.ai · Yoi ⚡

use bevy::input::keyboard::KeyboardInput;
use bevy::input::mouse::MouseButtonInput;
use bevy::input::touch::TouchInput;
use bevy::input::{ButtonState, InputSystems};
use bevy::prelude::*;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

use crate::local_settings::LocalSettingsState;
use crate::soft_play_bindings;
use shared::local_settings::LocalSettings;

/// Default left-stick deadzone (Peace desktop).
pub const STICK_DEADZONE: f32 = 0.18;

#[derive(Resource, Default, Debug)]
pub struct PlayerInput {
    pub movement: Vec2,
    pub ability_slot: Option<u32>,
    /// World Use / interact / soft harvest (E or gamepad South when enabled).
    /// Just-pressed edge. The 0.120 s feel-move buffer still folds into this flag.
    pub interact: bool,
    /// Same Use sources, held this frame: canonical E (after the remap path)
    /// or the first gamepad's Use button. Edit mode clears this with `interact`.
    pub interact_held: bool,
    /// Jump (Space; gamepad LeftTrigger/LeftBumper when South is Use).
    pub jump: bool,
    /// Sprint held (Shift; gamepad per sprint_mode).
    pub sprint: bool,
    /// Pad Start/Options edge — title_screen treats like Esc pause toggle.
    pub pause_toggle: bool,
    /// Pad West edge — sheet Q path (house / fabricator face).
    pub sheet_q: bool,
    /// Pad North edge — sheet L path (ledger).
    pub sheet_l: bool,
}

/// Last pointing device seen — drives `on_screen_sticks=auto`.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LastPointerKind {
    #[default]
    Mouse,
    Touch,
    Pad,
}

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct InputMapSet;

/// PreUpdate chain that copies physical Peace keys onto the canon action keys.
/// Edit mode's key guard runs after this set.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct PeaceRemapSet;

/// Physical keyboard state retained before custom source keys are consumed.
#[derive(Resource, Default)]
struct PhysicalKeyboard {
    pressed: HashSet<KeyCode>,
    just_pressed: HashSet<KeyCode>,
    just_released: HashSet<KeyCode>,
}

pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(PlayerInput::default())
            .insert_resource(LastPointerKind::default())
            .init_resource::<PhysicalKeyboard>()
            .configure_sets(Update, InputMapSet)
            .configure_sets(PreUpdate, PeaceRemapSet.after(InputSystems))
            .add_systems(
                PreUpdate,
                (capture_physical_keyboard, remap_peace_keyboard)
                    .chain()
                    .in_set(PeaceRemapSet),
            )
            .add_systems(
                Update,
                (track_last_pointer_kind, handle_player_input)
                    .chain()
                    .in_set(InputMapSet),
            )
            // No resource → this system does not run. No `--script` stays on the device path.
            // Idempotent: WindowPlugin already registers this message in the full client.
            .add_message::<bevy::window::WindowCloseRequested>()
            .add_systems(
                Update,
                apply_script_timeline
                    .after(handle_player_input)
                    .in_set(InputMapSet)
                    .run_if(resource_exists::<ScriptTimeline>),
            )
            // `First`, before Update and Last. A winit close is written before
            // `app.update()`, so the yard save and `close_when_requested` (Last)
            // both see it this frame. This system is that write.
            .add_systems(
                First,
                send_scripted_window_close.run_if(resource_exists::<ScriptTimeline>),
            );
    }
}

fn capture_physical_keyboard(
    mut events: MessageReader<KeyboardInput>,
    mut physical: ResMut<PhysicalKeyboard>,
) {
    physical.just_pressed.clear();
    physical.just_released.clear();
    for event in events.read() {
        match event.state {
            ButtonState::Pressed => {
                if physical.pressed.insert(event.key_code) {
                    physical.just_pressed.insert(event.key_code);
                }
            }
            ButtonState::Released => {
                if physical.pressed.remove(&event.key_code) {
                    physical.just_released.insert(event.key_code);
                }
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct KeyState {
    pressed: bool,
    just_pressed: bool,
    just_released: bool,
}

fn key_state(keyboard: &PhysicalKeyboard, key: KeyCode) -> KeyState {
    KeyState {
        pressed: keyboard.pressed.contains(&key),
        just_pressed: keyboard.just_pressed.contains(&key),
        just_released: keyboard.just_released.contains(&key),
    }
}

fn either_key_state(keyboard: &PhysicalKeyboard, left: KeyCode, right: KeyCode) -> KeyState {
    let left = key_state(keyboard, left);
    let right = key_state(keyboard, right);
    KeyState {
        pressed: left.pressed || right.pressed,
        just_pressed: left.just_pressed || right.just_pressed,
        just_released: left.just_released || right.just_released,
    }
}

fn write_key_state(keyboard: &mut ButtonInput<KeyCode>, key: KeyCode, state: KeyState) {
    keyboard.reset(key);
    if state.pressed {
        keyboard.press(key);
        if !state.just_pressed {
            keyboard.clear_just_pressed(key);
        }
    } else if state.just_released {
        // Recreate the release edge after reset so held-E/release consumers keep working.
        keyboard.press(key);
        keyboard.clear_just_pressed(key);
        keyboard.release(key);
    }
}

/// Translate persisted physical Peace keys onto the existing INPUT_CANON action keys.
///
/// Existing systems continue to consume one E Use, I satchel, H hide, R allocate, and the
/// canonical locomotion keys. A completely default/legacy settings file takes the exact old
/// keyboard path. Custom physical keys are consumed here so they do not also fire unrelated
/// fixed bindings.
fn remap_peace_keyboard(
    settings: Res<LocalSettingsState>,
    physical: Res<PhysicalKeyboard>,
    mut keyboard: ResMut<ButtonInput<KeyCode>>,
) {
    apply_peace_keyboard(&settings.inner, &physical, &mut keyboard);
}

fn apply_peace_keyboard(
    cfg: &LocalSettings,
    physical: &PhysicalKeyboard,
    keyboard: &mut ButtonInput<KeyCode>,
) {
    if cfg.peace_keys_are_default() {
        return;
    }

    let sprint_source = soft_play_bindings::peace_key_code(cfg.key_sprint);
    let sprint_state = if cfg.key_sprint == shared::local_settings::PeaceKey::LeftShift {
        // An unrelated remap must not remove the existing either-Shift default.
        either_key_state(
            physical,
            soft_play_bindings::SPRINT_LEFT,
            soft_play_bindings::SPRINT_RIGHT,
        )
    } else {
        key_state(physical, sprint_source)
    };

    let bindings = [
        (
            soft_play_bindings::MOVE_UP,
            soft_play_bindings::peace_key_code(cfg.key_move_up),
            key_state(
                physical,
                soft_play_bindings::peace_key_code(cfg.key_move_up),
            ),
        ),
        (
            soft_play_bindings::MOVE_DOWN,
            soft_play_bindings::peace_key_code(cfg.key_move_down),
            key_state(
                physical,
                soft_play_bindings::peace_key_code(cfg.key_move_down),
            ),
        ),
        (
            soft_play_bindings::MOVE_LEFT,
            soft_play_bindings::peace_key_code(cfg.key_move_left),
            key_state(
                physical,
                soft_play_bindings::peace_key_code(cfg.key_move_left),
            ),
        ),
        (
            soft_play_bindings::MOVE_RIGHT,
            soft_play_bindings::peace_key_code(cfg.key_move_right),
            key_state(
                physical,
                soft_play_bindings::peace_key_code(cfg.key_move_right),
            ),
        ),
        (
            soft_play_bindings::JUMP,
            soft_play_bindings::peace_key_code(cfg.key_jump),
            key_state(physical, soft_play_bindings::peace_key_code(cfg.key_jump)),
        ),
        (soft_play_bindings::SPRINT_LEFT, sprint_source, sprint_state),
        (
            soft_play_bindings::INTERACT,
            soft_play_bindings::peace_key_code(cfg.key_use),
            key_state(physical, soft_play_bindings::peace_key_code(cfg.key_use)),
        ),
        (
            soft_play_bindings::INVENTORY,
            soft_play_bindings::peace_key_code(cfg.key_satchel),
            key_state(
                physical,
                soft_play_bindings::peace_key_code(cfg.key_satchel),
            ),
        ),
        (
            soft_play_bindings::HIDE_GUIDANCE,
            soft_play_bindings::peace_key_code(cfg.key_hide),
            key_state(physical, soft_play_bindings::peace_key_code(cfg.key_hide)),
        ),
        (
            soft_play_bindings::ALLOCATE,
            soft_play_bindings::peace_key_code(cfg.key_allocate),
            key_state(
                physical,
                soft_play_bindings::peace_key_code(cfg.key_allocate),
            ),
        ),
    ];

    // Clear every destination and every custom source before rebuilding canonical state.
    for (canonical, source, _) in bindings {
        keyboard.reset(canonical);
        keyboard.reset(source);
    }
    keyboard.reset(soft_play_bindings::SPRINT_RIGHT);

    for (canonical, _, state) in bindings {
        write_key_state(keyboard, canonical, state);
    }
}

fn track_last_pointer_kind(
    mut last: ResMut<LastPointerKind>,
    mut mouse: MessageReader<MouseButtonInput>,
    mut touch: MessageReader<TouchInput>,
    gamepads: Query<&Gamepad>,
) {
    // POINTER-KIND-DRAIN-1. Drain both readers every frame. Stopping at the first message left
    // a same-frame click unread, and it flipped Touch back to Mouse one frame later.
    let touched = touch.read().count() > 0;
    let clicked = mouse.read().count() > 0;
    if touched {
        *last = LastPointerKind::Touch;
        return;
    }
    if clicked {
        *last = LastPointerKind::Mouse;
        return;
    }
    // Any connected pad activity → Pad (hot-plug: first query hit is P1).
    // INPUT-CLIPPY-LOOPS-1. Read the first pad directly instead of a loop that always breaks.
    if let Some(gamepad) = gamepads.iter().next() {
        let active_btn = [
            GamepadButton::South,
            GamepadButton::East,
            GamepadButton::West,
            GamepadButton::North,
            GamepadButton::Start,
            GamepadButton::Select,
            GamepadButton::LeftTrigger,
            GamepadButton::RightTrigger,
            GamepadButton::LeftThumb,
            GamepadButton::RightThumb,
        ]
        .iter()
        .any(|button| gamepad.pressed(*button) || gamepad.just_pressed(*button));
        if active_btn {
            *last = LastPointerKind::Pad;
            return;
        }
        let lx = gamepad.get(GamepadAxis::LeftStickX).unwrap_or(0.0);
        let ly = gamepad.get(GamepadAxis::LeftStickY).unwrap_or(0.0);
        if lx.abs() > STICK_DEADZONE || ly.abs() > STICK_DEADZONE {
            *last = LastPointerKind::Pad;
        }
    }
}

pub(crate) fn handle_player_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    settings: Res<LocalSettingsState>,
    edit: Option<Res<crate::hud_edit_mode::HudEditMode>>,
    mut player_input: ResMut<PlayerInput>,
) {
    let cfg = &settings.inner;
    let mut movement = Vec2::ZERO;

    // Keyboard (WASD + arrows)
    if keyboard.pressed(KeyCode::KeyW) || keyboard.pressed(KeyCode::ArrowUp) {
        movement.y += 1.0;
    }
    if keyboard.pressed(KeyCode::KeyS) || keyboard.pressed(KeyCode::ArrowDown) {
        movement.y -= 1.0;
    }
    if keyboard.pressed(KeyCode::KeyA) || keyboard.pressed(KeyCode::ArrowLeft) {
        movement.x -= 1.0;
    }
    if keyboard.pressed(KeyCode::KeyD) || keyboard.pressed(KeyCode::ArrowRight) {
        movement.x += 1.0;
    }

    // Gamepad left stick — Player 1 = first connected (hot-plug safe).
    // INPUT-CLIPPY-LOOPS-1. The first pad, read directly instead of a loop that always breaks.
    let pad = gamepads.iter().next();
    if let Some(gamepad) = pad {
        let lx = gamepad.get(GamepadAxis::LeftStickX).unwrap_or(0.0);
        let ly = gamepad.get(GamepadAxis::LeftStickY).unwrap_or(0.0);
        if lx.abs() > STICK_DEADZONE {
            movement.x += lx;
        }
        if ly.abs() > STICK_DEADZONE {
            movement.y += ly;
        }
    }

    if movement.length_squared() > 1.0 {
        movement = movement.normalize();
    }
    player_input.movement = movement;

    // Ability slots 1–4
    player_input.ability_slot = if keyboard.just_pressed(KeyCode::Digit1) {
        Some(0)
    } else if keyboard.just_pressed(KeyCode::Digit2) || pad.is_some_and(|g| g.just_pressed(GamepadButton::RightTrigger)) {
        Some(1)
    } else if keyboard.just_pressed(KeyCode::Digit3) {
        Some(2)
    } else if keyboard.just_pressed(KeyCode::Digit4) {
        Some(3)
    } else {
        None
    };

    let kb_use = keyboard.just_pressed(soft_play_bindings::INTERACT);
    let pad_use = pad
        .map(|g| pad_use_just_pressed(g, cfg.gamepad_south_use))
        .unwrap_or(false);
    let kb_held = keyboard.pressed(soft_play_bindings::INTERACT);
    let pad_held = pad
        .map(|g| pad_use_held(g, cfg.gamepad_south_use))
        .unwrap_or(false);
    // One Use edge — keyboard E and South alias must not double-fire same frame.
    // Q17: edit mode kills Use. WASD, jump, and sprint above stay live.
    // The held level uses that same gate and the same two sources.
    let editing = edit.as_ref().is_some_and(|mode| mode.active);
    player_input.interact = if editing {
        false
    } else {
        use_edge(kb_use, pad_use)
    };
    player_input.interact_held = if editing { false } else { kb_held || pad_held };

    let kb_jump = keyboard.just_pressed(soft_play_bindings::JUMP);
    let pad_jump = pad
        .map(|g| pad_jump_just_pressed(g, cfg.gamepad_south_use))
        .unwrap_or(false);
    player_input.jump = kb_jump || pad_jump;

    let kb_sprint = keyboard.pressed(KeyCode::ShiftLeft) || keyboard.pressed(KeyCode::ShiftRight);
    let pad_sprint = pad
        .map(|g| pad_sprint_pressed(g, cfg.sprint_mode.as_str()))
        .unwrap_or(false);
    player_input.sprint = kb_sprint || pad_sprint;

    player_input.pause_toggle = if editing {
        false
    } else {
        pad.map(|g| g.just_pressed(GamepadButton::Start))
            .unwrap_or(false)
    };
    player_input.sheet_q = if editing {
        false
    } else {
        pad.map(|g| g.just_pressed(GamepadButton::West))
            .unwrap_or(false)
    };
    player_input.sheet_l = pad
        .map(|g| g.just_pressed(GamepadButton::North))
        .unwrap_or(false);
}

/// Collapse keyboard+pad Use edges into one verb fire.
pub fn use_edge(keyboard_use: bool, pad_use: bool) -> bool {
    keyboard_use || pad_use
}

/// Pure: pad Use when South maps to Use.
pub fn pad_use_just_pressed(gamepad: &Gamepad, gamepad_south_use: bool) -> bool {
    if !gamepad_south_use {
        return false;
    }
    gamepad.just_pressed(GamepadButton::South)
}

/// Pure: pad Use held when South maps to Use. Same button as [`pad_use_just_pressed`].
fn pad_use_held(gamepad: &Gamepad, gamepad_south_use: bool) -> bool {
    if !gamepad_south_use {
        return false;
    }
    gamepad.pressed(GamepadButton::South)
}

/// Pure helper for unit tests — South maps to Use iff enabled.
pub fn south_is_use(gamepad_south_use: bool) -> bool {
    gamepad_south_use
}

/// Jump on pad: when South is Use, jump is LeftTrigger or LeftBumper (LB).
/// When South is not Use, South remains jump (legacy escape hatch).
pub fn pad_jump_just_pressed(gamepad: &Gamepad, gamepad_south_use: bool) -> bool {
    if gamepad_south_use {
        // Bevy 0.15: LeftTrigger is still the bumper; LeftTrigger2 is the analog trigger.
        gamepad.just_pressed(GamepadButton::LeftTrigger)
    } else {
        gamepad.just_pressed(GamepadButton::South)
    }
}

/// Sprint hold from pad per sprint_mode (stick / trigger / key).
/// `key` = keyboard Shift only (no pad sprint).
/// `stick` = LeftThumb (stick click).
/// `trigger` = LeftTrigger2 (LT analog digital).
pub fn pad_sprint_pressed(gamepad: &Gamepad, sprint_mode: &str) -> bool {
    match sprint_mode.trim().to_ascii_lowercase().as_str() {
        "stick" => gamepad.pressed(GamepadButton::LeftThumb),
        "trigger" => gamepad.pressed(GamepadButton::LeftTrigger2),
        _ => false, // key = Shift only
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum PadVerb { Move, Jump, Sprint, Use, Satchel, Allocate, Flow, Reserve, Chart, SheetQ, Ledger, Embassy, Hide }
pub(crate) fn pad_hint(verb: PadVerb, settings: &LocalSettings) -> Option<&'static str> {
    let south = settings.gamepad_south_use;
    let mode = settings.sprint_mode.trim().to_ascii_lowercase();
    match verb {
        PadVerb::Embassy | PadVerb::Hide => None,
        PadVerb::Use if !south => None,
        PadVerb::Sprint if mode != "stick" && mode != "trigger" => None,
        PadVerb::Move => Some("left stick"),
        PadVerb::Jump => Some(if south { "LB" } else { "A" }),
        PadVerb::Sprint => Some(if mode == "stick" { "LS" } else { "LT" }),
        PadVerb::Use => Some("A"),
        PadVerb::Satchel => Some("D-pad Down"),
        PadVerb::Allocate => Some("D-pad Up"),
        PadVerb::Flow => Some("D-pad Left"),
        PadVerb::Reserve => Some("D-pad Right"),
        PadVerb::Chart => Some("View"),
        PadVerb::SheetQ => Some("X"),
        PadVerb::Ledger => Some("Y"),
    }
}
pub(crate) fn apply_pad_tokens(line: &mut String, row: &[(&str, PadVerb)], settings: &LocalSettings) {
    for &(key, verb) in row {
        if let Some(hint) = pad_hint(verb, settings) {
            if let Some(at) = line.find(key) { line.replace_range(at..at + key.len(), hint); }
        }
    }
}

/// Resolve overlay visibility from settings + last pointer (pure).
pub fn overlay_sticks_visible(settings: &LocalSettings, last: LastPointerKind) -> bool {
    settings.resolve_on_screen_sticks(last == LastPointerKind::Touch)
}

/// One row of a `--script` timeline.
///
/// `seconds` is [`Time::elapsed_secs_f64`]. From that time on, `move_x` /
/// `move_y` are [`PlayerInput::movement`] and `use_held` is the Use level.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScriptSample {
    pub seconds: f64,
    pub move_x: f32,
    pub move_y: f32,
    pub use_held: bool,
}

/// `--script <path>` timeline. `main` inserts this only when that argument is present.
///
/// Plain text. Blank lines and `#` comments are skipped. Every other line is
/// `seconds move_x move_y use_held`, split on whitespace, commas, or both.
/// `use_held` is the token `0` or `1`. Each line holds until the next one.
/// Before the first timestamp the three columns are 0.
///
/// A missing file or a bad line logs one warning and leaves device input.
///
/// Once [`Time::elapsed_secs_f64`] passes the last row's timestamp, a close is
/// marked pending (once). [`send_scripted_window_close`] in [`First`] then
/// writes one [`bevy::window::WindowCloseRequested`] for the primary window.
/// Further frames do not write another.
#[derive(Resource, Debug)]
pub struct ScriptTimeline {
    path: PathBuf,
    phase: ScriptPhase,
    /// Previous frame's `use_held` column. The Use edge is the 0→1 step.
    prev_held: bool,
    /// Latched the first frame the clock is past the last row.
    close_pending: bool,
    /// Latched after the one close message is written.
    close_sent: bool,
}

#[derive(Debug)]
enum ScriptPhase {
    Pending,
    Live(Vec<ScriptSample>),
    Fallback,
}

impl ScriptTimeline {
    pub fn from_path(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            phase: ScriptPhase::Pending,
            prev_held: false,
            close_pending: false,
            close_sent: false,
        }
    }

    /// `Ok(true)` once a timeline is live. `Ok(false)` after the one warning.
    fn ensure_loaded(&mut self) -> bool {
        match self.phase {
            ScriptPhase::Live(_) => true,
            ScriptPhase::Fallback => false,
            ScriptPhase::Pending => {
                let path = self.path.clone();
                match read_script_file(&path) {
                    Ok(samples) => {
                        self.phase = ScriptPhase::Live(samples);
                        true
                    }
                    Err(err) => {
                        warn!("--script {}: {err}", path.display());
                        self.phase = ScriptPhase::Fallback;
                        false
                    }
                }
            }
        }
    }
}

fn read_script_file(path: &Path) -> Result<Vec<ScriptSample>, String> {
    let text = std::fs::read_to_string(path).map_err(|err| err.to_string())?;
    parse_script_timeline(&text)
}

/// Parse a timeline. Bad lines are `Err`; this does not panic.
pub fn parse_script_timeline(text: &str) -> Result<Vec<ScriptSample>, String> {
    let mut samples = Vec::new();
    for (idx, line) in text.lines().enumerate() {
        let line_no = idx + 1;
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = trimmed
            .split(|c: char| c.is_whitespace() || c == ',')
            .filter(|part| !part.is_empty())
            .collect();
        if fields.len() != 4 {
            return Err(format!(
                "line {line_no}: expected seconds, move_x, move_y, use_held (0/1)"
            ));
        }
        let seconds = parse_finite_f64(fields[0])
            .ok_or_else(|| format!("line {line_no}: seconds is not a finite number"))?;
        let move_x = parse_finite_f32(fields[1])
            .ok_or_else(|| format!("line {line_no}: move_x is not a finite number"))?;
        let move_y = parse_finite_f32(fields[2])
            .ok_or_else(|| format!("line {line_no}: move_y is not a finite number"))?;
        let use_held = match fields[3] {
            "0" => false,
            "1" => true,
            _ => return Err(format!("line {line_no}: use_held must be 0 or 1")),
        };
        samples.push(ScriptSample {
            seconds,
            move_x,
            move_y,
            use_held,
        });
    }
    Ok(samples)
}

fn parse_finite_f64(text: &str) -> Option<f64> {
    let value: f64 = text.parse().ok()?;
    value.is_finite().then_some(value)
}

fn parse_finite_f32(text: &str) -> Option<f32> {
    let value: f32 = text.parse().ok()?;
    value.is_finite().then_some(value)
}

/// Greatest timestamp. That row is the end of the timeline.
fn last_row_secs(samples: &[ScriptSample]) -> Option<f64> {
    samples.iter().map(|sample| sample.seconds).reduce(f64::max)
}

/// Latest line with `seconds <= now`. Equal timestamps: the later line wins.
fn sample_at(samples: &[ScriptSample], now: f64) -> Option<&ScriptSample> {
    let mut best: Option<&ScriptSample> = None;
    for sample in samples {
        if sample.seconds <= now {
            let replace = best.is_none_or(|prev| sample.seconds >= prev.seconds);
            if replace {
                best = Some(sample);
            }
        }
    }
    best
}

/// Device reads run first. This writes movement and Use for the loaded timeline.
///
/// `interact` is the 0→1 rise of `use_held`, one frame per rise.
/// Edit mode clears `interact` and `interact_held` the same way device Use does.
///
/// When the clock passes the last row, mark one close pending. The message
/// itself is [`send_scripted_window_close`] in [`First`] on a later frame.
/// No `AppExit` here.
pub(crate) fn apply_script_timeline(
    time: Res<Time>,
    edit: Option<Res<crate::hud_edit_mode::HudEditMode>>,
    mut script: ResMut<ScriptTimeline>,
    mut player_input: ResMut<PlayerInput>,
) {
    if !script.ensure_loaded() {
        return;
    }
    let now = time.elapsed_secs_f64();
    let (move_x, move_y, held, mark_pending) = {
        let ScriptPhase::Live(samples) = &script.phase else {
            return;
        };
        let mark_pending =
            !script.close_pending && last_row_secs(samples).is_some_and(|end| now > end);
        let (move_x, move_y, held) = match sample_at(samples, now) {
            Some(sample) => (sample.move_x, sample.move_y, sample.use_held),
            None => (0.0, 0.0, false),
        };
        (move_x, move_y, held, mark_pending)
    };
    let edge = !script.prev_held && held;
    script.prev_held = held;
    player_input.movement = Vec2::new(move_x, move_y);
    let editing = edit.as_ref().is_some_and(|mode| mode.active);
    player_input.interact = if editing { false } else { edge };
    player_input.interact_held = if editing { false } else { held };
    if mark_pending {
        script.close_pending = true;
    }
}

/// One [`bevy::window::WindowCloseRequested`] for the primary window.
///
/// Runs in [`First`]. Winit writes that message before `app.update()`, so
/// `persist_in_yard_on_window_close` (Update) and `close_when_requested`
/// (Last) both see a human close on that frame. This is the same slot.
/// A missing primary window waits and does not latch.
fn send_scripted_window_close(
    mut script: ResMut<ScriptTimeline>,
    primary: Query<Entity, With<bevy::window::PrimaryWindow>>,
    mut close: MessageWriter<bevy::window::WindowCloseRequested>,
) {
    if !script.close_pending || script.close_sent {
        return;
    }
    let Ok(window) = primary.single() else {
        return;
    };
    close.write(bevy::window::WindowCloseRequested { window });
    script.close_sent = true;
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::local_settings::PeaceKey;

    #[test]
    fn use_edge_dedupes_same_frame_alias() {
        assert!(!use_edge(false, false));
        assert!(use_edge(true, false));
        assert!(use_edge(false, true));
        // Both true → still one Use (bool OR, not two events).
        assert!(use_edge(true, true));
    }

    #[test]
    fn south_maps_to_use_by_default() {
        assert!(south_is_use(true));
        assert!(!south_is_use(false));
        let s = LocalSettings::peace_defaults();
        assert!(s.gamepad_south_use);
        assert!(south_is_use(s.gamepad_south_use));
    }

    #[test]
    fn overlay_hidden_for_mouse_auto() {
        let s = LocalSettings::peace_defaults();
        assert_eq!(s.on_screen_sticks, "auto");
        assert!(!overlay_sticks_visible(&s, LastPointerKind::Mouse));
        assert!(!overlay_sticks_visible(&s, LastPointerKind::Pad));
        assert!(overlay_sticks_visible(&s, LastPointerKind::Touch));
        let mut on = s.clone();
        on.on_screen_sticks = "on".into();
        assert!(overlay_sticks_visible(&on, LastPointerKind::Mouse));
        let mut off = s.clone();
        off.on_screen_sticks = "off".into();
        assert!(!overlay_sticks_visible(&off, LastPointerKind::Touch));
    }

    #[test]
    fn sprint_mode_key_is_peace_default() {
        let s = LocalSettings::peace_defaults();
        assert!(!s.sprint_mode_is_key());
        assert!(!s.sprint_mode_is_stick());
        assert!(s.sprint_mode_is_trigger());
    }

    #[test]
    fn default_keyboard_path_is_untouched() {
        let settings = LocalSettings::peace_defaults();
        let mut keyboard = ButtonInput::default();
        keyboard.press(KeyCode::KeyE);
        keyboard.press(KeyCode::ShiftRight);

        apply_peace_keyboard(&settings, &PhysicalKeyboard::default(), &mut keyboard);

        assert!(keyboard.just_pressed(KeyCode::KeyE));
        assert!(keyboard.pressed(KeyCode::ShiftRight));
        assert!(!keyboard.pressed(KeyCode::ShiftLeft));
    }

    #[test]
    fn custom_keys_feed_existing_input_canon_and_consume_sources() {
        let mut settings = LocalSettings::peace_defaults();
        settings.key_move_up = PeaceKey::ArrowUp;
        settings.key_jump = PeaceKey::J;
        settings.key_sprint = PeaceKey::LeftControl;
        settings.key_use = PeaceKey::F;
        settings.key_satchel = PeaceKey::B;
        settings.key_hide = PeaceKey::V;
        settings.key_allocate = PeaceKey::N;
        let mut keyboard = ButtonInput::default();
        for key in [
            KeyCode::ArrowUp,
            KeyCode::KeyJ,
            KeyCode::ControlLeft,
            KeyCode::KeyF,
            KeyCode::KeyB,
            KeyCode::KeyV,
            KeyCode::KeyN,
        ] {
            keyboard.press(key);
        }
        // Old defaults are physical presses too, but a custom map replaces them.
        keyboard.press(KeyCode::KeyE);
        keyboard.press(KeyCode::Space);
        let remapped_sources = [
            KeyCode::ArrowUp,
            KeyCode::KeyJ,
            KeyCode::ControlLeft,
            KeyCode::KeyF,
            KeyCode::KeyB,
            KeyCode::KeyV,
            KeyCode::KeyN,
        ];
        let physical = PhysicalKeyboard {
            pressed: remapped_sources.into_iter().collect(),
            just_pressed: remapped_sources.into_iter().collect(),
            just_released: HashSet::new(),
        };

        apply_peace_keyboard(&settings, &physical, &mut keyboard);

        for canonical in [
            KeyCode::KeyW,
            KeyCode::Space,
            KeyCode::ShiftLeft,
            KeyCode::KeyE,
            KeyCode::KeyI,
            KeyCode::KeyH,
            KeyCode::KeyR,
        ] {
            assert!(
                keyboard.pressed(canonical),
                "{canonical:?} was not translated"
            );
            assert!(
                keyboard.just_pressed(canonical),
                "{canonical:?} lost its press edge"
            );
        }
        for source in [
            KeyCode::ArrowUp,
            KeyCode::KeyJ,
            KeyCode::ControlLeft,
            KeyCode::KeyF,
            KeyCode::KeyB,
            KeyCode::KeyV,
            KeyCode::KeyN,
        ] {
            assert!(!keyboard.pressed(source), "{source:?} was not consumed");
        }
    }

    #[test]
    fn remapped_use_preserves_release_edge_for_hold_consumers() {
        let mut settings = LocalSettings::peace_defaults();
        settings.key_use = PeaceKey::F;
        let mut keyboard = ButtonInput::default();
        keyboard.press(KeyCode::KeyF);
        keyboard.clear();
        keyboard.release(KeyCode::KeyF);
        let physical = PhysicalKeyboard {
            pressed: HashSet::new(),
            just_pressed: HashSet::new(),
            just_released: [KeyCode::KeyF].into_iter().collect(),
        };

        apply_peace_keyboard(&settings, &physical, &mut keyboard);

        assert!(!keyboard.pressed(KeyCode::KeyE));
        assert!(keyboard.just_released(KeyCode::KeyE));
        assert!(!keyboard.just_released(KeyCode::KeyF));
    }

    #[test]
    fn remapped_hold_survives_after_source_is_consumed() {
        let mut settings = LocalSettings::peace_defaults();
        settings.key_move_up = PeaceKey::ArrowUp;
        let mut physical = PhysicalKeyboard {
            pressed: [KeyCode::ArrowUp].into_iter().collect(),
            just_pressed: [KeyCode::ArrowUp].into_iter().collect(),
            just_released: HashSet::new(),
        };
        let mut keyboard = ButtonInput::default();
        keyboard.press(KeyCode::ArrowUp);

        apply_peace_keyboard(&settings, &physical, &mut keyboard);
        assert!(keyboard.pressed(KeyCode::KeyW));
        assert!(keyboard.just_pressed(KeyCode::KeyW));
        assert!(!keyboard.pressed(KeyCode::ArrowUp));

        physical.just_pressed.clear();
        keyboard.clear();
        apply_peace_keyboard(&settings, &physical, &mut keyboard);
        assert!(keyboard.pressed(KeyCode::KeyW));
        assert!(!keyboard.just_pressed(KeyCode::KeyW));
        assert!(!keyboard.pressed(KeyCode::ArrowUp));
    }

    /// POINTER-KIND-DRAIN-1. Only the pointer tracker, with the two message streams it reads.
    fn pointer_app() -> App {
        let mut app = App::new();
        app.add_plugins(bevy::MinimalPlugins)
            .add_message::<MouseButtonInput>()
            .add_message::<TouchInput>()
            .insert_resource(LastPointerKind::default())
            .add_systems(Update, track_last_pointer_kind);
        app
    }

    fn send_touch(app: &mut App, id: u64) {
        app.world_mut().write_message(TouchInput {
            phase: bevy::input::touch::TouchPhase::Started,
            position: Vec2::new(10.0, 10.0),
            window: Entity::PLACEHOLDER,
            force: None,
            id,
        });
    }

    fn send_click(app: &mut App) {
        app.world_mut().write_message(MouseButtonInput {
            button: MouseButton::Left,
            state: bevy::input::ButtonState::Pressed,
            window: Entity::PLACEHOLDER,
        });
    }

    /// POINTER-KIND-DRAIN-1. A touch and a mouse press in the same frame (a touch screen that also
    /// emits a synthetic click) read as Touch, and stay Touch on the next, quiet frame.
    #[test]
    fn pkd1_touch_and_click_in_one_frame_stay_touch() {
        let mut app = pointer_app();
        send_touch(&mut app, 1);
        send_click(&mut app);
        app.update();
        assert_eq!(*app.world().resource::<LastPointerKind>(), LastPointerKind::Touch);
        app.update();
        assert_eq!(
            *app.world().resource::<LastPointerKind>(),
            LastPointerKind::Touch,
            "a same-frame click was read a frame late and flipped the pointer to Mouse"
        );
    }

    /// POINTER-KIND-DRAIN-1. Plain cases: a click alone is Mouse, a touch alone is Touch, a later
    /// click after a touch is Mouse again.
    #[test]
    fn pkd1_single_streams_pick_their_kind() {
        let mut app = pointer_app();
        send_click(&mut app);
        app.update();
        assert_eq!(*app.world().resource::<LastPointerKind>(), LastPointerKind::Mouse);
        send_touch(&mut app, 2);
        send_touch(&mut app, 3);
        app.update();
        assert_eq!(*app.world().resource::<LastPointerKind>(), LastPointerKind::Touch);
        app.update();
        assert_eq!(*app.world().resource::<LastPointerKind>(), LastPointerKind::Touch);
        send_click(&mut app);
        app.update();
        assert_eq!(*app.world().resource::<LastPointerKind>(), LastPointerKind::Mouse);
    }

    /// INPUT-CLIPPY-LOOPS-1. Two pads: only the first connected one is P1. Its stick moves the
    /// player and marks the pointer Pad; a second pad's stick or buttons do neither.
    fn icl1_two_pads(first_x: f32, second_x: f32, second_south: bool) -> (Vec2, LastPointerKind) {
        let mut app = input_app();
        app.add_message::<MouseButtonInput>()
            .add_message::<TouchInput>()
            .insert_resource(LastPointerKind::Mouse)
            .add_systems(Update, track_last_pointer_kind);
        let mut first = Gamepad::default();
        first.analog_mut().set(GamepadAxis::LeftStickX, first_x);
        let mut second = Gamepad::default();
        second.analog_mut().set(GamepadAxis::LeftStickX, second_x);
        if second_south {
            second.digital_mut().press(GamepadButton::South);
        }
        app.world_mut().spawn(first);
        app.world_mut().spawn(second);
        app.update();
        (
            app.world().resource::<PlayerInput>().movement,
            *app.world().resource::<LastPointerKind>(),
        )
    }

    #[test]
    fn icl1_first_pad_drives_movement_and_pointer_kind() {
        let (movement, kind) = icl1_two_pads(0.9, 0.0, false);
        assert!((movement.x - 0.9).abs() < 1e-6 && movement.y == 0.0, "{movement:?}");
        assert_eq!(kind, LastPointerKind::Pad);
    }

    #[test]
    fn icl1_second_pad_is_ignored() {
        let (movement, kind) = icl1_two_pads(0.0, 0.9, true);
        assert_eq!(movement, Vec2::ZERO);
        assert_eq!(kind, LastPointerKind::Mouse);
        let (movement, kind) = icl1_two_pads(0.1, 0.9, false);
        assert_eq!(movement, Vec2::ZERO, "first pad inside the deadzone; second pad ignored");
        assert_eq!(kind, LastPointerKind::Mouse);
    }

    fn input_app() -> App {
        let mut app = App::new();
        app.add_plugins(bevy::MinimalPlugins)
            .insert_resource(LocalSettingsState {
                inner: LocalSettings::peace_defaults(),
                dirty: false,
            })
            .insert_resource(PlayerInput::default())
            .init_resource::<ButtonInput<KeyCode>>()
            .add_systems(Update, handle_player_input);
        app
    }

    /// CARD SCRIPT-HOLD-TEND-1 — E fills the held level beside the just-pressed edge.
    /// Q17 edit mode clears both.
    #[test]
    fn interact_held_tracks_use_key_and_edit_mode_clears_it() {
        let mut app = input_app();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyE);
        app.update();
        {
            let input = app.world().resource::<PlayerInput>();
            assert!(input.interact, "press frame is the Use edge");
            assert!(input.interact_held, "press frame is also held");
        }

        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .clear();
        app.update();
        {
            let input = app.world().resource::<PlayerInput>();
            assert!(!input.interact, "held frame drops the edge");
            assert!(input.interact_held, "key still down");
        }

        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .release(KeyCode::KeyE);
        app.update();
        {
            let input = app.world().resource::<PlayerInput>();
            assert!(!input.interact);
            assert!(!input.interact_held);
        }

        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyE);
        let mut edit = crate::hud_edit_mode::HudEditMode::default();
        edit.active = true;
        app.insert_resource(edit);
        app.update();
        let input = app.world().resource::<PlayerInput>();
        assert!(!input.interact, "edit mode kills the Use edge");
        assert!(!input.interact_held, "edit mode kills the held level");
    }

    /// Remap writes the physical Use key onto canonical E before this system reads it.
    #[test]
    fn remapped_use_hold_sets_interact_held() {
        let mut settings = LocalSettings::peace_defaults();
        settings.key_use = PeaceKey::F;
        let mut app = App::new();
        app.add_plugins(bevy::MinimalPlugins)
            .insert_resource(LocalSettingsState {
                inner: settings,
                dirty: false,
            })
            .insert_resource(PlayerInput::default())
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(PhysicalKeyboard {
                pressed: [KeyCode::KeyF].into_iter().collect(),
                just_pressed: [KeyCode::KeyF].into_iter().collect(),
                just_released: HashSet::new(),
            })
            .add_systems(Update, (remap_peace_keyboard, handle_player_input).chain());

        app.update();
        {
            let input = app.world().resource::<PlayerInput>();
            assert!(input.interact);
            assert!(input.interact_held);
        }
        assert!(app
            .world()
            .resource::<ButtonInput<KeyCode>>()
            .pressed(KeyCode::KeyE));

        app.world_mut()
            .resource_mut::<PhysicalKeyboard>()
            .just_pressed
            .clear();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .clear();
        app.update();
        let input = app.world().resource::<PlayerInput>();
        assert!(!input.interact, "remap hold is not a new edge");
        assert!(input.interact_held, "remapped Use stays held");
    }

    /// First connected pad's existing South Use button. No new pad source.
    #[test]
    fn first_gamepad_use_hold_sets_interact_held() {
        let mut app = input_app();
        let mut pad = Gamepad::default();
        pad.digital_mut().press(GamepadButton::South);
        app.world_mut().spawn(pad);
        app.update();
        {
            let input = app.world().resource::<PlayerInput>();
            assert!(input.interact);
            assert!(input.interact_held);
        }

        {
            let mut pads = app.world_mut().query::<&mut Gamepad>();
            pads.single_mut(app.world_mut())
                .unwrap()
                .digital_mut()
                .clear();
        }
        app.update();
        {
            let input = app.world().resource::<PlayerInput>();
            assert!(!input.interact, "pad hold drops the edge");
            assert!(input.interact_held, "South still down");
        }

        app.world_mut()
            .resource_mut::<LocalSettingsState>()
            .inner
            .gamepad_south_use = false;
        app.update();
        let input = app.world().resource::<PlayerInput>();
        assert!(!input.interact);
        assert!(
            !input.interact_held,
            "South is not Use when gamepad_south_use is off"
        );
    }

    #[test]
    fn script_timeline_parse_reads_inline_steps() {
        let text = "\
# east, then a tie at 1.5
\n\
0, 1, 0, 0\n\
\n\
1.5  -0.25\t0.5, 1\n\
1.5, 0.5, 0, 0\n";
        let samples = parse_script_timeline(text).expect("inline timeline");
        assert_eq!(
            samples,
            vec![
                ScriptSample {
                    seconds: 0.0,
                    move_x: 1.0,
                    move_y: 0.0,
                    use_held: false,
                },
                ScriptSample {
                    seconds: 1.5,
                    move_x: -0.25,
                    move_y: 0.5,
                    use_held: true,
                },
                ScriptSample {
                    seconds: 1.5,
                    move_x: 0.5,
                    move_y: 0.0,
                    use_held: false,
                },
            ]
        );
        assert!(sample_at(&samples, -0.1).is_none());
        assert_eq!(sample_at(&samples, 1.0).unwrap().move_x, 1.0);
        let tied = sample_at(&samples, 1.5).unwrap();
        assert_eq!(tied.move_x, 0.5);
        assert!(!tied.use_held);
        assert!(parse_script_timeline("").unwrap().is_empty());
        assert!(parse_script_timeline("# only\n\n").unwrap().is_empty());
    }

    #[test]
    fn script_timeline_parse_bad_line_is_err() {
        for bad in [
            "0 0 0",
            "0 0 0 2",
            "0 0 0 1 extra",
            "nope",
            "0 0 NaN 0",
            "0 0 0 1.0",
        ] {
            let text = format!("0 0 0 0\n{bad}\n");
            let parsed = parse_script_timeline(&text);
            assert!(parsed.is_err(), "{bad} should be Err, got {parsed:?}");
        }
        let err = parse_script_timeline("0 0 0 0\nbad").unwrap_err();
        assert!(err.contains("line 2"), "{err}");
    }

    /// One dir per timeline; removed on drop, including a failed assert.
    struct TimelineDir(PathBuf);
    impl Drop for TimelineDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn write_timeline(name: &str, body: &str) -> (TimelineDir, PathBuf) {
        let dir = std::env::temp_dir()
            .join(format!("powrush-script-hour-drive-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(name);
        std::fs::write(&path, body).unwrap();
        (TimelineDir(dir), path)
    }

    /// Restores `POWRUSH_USER_DIR` on drop, including a failed assert.
    struct RestoreUserDir(Option<String>);

    impl Drop for RestoreUserDir {
        fn drop(&mut self) {
            match &self.0 {
                Some(value) => {
                    std::env::set_var(shared::user_persist::USER_DIR_OVERRIDE_ENV, value)
                }
                None => std::env::remove_var(shared::user_persist::USER_DIR_OVERRIDE_ENV),
            }
        }
    }

    fn user_dir_scratch(tag: &str) -> (PathBuf, RestoreUserDir) {
        let dir = std::env::temp_dir().join(format!(
            "powrush-script-close-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(&dir).expect("temp user dir");
        let prev = std::env::var(shared::user_persist::USER_DIR_OVERRIDE_ENV).ok();
        std::env::set_var(shared::user_persist::USER_DIR_OVERRIDE_ENV, &dir);
        (dir, RestoreUserDir(prev))
    }

    fn demo_lived_hour_bind() -> crate::lived_hour_bind::LivedHourBind {
        crate::lived_hour_bind::LivedHourBind {
            hour: shared::climate_node::LivedHour::new_demo(),
            climate: Default::default(),
            standing: Default::default(),
            week: Default::default(),
            last_line: String::new(),
            guidance_hidden: false,
            focus_id: None,
            climate_slab: None,
        }
    }

    /// Persist takes the user-dir lock. The test thread already holds it.
    fn single_thread_schedules(app: &mut App) {
        use bevy::ecs::schedule::{Schedule, SingleThreadedExecutor};
        fn use_single_thread(schedule: &mut Schedule) {
            schedule.set_executor(SingleThreadedExecutor::new());
        }
        app.edit_schedule(Startup, use_single_thread);
        app.edit_schedule(First, use_single_thread);
        app.edit_schedule(PreUpdate, use_single_thread);
        app.edit_schedule(Update, use_single_thread);
        app.edit_schedule(PostUpdate, use_single_thread);
        app.edit_schedule(Last, use_single_thread);
        crate::test_env::single_thread(app);
    }

    fn widen_clock(app: &mut App) {
        app.world_mut()
            .resource_mut::<Time<bevy::time::Virtual>>()
            .set_max_delta(std::time::Duration::from_secs(2));
    }

    fn set_dt(app: &mut App, secs: f64) {
        *app.world_mut()
            .resource_mut::<bevy::time::TimeUpdateStrategy>() =
            bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f64(
                secs,
            ));
    }

    fn device_app(script: Option<PathBuf>) -> App {
        let mut app = App::new();
        app.add_plugins(bevy::MinimalPlugins)
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::ZERO,
            ))
            .insert_resource(LocalSettingsState {
                inner: LocalSettings::peace_defaults(),
                dirty: false,
            })
            .add_message::<KeyboardInput>()
            .add_message::<MouseButtonInput>()
            .add_message::<TouchInput>()
            .init_resource::<ButtonInput<KeyCode>>()
            .add_plugins(InputPlugin);
        if let Some(path) = script {
            app.insert_resource(ScriptTimeline::from_path(path));
        }
        widen_clock(&mut app);
        app
    }

    fn predicted_elapsed(dts: &[f64]) -> Vec<f64> {
        let mut t = 0.0;
        dts.iter()
            .enumerate()
            .map(|(i, dt)| {
                if i > 0 {
                    t += *dt;
                }
                t
            })
            .collect()
    }

    #[derive(Clone, Copy, Debug)]
    struct UseSnap {
        elapsed: f64,
        interact: bool,
        interact_held: bool,
    }

    fn use_snap(app: &App) -> UseSnap {
        let input = app.world().resource::<PlayerInput>();
        UseSnap {
            elapsed: app.world().resource::<Time>().elapsed_secs_f64(),
            interact: input.interact,
            interact_held: input.interact_held,
        }
    }

    /// Keyboard Use for one frame. `edge` is the just-pressed frame.
    fn set_use_key(app: &mut App, held: bool, edge: bool) {
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        if held && edge {
            keys.release(KeyCode::KeyE);
            keys.clear();
            keys.press(KeyCode::KeyE);
        } else if held {
            keys.press(KeyCode::KeyE);
            keys.clear();
        } else {
            keys.release(KeyCode::KeyE);
            keys.clear();
        }
    }

    fn run_script_use(body: &str, name: &str, dts: &[f64]) -> Vec<UseSnap> {
        let (_dir, path) = write_timeline(name, body);
        let mut app = device_app(Some(path));
        let mut snaps = Vec::new();
        for (i, dt) in dts.iter().enumerate() {
            set_dt(&mut app, *dt);
            app.update();
            let snap = use_snap(&app);
            let want = predicted_elapsed(dts)[i];
            assert!(
                (snap.elapsed - want).abs() < 1e-6,
                "script clock {snap:?} wanted {want}"
            );
            assert_eq!(
                app.world().resource::<PlayerInput>().movement,
                Vec2::ZERO,
                "use rows in this timeline do not move"
            );
            snaps.push(snap);
        }
        snaps
    }

    fn run_keyboard_use(body: &str, dts: &[f64]) -> Vec<UseSnap> {
        let samples = parse_script_timeline(body).unwrap();
        let mut app = device_app(None);
        let mut prev = false;
        let mut snaps = Vec::new();
        let elapsed = predicted_elapsed(dts);
        for (i, dt) in dts.iter().enumerate() {
            let held = sample_at(&samples, elapsed[i]).is_some_and(|sample| sample.use_held);
            set_dt(&mut app, *dt);
            set_use_key(&mut app, held, held && !prev);
            prev = held;
            app.update();
            let snap = use_snap(&app);
            assert!(
                (snap.elapsed - elapsed[i]).abs() < 1e-6,
                "keyboard clock {snap:?} wanted {}",
                elapsed[i]
            );
            snaps.push(snap);
        }
        snaps
    }

    fn assert_script_matches_keyboard(body: &str, name: &str, dts: &[f64]) {
        let scripted = run_script_use(body, name, dts);
        let keyboard = run_keyboard_use(body, dts);
        assert_eq!(scripted.len(), keyboard.len());
        for (index, (scripted, keyboard)) in scripted.iter().zip(keyboard.iter()).enumerate() {
            assert!(
                (scripted.elapsed - keyboard.elapsed).abs() < 1e-6,
                "frame {index} clock"
            );
            assert_eq!(
                scripted.interact, keyboard.interact,
                "frame {index} interact at t={}",
                scripted.elapsed
            );
            assert_eq!(
                scripted.interact_held, keyboard.interact_held,
                "frame {index} interact_held at t={}",
                scripted.elapsed
            );
        }
    }

    /// CARD SCRIPT-HOLD-TEND-1's harness is private in `first_harvest_epiphany`.
    /// The keyboard path there maps this Use sequence to take+tend `(1, 1)` when
    /// the hold lasts `TEND_HOLD` (0.42) or more, and to take `(1, 0)` when the
    /// release lands sooner. This locks the same `PlayerInput` sequence.
    #[test]
    fn script_timeline_use_matches_keyboard_hold_and_release() {
        let tend = crate::first_harvest_epiphany::TEND_HOLD;
        assert!((tend - 0.42).abs() < 1e-9);

        let hold = "\
0 0 0 0
1.0 0 0 1
";
        let hold_dts = [0.0, 1.0, 0.5];
        assert_script_matches_keyboard(hold, "hold.txt", &hold_dts);
        let hold_snaps = run_script_use(hold, "hold-read.txt", &hold_dts);
        let edges: Vec<_> = hold_snaps.iter().filter(|snap| snap.interact).collect();
        assert_eq!(edges.len(), 1, "one rise, one interact edge");
        assert!((edges[0].elapsed - 1.0).abs() < 1e-6);
        let span = hold_snaps.last().unwrap().elapsed - edges[0].elapsed;
        assert!(span >= tend, "hold span {span} must reach TEND_HOLD");
        assert!(hold_snaps.last().unwrap().interact_held);
        assert!(!hold_snaps.last().unwrap().interact);

        let short = "\
0 0 0 0
1.0 0 0 1
1.2 0 0 0
";
        let short_dts = [0.0, 1.0, 0.2];
        assert_script_matches_keyboard(short, "short.txt", &short_dts);
        let short_snaps = run_script_use(short, "short-read.txt", &short_dts);
        let short_edges: Vec<_> = short_snaps.iter().filter(|snap| snap.interact).collect();
        assert_eq!(short_edges.len(), 1, "short hold still has one press edge");
        let short_span = short_snaps.last().unwrap().elapsed - short_edges[0].elapsed;
        assert!(
            short_span < tend,
            "short span {short_span} stays under TEND_HOLD"
        );
        assert!(!short_snaps.last().unwrap().interact_held);
        assert!(!short_snaps.last().unwrap().interact);

        let again = "\
0 0 0 0
1 0 0 1
2 0 0 0
3 0 0 1
3.5 0 0 1
";
        let again_dts = [0.0, 1.0, 1.0, 1.0, 0.5];
        assert_script_matches_keyboard(again, "again.txt", &again_dts);
        let again_snaps = run_script_use(again, "again-read.txt", &again_dts);
        let again_edges: Vec<_> = again_snaps
            .iter()
            .filter(|snap| snap.interact)
            .map(|snap| snap.elapsed)
            .collect();
        assert_eq!(again_edges.len(), 2, "each 0→1 rise is one edge");
        assert!((again_edges[0] - 1.0).abs() < 1e-6);
        assert!((again_edges[1] - 3.0).abs() < 1e-6);
    }

    #[test]
    fn script_timeline_walk_overrides_movement() {
        let (_dir, path) = write_timeline("walk.txt", "# east then north\n1.0, 1, 0, 0\n2.0 0, 1, 0\n");
        let mut app = device_app(Some(path));
        {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.press(KeyCode::KeyW);
            keys.press(KeyCode::Space);
            keys.press(KeyCode::ShiftLeft);
        }
        let steps = [
            (0.0, 0.0, Vec2::ZERO),
            (1.0, 1.0, Vec2::new(1.0, 0.0)),
            (1.0, 2.0, Vec2::new(0.0, 1.0)),
        ];
        for (dt, want_t, want_move) in steps {
            set_dt(&mut app, dt);
            app.update();
            let now = app.world().resource::<Time>().elapsed_secs_f64();
            let input = app.world().resource::<PlayerInput>();
            assert!((now - want_t).abs() < 1e-6, "t={now}");
            assert_eq!(input.movement, want_move, "script replaces WASD at t={now}");
            assert!(input.jump, "script leaves jump");
            assert!(input.sprint, "script leaves sprint");
            assert!(!input.interact);
            assert!(!input.interact_held);
        }
    }

    /// Past the last row: one `WindowCloseRequested` for the primary window.
    /// On that row, and before it, the count stays 0. The message is the next
    /// frame's `First` system. Further steps stay at 1.
    #[test]
    fn script_timeline_end_sends_one_window_close() {
        let (_dir, path) = write_timeline("end-close.txt", "0 0 0 0\n1.0 1 0 0\n2.0 0 1 0\n");
        let mut app = device_app(Some(path));
        let window = app.world_mut().spawn(bevy::window::PrimaryWindow).id();
        let mut cursor =
            bevy::ecs::message::MessageCursor::<bevy::window::WindowCloseRequested>::default();
        let mut total = 0usize;
        let mut saw_before = false;
        let mut saw_on_row = false;
        let mut saw_past = false;
        let end = 2.0;
        for dt in [0.0, 1.0, 1.0, 0.25, 0.25, 0.5, 1.0] {
            set_dt(&mut app, dt);
            app.update();
            let now = app.world().resource::<Time>().elapsed_secs_f64();
            let frames: Vec<_> = {
                let messages = app
                    .world()
                    .resource::<bevy::ecs::message::Messages<bevy::window::WindowCloseRequested>>();
                cursor.read(messages).map(|msg| msg.window).collect()
            };
            if now < end - 1e-6 {
                assert!(
                    frames.is_empty(),
                    "no close before the end at t={now}, got {frames:?}"
                );
                saw_before = true;
            } else if (now - end).abs() < 1e-6 {
                assert!(
                    frames.is_empty(),
                    "on the last row is not past it (t={now})"
                );
                assert_eq!(
                    app.world().resource::<PlayerInput>().movement,
                    Vec2::new(0.0, 1.0),
                    "the last row still drives movement"
                );
                saw_on_row = true;
            } else {
                assert!(now > end, "t={now}");
                saw_past = true;
            }
            total += frames.len();
            for entity in &frames {
                assert_eq!(*entity, window, "close targets the primary window");
            }
        }
        assert!(saw_before, "stepped frames before the last row");
        assert!(saw_on_row, "landed on the last row");
        assert!(saw_past, "kept stepping past the end");
        assert_eq!(total, 1, "one close, then the latch holds");
        assert!(app.world().resource::<ScriptTimeline>().close_sent);
    }

    /// Real `First` / `Update` / `Last`. Title's window-close save is the one
    /// `TitleScreenPlugin` registers. WindowPlugin's `close_when_requested`
    /// stays in `Last` (no second copy in Update). The yard house file and
    /// lived-hour bind land while the app is still running, then the real
    /// exit condition fires. Exactly one close message is sent.
    #[test]
    fn script_timeline_end_saves_yard_before_exit() {
        let _user_dir = crate::test_env::lock();
        let (dir, _restore) = user_dir_scratch("script-close");
        let house = dir.join("powrush_house.json");
        let tick = dir.join("powrush_lived_tick.json");
        assert!(!house.exists(), "house missing before the run");
        assert!(!tick.exists(), "lived hour missing before the run");

        let (_timeline, path) = write_timeline("yard-close.txt", "0 0 0 0\n");
        let mut app = device_app(Some(path));
        app.add_plugins(crate::title_screen::TitleScreenPlugin)
            .add_plugins(bevy::window::WindowPlugin::default())
            .insert_resource(crate::net_mode::SessionNetMode::default())
            .insert_resource(crate::title_screen::LaunchDoor::InYard)
            .insert_resource(demo_lived_hour_bind());
        single_thread_schedules(&mut app);
        let mut windows = app
            .world_mut()
            .query_filtered::<Entity, bevy::prelude::With<bevy::window::PrimaryWindow>>();
        let window = windows
            .single(app.world())
            .expect("WindowPlugin primary window");
        let mut cursor =
            bevy::ecs::message::MessageCursor::<bevy::window::WindowCloseRequested>::default();
        let mut closes = 0usize;
        let mut saved_while_running = false;
        let mut exited = false;
        for dt in [0.0, 0.5, 0.5, 0.5, 0.5, 0.5, 0.5] {
            set_dt(&mut app, dt);
            app.update();
            let frames: Vec<_> = {
                let messages = app
                    .world()
                    .resource::<bevy::ecs::message::Messages<bevy::window::WindowCloseRequested>>();
                cursor.read(messages).map(|msg| msg.window).collect()
            };
            closes += frames.len();
            for entity in &frames {
                assert_eq!(*entity, window, "close targets the primary window");
            }
            let saved = house.is_file() && tick.is_file();
            let exit = app.should_exit();
            if saved && exit.is_none() {
                saved_while_running = true;
            }
            if exit.is_some() {
                exited = true;
                break;
            }
        }
        assert!(
            saved_while_running,
            "house and lived hour are written before AppExit"
        );
        assert!(
            exited,
            "WindowPlugin exit_on_all_closed fires after the close"
        );
        assert_eq!(closes, 1, "one WindowCloseRequested, then the latch holds");
        assert!(app.world().resource::<ScriptTimeline>().close_pending);
        assert!(app.world().resource::<ScriptTimeline>().close_sent);
        let house_json: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&house).unwrap()).unwrap();
        assert_eq!(house_json["schema"], "powrush_house_v1");
        let tick_json: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&tick).unwrap()).unwrap();
        assert!(tick_json.is_object());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn script_timeline_use_edit_gate_matches_keyboard() {
        let body = "0, 1, 0, 1\n";
        let (_dir, path) = write_timeline("edit.txt", body);
        let mut scripted = device_app(Some(path));
        let mut keyboard = device_app(None);
        let mut edit = crate::hud_edit_mode::HudEditMode::default();
        edit.active = true;
        scripted.insert_resource(edit.clone());
        keyboard.insert_resource(edit);
        set_dt(&mut scripted, 0.0);
        set_dt(&mut keyboard, 0.0);
        set_use_key(&mut keyboard, true, true);
        scripted.update();
        keyboard.update();
        for app in [&scripted, &keyboard] {
            let input = app.world().resource::<PlayerInput>();
            assert!(!input.interact, "edit mode kills the Use edge");
            assert!(!input.interact_held, "edit mode kills the held level");
        }
        assert_eq!(
            scripted.world().resource::<PlayerInput>().movement,
            Vec2::new(1.0, 0.0),
            "edit mode does not clear scripted move"
        );

        scripted
            .world_mut()
            .resource_mut::<crate::hud_edit_mode::HudEditMode>()
            .active = false;
        keyboard
            .world_mut()
            .resource_mut::<crate::hud_edit_mode::HudEditMode>()
            .active = false;
        set_dt(&mut scripted, 0.0);
        set_dt(&mut keyboard, 0.0);
        set_use_key(&mut keyboard, true, false);
        scripted.update();
        keyboard.update();
        for app in [&scripted, &keyboard] {
            let input = app.world().resource::<PlayerInput>();
            assert!(
                !input.interact,
                "the rise already happened; leaving edit does not re-fire it"
            );
            assert!(input.interact_held);
        }

        let (_open_dir, open_path) = write_timeline("edit-open.txt", body);
        let mut open = device_app(Some(open_path));
        set_dt(&mut open, 0.0);
        open.update();
        let input = open.world().resource::<PlayerInput>();
        assert!(input.interact, "without edit, the rise is the Use edge");
        assert!(input.interact_held);
        assert_eq!(input.movement, Vec2::new(1.0, 0.0));
    }

    #[test]
    fn script_timeline_absent_leaves_device_input() {
        let mut app = device_app(None);
        {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.press(KeyCode::KeyW);
            keys.press(KeyCode::KeyE);
        }
        set_dt(&mut app, 0.0);
        app.update();
        let input = app.world().resource::<PlayerInput>();
        assert_eq!(input.movement, Vec2::new(0.0, 1.0));
        assert!(input.interact);
        assert!(input.interact_held);
        assert!(app.world().get_resource::<ScriptTimeline>().is_none());
    }

    #[test]
    fn script_timeline_bad_file_warns_once_and_keeps_human_input() {
        assert_fallback_keeps_wasd(PathBuf::from(
            "/tmp/powrush-script-hour-drive-missing-no-such-file",
        ));
        let (_dir, bad) = write_timeline("bad.txt", "0 0 0 0\nnot-a-row\n");
        assert_fallback_keeps_wasd(bad);
    }

    fn assert_fallback_keeps_wasd(path: PathBuf) {
        let count = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let counter = ScriptWarnCounter(std::sync::Arc::clone(&count));
        let mut app = device_app(Some(path));
        // The log subscriber is thread-local. The multi-thread executor would
        // emit the warning on a worker, where this subscriber is not installed.
        app.edit_schedule(Update, |schedule| {
            schedule.set_executor(bevy::ecs::schedule::SingleThreadedExecutor::new());
        });
        {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.press(KeyCode::KeyW);
        }
        tracing::subscriber::with_default(counter, || {
            set_dt(&mut app, 0.0);
            app.update();
            set_dt(&mut app, 0.0);
            app.update();
        });
        assert_eq!(
            count.load(std::sync::atomic::Ordering::Relaxed),
            1,
            "a bad or missing script logs one warning"
        );
        let input = app.world().resource::<PlayerInput>();
        assert_eq!(input.movement, Vec2::new(0.0, 1.0));
        assert!(!input.interact);
        assert!(matches!(
            app.world().resource::<ScriptTimeline>().phase,
            ScriptPhase::Fallback
        ));
    }

    struct ScriptWarnCounter(std::sync::Arc<std::sync::atomic::AtomicUsize>);

    impl tracing::Subscriber for ScriptWarnCounter {
        fn enabled(&self, metadata: &tracing::Metadata<'_>) -> bool {
            *metadata.level() == tracing::Level::WARN && metadata.target().ends_with("::input")
        }

        fn new_span(&self, _span: &tracing::span::Attributes<'_>) -> tracing::span::Id {
            tracing::span::Id::from_u64(1)
        }

        fn record(&self, _span: &tracing::span::Id, _values: &tracing::span::Record<'_>) {}

        fn record_follows_from(&self, _span: &tracing::span::Id, _follows: &tracing::span::Id) {}

        fn event(&self, event: &tracing::Event<'_>) {
            let meta = event.metadata();
            if *meta.level() == tracing::Level::WARN && meta.target().ends_with("::input") {
                self.0.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
        }

        fn enter(&self, _span: &tracing::span::Id) {}

        fn exit(&self, _span: &tracing::span::Id) {}
    }

    // PLATE-PAD-1 — CUT 7058448088: RB (`GamepadButton::RightTrigger`) on the first pad is ability slot 1, the key 2 Plate path.
    use crate::combat_core::{CombatState, LUNGE_SECS, LUNGE_TELL_SECS};
    const PP1_TELL: f32 = LUNGE_SECS - LUNGE_TELL_SECS;
    const RB: GamepadButton = GamepadButton::RightTrigger;
    fn pp1_tick(app: &mut App, dt: f32) { app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(std::time::Duration::from_secs_f32(dt))); app.update(); }
    /// The combat_core `cc2a` yard (Heartwood, at the predator, Classic HUD), plus one connected pad; `shell` cycles the slot like the satchel.
    fn pp1<R>(tag: &str, shell: Option<usize>, body: impl FnOnce(&mut App) -> R) -> R {
        use crate::{difficulty::*, first_harvest_epiphany::*, hex_travel::*, hud_presets::*, title_screen::*};
        crate::loot_drops::tests::in_user_dir(tag, |_| {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default(), InputPlugin, crate::first_session_guidance::FirstSessionGuidancePlugin, FirstHarvestEpiphanyPlugin, HudLayoutPlugin, crate::ui_font::UiFontPlugin, crate::combat_core::CombatCorePlugin)).init_asset::<bevy::audio::AudioSource>().init_asset::<Mesh>().init_asset::<StandardMaterial>().insert_resource(ActiveHudPreset { id: Some(HudPresetId::Classic) }).insert_resource(LaunchDoor::InYard).insert_resource(HouseLabel::default()).insert_resource(PlacesPlate::default()).insert_resource(CalmQueue::default()).insert_resource(HexTravelState { current: shared::hex_travel::PlaceId::Heartwood }).insert_resource(ButtonInput::<KeyCode>::default());
            let [x, z] = crate::combat_core::PREDATOR_HOME;
            app.insert_resource(crate::human_presence::SoftPresence { position: Vec3::new(x, 0.9, z), grounded: true, ..default() }).insert_resource(AreaDifficulty { default: DifficultyTier::Sheltered, ..Default::default() }).init_resource::<crate::skill_xp::SkillXp>().insert_resource(LocalSettingsState { inner: LocalSettings::default(), dirty: false }).init_resource::<crate::hour_sacred::HourSacred>().init_resource::<crate::thriving_moments::ThrivingMoments>().init_resource::<crate::abundance_journey_echo::AbundanceJourneyEcho>().init_resource::<crate::mercy_harvest_nodes::NearbyMercyNode>().init_resource::<crate::harvest_feel::SoftRbePool>().init_resource::<crate::world_answer::WorldAnswer>().add_message::<KeyboardInput>().add_message::<MouseButtonInput>().add_message::<TouchInput>().add_message::<bevy::input::gamepad::GamepadRumbleRequest>();
            app.world_mut().spawn((Window { focused: true, ..default() }, bevy::window::PrimaryWindow));
            app.world_mut().spawn(Gamepad::default());
            crate::test_env::single_thread(&mut app);
            pp1_tick(&mut app, 0.0);
            let mut f = app.world_mut().resource_mut::<crate::loot_drops::FoundFinds>(); f.names = shared::temper::NAMED_FINDS.iter().map(|n| n.name).collect();
            if let Some(i) = shell { for _ in 0..=i { assert!(f.cycle_equipped()); } } drop(f);
            body(&mut app)
        })
    }
    /// One frame with `keys` and pad `buttons` just pressed, then both released (the pad edge is cleared by hand, as in the South test).
    fn pp1_press(app: &mut App, keys: &[KeyCode], buttons: &[GamepadButton]) {
        keys.iter().for_each(|k| app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(*k));
        { let mut q = app.world_mut().query::<&mut Gamepad>(); let mut pad = q.single_mut(app.world_mut()).unwrap(); buttons.iter().for_each(|b| pad.digital_mut().press(*b)); }
        pp1_tick(app, 0.0); keys.iter().for_each(|k| app.world_mut().resource_mut::<ButtonInput<KeyCode>>().reset(*k));
        let mut q = app.world_mut().query::<&mut Gamepad>(); let mut pad = q.single_mut(app.world_mut()).unwrap(); buttons.iter().for_each(|b| pad.digital_mut().release(*b)); pad.digital_mut().clear();
    }
    fn pp1_rb_at(app: &mut App, timer: f32) -> (bool, f32, u32) {
        app.world_mut().resource_mut::<CombatState>().lunge_timer = timer; pp1_press(app, &[], &[RB]);
        let c = app.world().resource::<CombatState>(); (c.plate_armed, c.plate_secs, c.strikes)
    }
    fn pp1_hits(app: &mut App, secs: f32) -> Vec<u32> {
        (0..(secs * 60.0).round() as usize).filter_map(|_| { let b = app.world().resource::<CombatState>().player_taken; pp1_tick(app, 1.0 / 60.0); Some(app.world().resource::<CombatState>().player_taken.saturating_sub(b)).filter(|d| *d > 0) }).collect()
    }
    #[test] fn pp1_s1_rb_in_the_tell_with_shell_plates_lunges_for_three_seconds() {
        pp1("pp1s1", Some(0), |app| { pp1_rb_at(app, PP1_TELL); assert_eq!(pp1_hits(app, 3.4), [11, 11, 15], "plated wraps, then plain 15"); });
    }
    #[test] fn pp1_s2_rb_edge_is_slot_one_and_a_held_rb_is_not() {
        let mut app = input_app();
        let mut pad = Gamepad::default(); pad.digital_mut().press(RB); app.world_mut().spawn(pad);
        app.update(); assert_eq!(app.world().resource::<PlayerInput>().ability_slot, Some(1));
        app.world_mut().query::<&mut Gamepad>().single_mut(app.world_mut()).unwrap().digital_mut().clear(); app.update(); assert_eq!(app.world().resource::<PlayerInput>().ability_slot, None, "RB still down, no new edge");
    }
    #[test] fn pp1_s3_rb_and_rt2_same_frame_arm_plate_and_strike_once() {
        pp1("pp1s3", Some(0), |app| { app.world_mut().resource_mut::<CombatState>().lunge_timer = PP1_TELL; pp1_press(app, &[], &[RB, crate::soft_play_bindings::FIRE_PAD]); let c = app.world().resource::<CombatState>(); assert!(c.plate_armed && c.plate_secs > 0.0 && c.strikes == 1, "{c:?}"); });
    }
    #[test] fn pp1_s4_key1_with_rb_is_a_strike_and_no_plate() {
        pp1("pp1s4", Some(0), |app| {
            app.world_mut().resource_mut::<CombatState>().lunge_timer = PP1_TELL; pp1_press(app, &[KeyCode::Digit1], &[RB]); let c = app.world().resource::<CombatState>();
            assert!(app.world().resource::<PlayerInput>().ability_slot == Some(0) && c.strikes == 1 && c.predator_taken > 0 && !c.plate_armed && c.plate_secs == 0.0, "{c:?}");
        });
    }
    #[test] fn pp1_s5_rb_arms_nothing_behind_pause_hud_edit_places_or_satchel() {
        for gate in 0..4 {
            pp1(&format!("pp1s5{gate}"), Some(0), |app| {
                let w = app.world_mut();
                match gate { 0 => w.resource_mut::<crate::title_screen::HouseLabel>().settings_open = true, 1 => w.get_resource_or_init::<crate::hud_edit_mode::HudEditMode>().active = true, 2 => w.resource_mut::<crate::hex_travel::PlacesPlate>().open = true, _ => w.get_resource_or_init::<crate::human_inventory::HumanInventory>().open = true }
                assert_eq!(pp1_rb_at(app, PP1_TELL), (false, 0.0, 0), "gate {gate}");
            });
        }
    }
    #[test] fn pp1_s6_rb_outside_the_tell_or_without_shell_arms_nothing() {
        pp1("pp1s6a", Some(0), |app| assert_eq!(pp1_rb_at(app, 0.0), (false, 0.0, 0)));
        pp1("pp1s6b", None, |app| assert_eq!(pp1_rb_at(app, PP1_TELL), (true, 3.0, 0)));
    }
    #[test] fn pp1_s7_other_pad_buttons_unchanged_and_rb_sets_no_other_verb() {
        let read = |mode: &str, b: GamepadButton| {
            let mut app = input_app();
            app.world_mut().resource_mut::<LocalSettingsState>().inner.sprint_mode = mode.into();
            let mut pad = Gamepad::default(); pad.digital_mut().press(b); app.world_mut().spawn(pad); app.update();
            let i = app.world().resource::<PlayerInput>(); [i.interact, i.jump, i.sheet_q, i.sheet_l, i.pause_toggle, i.sprint]
        };
        let want = |n: usize| std::array::from_fn::<bool, 6, _>(|j| j == n);
        for (b, n) in [(GamepadButton::South, 0), (GamepadButton::LeftTrigger, 1), (GamepadButton::West, 2), (GamepadButton::North, 3), (GamepadButton::Start, 4)] { assert_eq!(read("key", b), want(n), "{b:?}"); }
        assert!(read("stick", GamepadButton::LeftThumb)[5] && read("trigger", GamepadButton::LeftTrigger2)[5]);
        for mode in ["key", "stick", "trigger"] { assert_eq!(read(mode, RB), [false; 6], "{mode}"); }
    }
    #[test]
    fn pad_sprint_t6_default_lt_sprints_only() {
        let mut app = input_app();
        let mut pad = Gamepad::default();
        pad.digital_mut().press(GamepadButton::LeftTrigger2);
        app.world_mut().spawn(pad);
        app.update();
        let i = app.world().resource::<PlayerInput>();
        assert!(i.sprint && !i.interact && !i.jump && !i.sheet_q && !i.sheet_l && !i.pause_toggle);
    }
    #[test]
    fn pad_sprint_t7_legacy_key_lt_sprints_shift_in_every_mode() {
        let mut app = input_app();
        let legacy = r#"{"schema":"powrush_settings_v1","sprint_mode":"key"}"#;
        app.world_mut().resource_mut::<LocalSettingsState>().inner =
            LocalSettings::from_json(legacy).unwrap();
        let mut pad = Gamepad::default();
        pad.digital_mut().press(GamepadButton::LeftTrigger2);
        app.world_mut().spawn(pad);
        app.update();
        assert!(app.world().resource::<PlayerInput>().sprint);
        let marked = r#"{"schema":"powrush_settings_v1","sprint_mode":"key","sprint_cycled":true}"#;
        app.world_mut().resource_mut::<LocalSettingsState>().inner =
            LocalSettings::from_json(marked).unwrap();
        app.update();
        assert!(!app.world().resource::<PlayerInput>().sprint);
        app.world_mut()
            .query::<&mut Gamepad>()
            .single_mut(app.world_mut())
            .unwrap()
            .digital_mut()
            .release(GamepadButton::LeftTrigger2);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::ShiftLeft);
        for mode in ["key", "stick", "trigger"] {
            app.world_mut().resource_mut::<LocalSettingsState>().inner.sprint_mode = mode.into();
            app.update();
            assert!(app.world().resource::<PlayerInput>().sprint, "{mode}");
        }
    }
    #[test] fn pp1_s8_source_one_slot_writer_one_rb_edge_and_combat_fire_unchanged() {
        let prod = include_str!("input.rs").split("\n#[cfg(test)]\nmod tests {").next().unwrap();
        assert!(prod.matches("player_input.ability_slot =").count() == 1 && prod.matches("just_pressed(GamepadButton::RightTrigger)").count() <= 1);
        let combat = include_str!("combat_core.rs").split("\n#[cfg(test)]\nmod tests {").next().unwrap();
        assert!(combat.contains("let plate_key = gate && input.as_deref().and_then(|i| i.ability_slot) == Some(1);") && combat.contains("if plate_key && allowed { plate_arm(&mut combat, reach, true); }"));
    }
    fn pad_prod(s: &'static str) -> &'static str { s.split("\n#[cfg(test)]\nmod tests {").next().unwrap() }
    #[test]
    fn pad_prompts_p1_readers() {
        let (input, inv, alloc, ridge) = (pad_prod(include_str!("input.rs")), pad_prod(include_str!("human_inventory.rs")), pad_prod(include_str!("rbe_allocate_choice.rs")), pad_prod(include_str!("hour_sacred.rs")));
        assert!(input.contains("GamepadButton::West") && input.contains("GamepadButton::North") && inv.contains("GamepadButton::DPadDown") && alloc.contains("GamepadButton::DPadUp") && alloc.contains("GamepadButton::DPadLeft") && alloc.contains("GamepadButton::DPadRight") && ridge.contains("GamepadButton::Select"));
        for south in [false, true] {
            for mode in ["stick", "trigger", "key"] {
                let mut s = LocalSettings::default();
                (s.gamepad_south_use, s.sprint_mode) = (south, mode.into());
                for (i, v) in [PadVerb::Move, PadVerb::Jump, PadVerb::Sprint, PadVerb::Use, PadVerb::Satchel, PadVerb::Allocate, PadVerb::Flow, PadVerb::Reserve, PadVerb::Chart, PadVerb::SheetQ, PadVerb::Ledger, PadVerb::Embassy, PadVerb::Hide].into_iter().enumerate() {
                    let b = match i {
                        1 if south => Some(GamepadButton::LeftTrigger), 1 => Some(GamepadButton::South),
                        2 if mode == "stick" => Some(GamepadButton::LeftThumb), 2 if mode == "trigger" => Some(GamepadButton::LeftTrigger2),
                        3 if south => Some(GamepadButton::South),
                        4 => Some(GamepadButton::DPadDown), 5 => Some(GamepadButton::DPadUp), 6 => Some(GamepadButton::DPadLeft), 7 => Some(GamepadButton::DPadRight),
                        8 => Some(GamepadButton::Select), 9 => Some(GamepadButton::West), 10 => Some(GamepadButton::North), _ => None,
                    };
                    let mut pad = Gamepad::default();
                    if let Some(button) = b { pad.digital_mut().press(button); }
                    let live = match i { 1 => pad_jump_just_pressed(&pad, south), 2 => pad_sprint_pressed(&pad, mode), 3 => pad_use_just_pressed(&pad, south), 0 => true, 4..=10 => pad.just_pressed(b.unwrap()), _ => false };
                    assert_eq!(pad_hint(v, &s).is_some(), live, "{i} south={south} {mode}");
                }
            }
        }
    }
}
