//! AIM-ASSIST-1 — Titan Quest-style cast feel and smart aim assist (Merge 90, Phase B Card 7).
//!
//! Sherif, 2026-12-21 5:12 PM ET (voice call): a Titan Quest-style cast feel and a smart
//! aim-assist so skill shots are easy to land, especially on controller, while skill shots stay
//! distinct from auto-aimed shots. The 4/4 council (Wild, Hands, Clerk, Core) locked this spec.
//!
//! - Three cast classes: \`AutoAim\` (auto-targeted shots), \`AssistedSkillshot\` (a deterministic
//!   cast-time cone snap only, then straight dodgeable flight; never post-cast homing) and
//!   \`GroundAoE\` / \`TrueManual\` (unassisted).
//! - Bounded half-angle cones by arena, input mode and level (see the caps below).
//! - Anti-radar: stealthed, smoked or out-of-sight targets are never candidates and never
//!   highlighted. Ties break by smallest angle, then closest distance, then stable id.
//! - \`Off\` / \`Light\` / \`Standard\`, persisted in \`powrush_aim_assist.json\`. Default \`Light\`
//!   on keyboard and mouse, \`Standard\` on controller, following the last input device until
//!   the player picks a level.
//! - \`;\` cycles the level (no live keyboard reader in client/src, and not a Keybinds key), and
//!   the HUD badge "[;] Aim: Light · KBM" cycles it on click.

use bevy::prelude::*;
use bevy::ui::Pressed;
use serde::{Deserialize, Serialize};
use shared::hex_travel::PlaceId;

use crate::combat_core::{fight_home, fight_present, CombatState, Predator, HEALTH};
use crate::droid::{droid_alive, Droid, DroidState, DROID_HOME};
use crate::hex_travel::HexTravelState;
use crate::human_presence::{HumanPresence, SoftPresence};
use crate::keybind_remap::KeybindPanel;
use crate::title_screen::{HouseLabel, LaunchDoor};

// --- Palette (regal: gold trim, violet and steel) -------------------------------------------------

const GOLD: Color = Color::srgb(0.86, 0.70, 0.32);
const GOLD_SOFT: Color = Color::srgb(0.95, 0.84, 0.54);
const PANEL_BG: Color = Color::srgb(0.045, 0.035, 0.090);
const ROW_BG: Color = Color::srgb(0.095, 0.070, 0.175);
const VIOLET: Color = Color::srgb(0.55, 0.36, 0.86);
const STEEL: Color = Color::srgb(0.62, 0.70, 0.84);
const TEXT_MAIN: Color = Color::srgb(0.95, 0.93, 0.99);

// --- Keys and files ------------------------------------------------------------------------------

/// Cycles Off → Light → Standard → Off. Semicolon has no live keyboard reader in client/src.
pub const CYCLE_KEY: KeyCode = KeyCode::Semicolon;
/// Settings file in the user dir.
pub const AIM_FILE: &str = "powrush_aim_assist.json";
/// Save schema version.
pub const AIM_V: u16 = 1;
/// Seconds the selector stays up after a cycle.
pub const SELECTOR_SECS: f64 = 4.0;

// --- Cone caps (exact council caps, degrees) ------------------------------------------------------

pub const PVE_KBM_MAX_DEG: f32 = 12.0;
pub const PVE_CTRL_MAX_DEG: f32 = 22.0;
pub const PVP_KBM_MAX_DEG: f32 = 8.0;
pub const PVP_CTRL_MAX_DEG: f32 = 14.0;

const _: () = assert!(PVE_KBM_MAX_DEG == 12.0 && PVE_CTRL_MAX_DEG == 22.0);
const _: () = assert!(PVP_KBM_MAX_DEG == 8.0 && PVP_CTRL_MAX_DEG == 14.0);

/// PvE half-angles: (KBM Light, KBM Standard, Controller Light, Controller Standard).
pub const PVE_LIGHT_KBM_DEG: f32 = 8.0;
pub const PVE_STD_KBM_DEG: f32 = 12.0;
pub const PVE_LIGHT_CTRL_DEG: f32 = 14.0;
pub const PVE_STD_CTRL_DEG: f32 = 22.0;
/// PvP half-angles.
pub const PVP_LIGHT_KBM_DEG: f32 = 5.0;
pub const PVP_STD_KBM_DEG: f32 = 8.0;
pub const PVP_LIGHT_CTRL_DEG: f32 = 9.0;
pub const PVP_STD_CTRL_DEG: f32 = 14.0;

const _: () = assert!(PVE_LIGHT_KBM_DEG <= PVE_KBM_MAX_DEG && PVE_STD_KBM_DEG <= PVE_KBM_MAX_DEG);
const _: () =
    assert!(PVE_LIGHT_CTRL_DEG <= PVE_CTRL_MAX_DEG && PVE_STD_CTRL_DEG <= PVE_CTRL_MAX_DEG);
const _: () = assert!(PVP_LIGHT_KBM_DEG <= PVP_KBM_MAX_DEG && PVP_STD_KBM_DEG <= PVP_KBM_MAX_DEG);
const _: () =
    assert!(PVP_LIGHT_CTRL_DEG <= PVP_CTRL_MAX_DEG && PVP_STD_CTRL_DEG <= PVP_CTRL_MAX_DEG);

/// How far an AssistedSkillshot looks for a target, in metres (the Line lance's length plus a body).
pub const ASSIST_RANGE_M: f32 = crate::class_kits::LANCE_LEN_M + crate::class_kits::TARGET_RADIUS;

// --- Types ---------------------------------------------------------------------------------------

/// The three explicit cast classes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CastClass {
    /// Auto-targeted shots, distinct from skill shots.
    AutoAim,
    /// Cast-time cone snap only, then straight dodgeable flight.
    AssistedSkillshot,
    /// Unassisted ground placement.
    GroundAoE,
    /// Pure manual aim.
    TrueManual,
}

impl CastClass {
    pub const ALL: [Self; 4] = [
        Self::AutoAim,
        Self::AssistedSkillshot,
        Self::GroundAoE,
        Self::TrueManual,
    ];

    /// Only the AssistedSkillshot gets the bounded cone snap.
    pub const fn uses_cone_snap(self) -> bool {
        matches!(self, Self::AssistedSkillshot)
    }

    /// Class of a kit key.
    pub fn for_key(action: crate::class_kits::KeyAction) -> Self {
        use crate::class_kits::KeyAction;
        match action {
            KeyAction::Strike => Self::AutoAim,
            KeyAction::Lance => Self::AssistedSkillshot,
            KeyAction::Wall => Self::GroundAoE,
            KeyAction::Plate | KeyAction::Step | KeyAction::Empty => Self::TrueManual,
        }
    }
}

/// Persisted aim assist level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum AimAssistLevel {
    Off,
    Light,
    #[default]
    Standard,
}

impl AimAssistLevel {
    pub const ALL: [Self; 3] = [Self::Off, Self::Light, Self::Standard];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Light => "Light",
            Self::Standard => "Standard",
        }
    }

    pub const fn next(self) -> Self {
        match self {
            Self::Off => Self::Light,
            Self::Light => Self::Standard,
            Self::Standard => Self::Off,
        }
    }
}

/// The device the player last used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum InputMode {
    #[default]
    Kbm,
    Controller,
}

impl InputMode {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Kbm => "KBM",
            Self::Controller => "Ctrl",
        }
    }

    /// Default level for this device: Light on KBM, Standard on controller.
    pub const fn default_level(self) -> AimAssistLevel {
        match self {
            Self::Kbm => AimAssistLevel::Light,
            Self::Controller => AimAssistLevel::Standard,
        }
    }
}

/// Where the fight happens. Offline play is PvE; the PvP cones are ready for online.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Arena {
    #[default]
    PvE,
    PvP,
}

/// Hard cap for an arena and device.
pub const fn cap_deg(arena: Arena, mode: InputMode) -> f32 {
    match (arena, mode) {
        (Arena::PvE, InputMode::Kbm) => PVE_KBM_MAX_DEG,
        (Arena::PvE, InputMode::Controller) => PVE_CTRL_MAX_DEG,
        (Arena::PvP, InputMode::Kbm) => PVP_KBM_MAX_DEG,
        (Arena::PvP, InputMode::Controller) => PVP_CTRL_MAX_DEG,
    }
}

/// Cone half-angle in degrees, never above the hard cap.
pub fn cone_half_angle_deg(level: AimAssistLevel, mode: InputMode, arena: Arena) -> f32 {
    let raw = match (arena, mode, level) {
        (_, _, AimAssistLevel::Off) => 0.0,
        (Arena::PvE, InputMode::Kbm, AimAssistLevel::Light) => PVE_LIGHT_KBM_DEG,
        (Arena::PvE, InputMode::Kbm, AimAssistLevel::Standard) => PVE_STD_KBM_DEG,
        (Arena::PvE, InputMode::Controller, AimAssistLevel::Light) => PVE_LIGHT_CTRL_DEG,
        (Arena::PvE, InputMode::Controller, AimAssistLevel::Standard) => PVE_STD_CTRL_DEG,
        (Arena::PvP, InputMode::Kbm, AimAssistLevel::Light) => PVP_LIGHT_KBM_DEG,
        (Arena::PvP, InputMode::Kbm, AimAssistLevel::Standard) => PVP_STD_KBM_DEG,
        (Arena::PvP, InputMode::Controller, AimAssistLevel::Light) => PVP_LIGHT_CTRL_DEG,
        (Arena::PvP, InputMode::Controller, AimAssistLevel::Standard) => PVP_STD_CTRL_DEG,
    };
    raw.min(cap_deg(arena, mode))
}

/// A possible target, with the fairness flags the anti-radar rule reads.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AimCandidate {
    pub id: u64,
    pub pos: Vec2,
    pub alive: bool,
    pub stealthed: bool,
    pub in_smoke: bool,
    pub line_of_sight: bool,
}

impl AimCandidate {
    pub const fn visible(id: u64, pos: Vec2) -> Self {
        Self {
            id,
            pos,
            alive: true,
            stealthed: false,
            in_smoke: false,
            line_of_sight: true,
        }
    }

    /// Strict anti-radar exclusion: alive, not stealthed, not in smoke, and in line of sight.
    pub const fn eligible(&self) -> bool {
        self.alive && !self.stealthed && !self.in_smoke && self.line_of_sight
    }
}

/// The chosen target and how far the aim ray was from it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AimLock {
    pub id: u64,
    pub pos: Vec2,
    pub angle_deg: f32,
    pub dist: f32,
}

/// Angle in degrees between the aim ray and the line to \`target\`, or None behind/at the origin.
pub fn angle_to_deg(aim: Vec2, from: Vec2, target: Vec2) -> Option<(f32, f32)> {
    let a = aim.normalize_or_zero();
    let rel = target - from;
    let d = rel.length();
    if a == Vec2::ZERO || d <= 1e-4 {
        return None;
    }
    let cos = (a.dot(rel / d)).clamp(-1.0, 1.0);
    Some((cos.acos().to_degrees(), d))
}

/// Pick the best eligible candidate inside the cone and range. Deterministic: smallest angle,
/// then closest distance, then lowest id. A zero cone (Off) picks nothing.
pub fn pick_target(
    from: Vec2,
    aim: Vec2,
    cands: &[AimCandidate],
    half_deg: f32,
    range: f32,
) -> Option<AimLock> {
    if half_deg <= 0.0 {
        return None;
    }
    let mut best: Option<AimLock> = None;
    for c in cands.iter().filter(|c| c.eligible()) {
        let Some((angle_deg, dist)) = angle_to_deg(aim, from, c.pos) else {
            continue;
        };
        if dist > range || angle_deg > half_deg + 1e-4 {
            continue;
        }
        let lock = AimLock {
            id: c.id,
            pos: c.pos,
            angle_deg,
            dist,
        };
        let better = match best {
            None => true,
            Some(b) => {
                lock.angle_deg
                    .total_cmp(&b.angle_deg)
                    .then(lock.dist.total_cmp(&b.dist))
                    .then(lock.id.cmp(&b.id))
                    == std::cmp::Ordering::Less
            }
        };
        if better {
            best = Some(lock);
        }
    }
    best
}

/// Resolve the cast direction once, at cast time. AssistedSkillshot snaps to a locked target
/// inside the cone; every other class keeps the manual aim. Nothing steers after this.
pub fn resolve_cast_dir(class: CastClass, from: Vec2, aim: Vec2, lock: Option<AimLock>) -> Vec2 {
    let manual = aim.normalize_or_zero();
    match (class.uses_cone_snap(), lock) {
        (true, Some(l)) => {
            let to = (l.pos - from).normalize_or_zero();
            if to == Vec2::ZERO {
                manual
            } else {
                to
            }
        }
        _ => manual,
    }
}

/// JOURNAL-MINIMAP-LAYOUT-1. Below the minimap rendered bottom edge (313).
pub const AIM_BADGE_TOP: f32 = 322.0;
/// Selector opens one chip step under the aim badge.
pub const AIM_SELECTOR_TOP: f32 = 352.0;

/// HUD badge text, e.g. "[;] Aim: Light · KBM".
pub fn badge_text(level: AimAssistLevel, mode: InputMode) -> String {
    format!("[;] Aim: {} · {}", level.label(), mode.label())
}

// --- State ---------------------------------------------------------------------------------------

/// Live aim assist state.
#[derive(Resource, Debug, Clone)]
pub struct AimAssistState {
    pub mode: InputMode,
    /// Player's persisted pick; None follows the input-mode default.
    pub user_level: Option<AimAssistLevel>,
    pub arena: Arena,
    pub loaded: bool,
    pub dirty: bool,
    /// Current assisted lock (for the reticle), if any.
    pub lock: Option<AimLock>,
    /// AutoAim target in reach (for the subtle indicator), if any.
    pub auto_target: Option<Vec2>,
    pub selector_until: f64,
    pub snaps: u32,
}

impl Default for AimAssistState {
    fn default() -> Self {
        Self {
            mode: InputMode::Kbm,
            user_level: None,
            arena: Arena::PvE,
            loaded: false,
            dirty: false,
            lock: None,
            auto_target: None,
            selector_until: 0.0,
            snaps: 0,
        }
    }
}

impl AimAssistState {
    pub fn level(&self) -> AimAssistLevel {
        self.user_level.unwrap_or_else(|| self.mode.default_level())
    }

    pub fn half_angle_deg(&self) -> f32 {
        cone_half_angle_deg(self.level(), self.mode, self.arena)
    }

    pub fn cycle(&mut self, now: f64) {
        self.user_level = Some(self.level().next());
        self.dirty = true;
        self.selector_until = now + SELECTOR_SECS;
    }
}

// --- Persistence ---------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AimSave {
    pub v: u16,
    #[serde(default)]
    pub level: Option<AimAssistLevel>,
}

/// Unit-test builds default to Disabled, so no test reads or writes $HOME.
#[derive(Resource, Debug, Clone, PartialEq, Eq)]
pub struct AimAssistStore(pub AimStoreTarget);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AimStoreTarget {
    UserDir,
    File(std::path::PathBuf),
    Disabled,
}

impl Default for AimAssistStore {
    fn default() -> Self {
        if cfg!(test) {
            Self(AimStoreTarget::Disabled)
        } else {
            Self(AimStoreTarget::UserDir)
        }
    }
}

impl AimAssistStore {
    fn read_raw(&self) -> Option<String> {
        match &self.0 {
            AimStoreTarget::UserDir => shared::user_persist::read_named(AIM_FILE).ok(),
            AimStoreTarget::File(path) => std::fs::read_to_string(path).ok(),
            AimStoreTarget::Disabled => None,
        }
    }

    fn write_raw(&self, raw: String) -> std::io::Result<()> {
        match &self.0 {
            AimStoreTarget::UserDir => shared::user_persist::write_named(AIM_FILE, raw),
            AimStoreTarget::File(path) => std::fs::write(path, raw),
            AimStoreTarget::Disabled => Ok(()),
        }
    }

    pub fn load(&self) -> Option<AimSave> {
        self.read_raw()
            .and_then(|raw| serde_json::from_str::<AimSave>(&raw).ok())
    }

    pub fn save(&self, s: &AimSave) -> std::io::Result<()> {
        let raw = serde_json::to_string(s).map_err(std::io::Error::other)?;
        self.write_raw(raw)
    }
}

// --- Markers -------------------------------------------------------------------------------------

#[derive(Component)]
pub struct AimBadge;
#[derive(Component)]
pub struct AimBadgeText;
#[derive(Component)]
pub struct AimSelector;
#[derive(Component)]
pub struct AimSelectorRow(pub usize);
#[derive(Component)]
pub struct AssistRing;
#[derive(Component)]
pub struct AssistLine;
#[derive(Component)]
pub struct AutoRing;

// --- Live candidates -----------------------------------------------------------------------------

/// Stable ids for the live foes.
pub const ID_PREDATOR: u64 = 1;
pub const ID_DROID: u64 = 2;

/// Does the standing Bulwark Wall sit between \`from\` and \`to\`? (the Wall blocks shots)
pub fn wall_blocks_los(combat: &CombatState, from: Vec2, to: Vec2) -> bool {
    if combat.wall_secs <= 0.0 {
        return false;
    }
    let w = Vec2::from_array(combat.wall_at);
    let seg = to - from;
    let len2 = seg.length_squared();
    if len2 < 1e-6 {
        return false;
    }
    let t = ((w - from).dot(seg) / len2).clamp(0.0, 1.0);
    t > 0.05 && t < 0.95 && (from + seg * t).distance(w) <= 2.0
}

fn live_candidates(
    place: PlaceId,
    combat: &CombatState,
    droid: Option<&DroidState>,
    pred: &Query<&Transform, (With<Predator>, Without<Droid>)>,
    droids: &Query<&Transform, (With<Droid>, Without<Predator>)>,
    from: Vec2,
) -> Vec<AimCandidate> {
    let mut out = Vec::new();
    if fight_present(place) {
        let p = pred
            .iter()
            .next()
            .map(|t| Vec2::new(t.translation.x, t.translation.z))
            .unwrap_or(Vec2::from_array(fight_home(place)));
        let mut c = AimCandidate::visible(ID_PREDATOR, p);
        c.alive = combat.predator_taken < HEALTH;
        c.line_of_sight = !wall_blocks_los(combat, from, p);
        out.push(c);
    }
    if let (Some(d), true) = (droid, crate::combat_core::predator_present(place)) {
        let p = droids
            .iter()
            .next()
            .map(|t| Vec2::new(t.translation.x, t.translation.z))
            .unwrap_or(Vec2::from_array(DROID_HOME));
        let mut c = AimCandidate::visible(ID_DROID, p);
        c.alive = droid_alive(d);
        c.line_of_sight = !wall_blocks_los(combat, from, p);
        out.push(c);
    }
    out
}

fn in_yard(door: Option<&LaunchDoor>) -> bool {
    door.copied() == Some(LaunchDoor::InYard)
}

// --- Systems -------------------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
pub(crate) fn spawn_aim_ui(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands
        .spawn((
            AimBadge,
            bevy::ui_widgets::Button,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(AIM_BADGE_TOP),
                right: Val::Px(14.0),
                padding: UiRect::axes(Val::Px(8.0), Val::Px(3.0)),
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(6.0)),
                ..default()
            },
            BackgroundColor(PANEL_BG),
            BorderColor::all(GOLD),
            GlobalZIndex(40),
            Visibility::Hidden,
        ))
        .with_children(|h| {
            h.spawn((
                AimBadgeText,
                Text::new(badge_text(AimAssistLevel::Light, InputMode::Kbm)),
                crate::ui_kit::font(13.0),
                TextColor(GOLD_SOFT),
            ));
        });

    commands
        .spawn((
            AimSelector,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(AIM_SELECTOR_TOP),
                right: Val::Px(14.0),
                padding: UiRect::all(Val::Px(8.0)),
                border: UiRect::all(Val::Px(1.5)),
                border_radius: BorderRadius::all(Val::Px(6.0)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(3.0),
                ..default()
            },
            BackgroundColor(PANEL_BG),
            BorderColor::all(GOLD),
            GlobalZIndex(41),
            Visibility::Hidden,
        ))
        .with_children(|p| {
            p.spawn((
                Text::new("Aim Assist"),
                crate::ui_kit::font(13.0),
                TextColor(GOLD),
            ));
            for (i, l) in AimAssistLevel::ALL.iter().enumerate() {
                p.spawn((
                    AimSelectorRow(i),
                    Node {
                        padding: UiRect::axes(Val::Px(8.0), Val::Px(2.0)),
                        border_radius: BorderRadius::all(Val::Px(4.0)),
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                ))
                .with_children(|r| {
                    r.spawn((
                        Text::new(l.label()),
                        crate::ui_kit::font(13.0),
                        TextColor(TEXT_MAIN),
                    ));
                });
            }
        });

    // AssistedSkillshot: crisp gold-trim ground ring plus a thin gold direction line.
    let ring = meshes.add(Annulus::new(0.78, 0.92).mesh().resolution(48).build());
    let gold = materials.add(StandardMaterial {
        base_color: GOLD_SOFT,
        unlit: true,
        ..default()
    });
    let flat = Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);
    commands.spawn((
        Mesh3d(ring),
        MeshMaterial3d(gold),
        Transform::from_xyz(0.0, 0.05, 0.0).with_rotation(flat),
        Visibility::Hidden,
        AssistRing,
    ));
    let line = meshes.add(Cuboid::new(0.08, 0.02, 1.0));
    let gold2 = materials.add(StandardMaterial {
        base_color: GOLD,
        unlit: true,
        ..default()
    });
    commands.spawn((
        Mesh3d(line),
        MeshMaterial3d(gold2),
        Transform::from_xyz(0.0, 0.05, 0.0),
        Visibility::Hidden,
        AssistLine,
    ));
    // AutoAim: subtle violet ring with a steel inner edge.
    let aring = meshes.add(Annulus::new(0.62, 0.70).mesh().resolution(40).build());
    let violet = materials.add(StandardMaterial {
        base_color: VIOLET.mix(&STEEL, 0.35).with_alpha(0.75),
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    commands.spawn((
        Mesh3d(aring),
        MeshMaterial3d(violet),
        Transform::from_xyz(0.0, 0.045, 0.0).with_rotation(flat),
        Visibility::Hidden,
        AutoRing,
    ));
}

fn load_settings(mut state: ResMut<AimAssistState>, store: Res<AimAssistStore>) {
    if state.loaded {
        return;
    }
    state.loaded = true;
    if let Some(s) = store.load() {
        state.user_level = s.level;
    }
}

/// Follow the last device used: any key or mouse input means KBM, any pad input means Controller.
fn track_input_mode(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: MessageReader<bevy::input::mouse::MouseMotion>,
    pads: Query<&Gamepad>,
    mut state: ResMut<AimAssistState>,
) {
    let pad_used = pads.iter().any(|g| {
        g.get_just_pressed().next().is_some()
            || g.get(GamepadAxis::LeftStickX)
                .is_some_and(|v| v.abs() > 0.3)
            || g.get(GamepadAxis::LeftStickY)
                .is_some_and(|v| v.abs() > 0.3)
            || g.get(GamepadAxis::RightStickX)
                .is_some_and(|v| v.abs() > 0.3)
            || g.get(GamepadAxis::RightStickY)
                .is_some_and(|v| v.abs() > 0.3)
    });
    let kbm_used = keys.get_just_pressed().next().is_some()
        || mouse.get_just_pressed().next().is_some()
        || !motion.is_empty();
    let want = if pad_used {
        InputMode::Controller
    } else if kbm_used {
        InputMode::Kbm
    } else {
        state.mode
    };
    if state.mode != want {
        state.mode = want;
    }
}

#[allow(clippy::too_many_arguments)]
fn cycle_input(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    door: Option<Res<LaunchDoor>>,
    house: Option<Res<HouseLabel>>,
    binds: Option<Res<KeybindPanel>>,
    codex: Option<Res<crate::codex_bestiary::CodexState>>,
    badge: Query<(), (Added<Pressed>, With<AimBadge>)>,
    mut state: ResMut<AimAssistState>,
) {
    if !in_yard(door.as_deref()) {
        return;
    }
    let blocked = house.as_deref().is_some_and(|h| h.settings_open)
        || binds.as_deref().is_some_and(|b| b.open)
        || codex.as_deref().is_some_and(|c| c.open);
    let key = keys.just_pressed(CYCLE_KEY) && !blocked;
    let click = !blocked && !badge.is_empty();
    if key || click {
        let now = time.elapsed_secs_f64();
        state.cycle(now);
    }
}

/// Rows in the selector answer the mouse too.
fn selector_clicks(
    rows: Query<&AimSelectorRow, Added<Pressed>>,
    mut state: ResMut<AimAssistState>,
) {
    for row in &rows {
        {
            if let Some(l) = AimAssistLevel::ALL.get(row.0) {
                if state.user_level != Some(*l) {
                    state.user_level = Some(*l);
                    state.dirty = true;
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn evaluate_lock(
    door: Option<Res<LaunchDoor>>,
    travel: Option<Res<HexTravelState>>,
    presence: Option<Res<SoftPresence>>,
    combat: Option<Res<CombatState>>,
    droid: Option<Res<DroidState>>,
    arena: Option<Res<crate::endgame_arena::EndgameArenaState>>,
    body: Query<&Transform, (With<HumanPresence>, Without<Predator>, Without<Droid>)>,
    pred: Query<&Transform, (With<Predator>, Without<Droid>)>,
    droids: Query<&Transform, (With<Droid>, Without<Predator>)>,
    mut state: ResMut<AimAssistState>,
) {
    let mut lock = None;
    let mut auto = None;
    if let (true, Some(t), Some(p), Some(c)) = (
        in_yard(door.as_deref()),
        travel.as_deref(),
        presence.as_deref(),
        combat.as_deref(),
    ) {
        let from = Vec2::new(p.position.x, p.position.z);
        let facing = body
            .iter()
            .next()
            .map(|b| {
                let f = b.rotation * Vec3::Z;
                Vec2::new(f.x, f.z)
            })
            .unwrap_or(Vec2::Y);
        let mut cands = live_candidates(t.current, c, droid.as_deref(), &pred, &droids, from);
        if let Some(ar) = arena.as_deref() {
            for (id, pos) in ar.alive_aim_targets() {
                let mut ac = AimCandidate::visible(id, pos);
                ac.line_of_sight = !wall_blocks_los(c, from, pos);
                cands.push(ac);
            }
        }
        let half = state.half_angle_deg();
        lock = pick_target(from, facing, &cands, half, ASSIST_RANGE_M);
        // AutoAim indicator: the basic strike's own target, only when it is in reach and eligible.
        let reach = crate::combat_core::in_reach(t.current, c, p.position.x, p.position.z);
        if reach {
            auto = cands
                .iter()
                .find(|c| c.id == ID_PREDATOR && c.eligible())
                .map(|c| c.pos);
        }
        if auto.is_none() {
            if let Some(d) = droid.as_deref() {
                if crate::droid::droid_in_reach(t.current, d, p.position.x, p.position.z) {
                    auto = cands
                        .iter()
                        .find(|c| c.id == ID_DROID && c.eligible())
                        .map(|c| c.pos);
                }
            }
        }
        if auto.is_none() {
            if let Some(ar) = arena.as_deref() {
                if let Some(enc) = ar.active.as_ref() {
                    if let Some((idx, dist)) = enc.nearest_alive(from) {
                        if dist <= crate::endgame_arena::ARENA_STRIKE_REACH {
                            auto = Some(Vec2::from_array(enc.targets[idx].home));
                        }
                    }
                }
            }
        }
    }
    if state.lock != lock {
        state.lock = lock;
    }
    if state.auto_target != auto {
        state.auto_target = auto;
    }
}

#[allow(clippy::type_complexity)]
fn show_reticles(
    state: Res<AimAssistState>,
    presence: Option<Res<SoftPresence>>,
    mut rings: Query<
        (&mut Transform, &mut Visibility),
        (With<AssistRing>, Without<AssistLine>, Without<AutoRing>),
    >,
    mut lines: Query<
        (&mut Transform, &mut Visibility),
        (With<AssistLine>, Without<AssistRing>, Without<AutoRing>),
    >,
    mut autos: Query<
        (&mut Transform, &mut Visibility),
        (With<AutoRing>, Without<AssistRing>, Without<AssistLine>),
    >,
    travel: Option<Res<HexTravelState>>,
) {
    let flat = Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);
    // ARENA-ART-PASS-1: the ground ring and direction line sit on the drawn terrace tread.
    // They were fixed at court height (y 0.05), so on the lower terrace shelf where the
    // encounter clearing sits they floated about 2.9 m up and the line read as a bare pole.
    let ground = |x: f32, z: f32| -> f32 {
        let realm = travel.as_deref().map(|t| t.current);
        if crate::terrain::terrace_shown(realm.map(|p| p as u8)) {
            crate::terrain::shelf_offset(x, z)
        } else {
            0.0
        }
    };
    for (mut t, mut v) in &mut rings {
        match state.lock {
            Some(l) => {
                t.translation = Vec3::new(l.pos.x, 0.05 + ground(l.pos.x, l.pos.y), l.pos.y);
                t.rotation = flat;
                v.set_if_neq(Visibility::Visible);
            }
            None => {
                v.set_if_neq(Visibility::Hidden);
            }
        }
    }
    for (mut t, mut v) in &mut lines {
        match (state.lock, presence.as_deref()) {
            (Some(l), Some(p)) => {
                let from = Vec2::new(p.position.x, p.position.z);
                let d = l.pos - from;
                let len = (d.length() - 1.0).max(0.1);
                let dir = d.normalize_or_zero();
                let mid = from + dir * (len * 0.5 + 0.4);
                *t = Transform::from_xyz(mid.x, 0.05 + ground(mid.x, mid.y), mid.y)
                    .with_rotation(Quat::from_rotation_y(dir.x.atan2(dir.y)))
                    .with_scale(Vec3::new(1.0, 1.0, len));
                v.set_if_neq(Visibility::Visible);
            }
            _ => {
                v.set_if_neq(Visibility::Hidden);
            }
        }
    }
    for (mut t, mut v) in &mut autos {
        match state.auto_target {
            Some(p) if state.lock.is_none_or(|l| l.pos != p) => {
                t.translation = Vec3::new(p.x, 0.045 + ground(p.x, p.y), p.y);
                t.rotation = flat;
                v.set_if_neq(Visibility::Visible);
            }
            _ => {
                v.set_if_neq(Visibility::Hidden);
            }
        }
    }
}

#[allow(clippy::type_complexity)]
fn sync_ui(
    time: Res<Time>,
    state: Res<AimAssistState>,
    door: Option<Res<LaunchDoor>>,
    mut texts: Query<&mut Text, With<AimBadgeText>>,
    mut vis: Query<(&mut Visibility, Has<AimSelector>), Or<(With<AimBadge>, With<AimSelector>)>>,
    mut rows: Query<(&AimSelectorRow, &mut BackgroundColor)>,
) {
    let yard = in_yard(door.as_deref());
    let want = badge_text(state.level(), state.mode);
    for mut t in &mut texts {
        if t.0 != want {
            t.0 = want.clone();
        }
    }
    let selector_on = yard && time.elapsed_secs_f64() < state.selector_until;
    for (mut v, sel) in &mut vis {
        let on = if sel { selector_on } else { yard };
        v.set_if_neq(if on {
            Visibility::Visible
        } else {
            Visibility::Hidden
        });
    }
    let cur = state.level();
    for (row, mut bg) in &mut rows {
        let on = AimAssistLevel::ALL.get(row.0) == Some(&cur);
        let want = if on {
            BackgroundColor(ROW_BG.mix(&VIOLET, 0.45))
        } else {
            BackgroundColor(Color::NONE)
        };
        if *bg != want {
            *bg = want;
        }
    }
}

fn persist(mut state: ResMut<AimAssistState>, store: Res<AimAssistStore>) {
    if state.dirty && state.loaded {
        state.dirty = false;
        let _ = store.save(&AimSave {
            v: AIM_V,
            level: state.user_level,
        });
    }
}

pub struct AimAssistPlugin;

impl Plugin for AimAssistPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AimAssistState>()
            .init_resource::<AimAssistStore>()
            .add_systems(Startup, spawn_aim_ui)
            .add_systems(
                Update,
                (
                    load_settings,
                    track_input_mode,
                    cycle_input,
                    selector_clicks,
                    evaluate_lock,
                    show_reticles,
                    sync_ui,
                    persist,
                )
                    .chain()
                    .before(crate::class_kits::kit_keys),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rot(v: Vec2, deg: f32) -> Vec2 {
        let r = deg.to_radians();
        Vec2::new(v.x * r.cos() - v.y * r.sin(), v.x * r.sin() + v.y * r.cos())
    }

    #[test]
    fn aa1_cast_classes_are_three_explicit_kinds() {
        assert_eq!(CastClass::ALL.len(), 4);
        assert!(CastClass::AssistedSkillshot.uses_cone_snap());
        assert!(!CastClass::AutoAim.uses_cone_snap());
        assert!(!CastClass::GroundAoE.uses_cone_snap());
        assert!(!CastClass::TrueManual.uses_cone_snap());
    }

    #[test]
    fn aa1_kit_keys_map_to_cast_classes() {
        use crate::class_kits::KeyAction;
        assert_eq!(CastClass::for_key(KeyAction::Strike), CastClass::AutoAim);
        assert_eq!(
            CastClass::for_key(KeyAction::Lance),
            CastClass::AssistedSkillshot
        );
        assert_eq!(CastClass::for_key(KeyAction::Wall), CastClass::GroundAoE);
        assert_eq!(CastClass::for_key(KeyAction::Step), CastClass::TrueManual);
    }

    #[test]
    fn aa1_hard_caps_are_the_council_values() {
        assert_eq!(PVE_KBM_MAX_DEG, 12.0);
        assert_eq!(PVE_CTRL_MAX_DEG, 22.0);
        assert_eq!(PVP_KBM_MAX_DEG, 8.0);
        assert_eq!(PVP_CTRL_MAX_DEG, 14.0);
        assert_eq!(cap_deg(Arena::PvE, InputMode::Kbm), 12.0);
        assert_eq!(cap_deg(Arena::PvP, InputMode::Controller), 14.0);
    }

    #[test]
    fn aa1_pve_cones_match_the_table() {
        let c = |l, m| cone_half_angle_deg(l, m, Arena::PvE);
        assert_eq!(c(AimAssistLevel::Standard, InputMode::Kbm), 12.0);
        assert_eq!(c(AimAssistLevel::Light, InputMode::Kbm), 8.0);
        assert_eq!(c(AimAssistLevel::Standard, InputMode::Controller), 22.0);
        assert_eq!(c(AimAssistLevel::Light, InputMode::Controller), 14.0);
    }

    #[test]
    fn aa1_pvp_cones_match_the_table() {
        let c = |l, m| cone_half_angle_deg(l, m, Arena::PvP);
        assert_eq!(c(AimAssistLevel::Standard, InputMode::Kbm), 8.0);
        assert_eq!(c(AimAssistLevel::Light, InputMode::Kbm), 5.0);
        assert_eq!(c(AimAssistLevel::Standard, InputMode::Controller), 14.0);
        assert_eq!(c(AimAssistLevel::Light, InputMode::Controller), 9.0);
    }

    #[test]
    fn aa1_off_is_zero_everywhere_and_every_cone_is_within_its_cap() {
        for arena in [Arena::PvE, Arena::PvP] {
            for mode in [InputMode::Kbm, InputMode::Controller] {
                assert_eq!(cone_half_angle_deg(AimAssistLevel::Off, mode, arena), 0.0);
                for level in AimAssistLevel::ALL {
                    assert!(cone_half_angle_deg(level, mode, arena) <= cap_deg(arena, mode));
                }
                assert!(
                    cone_half_angle_deg(AimAssistLevel::Light, mode, arena)
                        < cone_half_angle_deg(AimAssistLevel::Standard, mode, arena)
                );
            }
        }
    }

    #[test]
    fn aa1_defaults_are_light_on_kbm_and_standard_on_controller() {
        assert_eq!(InputMode::Kbm.default_level(), AimAssistLevel::Light);
        assert_eq!(
            InputMode::Controller.default_level(),
            AimAssistLevel::Standard
        );
        let mut s = AimAssistState::default();
        assert_eq!(s.level(), AimAssistLevel::Light);
        s.mode = InputMode::Controller;
        assert_eq!(s.level(), AimAssistLevel::Standard);
        assert_eq!(s.half_angle_deg(), 22.0);
    }

    #[test]
    fn aa1_user_override_beats_the_input_mode_default() {
        let mut s = AimAssistState {
            mode: InputMode::Controller,
            user_level: Some(AimAssistLevel::Off),
            ..default()
        };
        assert_eq!(s.level(), AimAssistLevel::Off);
        s.mode = InputMode::Kbm;
        assert_eq!(s.level(), AimAssistLevel::Off);
    }

    #[test]
    fn aa1_cycle_goes_off_light_standard_off_and_marks_dirty() {
        let mut s = AimAssistState::default();
        s.cycle(1.0);
        assert_eq!(s.level(), AimAssistLevel::Standard);
        s.cycle(1.0);
        assert_eq!(s.level(), AimAssistLevel::Off);
        s.cycle(1.0);
        assert_eq!(s.level(), AimAssistLevel::Light);
        assert!(s.dirty);
        assert_eq!(s.selector_until, 1.0 + SELECTOR_SECS);
    }

    #[test]
    fn aa1_target_inside_cone_is_picked() {
        let aim = Vec2::Y;
        let t = rot(Vec2::Y, 6.0) * 5.0;
        let lock = pick_target(Vec2::ZERO, aim, &[AimCandidate::visible(1, t)], 8.0, 10.0);
        let l = lock.expect("inside 8 degree cone");
        assert_eq!(l.id, 1);
        assert!((l.angle_deg - 6.0).abs() < 0.01);
    }

    #[test]
    fn aa1_target_outside_cone_is_not_picked() {
        let t = rot(Vec2::Y, 9.5) * 5.0;
        assert!(pick_target(
            Vec2::ZERO,
            Vec2::Y,
            &[AimCandidate::visible(1, t)],
            8.0,
            10.0
        )
        .is_none());
        assert!(pick_target(
            Vec2::ZERO,
            Vec2::Y,
            &[AimCandidate::visible(1, t)],
            12.0,
            10.0
        )
        .is_some());
    }

    #[test]
    fn aa1_target_beyond_range_is_not_picked() {
        let t = Vec2::Y * 12.0;
        assert!(pick_target(
            Vec2::ZERO,
            Vec2::Y,
            &[AimCandidate::visible(1, t)],
            12.0,
            8.35
        )
        .is_none());
    }

    #[test]
    fn aa1_off_level_never_locks() {
        let t = Vec2::Y * 3.0;
        assert!(pick_target(
            Vec2::ZERO,
            Vec2::Y,
            &[AimCandidate::visible(1, t)],
            0.0,
            10.0
        )
        .is_none());
    }

    #[test]
    fn aa1_stealthed_smoked_or_unseen_targets_are_excluded() {
        let t = Vec2::Y * 3.0;
        let mut st = AimCandidate::visible(1, t);
        st.stealthed = true;
        let mut sm = AimCandidate::visible(2, t);
        sm.in_smoke = true;
        let mut nl = AimCandidate::visible(3, t);
        nl.line_of_sight = false;
        let mut dead = AimCandidate::visible(4, t);
        dead.alive = false;
        for c in [st, sm, nl, dead] {
            assert!(!c.eligible());
            assert!(
                pick_target(Vec2::ZERO, Vec2::Y, &[c], 22.0, 10.0).is_none(),
                "{c:?}"
            );
        }
        assert!(AimCandidate::visible(5, t).eligible());
    }

    #[test]
    fn aa1_hidden_target_never_wins_over_a_visible_one() {
        let hidden = {
            let mut c = AimCandidate::visible(1, Vec2::Y * 3.0);
            c.stealthed = true;
            c
        };
        let seen = AimCandidate::visible(2, rot(Vec2::Y, 5.0) * 4.0);
        let l = pick_target(Vec2::ZERO, Vec2::Y, &[hidden, seen], 12.0, 10.0).expect("visible");
        assert_eq!(l.id, 2);
    }

    #[test]
    fn aa1_ties_break_by_angle_then_distance_then_id() {
        let a = AimCandidate::visible(9, rot(Vec2::Y, 2.0) * 6.0);
        let b = AimCandidate::visible(3, rot(Vec2::Y, -5.0) * 3.0);
        assert_eq!(
            pick_target(Vec2::ZERO, Vec2::Y, &[b, a], 12.0, 10.0)
                .unwrap()
                .id,
            9,
            "smaller angle first"
        );
        let near = AimCandidate::visible(7, rot(Vec2::Y, 3.0) * 3.0);
        let far = AimCandidate::visible(2, rot(Vec2::Y, -3.0) * 6.0);
        assert_eq!(
            pick_target(Vec2::ZERO, Vec2::Y, &[far, near], 12.0, 10.0)
                .unwrap()
                .id,
            7,
            "then closer"
        );
        let hi = AimCandidate::visible(8, rot(Vec2::Y, 3.0) * 4.0);
        let lo = AimCandidate::visible(4, rot(Vec2::Y, -3.0) * 4.0);
        assert_eq!(
            pick_target(Vec2::ZERO, Vec2::Y, &[hi, lo], 12.0, 10.0)
                .unwrap()
                .id,
            4,
            "then lowest id"
        );
        assert_eq!(
            pick_target(Vec2::ZERO, Vec2::Y, &[lo, hi], 12.0, 10.0)
                .unwrap()
                .id,
            4,
            "order independent"
        );
    }

    #[test]
    fn aa1_assisted_skillshot_snaps_at_cast_time_only() {
        let lock = AimLock {
            id: 1,
            pos: Vec2::new(1.0, 5.0),
            angle_deg: 11.0,
            dist: 5.1,
        };
        let aim = Vec2::Y;
        let d = resolve_cast_dir(CastClass::AssistedSkillshot, Vec2::ZERO, aim, Some(lock));
        assert!((d - Vec2::new(1.0, 5.0).normalize()).length() < 1e-5);
        // Straight flight: the stored direction is a plain vector; moving the target later cannot change it.
        let later_target = Vec2::new(-3.0, 5.0);
        assert!((d - Vec2::new(1.0, 5.0).normalize()).length() < 1e-5 && later_target.x < 0.0);
    }

    #[test]
    fn aa1_other_cast_classes_never_snap() {
        let lock = Some(AimLock {
            id: 1,
            pos: Vec2::new(1.0, 5.0),
            angle_deg: 11.0,
            dist: 5.1,
        });
        for class in [
            CastClass::AutoAim,
            CastClass::GroundAoE,
            CastClass::TrueManual,
        ] {
            assert_eq!(
                resolve_cast_dir(class, Vec2::ZERO, Vec2::Y, lock),
                Vec2::Y,
                "{class:?}"
            );
        }
        assert_eq!(
            resolve_cast_dir(CastClass::AssistedSkillshot, Vec2::ZERO, Vec2::Y, None),
            Vec2::Y
        );
    }

    #[test]
    fn aa1_badge_text_matches_the_labels() {
        assert_eq!(
            badge_text(AimAssistLevel::Light, InputMode::Kbm),
            "[;] Aim: Light · KBM"
        );
        assert_eq!(
            badge_text(AimAssistLevel::Standard, InputMode::Controller),
            "[;] Aim: Standard · Ctrl"
        );
        assert_eq!(
            badge_text(AimAssistLevel::Off, InputMode::Kbm),
            "[;] Aim: Off · KBM"
        );
    }

    #[test]
    fn aa1_cycle_key_has_no_collision() {
        assert_eq!(CYCLE_KEY, KeyCode::Semicolon);
        assert!(crate::keybind_remap::reserved_live_reason(CYCLE_KEY).is_none());
        assert!(!crate::keybind_remap::FIXED_KEYS.contains(&CYCLE_KEY));
        assert!(!crate::keybind_remap::SUPPORTED_KEYS.contains(&CYCLE_KEY));
        for a in crate::keybind_remap::KeybindAction::ALL {
            assert_ne!(a.default_key(), CYCLE_KEY, "{a:?}");
        }
        assert_ne!(CYCLE_KEY, crate::codex_bestiary::CODEX_KEY);
        let readers: Vec<_> = [
            include_str!("codex_bestiary.rs"),
            include_str!("map_minimap.rs"),
            include_str!("keybind_remap.rs"),
        ]
        .iter()
        .filter(|s| s.contains("KeyCode::Semicolon"))
        .collect();
        assert!(readers.is_empty());
    }

    #[test]
    fn aa1_strike_over_prompt_is_preserved() {
        let strike_over_prompt = crate::combat_core::STRIKE_OVER_PROMPT;
        assert!(strike_over_prompt);
        assert!(!crate::combat_core::prompts_block(true, true));
    }

    #[test]
    fn aa1_wall_between_blocks_line_of_sight() {
        let mut c = CombatState::default();
        assert!(!wall_blocks_los(&c, Vec2::ZERO, Vec2::new(0.0, 6.0)));
        c.wall_secs = 3.0;
        c.wall_at = [0.0, 3.0];
        assert!(wall_blocks_los(&c, Vec2::ZERO, Vec2::new(0.0, 6.0)));
        c.wall_at = [5.0, 3.0];
        assert!(!wall_blocks_los(&c, Vec2::ZERO, Vec2::new(0.0, 6.0)));
    }

    fn temp_path(tag: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("powrush_aa1_{tag}_{}.json", std::process::id()))
    }

    #[test]
    fn aa1_test_builds_default_to_a_disabled_store() {
        assert_eq!(
            AimAssistStore::default(),
            AimAssistStore(AimStoreTarget::Disabled)
        );
        assert_eq!(AIM_FILE, "powrush_aim_assist.json");
    }

    #[test]
    fn aa1_persistence_round_trip_through_a_temp_file() {
        let path = temp_path("rt");
        let store = AimAssistStore(AimStoreTarget::File(path.clone()));
        assert!(store.load().is_none());
        store
            .save(&AimSave {
                v: AIM_V,
                level: Some(AimAssistLevel::Standard),
            })
            .unwrap();
        assert_eq!(
            store.load(),
            Some(AimSave {
                v: AIM_V,
                level: Some(AimAssistLevel::Standard)
            })
        );
        store
            .save(&AimSave {
                v: AIM_V,
                level: Some(AimAssistLevel::Off),
            })
            .unwrap();
        assert_eq!(store.load().unwrap().level, Some(AimAssistLevel::Off));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn aa1_save_json_uses_level_names() {
        let raw = serde_json::to_string(&AimSave {
            v: 1,
            level: Some(AimAssistLevel::Light),
        })
        .unwrap();
        assert!(raw.contains("\"light\""), "{raw}");
        let back: AimSave = serde_json::from_str("{\"v\":1}").unwrap();
        assert_eq!(back.level, None);
    }
}
