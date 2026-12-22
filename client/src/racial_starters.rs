//! RACIAL-STARTERS-1 (Phase B, Card 5): per-peoples starting flavour and the
//! Vanilla/TBC-style narrated homeland flyover intro, classic modernized.
//!
//! Design doc: serves Sherif's Dec 19 rulings t3328u-t3331u (per-peoples
//! starting zones, quests and lore, like WoW racial starting zones, only
//! better, strictly following docs/GDD.md and docs/PLAYABLE_RACES.md) and his
//! Dec 21 ruling t3483u (faction intros learn from Vanilla and The Burning
//! Crusade: iconic narrated homeland flyover openings, classic modernized).
//! 0 conflicts with Sherif's rulings. The five canon peoples are Human,
//! Cydruid, Quellorian, Draek and Ambrosian (client/src/player_lineage.rs).
//!
//! - RacialStarterProfile: one canonical profile per playable people, built on
//!   the QUEST-SANCTUARY-1 starting-zone registry (homeland banner, marshal).
//! - First yard entry per people (persisted in powrush_racial_intro.json via
//!   the test-isolated RacialIntroStore): a sweeping eased flyover that orbits
//!   the courtyard and settles behind the player facing the opening
//!   quest-giver, then blends back into the normal follow camera.
//! - Regal letterboxed narration: peoples crest, homeland title, peoples
//!   subtitle, 3 timed lore beats with progress dots, "Continue / Next" and
//!   "Skip Intro (Space / Esc)" buttons (real Bevy Button entities).
//! - Arrival banner after the intro: homeland banner plus marshal welcome.
//! - Coexistence: closes cleanly when Title, pause, licences, Places, Keybinds
//!   (O), Inventory (I), the World Map (Y) or My Mercy Journey (M) opens, and
//!   swallows Space / Esc / E while it plays so no key leaks into jump, pause
//!   or talk. Strike is never touched (STRIKE_OVER_PROMPT stays as is).

use bevy::prelude::*;
use bevy::ui::{Pressed, UiTargetCamera};
use bevy::ui_widgets::Button;
use serde::{Deserialize, Serialize};

use crate::abundance_journey_echo::AbundanceJourneyEcho;
use crate::hex_travel::HexTravelState;
use crate::human_inventory::HumanInventory;
use crate::human_presence::SoftPresence;
use crate::human_soft_panels::HumanSoftPanels;
use crate::input::{InputMapSet, PlayerInput};
use crate::keybind_remap::KeybindPanel;
use crate::map_minimap::MapState;
use crate::player_lineage::PlayerLineage;
use crate::starting_quests::{PeoplesId, StartingQuestState, QUEST_GIVER_SPOT};
use crate::title_screen::{HouseLabel, LaunchDoor};
use crate::ui_above_world::{LivedUiCamera, LIVED_UI_Z_LEDGER};
use crate::ui_kit;

// --- Palette: deep obsidian / indigo, gold borders, royal purple, cobalt, logo orange. ---
const BAR_BG: Color = Color::srgb(0.020, 0.016, 0.045);
const PANEL_BG: Color = Color::srgb(0.045, 0.035, 0.090);
const INSET_BG: Color = Color::srgb(0.075, 0.055, 0.140);
const GOLD: Color = Color::srgb(0.86, 0.70, 0.32);
const GOLD_SOFT: Color = Color::srgb(0.95, 0.84, 0.54);
const PURPLE: Color = Color::srgb(0.55, 0.36, 0.86);
const PURPLE_DEEP: Color = Color::srgb(0.26, 0.12, 0.46);
const PURPLE_BTN: Color = Color::srgb(0.22, 0.10, 0.36);
const COBALT_DEEP: Color = Color::srgb(0.08, 0.16, 0.46);
const LOGO_ORANGE: Color = Color::srgb(1.0, 0.55, 0.16);
const TEXT_MAIN: Color = Color::srgb(0.95, 0.93, 0.99);
const TEXT_DIM: Color = Color::srgb(0.74, 0.70, 0.86);

/// Every colour this module paints, for the vivid regal palette guard.
pub const PALETTE: [[f32; 3]; 16] = [
    [0.020, 0.016, 0.045],
    [0.045, 0.035, 0.090],
    [0.075, 0.055, 0.140],
    [0.86, 0.70, 0.32],
    [0.95, 0.84, 0.54],
    [0.55, 0.36, 0.86],
    [0.26, 0.12, 0.46],
    [0.22, 0.10, 0.36],
    [0.08, 0.16, 0.46],
    [1.0, 0.55, 0.16],
    [0.95, 0.93, 0.99],
    [0.74, 0.70, 0.86],
    [0.55, 0.78, 0.92],
    [0.10, 0.50, 0.70],
    [0.78, 0.72, 0.88],
    [0.12, 0.34, 0.88],
];

pub const INTRO_FILE: &str = "powrush_racial_intro.json";
pub const INTRO_V: u16 = 1;
/// Seconds each narration beat holds before auto-advancing.
pub const BEAT_SECS: f32 = 6.5;
/// Number of narrated lore beats per people.
pub const BEAT_COUNT: usize = 3;
/// Seconds the flyover takes to sweep and settle.
pub const FLYOVER_SECS: f32 = BEAT_SECS * BEAT_COUNT as f32;
/// Seconds the camera blends from the settled pose back to the follow camera.
pub const HANDOFF_SECS: f32 = 1.1;
/// Seconds the arrival banner stays up after the intro.
pub const ARRIVAL_SECS: f32 = 7.0;
pub const ARRIVAL_FADE_SECS: f32 = 1.2;
pub const NEXT_LABEL: &str = "Continue / Next";
pub const SKIP_LABEL: &str = "Skip Intro (Space / Esc)";
pub const LETTERBOX_TOP_PX: f32 = 92.0;
pub const LETTERBOX_BOTTOM_PX: f32 = 214.0;

// --- Profiles -------------------------------------------------------------------------------

/// Canonical starting flavour for one playable people.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RacialStarterProfile {
    pub peoples: PeoplesId,
    /// Homeland title shown large on the letterbox.
    pub homeland_title: &'static str,
    /// Peoples subtitle under the title.
    pub peoples_subtitle: &'static str,
    /// Short crest glyph letter inside the emblem.
    pub crest: &'static str,
    /// Heraldic accent colour (sRGB).
    pub accent: [f32; 3],
    /// Zone banner motto.
    pub motto: &'static str,
    /// Arrival banner line (canon names only).
    pub banner: &'static str,
    /// Opening officer who welcomes the player on arrival.
    pub giver: &'static str,
    /// Three narrated beats: who your people are, the threat, your charge.
    pub beats: [&'static str; BEAT_COUNT],
    /// Opening marshal greeting.
    pub marshal_greeting: &'static str,
    /// Peoples-specific lore topic label in the portrait dialogue panel.
    pub lore_topic_label: &'static str,
    /// Peoples-specific lore topic body.
    pub lore_topic_body: &'static str,
    /// Starter flavour line on the arrival banner.
    pub starter_flavour: &'static str,
}

pub const PROFILES: [RacialStarterProfile; 5] = [
    RacialStarterProfile {
        peoples: PeoplesId::Human,
        homeland_title: "Coalition Reach",
        peoples_subtitle: "Humanity · Sanctuary Prime",
        crest: "H",
        accent: [0.12, 0.34, 0.88],
        motto: "We endure. We choose. We become.",
        banner: "Coalition Reach · Sanctuary Prime",
        giver: "Warden Vance",
        beats: [
            "You are Human, of the Independent Earth Coalition. Earth is fractured, its cities scarred, and still your people endure.",
            "Two powers contend over this world: the Quellorian Alliance, which came to help defend it, and the Draek Dominion, which would spend it.",
            "Report to Warden Vance, the Sanctuary Marshal, in the courtyard. Draw your kit, learn the Forge, and take the fight to the Prowlers beyond the gate.",
        ],
        marshal_greeting: "Well met, traveler. The Coalition is glad to count you among its own.",
        lore_topic_label: "The Coalition",
        lore_topic_body: "The Independent Earth Coalition holds Sanctuary Prime, a sheltered yard in a temperate valley, and stands with the Quellorians and Cydruids against the Draek Dominion. We endure, we choose, and we become.",
        starter_flavour: "Coalition recruit · Sanctuary Prime",
    },
    RacialStarterProfile {
        peoples: PeoplesId::Cydruid,
        homeland_title: "Verdant Heartwood",
        peoples_subtitle: "Cydruids of Heartwood",
        crest: "C",
        accent: [0.10, 0.50, 0.70],
        motto: "The frame is worn. The grove is practiced. The person remains.",
        banner: "Cydruids of Heartwood · Verdant Heartwood",
        giver: "Frame Steward",
        beats: [
            "You are Cydruid: a human housed in a cyborg frame, a human mind and often a human heart carried in crafted machine. Your people lived in Earth's hollows for over five thousand years.",
            "The Draek invasion reached even the deep places, and the Dominion would turn the hollows into a mine.",
            "Report to the Frame Steward in the Heartwood. Ready your frame, harvest with care, and stand guard over the way down.",
        ],
        marshal_greeting: "Frame checked and ready. Welcome to the Heartwood, Cydruid.",
        lore_topic_label: "Cydruids of Heartwood",
        lore_topic_body: "The Cydruids of Heartwood are humans housed in cyborg frames, from a single crafted limb to a wholly machine body. The frame is worn, nature is their practice, and the person remains.",
        starter_flavour: "Cydruid of Heartwood · Verdant Heartwood",
    },
    RacialStarterProfile {
        peoples: PeoplesId::Quellorian,
        homeland_title: "Crystal Spires",
        peoples_subtitle: "Aetherion Luminari · Quellorian",
        crest: "Q",
        accent: [0.55, 0.78, 0.92],
        motto: "Through harmony, we transcend.",
        banner: "Aetherion Luminari · Crystal Spires",
        giver: "Relay Captain",
        beats: [
            "You are Quellorian of the Aetherion Luminari. Your homeworld, lit by two suns, is lost, and the Auroral Unification Nexus is your people's seat now.",
            "Long ago the Draeks stole Quellorian resonance technology. Now the Dominion threatens Earth, and your people came to defend it.",
            "Report to the Relay Captain at the Threshold. Secure the crystal relays, arm yourself, and clear the Sentry droids from the shelf.",
        ],
        marshal_greeting: "Welcome to the Threshold post, Luminari. The Relay Captain is expecting you.",
        lore_topic_label: "The Luminari",
        lore_topic_body: "The Quellorian Aetherion Luminari are the Alliance's masters of resonance technology, the Resonance Network that links their fleets and relays. Through harmony, we transcend.",
        starter_flavour: "Alliance recruit · Threshold",
    },
    RacialStarterProfile {
        peoples: PeoplesId::Draek,
        homeland_title: "Abyssal Depths",
        peoples_subtitle: "Draek Dominion · Depths",
        crest: "D",
        accent: [0.55, 0.36, 0.86],
        motto: "All will be one in the Brood.",
        banner: "Draek Dominion · Abyssal Depths",
        giver: "Dominion Commander",
        beats: [
            "You are Draek of the Dominion, a hivemind empire of biomechanical might. Drenadore, the red tomb-world, is your people's old home.",
            "The Alliance, the Coalition and the Cydruids stand against the Dominion on this fractured world.",
            "Report to your commander at the Depths landing. Take your issue, prove your strength, and claim the deep.",
        ],
        marshal_greeting: "Report, recruit. The Dominion has marked your strength.",
        lore_topic_label: "The Dominion",
        lore_topic_body: "The Draek Dominion is a hivemind empire under the Hivelord and the Crownstone, cold, ordered and militarised. All will be one in the Brood, though some Draek walk a rogue path of their own.",
        starter_flavour: "Dominion recruit · Abyssal Depths",
    },
    RacialStarterProfile {
        peoples: PeoplesId::Ambrosian,
        homeland_title: "Sanctuary Prime",
        peoples_subtitle: "Prism Choir · Sanctuary · The Well",
        crest: "A",
        accent: [0.78, 0.72, 0.88],
        motto: "We are the note. We are the chord. We are the song.",
        banner: "Prism Choir · Sanctuary · The Well",
        giver: "Warden Vance",
        beats: [
            "You are Ambrosian of the Prism Choir, crystalline-organic artisans and wardens, allied with the Quellorian Alliance.",
            "The Draek Dominion's corruption can crack a lattice and turn it Discordant. Your choir came to Sanctuary Prime to stand with the Coalition.",
            "You arrive from above at Sanctuary's well. Meet Warden Vance, the Sanctuary Marshal, learn the Coalition's craft, and keep your lattice whole.",
        ],
        marshal_greeting: "Welcome to Sanctuary Prime, Ambrosian. The Coalition is glad of the Prism Choir.",
        lore_topic_label: "The Prism Choir",
        lore_topic_body: "The Ambrosians of the Prism Choir are crystalline-organic beings and attunement specialists who strengthen the Quellorian Resonance Network. They arrive at Sanctuary's well from above and share Sanctuary Prime with the Human Coalition.",
        starter_flavour: "Prism Choir · Sanctuary Prime",
    },
];

/// Profile for one people.
pub fn profile_for(peoples: PeoplesId) -> &'static RacialStarterProfile {
    PROFILES
        .iter()
        .find(|p| p.peoples == peoples)
        .unwrap_or(&PROFILES[0])
}

/// Homeland banner line from this people's canon profile.
pub fn homeland_banner(peoples: PeoplesId) -> &'static str {
    profile_for(peoples).banner
}

/// Marshal welcome line for the arrival banner.
pub fn arrival_welcome(peoples: PeoplesId) -> String {
    let p = profile_for(peoples);
    format!("{}: {}", p.giver, p.marshal_greeting)
}

/// Beat indicator text, e.g. "Beat 2 / 3".
pub fn beat_indicator(beat: usize) -> String {
    format!("Beat {} / {}", beat.min(BEAT_COUNT - 1) + 1, BEAT_COUNT)
}

// --- Persistence ----------------------------------------------------------------------------

#[derive(Serialize, Deserialize, Debug, Default, Clone, PartialEq, Eq)]
struct IntroFile {
    v: u16,
    seen: Vec<String>,
}

/// Where the seen-intro record persists. Mirrors MapFogStore:
/// - UserDir: powrush_racial_intro.json in the user dir (the running client).
/// - File(path): one explicit file, used only by that App.
/// - Disabled: no disk reads or writes at all.
///
/// Unit-test builds default to Disabled, so no test reads or writes $HOME.
#[derive(Resource, Debug, Clone, PartialEq, Eq)]
pub struct RacialIntroStore(pub RacialIntroStoreTarget);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RacialIntroStoreTarget {
    UserDir,
    File(std::path::PathBuf),
    Disabled,
}

impl Default for RacialIntroStore {
    fn default() -> Self {
        if cfg!(test) {
            Self(RacialIntroStoreTarget::Disabled)
        } else {
            Self(RacialIntroStoreTarget::UserDir)
        }
    }
}

impl RacialIntroStore {
    fn read_raw(&self) -> Option<String> {
        match &self.0 {
            RacialIntroStoreTarget::UserDir => shared::user_persist::read_named(INTRO_FILE).ok(),
            RacialIntroStoreTarget::File(path) => std::fs::read_to_string(path).ok(),
            RacialIntroStoreTarget::Disabled => None,
        }
    }

    fn write_raw(&self, raw: String) -> std::io::Result<()> {
        match &self.0 {
            RacialIntroStoreTarget::UserDir => shared::user_persist::write_named(INTRO_FILE, raw),
            RacialIntroStoreTarget::File(path) => std::fs::write(path, raw),
            RacialIntroStoreTarget::Disabled => Ok(()),
        }
    }

    /// Peoples whose intro has been seen. A newer stamp reads as none seen.
    pub fn load_seen(&self) -> Vec<PeoplesId> {
        let Some(raw) = self.read_raw() else {
            return Vec::new();
        };
        let Ok(file) = serde_json::from_str::<IntroFile>(&raw) else {
            return Vec::new();
        };
        if file.v > INTRO_V {
            return Vec::new();
        }
        PeoplesId::ALL
            .into_iter()
            .filter(|p| file.seen.iter().any(|s| s == p.label()))
            .collect()
    }

    pub fn save_seen(&self, seen: &[PeoplesId]) {
        let file = IntroFile {
            v: INTRO_V,
            seen: seen.iter().map(|p| p.label().to_string()).collect(),
        };
        if let Ok(raw) = serde_json::to_string(&file) {
            let _ = self.write_raw(raw);
        }
    }
}

// --- State ----------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IntroPhase {
    /// Watching for the first yard entry.
    #[default]
    Idle,
    /// Flyover and narration playing.
    Playing,
    /// Finished or skipped: blending the camera back to the follow camera.
    Handoff,
    /// Arrival banner showing.
    Arrival,
    /// Nothing showing.
    Done,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IntroEnd {
    Finished,
    Skipped,
    Interrupted,
}

#[derive(Resource, Debug, Clone)]
pub struct RacialIntroState {
    pub phase: IntroPhase,
    pub peoples: PeoplesId,
    pub beat: usize,
    pub beat_clock: f32,
    pub fly_clock: f32,
    pub handoff_clock: f32,
    pub arrival_clock: f32,
    pub seen: Vec<PeoplesId>,
    pub loaded: bool,
    /// Pending Continue / Next request (button).
    pub next_request: bool,
    /// Pending skip request (button or swallowed Space / Esc).
    pub skip_request: bool,
    /// Last cinematic camera pose, the start of the handoff blend.
    pub last_pose: Option<(Vec3, Quat)>,
    /// Why the last intro ended.
    pub ended_by: Option<IntroEnd>,
}

impl Default for RacialIntroState {
    fn default() -> Self {
        Self {
            phase: IntroPhase::Idle,
            peoples: PeoplesId::Human,
            beat: 0,
            beat_clock: 0.0,
            fly_clock: 0.0,
            handoff_clock: 0.0,
            arrival_clock: 0.0,
            seen: Vec::new(),
            loaded: false,
            next_request: false,
            skip_request: false,
            last_pose: None,
            ended_by: None,
        }
    }
}

impl RacialIntroState {
    /// True while the cinematic owns the camera.
    pub fn active(&self) -> bool {
        matches!(self.phase, IntroPhase::Playing | IntroPhase::Handoff)
    }

    pub fn overlay_visible(&self) -> bool {
        self.phase == IntroPhase::Playing
    }

    /// Start the intro for `peoples` and record it as seen.
    pub fn begin(&mut self, peoples: PeoplesId) {
        self.phase = IntroPhase::Playing;
        self.peoples = peoples;
        self.beat = 0;
        self.beat_clock = 0.0;
        self.fly_clock = 0.0;
        self.handoff_clock = 0.0;
        self.last_pose = None;
        self.ended_by = None;
        self.next_request = false;
        self.skip_request = false;
        if !self.seen.contains(&peoples) {
            self.seen.push(peoples);
        }
    }

    /// Continue / Next: advance a beat, or finish on the last beat.
    pub fn next_beat(&mut self) {
        if self.phase != IntroPhase::Playing {
            return;
        }
        if self.beat + 1 >= BEAT_COUNT {
            self.end(IntroEnd::Finished);
        } else {
            self.beat += 1;
            self.beat_clock = 0.0;
        }
    }

    pub fn end(&mut self, why: IntroEnd) {
        if self.phase == IntroPhase::Playing {
            self.phase = IntroPhase::Handoff;
            self.handoff_clock = 0.0;
            self.ended_by = Some(why);
            self.next_request = false;
            self.skip_request = false;
        }
    }

    /// Advance timers by `dt` seconds.
    pub fn tick(&mut self, dt: f32) {
        match self.phase {
            IntroPhase::Playing => {
                self.fly_clock += dt;
                self.beat_clock += dt;
                if self.beat_clock >= BEAT_SECS {
                    self.next_beat();
                }
            }
            IntroPhase::Handoff => {
                self.handoff_clock += dt;
                if self.handoff_clock >= HANDOFF_SECS {
                    if self.ended_by == Some(IntroEnd::Interrupted) {
                        self.phase = IntroPhase::Done;
                    } else {
                        self.phase = IntroPhase::Arrival;
                        self.arrival_clock = 0.0;
                    }
                }
            }
            IntroPhase::Arrival => {
                self.arrival_clock += dt;
                if self.arrival_clock >= ARRIVAL_SECS {
                    self.phase = IntroPhase::Done;
                }
            }
            IntroPhase::Idle | IntroPhase::Done => {}
        }
    }

    pub fn arrival_alpha(&self) -> f32 {
        if self.phase != IntroPhase::Arrival {
            return 0.0;
        }
        ((ARRIVAL_SECS - self.arrival_clock) / ARRIVAL_FADE_SECS).clamp(0.0, 1.0)
    }

    /// Flyover progress 0..1.
    pub fn fly_progress(&self) -> f32 {
        (self.fly_clock / FLYOVER_SECS).clamp(0.0, 1.0)
    }
}

// --- Camera ---------------------------------------------------------------------------------

pub fn ease_in_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn flat_dir(player: Vec3, giver: Vec3) -> Vec3 {
    let mut d = giver - player;
    d.y = 0.0;
    d.normalize_or(Vec3::NEG_Z)
}

/// Settled pose (eye, look-at): behind the player, facing the quest-giver.
pub fn settled_pose(player: Vec3, giver: Vec3) -> (Vec3, Vec3) {
    let dir = flat_dir(player, giver);
    let eye = player - dir * 6.2 + Vec3::Y * 3.4;
    let look = player + dir * 3.0 + Vec3::Y * 1.2;
    (eye, look)
}

/// Flyover camera pose at progress `t` (0..1): a high wide sweep that orbits
/// the courtyard and eases down into the settled pose behind the player.
pub fn flyover_pose(t: f32, player: Vec3, giver: Vec3) -> (Vec3, Vec3) {
    let (end_eye, end_look) = settled_pose(player, giver);
    let centre = (player + giver) * 0.5;
    let centre = Vec3::new(centre.x, 0.0, centre.z);
    let dir = flat_dir(player, giver);
    let end_off = end_eye - centre;
    let end_angle = end_off.x.atan2(end_off.z);
    let sweep = std::f32::consts::TAU * 0.8;
    let e = ease_in_out(t);
    let angle = end_angle - sweep * (1.0 - e);
    let end_r = end_off.x.hypot(end_off.z);
    let radius = 17.0 + (end_r - 17.0) * e;
    let height = 13.5 + (end_eye.y - 13.5) * e;
    let eye = centre + Vec3::new(angle.sin() * radius, height, angle.cos() * radius);
    let wide_look = centre + dir * 1.5 + Vec3::Y * 1.0;
    let look = wide_look.lerp(end_look, e);
    (eye, look)
}

// --- Guards ---------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IntroGuard {
    pub in_yard: bool,
    pub menu_captured: bool,
    pub keybinds_open: bool,
    pub inventory_open: bool,
    pub world_map_open: bool,
    pub journey_open: bool,
    pub dialogue_open: bool,
    pub in_sanctuary: bool,
}

/// Something covering the yard that must close a playing intro.
pub fn intro_blocked(g: &IntroGuard) -> bool {
    !g.in_yard
        || g.menu_captured
        || g.keybinds_open
        || g.inventory_open
        || g.world_map_open
        || g.journey_open
}

/// The intro may start only in the live Sanctuary yard with nothing over it.
pub fn intro_may_start(g: &IntroGuard) -> bool {
    g.in_yard && g.in_sanctuary && !intro_blocked(g) && !g.dialogue_open
}

// --- Components -----------------------------------------------------------------------------

#[derive(Component)]
struct IntroRoot;
#[derive(Component)]
struct ArrivalRoot;
#[derive(Component)]
struct NextBtn;
#[derive(Component)]
struct SkipBtn;
#[derive(Component, Clone, Copy)]
struct BeatDot(usize);

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum IntroText {
    Title,
    Subtitle,
    Motto,
    Crest,
    Beat,
    Indicator,
    ArrivalBanner,
    ArrivalWelcome,
    ArrivalFlavour,
}

#[derive(Component)]
struct CrestCore;

pub struct RacialStartersPlugin;

impl Plugin for RacialStartersPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RacialIntroState>()
            .init_resource::<RacialIntroStore>()
            .add_systems(PostUpdate, spawn_intro_ui.before(sync_intro_ui))
            .add_systems(
                Update,
                (
                    swallow_intro_keys.before(InputMapSet),
                    drive_intro.after(InputMapSet),
                ),
            )
            .add_systems(
                PostUpdate,
                drive_intro_camera.before(TransformSystems::Propagate),
            )
            .add_systems(PostUpdate, sync_intro_ui.after(TransformSystems::Propagate));
    }
}

fn letterbox_bar(top: bool) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(0.0),
        right: Val::Px(0.0),
        top: if top { Val::Px(0.0) } else { Val::Auto },
        bottom: if top { Val::Auto } else { Val::Px(0.0) },
        height: Val::Px(if top {
            LETTERBOX_TOP_PX
        } else {
            LETTERBOX_BOTTOM_PX
        }),
        border: if top {
            UiRect::bottom(Val::Px(3.0))
        } else {
            UiRect::top(Val::Px(3.0))
        },
        ..default()
    }
}

fn spawn_intro_ui(
    mut cmd: Commands,
    ui_cam: Query<Entity, With<LivedUiCamera>>,
    existing: Query<(), With<IntroRoot>>,
) {
    if !existing.is_empty() {
        return;
    }
    let Ok(cam) = ui_cam.single() else {
        return;
    };
    cmd.spawn((
        IntroRoot,
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        UiTargetCamera(cam),
        GlobalZIndex(LIVED_UI_Z_LEDGER + 3),
        Visibility::Hidden,
    ))
    .with_children(|root| {
        root.spawn((
            letterbox_bar(true),
            BackgroundColor(BAR_BG),
            BorderColor::all(GOLD),
        ));
        root.spawn((
            letterbox_bar(false),
            BackgroundColor(BAR_BG),
            BorderColor::all(GOLD),
        ))
        .with_children(|b| {
            b.spawn(Node {
                position_type: PositionType::Absolute,
                left: Val::Px(40.0),
                top: Val::Px(14.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(16.0),
                ..default()
            })
            .with_children(|row| {
                row.spawn((
                    Node {
                        width: Val::Px(64.0),
                        height: Val::Px(64.0),
                        border: UiRect::all(Val::Px(3.0)),
                        border_radius: BorderRadius::all(Val::Px(32.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(GOLD),
                    BorderColor::all(GOLD_SOFT),
                ))
                .with_children(|ring| {
                    ring.spawn((
                        CrestCore,
                        Node {
                            width: Val::Px(50.0),
                            height: Val::Px(50.0),
                            border: UiRect::all(Val::Px(2.0)),
                            border_radius: BorderRadius::all(Val::Px(25.0)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(COBALT_DEEP),
                        BorderColor::all(PURPLE),
                    ))
                    .with_children(|c| {
                        c.spawn((
                            Text::new("H"),
                            ui_kit::font(30.0),
                            TextColor(GOLD_SOFT),
                            IntroText::Crest,
                        ));
                    });
                });
                row.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(2.0),
                    ..default()
                })
                .with_children(|t| {
                    t.spawn((
                        Text::new(""),
                        ui_kit::font(32.0),
                        TextColor(GOLD_SOFT),
                        IntroText::Title,
                    ));
                    t.spawn((
                        Text::new(""),
                        ui_kit::font(17.0),
                        TextColor(PURPLE),
                        IntroText::Subtitle,
                    ));
                    t.spawn((
                        Text::new(""),
                        ui_kit::font(14.0),
                        TextColor(LOGO_ORANGE),
                        IntroText::Motto,
                    ));
                });
            });
            b.spawn((
                Text::new(""),
                ui_kit::font(20.0),
                TextColor(TEXT_MAIN),
                TextLayout::justify(Justify::Center),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(60.0),
                    right: Val::Px(60.0),
                    top: Val::Px(94.0),
                    ..default()
                },
                IntroText::Beat,
            ));
            b.spawn(Node {
                position_type: PositionType::Absolute,
                left: Val::Px(40.0),
                bottom: Val::Px(22.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: Val::Px(8.0),
                ..default()
            })
            .with_children(|d| {
                for i in 0..BEAT_COUNT {
                    d.spawn((
                        BeatDot(i),
                        Node {
                            width: Val::Px(12.0),
                            height: Val::Px(12.0),
                            border: UiRect::all(Val::Px(1.5)),
                            border_radius: BorderRadius::all(Val::Px(6.0)),
                            ..default()
                        },
                        BackgroundColor(PURPLE_DEEP),
                        BorderColor::all(GOLD),
                    ));
                }
                d.spawn((
                    Text::new(beat_indicator(0)),
                    ui_kit::font(14.0),
                    TextColor(TEXT_DIM),
                    Node {
                        margin: UiRect::left(Val::Px(6.0)),
                        ..default()
                    },
                    IntroText::Indicator,
                ));
            });
            b.spawn(Node {
                position_type: PositionType::Absolute,
                right: Val::Px(40.0),
                bottom: Val::Px(14.0),
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(12.0),
                ..default()
            })
            .with_children(|btns| {
                btns.spawn((
                    Button,
                    SkipBtn,
                    Node {
                        padding: UiRect::axes(Val::Px(18.0), Val::Px(8.0)),
                        border: UiRect::all(Val::Px(1.5)),
                        border_radius: BorderRadius::all(Val::Px(6.0)),
                        ..default()
                    },
                    BackgroundColor(INSET_BG),
                    BorderColor::all(PURPLE),
                ))
                .with_children(|s| {
                    s.spawn((
                        Text::new(SKIP_LABEL),
                        ui_kit::font(15.0),
                        TextColor(TEXT_MAIN),
                    ));
                });
                btns.spawn((
                    Button,
                    NextBtn,
                    Node {
                        padding: UiRect::axes(Val::Px(20.0), Val::Px(8.0)),
                        border: UiRect::all(Val::Px(2.0)),
                        border_radius: BorderRadius::all(Val::Px(6.0)),
                        ..default()
                    },
                    BackgroundColor(PURPLE_BTN),
                    BorderColor::all(GOLD),
                ))
                .with_children(|s| {
                    s.spawn((
                        Text::new(NEXT_LABEL),
                        ui_kit::font(15.0),
                        TextColor(GOLD_SOFT),
                    ));
                });
            });
        });
    });

    cmd.spawn((
        ArrivalRoot,
        Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(50.0),
            margin: UiRect::left(Val::Px(-270.0)),
            top: Val::Px(118.0),
            width: Val::Px(540.0),
            padding: UiRect::all(Val::Px(3.0)),
            border: UiRect::all(Val::Px(2.0)),
            border_radius: BorderRadius::all(Val::Px(12.0)),
            flex_direction: FlexDirection::Column,
            ..default()
        },
        BackgroundColor(PANEL_BG),
        BorderColor::all(GOLD),
        UiTargetCamera(cam),
        GlobalZIndex(LIVED_UI_Z_LEDGER + 1),
        Visibility::Hidden,
    ))
    .with_children(|frame| {
        frame
            .spawn((
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::axes(Val::Px(18.0), Val::Px(10.0)),
                    border: UiRect::all(Val::Px(1.5)),
                    border_radius: BorderRadius::all(Val::Px(9.0)),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(4.0),
                    ..default()
                },
                BackgroundColor(PANEL_BG),
                BorderColor::all(PURPLE),
            ))
            .with_children(|c| {
                c.spawn((
                    Text::new(""),
                    ui_kit::font(26.0),
                    TextColor(GOLD_SOFT),
                    TextLayout::justify(Justify::Center),
                    IntroText::ArrivalBanner,
                ));
                c.spawn((
                    Text::new(""),
                    ui_kit::font(16.0),
                    TextColor(TEXT_MAIN),
                    TextLayout::justify(Justify::Center),
                    IntroText::ArrivalWelcome,
                ));
                c.spawn((
                    Text::new(""),
                    ui_kit::font(13.0),
                    TextColor(LOGO_ORANGE),
                    TextLayout::justify(Justify::Center),
                    IntroText::ArrivalFlavour,
                ));
            });
    });
}

#[derive(bevy::ecs::system::SystemParam)]
struct GuardSources<'w> {
    door: Option<Res<'w, LaunchDoor>>,
    label: Option<Res<'w, HouseLabel>>,
    licences: Option<Res<'w, crate::licences_screen::LicencesScreen>>,
    places: Option<Res<'w, crate::hex_travel::PlacesPlate>>,
    keybinds: Option<Res<'w, KeybindPanel>>,
    inventory: Option<Res<'w, HumanInventory>>,
    map: Option<Res<'w, MapState>>,
    journey: Option<Res<'w, AbundanceJourneyEcho>>,
    soft: Option<Res<'w, HumanSoftPanels>>,
    travel: Option<Res<'w, HexTravelState>>,
    quests: Option<Res<'w, StartingQuestState>>,
}

impl GuardSources<'_> {
    fn read(&self) -> IntroGuard {
        let door = self.door.as_deref().copied();
        IntroGuard {
            in_yard: door.is_none_or(|d| d == LaunchDoor::InYard),
            menu_captured: crate::title_screen::keys_captured(
                self.door.as_deref(),
                self.label.as_deref(),
                self.licences.as_deref(),
                self.places.as_deref(),
            ),
            keybinds_open: self.keybinds.as_deref().is_some_and(|k| k.open),
            inventory_open: self.inventory.as_deref().is_some_and(|i| i.open),
            world_map_open: self.map.as_deref().is_some_and(|m| m.world_open),
            journey_open: self.journey.as_deref().is_some_and(|j| j.panel_open)
                || self.soft.as_deref().is_some_and(|s| s.mercy_open),
            dialogue_open: self.quests.as_deref().is_some_and(|q| q.dialogue_open),
            in_sanctuary: self
                .travel
                .as_deref()
                .is_none_or(|t| t.current == shared::hex_travel::PlaceId::Sanctuary),
        }
    }
}

/// While the intro plays, Space / Esc request a skip and are swallowed, and E
/// is swallowed, so none of them reach jump, pause or talk.
fn swallow_intro_keys(
    mut state: ResMut<RacialIntroState>,
    keyboard: Option<ResMut<ButtonInput<KeyCode>>>,
    input: Option<ResMut<PlayerInput>>,
    guards: GuardSources,
) {
    if !state.overlay_visible() || intro_blocked(&guards.read()) {
        return;
    }
    let Some(mut kb) = keyboard else {
        return;
    };
    let mut input = input;
    if kb.just_pressed(KeyCode::Space) {
        kb.clear_just_pressed(KeyCode::Space);
        state.skip_request = true;
        if let Some(i) = input.as_deref_mut() {
            i.jump = false;
        }
    }
    if kb.just_pressed(KeyCode::Escape) {
        kb.clear_just_pressed(KeyCode::Escape);
        state.skip_request = true;
    }
    if kb.just_pressed(KeyCode::KeyE) {
        kb.clear_just_pressed(KeyCode::KeyE);
        if let Some(i) = input.as_deref_mut() {
            i.interact = false;
        }
    }
}

fn drive_intro(
    time: Res<Time>,
    mut state: ResMut<RacialIntroState>,
    store: Res<RacialIntroStore>,
    lineage: Option<Res<PlayerLineage>>,
    guards: GuardSources,
    next: Query<(), (Added<Pressed>, With<NextBtn>)>,
    skip: Query<(), (Added<Pressed>, With<SkipBtn>)>,
) {
    let dt = time.delta_secs();
    if !state.loaded {
        state.loaded = true;
        state.seen = store.load_seen();
    }
    let g = guards.read();
    let peoples = lineage
        .as_deref()
        .map(|l| PeoplesId::from_lineage(l.current))
        .unwrap_or(PeoplesId::Human);

    if state.phase == IntroPhase::Idle {
        if !intro_may_start(&g) {
            return;
        }
        state.peoples = peoples;
        if state.seen.contains(&peoples) {
            state.phase = IntroPhase::Done;
        } else {
            state.begin(peoples);
            store.save_seen(&state.seen);
        }
        return;
    }

    // Switching people (C) starts an unseen people's intro.
    if matches!(state.phase, IntroPhase::Done | IntroPhase::Arrival) && peoples != state.peoples {
        state.peoples = peoples;
        if !state.seen.contains(&peoples) && intro_may_start(&g) {
            state.begin(peoples);
            store.save_seen(&state.seen);
            return;
        }
        if state.phase == IntroPhase::Arrival {
            state.phase = IntroPhase::Done;
        }
    }

    if state.phase == IntroPhase::Playing {
        if intro_blocked(&g) {
            state.end(IntroEnd::Interrupted);
        } else if state.skip_request || !skip.is_empty() {
            state.end(IntroEnd::Skipped);
        } else if state.next_request || !next.is_empty() {
            state.next_request = false;
            state.next_beat();
        }
    } else if state.phase == IntroPhase::Arrival && intro_blocked(&g) {
        state.phase = IntroPhase::Done;
    }
    state.tick(dt);
}

fn drive_intro_camera(
    mut state: ResMut<RacialIntroState>,
    presence: Option<Res<SoftPresence>>,
    mut cams: Query<&mut Transform, (With<Camera3d>, Without<LivedUiCamera>)>,
) {
    if !state.active() {
        return;
    }
    let player = presence
        .as_deref()
        .map(|p| p.position)
        .unwrap_or(Vec3::ZERO);
    let giver = Vec3::new(QUEST_GIVER_SPOT[0], 0.0, QUEST_GIVER_SPOT[1]);
    match state.phase {
        IntroPhase::Playing => {
            let (eye, look) = flyover_pose(state.fly_progress(), player, giver);
            for mut cam in &mut cams {
                cam.translation = eye;
                cam.look_at(look, Vec3::Y);
                state.last_pose = Some((cam.translation, cam.rotation));
            }
        }
        IntroPhase::Handoff => {
            let Some((from_pos, from_rot)) = state.last_pose else {
                return;
            };
            let t = ease_in_out(state.handoff_clock / HANDOFF_SECS);
            for mut cam in &mut cams {
                let to_pos = cam.translation;
                let to_rot = cam.rotation;
                cam.translation = from_pos.lerp(to_pos, t);
                cam.rotation = from_rot.slerp(to_rot, t);
            }
        }
        _ => {}
    }
}

type IntroTexts<'w, 's> = Query<'w, 's, (&'static IntroText, &'static mut Text)>;
type ArrivalRoots<'w, 's> = Query<
    'w,
    's,
    (&'static mut Visibility, &'static mut BackgroundColor),
    (With<ArrivalRoot>, Without<IntroRoot>),
>;
type CrestCores<'w, 's> = Query<
    'w,
    's,
    &'static mut BackgroundColor,
    (With<CrestCore>, Without<ArrivalRoot>, Without<BeatDot>),
>;

fn sync_intro_ui(
    state: Res<RacialIntroState>,
    guards: GuardSources,
    mut roots: Query<&mut Visibility, (With<IntroRoot>, Without<ArrivalRoot>)>,
    mut arrivals: ArrivalRoots,
    mut texts: IntroTexts,
    mut dots: Query<(&BeatDot, &mut BackgroundColor), Without<ArrivalRoot>>,
    mut crest: CrestCores,
) {
    let g = guards.read();
    let show = state.overlay_visible() && !intro_blocked(&g);
    for mut v in &mut roots {
        v.set_if_neq(if show {
            Visibility::Visible
        } else {
            Visibility::Hidden
        });
    }
    let arrival_show = state.phase == IntroPhase::Arrival && !intro_blocked(&g);
    let alpha = if arrival_show {
        state.arrival_alpha()
    } else {
        0.0
    };
    for (mut v, mut bg) in &mut arrivals {
        v.set_if_neq(if arrival_show && alpha > 0.0 {
            Visibility::Visible
        } else {
            Visibility::Hidden
        });
        bg.set_if_neq(BackgroundColor(PANEL_BG.with_alpha(alpha)));
    }
    let p = profile_for(state.peoples);
    for (field, mut text) in &mut texts {
        let want = match field {
            IntroText::Title => p.homeland_title.to_string(),
            IntroText::Subtitle => p.peoples_subtitle.to_string(),
            IntroText::Motto => p.motto.to_string(),
            IntroText::Crest => p.crest.to_string(),
            IntroText::Beat => p.beats[state.beat.min(BEAT_COUNT - 1)].to_string(),
            IntroText::Indicator => beat_indicator(state.beat),
            IntroText::ArrivalBanner => homeland_banner(state.peoples).to_string(),
            IntroText::ArrivalWelcome => arrival_welcome(state.peoples),
            IntroText::ArrivalFlavour => p.starter_flavour.to_string(),
        };
        if text.0 != want {
            text.0 = want;
        }
    }
    for (dot, mut bg) in &mut dots {
        let on = dot.0 <= state.beat;
        bg.set_if_neq(BackgroundColor(if on { GOLD } else { PURPLE_DEEP }));
    }
    let [r, gg, b] = p.accent;
    for mut bg in &mut crest {
        bg.set_if_neq(BackgroundColor(Color::srgb(r * 0.55, gg * 0.55, b * 0.55)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player_lineage::Lineage;
    use crate::starting_quests::StartingQuestsPlugin;

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .configure_sets(Update, InputMapSet)
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<HexTravelState>()
            .init_resource::<SoftPresence>()
            .init_resource::<PlayerInput>()
            .init_resource::<PlayerLineage>()
            .insert_resource(LaunchDoor::InYard)
            .add_plugins((StartingQuestsPlugin, RacialStartersPlugin));
        app.world_mut().spawn(LivedUiCamera);
        app.update();
        app
    }

    fn step(app: &mut App, secs: f32) {
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_secs_f32(secs),
        ));
        app.update();
    }

    fn run_secs(app: &mut App, secs: f32) {
        let mut left = secs;
        while left > 0.0 {
            step(app, 0.05);
            left -= 0.05;
        }
    }

    fn state(app: &App) -> RacialIntroState {
        app.world().resource::<RacialIntroState>().clone()
    }

    fn tap(app: &mut App, key: KeyCode) {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(key);
        app.update();
        let mut kb = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        kb.release(key);
        kb.clear();
    }

    fn texts(app: &mut App) -> Vec<String> {
        let mut q = app.world_mut().query::<&Text>();
        q.iter(app.world()).map(|t| t.0.clone()).collect()
    }

    fn intro_vis(app: &mut App) -> Visibility {
        let mut q = app
            .world_mut()
            .query_filtered::<&Visibility, With<IntroRoot>>();
        *q.single(app.world()).expect("intro root spawned")
    }

    fn arrival_vis(app: &mut App) -> Visibility {
        let mut q = app
            .world_mut()
            .query_filtered::<&Visibility, With<ArrivalRoot>>();
        *q.single(app.world()).expect("arrival root spawned")
    }

    fn press<M: Component>(app: &mut App) {
        let mut q = app.world_mut().query_filtered::<Entity, With<M>>();
        let e = q.single(app.world()).expect("button");
        app.world_mut().entity_mut(e).insert(Pressed);
        app.update();
        app.world_mut().entity_mut(e).remove::<Pressed>();
    }

    #[test]
    fn rs1_every_people_has_distinct_profile() {
        assert_eq!(PROFILES.len(), PeoplesId::ALL.len());
        for p in PeoplesId::ALL {
            let prof = profile_for(p);
            assert_eq!(prof.peoples, p);
            assert!(!prof.homeland_title.is_empty());
            assert!(!prof.peoples_subtitle.is_empty());
            assert_eq!(prof.beats.len(), BEAT_COUNT);
            for b in prof.beats {
                assert!(b.len() > 40, "beat too short for {p:?}");
            }
            assert!(!homeland_banner(p).is_empty());
        }
        for (i, a) in PROFILES.iter().enumerate() {
            for b in PROFILES.iter().skip(i + 1) {
                assert_ne!(a.homeland_title, b.homeland_title);
                assert_ne!(a.peoples_subtitle, b.peoples_subtitle);
                assert_ne!(a.beats, b.beats);
                assert_ne!(a.marshal_greeting, b.marshal_greeting);
                assert_ne!(a.lore_topic_label, b.lore_topic_label);
                assert_ne!(a.lore_topic_body, b.lore_topic_body);
                assert_ne!(a.crest, b.crest);
            }
        }
        assert_eq!(
            profile_for(PeoplesId::Cydruid).homeland_title,
            "Verdant Heartwood"
        );
        assert_eq!(beat_indicator(1), "Beat 2 / 3");
        assert!(arrival_welcome(PeoplesId::Human).starts_with("Warden Vance: "));
        assert!(arrival_welcome(PeoplesId::Draek).starts_with("Dominion Commander: "));
    }

    /// r3 canon scrub (Sherif t3495u-t3497u): every RACIAL-STARTERS-1 line is
    /// Powrush Lore Canon. No placeholder glow-tending, no invented names, no
    /// woo-woo register, no tree-people drift, no Draek secret.
    #[test]
    fn rs1_canon_copy_guard_rejects_drift() {
        let banned = [
            "tend the courtyard glows",
            "tend three glows",
            "keep the harmony bright",
            "bind sanctuary's wells",
            "harmonic well",
            "cydruid conclave",
            "conclave",
            "artificer kael",
            "aether-seer",
            "solen",
            "overseer vex",
            "bark",
            "vine",
            "treant",
            "tree people",
            "great betrayal",
            "memory of betrayal",
            "satchel",
        ];
        for p in &PROFILES {
            let lines = [
                p.homeland_title,
                p.peoples_subtitle,
                p.motto,
                p.banner,
                p.giver,
                p.beats[0],
                p.beats[1],
                p.beats[2],
                p.marshal_greeting,
                p.lore_topic_label,
                p.lore_topic_body,
                p.starter_flavour,
                homeland_banner(p.peoples),
            ];
            let welcome = arrival_welcome(p.peoples);
            for line in lines
                .iter()
                .copied()
                .chain(std::iter::once(welcome.as_str()))
            {
                let low = line.to_lowercase();
                for b in banned {
                    assert!(
                        !low.contains(b),
                        "{:?} copy drifts from canon ({b:?}): {line}",
                        p.peoples
                    );
                }
            }
        }
        // Exact PLAYABLE_RACES.md core themes.
        assert_eq!(
            profile_for(PeoplesId::Human).motto,
            "We endure. We choose. We become."
        );
        assert_eq!(
            profile_for(PeoplesId::Cydruid).motto,
            "The frame is worn. The grove is practiced. The person remains."
        );
        assert_eq!(
            profile_for(PeoplesId::Quellorian).motto,
            "Through harmony, we transcend."
        );
        assert_eq!(
            profile_for(PeoplesId::Draek).motto,
            "All will be one in the Brood."
        );
        assert_eq!(
            profile_for(PeoplesId::Ambrosian).motto,
            "We are the note. We are the chord. We are the song."
        );
        assert_eq!(
            profile_for(PeoplesId::Ambrosian).homeland_title,
            "Sanctuary Prime"
        );
        assert_eq!(
            homeland_banner(PeoplesId::Ambrosian),
            "Prism Choir · Sanctuary · The Well"
        );
        assert_eq!(
            homeland_banner(PeoplesId::Cydruid),
            "Cydruids of Heartwood · Verdant Heartwood"
        );
        assert!(profile_for(PeoplesId::Cydruid).beats[0].contains("human housed in a cyborg frame"));
    }

    #[test]
    fn rs1_profile_copy_has_no_tree_people_or_satchel() {
        for p in &PROFILES {
            let all = format!(
                "{} {} {} {} {} {} {}",
                p.homeland_title,
                p.motto,
                p.beats.join(" "),
                p.marshal_greeting,
                p.lore_topic_body,
                p.starter_flavour,
                p.lore_topic_label
            )
            .to_lowercase();
            assert!(!all.contains("treant") && !all.contains("tree people"));
            assert!(!all.contains("satchel"));
        }
    }

    #[test]
    fn rs1_palette_is_vivid_regal() {
        for [r, g, b] in PALETTE {
            let max = r.max(g).max(b);
            let min = r.min(g).min(b);
            // No mud / brown / beige: either dark obsidian or clearly saturated / bright.
            assert!(
                max < 0.2 || max - min > 0.18 || min > 0.6,
                "muddy {r} {g} {b}"
            );
            // No green-dominant colour.
            assert!(!(g > r + 0.1 && g > b + 0.1), "green {r} {g} {b}");
        }
    }

    #[test]
    fn rs1_store_defaults_disabled_in_tests_and_round_trips_file() {
        assert_eq!(
            RacialIntroStore::default(),
            RacialIntroStore(RacialIntroStoreTarget::Disabled)
        );
        let dir = std::env::temp_dir().join(format!("rs1-store-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("intro.json");
        let store = RacialIntroStore(RacialIntroStoreTarget::File(path.clone()));
        assert!(store.load_seen().is_empty());
        store.save_seen(&[PeoplesId::Human, PeoplesId::Draek]);
        assert_eq!(store.load_seen(), vec![PeoplesId::Human, PeoplesId::Draek]);
        std::fs::write(&path, "{\"v\":99,\"seen\":[\"Human\"]}").unwrap();
        assert!(
            store.load_seen().is_empty(),
            "newer stamp reads as none seen"
        );
        std::fs::write(&path, "garbage").unwrap();
        assert!(store.load_seen().is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rs1_first_yard_entry_starts_intro_once_and_records_seen() {
        let mut app = app();
        let s = state(&app);
        assert_eq!(s.phase, IntroPhase::Playing);
        assert_eq!(s.peoples, PeoplesId::Human);
        assert_eq!(s.seen, vec![PeoplesId::Human]);
        assert_eq!(intro_vis(&mut app), Visibility::Visible);
        let t = texts(&mut app);
        for want in [
            "Coalition Reach",
            "Humanity · Sanctuary Prime",
            NEXT_LABEL,
            SKIP_LABEL,
            "Beat 1 / 3",
        ] {
            assert!(t.iter().any(|x| x == want), "missing {want}");
        }
        assert!(t
            .iter()
            .any(|x| x == profile_for(PeoplesId::Human).beats[0]));
    }

    #[test]
    fn rs1_seen_people_does_not_replay_intro() {
        let dir = std::env::temp_dir().join(format!("rs1-seen-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("intro.json");
        let store = RacialIntroStore(RacialIntroStoreTarget::File(path));
        store.save_seen(&[PeoplesId::Human]);
        let mut app = app();
        app.world_mut().insert_resource(store);
        app.world_mut().insert_resource(RacialIntroState::default());
        app.update();
        assert_eq!(state(&app).phase, IntroPhase::Done);
        assert_eq!(intro_vis(&mut app), Visibility::Hidden);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rs1_next_button_advances_beats_then_finishes() {
        let mut app = app();
        press::<NextBtn>(&mut app);
        assert_eq!(state(&app).beat, 1);
        assert!(texts(&mut app).iter().any(|x| x == "Beat 2 / 3"));
        press::<NextBtn>(&mut app);
        assert_eq!(state(&app).beat, 2);
        press::<NextBtn>(&mut app);
        let s = state(&app);
        assert_eq!(s.phase, IntroPhase::Handoff);
        assert_eq!(s.ended_by, Some(IntroEnd::Finished));
        assert_eq!(intro_vis(&mut app), Visibility::Hidden);
    }

    #[test]
    fn rs1_skip_button_ends_intro_and_shows_arrival_banner() {
        let mut app = app();
        press::<SkipBtn>(&mut app);
        let s = state(&app);
        assert_eq!(s.phase, IntroPhase::Handoff);
        assert_eq!(s.ended_by, Some(IntroEnd::Skipped));
        run_secs(&mut app, 1.5);
        assert_eq!(state(&app).phase, IntroPhase::Arrival);
        assert_eq!(arrival_vis(&mut app), Visibility::Visible);
        let t = texts(&mut app);
        assert!(t.iter().any(|x| x == "Coalition Reach · Sanctuary Prime"));
        assert!(t.iter().any(|x| x == &arrival_welcome(PeoplesId::Human)));
    }

    #[test]
    fn rs1_buttons_are_real_bevy_buttons() {
        let mut app = app();
        let mut q = app
            .world_mut()
            .query_filtered::<&Button, Or<(With<NextBtn>, With<SkipBtn>)>>();
        assert_eq!(q.iter(app.world()).count(), 2);
    }

    #[test]
    fn rs1_space_and_escape_skip_without_leaking() {
        for key in [KeyCode::Space, KeyCode::Escape] {
            let mut app = app();
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(key);
            app.update();
            let s = state(&app);
            assert_eq!(s.phase, IntroPhase::Handoff, "{key:?} skips");
            assert_eq!(s.ended_by, Some(IntroEnd::Skipped));
            let kb = app.world().resource::<ButtonInput<KeyCode>>();
            assert!(!kb.just_pressed(key), "{key:?} swallowed");
            assert!(!app.world().resource::<PlayerInput>().jump);
        }
    }

    #[test]
    fn rs1_e_is_swallowed_while_intro_plays() {
        let mut app = app();
        tap(&mut app, KeyCode::KeyE);
        assert!(!app.world().resource::<StartingQuestState>().dialogue_open);
        assert_eq!(state(&app).phase, IntroPhase::Playing);
    }

    #[test]
    fn rs1_other_panels_close_intro_cleanly() {
        let mut app = app();
        app.init_resource::<HumanInventory>();
        app.world_mut().resource_mut::<HumanInventory>().open = true;
        app.update();
        let s = state(&app);
        assert_eq!(s.phase, IntroPhase::Handoff);
        assert_eq!(s.ended_by, Some(IntroEnd::Interrupted));
        assert_eq!(intro_vis(&mut app), Visibility::Hidden);
        run_secs(&mut app, 1.5);
        assert_eq!(state(&app).phase, IntroPhase::Done);
        assert_eq!(arrival_vis(&mut app), Visibility::Hidden);
    }

    #[test]
    fn rs1_title_or_pause_closes_intro_cleanly() {
        let mut app = app();
        app.world_mut().insert_resource(LaunchDoor::Title);
        app.update();
        let s = state(&app);
        assert_eq!(s.ended_by, Some(IntroEnd::Interrupted));
        assert_eq!(intro_vis(&mut app), Visibility::Hidden);
    }

    #[test]
    fn rs1_intro_waits_until_yard() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .configure_sets(Update, InputMapSet)
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(LaunchDoor::Title)
            .add_plugins((StartingQuestsPlugin, RacialStartersPlugin));
        app.update();
        app.update();
        assert_eq!(state(&app).phase, IntroPhase::Idle);
        app.world_mut().insert_resource(LaunchDoor::InYard);
        app.update();
        assert_eq!(state(&app).phase, IntroPhase::Playing);
    }

    #[test]
    fn rs1_switching_people_plays_their_unseen_intro() {
        let mut app = app();
        press::<SkipBtn>(&mut app);
        run_secs(&mut app, 9.0);
        assert_eq!(state(&app).phase, IntroPhase::Done);
        app.world_mut().resource_mut::<PlayerLineage>().current = Lineage::Quellorian;
        app.update();
        let s = state(&app);
        assert_eq!(s.phase, IntroPhase::Playing);
        assert_eq!(s.peoples, PeoplesId::Quellorian);
        assert!(texts(&mut app).iter().any(|x| x == "Crystal Spires"));
        assert!(s.seen.contains(&PeoplesId::Human) && s.seen.contains(&PeoplesId::Quellorian));
    }

    #[test]
    fn rs1_flyover_sweeps_and_settles_behind_player_facing_giver() {
        let player = Vec3::ZERO;
        let giver = Vec3::new(QUEST_GIVER_SPOT[0], 0.0, QUEST_GIVER_SPOT[1]);
        let (start_eye, _) = flyover_pose(0.0, player, giver);
        let (end_eye, end_look) = flyover_pose(1.0, player, giver);
        let (settled_eye, settled_look) = settled_pose(player, giver);
        assert!(start_eye.distance(end_eye) > 8.0, "sweeping path");
        assert!(start_eye.y > end_eye.y + 5.0, "starts high");
        assert!(end_eye.distance(settled_eye) < 1e-3);
        assert!(end_look.distance(settled_look) < 1e-3);
        // Camera is on the opposite side of the player from the giver.
        let to_cam = (settled_eye - player).with_y(0.0).normalize();
        let to_giver = giver.normalize();
        assert!(to_cam.dot(to_giver) < -0.99);
        assert!(
            (settled_look - player)
                .with_y(0.0)
                .normalize()
                .dot(to_giver)
                > 0.99
        );
        // Eased: slow start.
        assert!(ease_in_out(0.1) < 0.1 && ease_in_out(0.9) > 0.9);
        let mut prev = flyover_pose(0.0, player, giver).0;
        for i in 1..=20 {
            let p = flyover_pose(i as f32 / 20.0, player, giver).0;
            assert!(p.distance(prev) < 6.0, "continuous");
            prev = p;
        }
    }

    #[test]
    fn rs1_camera_is_driven_during_intro_and_handed_back() {
        let mut app = app();
        let cam = app
            .world_mut()
            .spawn((Camera3d::default(), Transform::from_xyz(0.0, 5.0, 9.0)))
            .id();
        app.update();
        let t = *app.world().get::<Transform>(cam).unwrap();
        let player = app.world().resource::<SoftPresence>().position;
        let giver = Vec3::new(QUEST_GIVER_SPOT[0], 0.0, QUEST_GIVER_SPOT[1]);
        let (eye, _) = flyover_pose(state(&app).fly_progress(), player, giver);
        assert!(
            t.translation.distance(eye) < 0.5,
            "cinematic pose {t:?} vs {eye:?}"
        );
        press::<SkipBtn>(&mut app);
        run_secs(&mut app, 1.5);
        assert!(!state(&app).active());
        let t = *app.world().get::<Transform>(cam).unwrap();
        assert!(t.translation.is_finite());
    }

    #[test]
    fn rs1_beats_auto_advance_and_finish() {
        let mut s = RacialIntroState::default();
        s.begin(PeoplesId::Ambrosian);
        s.tick(BEAT_SECS + 0.01);
        assert_eq!(s.beat, 1);
        s.tick(BEAT_SECS + 0.01);
        assert_eq!(s.beat, 2);
        s.tick(BEAT_SECS + 0.01);
        assert_eq!(s.phase, IntroPhase::Handoff);
        assert_eq!(s.ended_by, Some(IntroEnd::Finished));
        s.tick(HANDOFF_SECS);
        assert_eq!(s.phase, IntroPhase::Arrival);
        assert!(s.arrival_alpha() > 0.99);
        s.tick(ARRIVAL_SECS);
        assert_eq!(s.phase, IntroPhase::Done);
    }

    #[test]
    fn rs1_guards_truth_table() {
        let open = IntroGuard {
            in_yard: true,
            in_sanctuary: true,
            ..default()
        };
        assert!(intro_may_start(&open));
        for g in [
            IntroGuard {
                inventory_open: true,
                ..open
            },
            IntroGuard {
                keybinds_open: true,
                ..open
            },
            IntroGuard {
                world_map_open: true,
                ..open
            },
            IntroGuard {
                journey_open: true,
                ..open
            },
            IntroGuard {
                menu_captured: true,
                ..open
            },
            IntroGuard {
                in_yard: false,
                ..open
            },
        ] {
            assert!(intro_blocked(&g));
            assert!(!intro_may_start(&g));
        }
        assert!(!intro_may_start(&IntroGuard {
            dialogue_open: true,
            ..open
        }));
        assert!(!intro_may_start(&IntroGuard {
            in_sanctuary: false,
            ..open
        }));
    }

    #[test]
    fn rs1_portrait_peoples_topic_speaks_each_peoples_lore() {
        use crate::npc_dialogue_portrait::{topic_body_for, LoreTopic};
        let v = crate::npc_dialogue_portrait::QuestView::default();
        for p in PeoplesId::ALL {
            let body = topic_body_for(LoreTopic::Peoples, &v, p);
            assert!(body.starts_with(profile_for(p).marshal_greeting));
            assert!(body.contains(profile_for(p).lore_topic_body));
        }
        assert_eq!(
            topic_body_for(LoreTopic::Quest, &v, PeoplesId::Draek),
            crate::npc_dialogue_portrait::stage_narrative(&v)
        );
    }

    /// Core RETURN (#1475 7932239197): the hub greeting must stay suppressed
    /// through the Handoff blend-back, not only while the overlay plays, so it
    /// fires cleanly once the intro reaches Done.
    #[test]
    fn rs1_handoff_suppresses_hub_greeting_until_done() {
        use crate::npc_dialogue_portrait::{HubBark, NpcDialoguePortraitPlugin};
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .configure_sets(Update, InputMapSet)
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<HexTravelState>()
            .init_resource::<SoftPresence>()
            .init_resource::<PlayerInput>()
            .init_resource::<PlayerLineage>()
            .insert_resource(LaunchDoor::InYard)
            .add_plugins((
                StartingQuestsPlugin,
                NpcDialoguePortraitPlugin,
                RacialStartersPlugin,
            ));
        app.world_mut().spawn(LivedUiCamera);
        app.update();
        assert_eq!(state(&app).phase, IntroPhase::Playing);
        let greeting = |app: &App| app.world().resource::<HubBark>().0.showing_for.is_some();
        // Skip into the Handoff blend-back and step through all of it.
        press::<SkipBtn>(&mut app);
        assert_eq!(state(&app).phase, IntroPhase::Handoff);
        let mut handoff_frames = 0;
        while state(&app).phase == IntroPhase::Handoff {
            assert!(
                !greeting(&app),
                "no greeting while the camera blends back (Handoff)"
            );
            step(&mut app, 0.05);
            handoff_frames += 1;
            assert!(handoff_frames < 200, "handoff ends");
        }
        assert!(handoff_frames > 5, "handoff lasted several frames");
        assert_eq!(state(&app).phase, IntroPhase::Arrival);
        let mut arrival_frames = 0;
        while state(&app).phase == IntroPhase::Arrival {
            assert!(!greeting(&app), "no greeting under the arrival banner");
            step(&mut app, 0.05);
            arrival_frames += 1;
            assert!(arrival_frames < 400, "arrival ends");
        }
        assert_eq!(state(&app).phase, IntroPhase::Done);
        // Standing by Warden Vance, the greeting now fires without walking away.
        let mut fired = false;
        for _ in 0..20 {
            step(&mut app, 0.05);
            if greeting(&app) {
                fired = true;
                break;
            }
        }
        assert!(fired, "greeting fires cleanly once the intro is Done");
        assert!(
            app.world().resource::<HubBark>().0.greeted_once,
            "the greeting was not spent earlier during Handoff"
        );
    }
}
