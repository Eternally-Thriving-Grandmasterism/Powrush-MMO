#![cfg(test)]
//! MENU-HARNESS-1 — baseline test harness for Title, first-run creator, pause,
//! settings and keybinds (docs/design/MENU_DESIGN.md, Core CUT 8299084397).
//!
//! Test-only: no runtime code calls this module, and no menu, input, save or
//! player-facing text is changed.

pub(crate) mod known;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use bevy::camera::{ComputedCameraValues, RenderTargetInfo};
use bevy::input::gamepad::{
    GamepadConnection, GamepadConnectionEvent, GamepadRumbleRequest, RawGamepadButtonChangedEvent,
    RawGamepadEvent,
};
use bevy::input::keyboard::{Key, KeyboardInput, NativeKey};
use bevy::input::ButtonState;
use bevy::prelude::*;
use bevy::window::{PrimaryWindow, WindowResolution};
use shared::local_settings::{LocalSettings, DEFAULT_TEXT_SCALE, TEXT_SCALE_MAX, TEXT_SCALE_MIN};
use shared::persona::{ClassChoice, PersonaCommit};
use shared::title_house_proof::ONLINE_STUB_LABEL;
use shared::user_persist::USER_DIR_OVERRIDE_ENV as DIR_ENV;

use crate::age_gate::AgeGate;
use crate::hud_edit_mode::HudEditModePlugin;
use crate::hud_presets::{ActiveHudPreset, HudLayoutPlugin, HudPresetId};
use crate::keybind_remap::{
    KeybindAction, KeybindPanel, KeybindRemapPlugin, KeybindStore, KeybindStoreTarget,
};
use crate::launch_menu::{FirstRunCreatorPlugin, LaunchFocus, LaunchMenuPlugin, LaunchRow};
use crate::licences_screen::{LicencesScreen, LicencesScreenPlugin};
use crate::lived_hour_bind::LivedHourBind;
use crate::local_settings::{LocalSettingsPlugin, LocalSettingsState};
use crate::net_mode::SessionNetMode;
use crate::title_screen::{
    try_open_persona_creator, HouseLabel, LaunchDoor, PauseTab, PersonaCreatorRoot, PersonaCreatorStep,
    PersonaCreatorState, SettingsHudEditBtn, TitleRoot, TitleScreenPlugin,
};
use crate::ui_kit::{TITLE_BTN_ACTIVE_BG, TITLE_BTN_DISABLED_BG};
use crate::ui_modal_esc::UiModalEscPlugin;

/// Exact identity of a recorded finding (no Bevy entity IDs).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Identity {
    pub check: String,
    pub surface: String,
    pub state: String,
    pub variant: String,
    pub device: String,
    pub subject: String,
}

impl Identity {
    pub(crate) fn new(
        check: impl Into<String>,
        surface: impl Into<String>,
        state: impl Into<String>,
        variant: impl Into<String>,
        device: impl Into<String>,
        subject: impl Into<String>,
    ) -> Self {
        Self {
            check: check.into(),
            surface: surface.into(),
            state: state.into(),
            variant: variant.into(),
            device: device.into(),
            subject: subject.into(),
        }
    }

    pub(crate) fn key(&self) -> String {
        format!(
            "{}|{}|{}|{}|{}|{}",
            self.check, self.surface, self.state, self.variant, self.device, self.subject
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Finding {
    pub id: Identity,
    pub value: String,
    pub status: &'static str,
    pub rule: &'static str,
    pub source: &'static str,
    pub owner: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct KnownRow {
    pub check: &'static str,
    pub surface: &'static str,
    pub state: &'static str,
    pub variant: &'static str,
    pub device: &'static str,
    pub subject: &'static str,
    pub value: &'static str,
    pub status: &'static str,
    pub owner: &'static str,
}

impl KnownRow {
    pub(crate) fn id(&self) -> Identity {
        Identity::new(
            self.check,
            self.surface,
            self.state,
            self.variant,
            self.device,
            self.subject,
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ExceptionRow {
    pub surface: &'static str,
    pub subject: &'static str,
    pub reason: &'static str,
    pub source: &'static str,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct CompareResult {
    pub new_findings: Vec<String>,
    pub stale_entries: Vec<String>,
    pub worse_entries: Vec<String>,
    pub duplicates: Vec<String>,
    pub count_drift: Vec<String>,
}

impl CompareResult {
    pub(crate) fn clean(&self) -> bool {
        self.new_findings.is_empty()
            && self.stale_entries.is_empty()
            && self.worse_entries.is_empty()
            && self.duplicates.is_empty()
            && self.count_drift.is_empty()
    }

    pub(crate) fn describe(&self) -> String {
        let mut out = String::new();
        for (label, list) in [
            ("new", &self.new_findings),
            ("stale", &self.stale_entries),
            ("worse", &self.worse_entries),
            ("duplicate", &self.duplicates),
            ("count_drift", &self.count_drift),
        ] {
            if !list.is_empty() {
                out.push_str(&format!("[{label}] ({}):\n", list.len()));
                for item in list {
                    out.push_str(&format!("  {item}\n"));
                }
            }
        }
        out
    }
}

pub(crate) fn per_check_counts(findings: &[Finding]) -> BTreeMap<String, usize> {
    let mut map = BTreeMap::new();
    for f in findings {
        *map.entry(f.id.check.clone()).or_insert(0) += 1;
    }
    map
}

pub(crate) fn compare(
    actual: &[Finding],
    known_rows: &[KnownRow],
    pinned_total: usize,
    pinned_per_check: &[(&str, usize)],
) -> CompareResult {
    let mut res = CompareResult::default();
    let mut actual_map: BTreeMap<Identity, &Finding> = BTreeMap::new();
    for f in actual {
        if actual_map.insert(f.id.clone(), f).is_some() {
            res.duplicates.push(format!("actual: {}", f.id.key()));
        }
    }
    let mut known_map: BTreeMap<Identity, &KnownRow> = BTreeMap::new();
    for k in known_rows {
        let id = k.id();
        if known_map.insert(id.clone(), k).is_some() {
            res.duplicates.push(format!("known: {}", id.key()));
        }
    }
    for (id, f) in &actual_map {
        match known_map.get(id) {
            None => res.new_findings.push(format!(
                "{} | value={} | owner={} | source={}",
                id.key(),
                f.value,
                f.owner,
                f.source
            )),
            Some(k) => {
                if f.value != k.value || f.status != k.status || f.owner != k.owner {
                    res.worse_entries.push(format!(
                        "{} | got=({},{},{}) want=({},{},{})",
                        id.key(),
                        f.value,
                        f.status,
                        f.owner,
                        k.value,
                        k.status,
                        k.owner
                    ));
                }
            }
        }
    }
    for id in known_map.keys() {
        if !actual_map.contains_key(id) {
            res.stale_entries.push(id.key());
        }
    }
    if actual.len() != pinned_total {
        res.count_drift.push(format!(
            "total: actual={} pinned={}",
            actual.len(),
            pinned_total
        ));
    }
    let counts = per_check_counts(actual);
    let pinned_map: BTreeMap<String, usize> = pinned_per_check
        .iter()
        .map(|(k, v)| ((*k).to_string(), *v))
        .collect();
    let all_keys: BTreeSet<String> = counts.keys().chain(pinned_map.keys()).cloned().collect();
    for k in all_keys {
        let a = counts.get(&k).copied().unwrap_or(0);
        let p = pinned_map.get(&k).copied().unwrap_or(0);
        if a != p {
            res.count_drift.push(format!("check {k}: actual={a} pinned={p}"));
        }
    }
    res
}

#[derive(Clone, Debug)]
pub(crate) struct Run {
    pub findings: Vec<Finding>,
    pub nav_lines: Vec<String>,
    pub metrics_lines: Vec<String>,
    pub exceptions: Vec<ExceptionRow>,
    pub incomplete_lines: Vec<String>,
}

/// Scratch user dir under test_env::lock.
struct ScratchDir {
    dir: std::path::PathBuf,
    prev: Option<String>,
    _lock: crate::test_env::UserDirEnvGuard,
}

impl ScratchDir {
    fn new(tag: &str) -> Self {
        let _lock = crate::test_env::lock();
        let n = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let dir = std::env::temp_dir().join(format!("powrush-mh1-{tag}-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch dir");
        let prev = std::env::var(DIR_ENV).ok();
        std::env::set_var(DIR_ENV, &dir);
        Self { dir, prev, _lock }
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        match &self.prev {
            Some(v) => std::env::set_var(DIR_ENV, v),
            None => std::env::remove_var(DIR_ENV),
        }
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn tap_key(app: &mut App, code: KeyCode) {
    for state in [ButtonState::Pressed, ButtonState::Released] {
        app.world_mut().write_message(KeyboardInput {
            key_code: code,
            logical_key: Key::Unidentified(NativeKey::Unidentified),
            state,
            repeat: false,
            text: None,
            window: Entity::PLACEHOLDER,
        });
        app.update();
    }
}

fn ensure_pad(app: &mut App) -> Entity {
    if let Some(id) = app
        .world_mut()
        .query_filtered::<Entity, With<Gamepad>>()
        .iter(app.world())
        .next()
    {
        return id;
    }
    let id = app.world_mut().spawn_empty().id();
    app.world_mut().write_message(GamepadConnectionEvent::new(
        id,
        GamepadConnection::Connected {
            name: "mh1-pad".into(),
            vendor_id: None,
            product_id: None,
        },
    ));
    app.update();
    id
}

fn tap_pad(app: &mut App, button: GamepadButton) {
    let id = ensure_pad(app);
    for value in [1.0f32, 0.0f32] {
        app.world_mut().write_message(RawGamepadEvent::Button(
            RawGamepadButtonChangedEvent::new(id, button, value),
        ));
        app.update();
    }
}

fn build_nav_app(
    door: LaunchDoor,
    persist_present: bool,
    preset: HudPresetId,
    with_first_run: bool,
) -> App {
    let mut app = App::new();
    let mut settings = LocalSettings::peace_defaults();
    settings.hud_preset = preset.name().to_string();
    settings.comfort_graphics_banner_dismissed = true;
    app.insert_resource(LivedHourBind::default())
        .insert_resource(ActiveHudPreset { id: Some(preset) })
        .insert_resource(SessionNetMode::from_powrush_net(
            shared::hex_listen::PowrushNet::Off,
        ))
        .insert_resource(door)
        .insert_resource(KeybindStore(KeybindStoreTarget::Disabled))
        .add_message::<GamepadRumbleRequest>()
        .add_plugins((
            MinimalPlugins,
            bevy::input::InputPlugin,
            crate::input::InputPlugin,
            LocalSettingsPlugin,
            HudLayoutPlugin,
            HudEditModePlugin,
            TitleScreenPlugin,
            LicencesScreenPlugin,
            LaunchMenuPlugin,
            KeybindRemapPlugin,
            UiModalEscPlugin,
        ));
    if with_first_run {
        app.add_plugins(FirstRunCreatorPlugin);
    }
    app.insert_resource(LocalSettingsState {
        inner: settings,
        dirty: false,
    });
    crate::test_env::single_thread(&mut app);
    app.update();
    app.world_mut().resource_mut::<HouseLabel>().persist_present = persist_present;
    app.update();
    app
}

fn build_layout_app(w: u32, h: u32, scale: f32, text_scale: f32, preset: HudPresetId) -> App {
    let mut app = App::new();
    let mut settings = LocalSettings::peace_defaults();
    settings.hud_preset = preset.name().to_string();
    settings.text_scale = text_scale;
    settings.comfort_graphics_banner_dismissed = true;
    app.insert_resource(LivedHourBind::default())
        .insert_resource(ActiveHudPreset { id: Some(preset) })
        .insert_resource(SessionNetMode::from_powrush_net(
            shared::hex_listen::PowrushNet::Off,
        ))
        .insert_resource(LaunchDoor::Title)
        .insert_resource(KeybindStore(KeybindStoreTarget::Disabled))
        .add_message::<GamepadRumbleRequest>()
        .add_plugins((
            MinimalPlugins,
            bevy::camera::visibility::VisibilityPlugin,
            AssetPlugin::default(),
            bevy::input::InputPlugin,
            crate::input::InputPlugin,
            LocalSettingsPlugin,
            bevy::text::TextPlugin,
            bevy::ui::UiPlugin,
            crate::ui_font::UiFontPlugin,
        ))
        .init_asset::<Image>()
        .init_asset::<bevy::mesh::Mesh>()
        .init_asset::<bevy::mesh::skinning::SkinnedMeshInverseBindposes>()
        .init_asset::<TextureAtlasLayout>()
        .add_message::<bevy::picking::pointer::PointerInput>()
        .add_message::<bevy::picking::backend::PointerHits>()
        .init_resource::<bevy::picking::hover::HoverMap>()
        .init_resource::<bevy::picking::events::PointerState>()
        .add_plugins((
            HudLayoutPlugin,
            HudEditModePlugin,
            TitleScreenPlugin,
            LicencesScreenPlugin,
            LaunchMenuPlugin,
            KeybindRemapPlugin,
            UiModalEscPlugin,
        ));
    app.insert_resource(LocalSettingsState {
        inner: settings,
        dirty: false,
    });
    let info = Some(RenderTargetInfo {
        physical_size: UVec2::new(w, h),
        scale_factor: scale,
    });
    app.world_mut().spawn((
        Camera2d,
        Camera {
            computed: ComputedCameraValues {
                target_info: info,
                ..default()
            },
            ..default()
        },
    ));
    app.world_mut().spawn((
        Window {
            resolution: WindowResolution::new(w, h).with_scale_factor_override(scale),
            ..default()
        },
        PrimaryWindow,
    ));
    crate::test_env::single_thread(&mut app);
    app.update();
    app.update();
    app
}

fn top_ancestor(world: &World, mut e: Entity) -> Entity {
    while let Some(parent) = world.get::<ChildOf>(e) {
        e = parent.parent();
    }
    e
}

fn find_pause_root(world: &mut World) -> Entity {
    let edit_btn = world
        .query_filtered::<Entity, With<SettingsHudEditBtn>>()
        .single(world)
        .expect("SettingsHudEditBtn");
    top_ancestor(world, edit_btn)
}

fn find_keybinds_root(world: &mut World) -> Entity {
    let mut found = None;
    for (e, t) in world.query::<(Entity, &Text)>().iter(world) {
        if t.as_str().trim() == "Reset Defaults" {
            found = Some(top_ancestor(world, e));
            break;
        }
    }
    found.expect("KeybindsRoot via Reset Defaults")
}

fn collect_text_under(world: &World, root: Entity) -> String {
    let mut parts = Vec::new();
    let mut stack = vec![root];
    while let Some(e) = stack.pop() {
        if let Some(t) = world.get::<Text>(e) {
            let trimmed = t.as_str().trim();
            if !trimmed.is_empty() {
                parts.push(trimmed.to_string());
            }
        }
        if let Some(kids) = world.get::<Children>(e) {
            for k in kids.iter().rev() {
                stack.push(k);
            }
        }
    }
    parts.join(" | ")
}

#[derive(Clone, Debug)]
struct ControlInfo {
    entity: Entity,
    label: String,
    disabled_bg: bool,
    has_frame_image: bool,
    is_hud_edit: bool,
}

fn collect_visible_controls(world: &World, root: Entity) -> Vec<ControlInfo> {
    fn walk(world: &World, e: Entity, out: &mut Vec<ControlInfo>) {
        if world.get::<Node>(e).is_some_and(|n| n.display == Display::None) {
            return;
        }
        if world.get::<Visibility>(e) == Some(&Visibility::Hidden) {
            return;
        }
        #[allow(deprecated)]
        let is_btn = world.get::<bevy::ui_widgets::Button>(e).is_some()
            || world.get::<Interaction>(e).is_some();
        if is_btn {
            let disabled_bg = world
                .get::<BackgroundColor>(e)
                .is_some_and(|bg| bg.0 == TITLE_BTN_DISABLED_BG);
            let has_frame_image = world.get::<ImageNode>(e).is_some();
            let is_hud_edit = world.get::<SettingsHudEditBtn>(e).is_some();
            out.push(ControlInfo {
                entity: e,
                label: collect_text_under(world, e),
                disabled_bg,
                has_frame_image,
                is_hud_edit,
            });
            return;
        }
        if let Some(kids) = world.get::<Children>(e) {
            for k in kids.iter() {
                walk(world, k, out);
            }
        }
    }
    let mut out = Vec::new();
    walk(world, root, &mut out);
    out
}

fn collect_all_texts(world: &World, root: Entity) -> Vec<(String, bool)> {
    fn walk(world: &World, e: Entity, visible: bool, out: &mut Vec<(String, bool)>) {
        let vis = visible
            && !world.get::<Node>(e).is_some_and(|n| n.display == Display::None)
            && world.get::<Visibility>(e) != Some(&Visibility::Hidden);
        if let Some(t) = world.get::<Text>(e) {
            let s = t.as_str().trim();
            if !s.is_empty() {
                out.push((s.to_string(), vis));
            }
        }
        if let Some(kids) = world.get::<Children>(e) {
            for k in kids.iter() {
                walk(world, k, vis, out);
            }
        }
    }
    let mut out = Vec::new();
    walk(world, root, true, &mut out);
    out
}

fn is_active_bg(world: &World, e: Entity) -> bool {
    world
        .get::<BackgroundColor>(e)
        .is_some_and(|bg| bg.0 == TITLE_BTN_ACTIVE_BG)
}


fn is_lit(world: &World, e: Entity) -> bool {
    is_active_bg(world, e)
}

fn style_sig(world: &World, controls: &[ControlInfo]) -> Vec<(Entity, String)> {
    controls
        .iter()
        .map(|c| {
            let bg = world
                .get::<BackgroundColor>(c.entity)
                .map(|b| format!("{:?}", b.0))
                .unwrap_or_default();
            let border = world
                .get::<BorderColor>(c.entity)
                .map(|b| format!("{b:?}"))
                .unwrap_or_default();
            let img = world
                .get::<ImageNode>(c.entity)
                .map(|i| format!("{:?}", i.image.id()))
                .unwrap_or_default();
            (c.entity, format!("{bg}|{border}|{img}|{}", is_lit(world, c.entity)))
        })
        .collect()
}

fn lit_labels(world: &World, controls: &[ControlInfo]) -> BTreeSet<String> {
    controls
        .iter()
        .filter(|c| is_lit(world, c.entity))
        .map(|c| {
            if c.label.is_empty() {
                format!("{:?}", c.entity)
            } else {
                c.label.clone()
            }
        })
        .collect()
}

fn dead_copy_rows(controls: &[ControlInfo]) -> Vec<(&'static str, String, &'static str)> {
    let mut rows = Vec::new();
    for c in controls {
        if c.label.contains("not available yet") {
            rows.push((
                "online_story_help_not_available",
                c.label.clone(),
                "shared/persona.rs:776-778",
            ));
        }
        if c.label.contains("Story · write your own") && c.disabled_bg {
            rows.push((
                "story_write_your_own_disabled_stub",
                c.label.clone(),
                "client/src/title_screen.rs:3105",
            ));
        }
    }
    rows
}

fn dead_copy_labels(controls: &[ControlInfo]) -> Vec<String> {
    dead_copy_rows(controls)
        .into_iter()
        .map(|(_, value, _)| value)
        .collect()
}

fn census_unfolded_creator(preset: HudPresetId) -> Vec<String> {
    let mut app = build_nav_app(LaunchDoor::Title, false, preset, true);
    app.insert_resource(AgeGate { open: false });
    app.update();
    app.update();
    if !app.world().resource::<PersonaCreatorState>().open {
        return vec!["creator_did_not_open".into()];
    }
    let root = app
        .world_mut()
        .query_filtered::<Entity, With<PersonaCreatorRoot>>()
        .single(app.world())
        .expect("PersonaCreatorRoot");
    let _ = ensure_pad(&mut app);
    let folded = collect_visible_controls(app.world(), root);
    for _ in 0..(folded.len() + 2) {
        let on_more = folded
            .iter()
            .any(|c| c.label.contains("More options") && is_lit(app.world(), c.entity));
        if on_more {
            tap_pad(&mut app, GamepadButton::South);
            break;
        }
        tap_pad(&mut app, GamepadButton::DPadDown);
    }
    let unfolded = collect_visible_controls(app.world(), root);
    dead_copy_labels(&unfolded)
}

thread_local! {
    static CREATOR_FROM_TITLE: std::cell::RefCell<(bool, usize)> = const { std::cell::RefCell::new((false, 0)) };
}

fn check_nav_and_census(
    findings: &mut Vec<Finding>,
    nav_lines: &mut Vec<String>,
    metrics_lines: &mut Vec<String>,
    exceptions: &mut Vec<ExceptionRow>,
) {
    // 1. Title surface (fresh without save, and returning with save)
    for (state_name, persist) in [("fresh", false), ("returning", true)] {
        let mut app = build_nav_app(LaunchDoor::Title, persist, HudPresetId::Classic, false);
        let root = app
            .world_mut()
            .query_filtered::<Entity, With<TitleRoot>>()
            .single(app.world())
            .expect("TitleRoot");
        let controls = collect_visible_controls(app.world(), root);
        assert!(!controls.is_empty(), "Title controls inventory empty");
        let mut enabled_controls = Vec::new();
        for c in &controls {
            if c.label == ONLINE_STUB_LABEL {
                if state_name == "fresh" {
                    exceptions.push(ExceptionRow {
                        surface: "title",
                        subject: "TitleOnlineBtn",
                        reason: "intentionally disabled Online row (bound 1)",
                        source: "client/src/title_screen.rs:1945",
                    });
                }
                continue;
            }
            if c.disabled_bg {
                continue;
            }
            enabled_controls.push(c.clone());
        }
        let mut pad_order = Vec::new();
        let _ = ensure_pad(&mut app);
        let start = app.world().resource::<LaunchFocus>().0;
        pad_order.push(format!("{start:?}"));
        for _ in 0..LaunchRow::ALL.len() {
            tap_pad(&mut app, GamepadButton::DPadDown);
            let cur = app.world().resource::<LaunchFocus>().0;
            let name = format!("{cur:?}");
            if !pad_order.contains(&name) {
                pad_order.push(name);
            }
        }
        nav_lines.push(format!(
            "title|{state_name}|pad|order=[{}]|reached={}/{}",
            pad_order.join(","),
            pad_order.len(),
            enabled_controls.len()
        ));
        let before_kb = app.world().resource::<LaunchFocus>().0;
        tap_key(&mut app, KeyCode::ArrowDown);
        tap_key(&mut app, KeyCode::Tab);
        let after_kb = app.world().resource::<LaunchFocus>().0;
        assert_eq!(before_kb, after_kb, "Title keyboard unexpectedly moved LaunchFocus");
        let kb_direct: BTreeSet<&str> = if persist {
            ["Play", "Continue", "Settings"].into_iter().collect()
        } else {
            ["Play", "Settings"].into_iter().collect()
        };
        let mut kb_unreached = Vec::new();
        for c in &enabled_controls {
            if !kb_direct.contains(c.label.as_str()) {
                kb_unreached.push(c.label.clone());
            }
        }
        nav_lines.push(format!(
            "title|{state_name}|keyboard|focus_order=[]|direct_shortcuts={}/{}|unreached=[{}]",
            kb_direct.len(),
            enabled_controls.len(),
            kb_unreached.join(",")
        ));
        metrics_lines.push(format!(
            "reach_parity|title|{state_name}|pad={}/{}|keyboard={}/{}",
            pad_order.len(),
            enabled_controls.len(),
            kb_direct.len(),
            enabled_controls.len()
        ));
        if state_name == "returning" {
            findings.push(Finding {
                id: Identity::new("nav_no_kb_focus", "title", "returning", "all", "keyboard", "arrow_tab_focus"),
                value: format!("0/{}", enabled_controls.len()),
                status: "confirmed",
                rule: "bound 13",
                source: "client/src/title_screen.rs:3506-3541",
                owner: "ESC-MENU-1",
            });
            for missing in &kb_unreached {
                findings.push(Finding {
                    id: Identity::new(
                        "nav_kb_unreachable",
                        "title",
                        "returning",
                        "all",
                        "keyboard",
                        missing.to_lowercase(),
                    ),
                    value: "no_shortcut_or_focus".into(),
                    status: "confirmed",
                    rule: "bound 10",
                    source: "client/src/title_screen.rs:3506-3541",
                    owner: "TITLE-LAYOUT-1",
                });
            }
        }
    }

    // 1b. Credits / Licences from Title: pad has Prev/Next/Scroll/East; keyboard has Esc close only.
    {
        let mut app = build_nav_app(LaunchDoor::Title, true, HudPresetId::Classic, false);
        while app.world().resource::<LaunchFocus>().0 != LaunchRow::Credits {
            tap_pad(&mut app, GamepadButton::DPadDown);
        }
        tap_pad(&mut app, GamepadButton::South);
        assert!(app.world().resource::<LicencesScreen>().open, "pad opens Licences");
        let page0 = app.world().resource::<LicencesScreen>().page;
        tap_key(&mut app, KeyCode::ArrowRight);
        tap_key(&mut app, KeyCode::ArrowDown);
        let page_after_kb = app.world().resource::<LicencesScreen>().page;
        let kb_paged = page_after_kb != page0;
        tap_key(&mut app, KeyCode::Escape);
        let kb_closed = !app.world().resource::<LicencesScreen>().open;
        nav_lines.push(format!(
            "credits|from_title|keyboard|page_nav={kb_paged}|esc_back={kb_closed}"
        ));
        if !kb_paged {
            findings.push(Finding {
                id: Identity::new("nav_kb_unreachable", "credits", "from_title", "all", "keyboard", "page_and_scroll"),
                value: "pad_only_paging_and_scroll".into(),
                status: "confirmed",
                rule: "bound 10",
                source: "client/src/licences_screen.rs:119-152",
                owner: "TITLE-LAYOUT-1",
            });
        }
    }

    // 2. First-run Creator (folded and unfolded, Esc + pad East + GameplayTipsChoiceBtn + dead copy)
    {
        let mut app = build_nav_app(LaunchDoor::Title, false, HudPresetId::Classic, true);
        app.insert_resource(AgeGate { open: false });
        app.update();
        app.update();
        assert!(
            app.world().resource::<PersonaCreatorState>().open,
            "first-run creator should open automatically"
        );
        let root = app
            .world_mut()
            .query_filtered::<Entity, With<PersonaCreatorRoot>>()
            .single(app.world())
            .expect("PersonaCreatorRoot");
        let folded_controls = collect_visible_controls(app.world(), root);
        assert!(!folded_controls.is_empty(), "creator folded controls empty");

        let _ = ensure_pad(&mut app);
        let mut pad_reached = BTreeSet::new();
        for _ in 0..(folded_controls.len() + 2) {
            for c in &folded_controls {
                if is_active_bg(app.world(), c.entity) {
                    pad_reached.insert(c.label.clone());
                }
            }
            tap_pad(&mut app, GamepadButton::DPadDown);
        }
        let tips_visible = folded_controls.iter().any(|c| c.label == "Show tips");
        let tips_reached = pad_reached.contains("Show tips");
        if tips_visible && !tips_reached {
            findings.push(Finding {
                id: Identity::new(
                    "nav_pad_skipped",
                    "creator",
                    "first_run_folded",
                    "all",
                    "pad",
                    "GameplayTipsChoiceBtn",
                ),
                value: "skipped_by_persona_pad_nav".into(),
                status: "confirmed",
                rule: "bound 13",
                source: "client/src/title_screen.rs:4122",
                owner: "CREATOR-LAYOUT-1",
            });
        }

        tap_key(&mut app, KeyCode::Escape);
        let open_after_esc = app.world().resource::<PersonaCreatorState>().open;
        tap_pad(&mut app, GamepadButton::East);
        let open_after_east = app.world().resource::<PersonaCreatorState>().open;
        nav_lines.push(format!(
            "creator|first_run_folded|pad|reached={}/{}|east_back={}",
            pad_reached.len(),
            folded_controls.len(),
            !open_after_east
        ));
        nav_lines.push(format!(
            "creator|first_run_folded|keyboard|focus_order=[]|esc_back={}",
            !open_after_esc
        ));
        metrics_lines.push(format!(
            "reach_parity|creator|first_run_folded|pad={}/{}|keyboard=0/{}",
            pad_reached.len(),
            folded_controls.len(),
            folded_controls.len()
        ));
        if open_after_esc {
            findings.push(Finding {
                id: Identity::new(
                    "nav_back_missing",
                    "creator",
                    "first_run",
                    "all",
                    "keyboard",
                    "escape_back",
                ),
                value: "esc_does_not_close_creator".into(),
                status: "confirmed",
                rule: "bound 13",
                source: "client/src/title_screen.rs:3493-3495",
                owner: "CREATOR-LAYOUT-1",
            });
        }
        if open_after_east {
            findings.push(Finding {
                id: Identity::new(
                    "nav_back_missing",
                    "creator",
                    "first_run",
                    "all",
                    "pad",
                    "east_back",
                ),
                value: "pad_east_ignored_in_creator".into(),
                status: "confirmed",
                rule: "bound 13",
                source: "client/src/launch_menu.rs:114-118",
                owner: "CREATOR-LAYOUT-1",
            });
        }
        let controls = collect_visible_controls(app.world(), root);
        let before = style_sig(app.world(), &controls);
        let lit_before = lit_labels(app.world(), &controls);
        for key in [
            KeyCode::ArrowDown,
            KeyCode::ArrowUp,
            KeyCode::ArrowLeft,
            KeyCode::ArrowRight,
        ] {
            tap_key(&mut app, key);
        }
        let after_arrows = collect_visible_controls(app.world(), root);
        let arrow_moved = before != style_sig(app.world(), &after_arrows)
            || lit_before != lit_labels(app.world(), &after_arrows);
        let name_before_tab = app.world().resource::<PersonaCreatorState>().name_focused;
        let before_tab = style_sig(app.world(), &after_arrows);
        let lit_before_tab = lit_labels(app.world(), &after_arrows);
        tap_key(&mut app, KeyCode::Tab);
        let after_tab = collect_visible_controls(app.world(), root);
        let tab_style_changed = before_tab != style_sig(app.world(), &after_tab)
            || lit_before_tab != lit_labels(app.world(), &after_tab);
        let name_after_tab = app.world().resource::<PersonaCreatorState>().name_focused;
        let tab_toggled_name = name_before_tab != name_after_tab;
        let kb_lit = lit_labels(app.world(), &after_arrows).len();
        let kb_total = after_arrows.len();
        nav_lines.push(format!(
            "creator|first_run_folded|keyboard|arrows_moved={arrow_moved}|tab_style_changed={tab_style_changed}|tab_toggled_name_field={tab_toggled_name}|lit={kb_lit}/{kb_total}"
        ));
        if !arrow_moved {
            let value = if tab_toggled_name {
                "arrows_move_no_row_focus;tab_toggles_name_field".to_string()
            } else if tab_style_changed {
                "arrows_move_no_row_focus;tab_changes_style_without_name_toggle".to_string()
            } else {
                format!("{kb_lit}/{kb_total}")
            };
            findings.push(Finding {
                id: Identity::new(
                    "nav_no_kb_focus",
                    "creator",
                    "first_run_folded",
                    "all",
                    "keyboard",
                    "arrow_tab_focus",
                ),
                value,
                status: "confirmed",
                rule: "bound 13",
                source: "client/src/title_screen.rs:6350-6528",
                owner: "ESC-MENU-1",
            });
        }

        // Unfold "More options" via pad South on More options to inspect dead copy + folded controls
        for _ in 0..(folded_controls.len() + 2) {
            let on_more = folded_controls
                .iter()
                .any(|c| c.label.contains("More options") && is_active_bg(app.world(), c.entity));
            if on_more {
                tap_pad(&mut app, GamepadButton::South);
                break;
            }
            tap_pad(&mut app, GamepadButton::DPadDown);
        }
        let unfolded = collect_visible_controls(app.world(), root);
        let back_was_folded = !folded_controls.iter().any(|c| c.label == "Back");
        let back_now_visible = unfolded.iter().any(|c| c.label == "Back");
        if back_was_folded && back_now_visible {
            findings.push(Finding {
                id: Identity::new(
                    "creator_controls_folded",
                    "creator",
                    "first_run_folded",
                    "all",
                    "both",
                    "back_next_save_for_later",
                ),
                value: "hidden_behind_more_options".into(),
                status: "confirmed",
                rule: "section 4.2",
                source: "client/src/title_screen.rs:6212-6214",
                owner: "CREATOR-LAYOUT-1",
            });
        }
        let classic_dead = dead_copy_labels(&unfolded);
        let minimal_dead = census_unfolded_creator(HudPresetId::Minimal);
        nav_lines.push(format!(
            "creator|unfolded|dead_copy|classic=[{}]|minimal=[{}]",
            classic_dead.join(","),
            minimal_dead.join(",")
        ));
        let variant = if classic_dead == minimal_dead {
            "classic+minimal"
        } else {
            "classic"
        };
        for (subject, value, source) in dead_copy_rows(&unfolded) {
            findings.push(Finding {
                id: Identity::new("dead_copy", "creator", "unfolded", variant, "both", subject),
                value,
                status: "confirmed",
                rule: "bound 12",
                source,
                owner: "CREATOR-LAYOUT-1",
            });
        }
        if classic_dead != minimal_dead {
            for label in &minimal_dead {
                findings.push(Finding {
                    id: Identity::new(
                        "dead_copy",
                        "creator",
                        "unfolded",
                        "minimal",
                        "both",
                        label.to_lowercase().replace(' ', "_"),
                    ),
                    value: label.clone(),
                    status: "confirmed",
                    rule: "bound 12",
                    source: "client/src/title_screen.rs:3105",
                    owner: "CREATOR-LAYOUT-1",
                });
            }
        }
    }

    // 2b. Creator opened from Title, walking its six steps.
    {
        let mut app = build_nav_app(LaunchDoor::Title, true, HudPresetId::Classic, false);
        let _ = ensure_pad(&mut app);
        let mut opened = false;
        for _ in 0..(LaunchRow::ALL.len() + 1) {
            if app.world().resource::<LaunchFocus>().0 == LaunchRow::Persona {
                tap_pad(&mut app, GamepadButton::South);
                opened = app.world().resource::<PersonaCreatorState>().open;
                break;
            }
            tap_pad(&mut app, GamepadButton::DPadDown);
        }
        let mut seen: Vec<String> = Vec::new();
        if opened {
            let root = app
                .world_mut()
                .query_filtered::<Entity, With<PersonaCreatorRoot>>()
                .single(app.world())
                .expect("PersonaCreatorRoot");
            let folded = collect_visible_controls(app.world(), root);
            for _ in 0..(folded.len() + 2) {
                let on_more = folded.iter().any(|c| {
                    c.label.contains("More options") && is_lit(app.world(), c.entity)
                });
                if on_more {
                    tap_pad(&mut app, GamepadButton::South);
                    break;
                }
                if !folded.iter().any(|c| c.label.contains("More options")) {
                    break;
                }
                tap_pad(&mut app, GamepadButton::DPadDown);
            }
            for _ in 0..12 {
                let step = app.world().resource::<PersonaCreatorState>().step;
                let label = step.as_label().to_string();
                if !seen.contains(&label) {
                    seen.push(label);
                }
                if step == PersonaCreatorStep::Preview {
                    break;
                }
                let mut controls = collect_visible_controls(app.world(), root);
                if step == PersonaCreatorStep::Class {
                    for _ in 0..(controls.len() + 2) {
                        let on_class = controls.iter().any(|c| {
                            c.label.starts_with("Class") && is_lit(app.world(), c.entity)
                        });
                        if on_class {
                            tap_pad(&mut app, GamepadButton::South);
                            break;
                        }
                        tap_pad(&mut app, GamepadButton::DPadDown);
                    }
                    controls = collect_visible_controls(app.world(), root);
                }
                let mut advanced = false;
                for _ in 0..(controls.len() + 2) {
                    let on_next = controls.iter().any(|c| {
                        c.label.starts_with("Next") && is_lit(app.world(), c.entity)
                    });
                    if on_next {
                        tap_pad(&mut app, GamepadButton::South);
                        advanced = app.world().resource::<PersonaCreatorState>().step != step;
                        break;
                    }
                    tap_pad(&mut app, GamepadButton::DPadDown);
                }
                if !advanced {
                    break;
                }
            }
        }
        nav_lines.push(format!(
            "creator|from_title|opened={opened}|steps_seen={}/6|steps=[{}]",
            seen.len(),
            seen.join(",")
        ));
        CREATOR_FROM_TITLE.with(|c| *c.borrow_mut() = (opened, seen.len()));
    }

    // 3. Pause (InYard, all 4 tabs) and Settings (from Title)
    for (surface, door) in [("pause", LaunchDoor::InYard), ("settings", LaunchDoor::Title)] {
        let mut app = build_nav_app(door, true, HudPresetId::Classic, false);
        if door == LaunchDoor::InYard {
            tap_key(&mut app, KeyCode::Escape);
        } else {
            tap_key(&mut app, KeyCode::Digit3);
        }
        assert!(
            app.world().resource::<HouseLabel>().settings_open,
            "{surface} should open"
        );
        let root = find_pause_root(app.world_mut());
        let _ = ensure_pad(&mut app);

        for tab in [PauseTab::Comfort, PauseTab::Controls, PauseTab::Hud, PauseTab::Guide] {
            *app.world_mut().resource_mut::<PauseTab>() = tab;
            app.update();
            app.update();
            let controls = collect_visible_controls(app.world(), root);
            assert!(!controls.is_empty(), "{surface} {tab:?} controls empty");
            let mut pad_reached_entities = BTreeSet::new();
            for _ in 0..(controls.len() + 4) {
                for c in &controls {
                    if is_active_bg(app.world(), c.entity) {
                        pad_reached_entities.insert(c.entity);
                    }
                }
                tap_pad(&mut app, GamepadButton::DPadDown);
            }
            let mut enabled_total = 0usize;
            let mut skipped_binds = 0usize;
            let mut skipped_hud_edit = false;
            let mut unstyled_count = 0usize;
            for c in &controls {
                if c.label == ONLINE_STUB_LABEL {
                    if surface == "pause" && tab == PauseTab::Comfort {
                        exceptions.push(ExceptionRow {
                            surface: "pause",
                            subject: "SettingsOnlineStubBtn",
                            reason: "intentionally disabled Online row (bound 1)",
                            source: "client/src/title_screen.rs:2778",
                        });
                    }
                    continue;
                }
                if c.label.starts_with("Key conflicts") {
                    if surface == "pause" && tab == PauseTab::Controls {
                        exceptions.push(ExceptionRow {
                            surface: "pause",
                            subject: "SettingsPeaceConflictBtn",
                            reason: "display-only key-conflict status row",
                            source: "client/src/title_screen.rs:936-938",
                        });
                    }
                    continue;
                }
                if c.disabled_bg {
                    continue;
                }
                enabled_total += 1;
                if !c.has_frame_image {
                    unstyled_count += 1;
                }
                if !pad_reached_entities.contains(&c.entity) {
                    if c.is_hud_edit {
                        skipped_hud_edit = true;
                    } else if tab == PauseTab::Controls {
                        skipped_binds += 1;
                    }
                }
            }
            let tab_name = format!("{tab:?}").to_lowercase();
            nav_lines.push(format!(
                "{surface}|{tab_name}|pad|reached={}/{}",
                pad_reached_entities.len(),
                enabled_total
            ));
            metrics_lines.push(format!(
                "reach_parity|{surface}|{tab_name}|pad={}/{}|keyboard=0/{}",
                pad_reached_entities.len(),
                enabled_total,
                enabled_total
            ));
            if skipped_binds > 0 && surface == "pause" {
                findings.push(Finding {
                    id: Identity::new(
                        "nav_pad_skipped",
                        "pause",
                        "controls",
                        "all",
                        "pad",
                        "SettingsPeaceBindBtn",
                    ),
                    value: format!("{skipped_binds}_rows_skipped"),
                    status: "confirmed",
                    rule: "bound 13",
                    source: "client/src/title_screen.rs:4063",
                    owner: "UI-SETTINGS-1",
                });
            }
            if skipped_hud_edit && surface == "pause" {
                findings.push(Finding {
                    id: Identity::new(
                        "nav_pad_skipped",
                        "pause",
                        "hud",
                        "all",
                        "pad",
                        "SettingsHudEditBtn",
                    ),
                    value: "skipped_by_pause_pad_nav".into(),
                    status: "confirmed",
                    rule: "bound 13",
                    source: "client/src/title_screen.rs:4063",
                    owner: "UI-SETTINGS-1",
                });
            }
            if surface == "pause" && tab == PauseTab::Comfort && unstyled_count > 0 {
                findings.push(Finding {
                    id: Identity::new(
                        "look_generic_chrome",
                        "pause",
                        "comfort",
                        "all",
                        "both",
                        "buttons_without_frame_image",
                    ),
                    value: format!("{unstyled_count}_buttons"),
                    status: "confirmed",
                    rule: "look t3838u",
                    source: "client/src/title_screen.rs:2400-2430",
                    owner: "ESC-MENU-1",
                });
            }
        }

        // Real arrow probe on each tab: row focus is the lit set of visible controls.
        // Tab itself switches tabs, so it is measured separately and is not row focus.
        let mut arrow_moved_tabs = Vec::new();
        let mut tab_switched = false;
        for tab in [PauseTab::Comfort, PauseTab::Controls, PauseTab::Hud, PauseTab::Guide] {
            *app.world_mut().resource_mut::<PauseTab>() = tab;
            app.update();
            app.update();
            let controls = collect_visible_controls(app.world(), root);
            let before = style_sig(app.world(), &controls);
            let lit_before = lit_labels(app.world(), &controls);
            let mut moved = false;
            for key in [
                KeyCode::ArrowDown,
                KeyCode::ArrowUp,
                KeyCode::ArrowLeft,
                KeyCode::ArrowRight,
            ] {
                tap_key(&mut app, key);
                let after_controls = collect_visible_controls(app.world(), root);
                if before != style_sig(app.world(), &after_controls)
                    || lit_before != lit_labels(app.world(), &after_controls)
                    || *app.world().resource::<PauseTab>() != tab
                {
                    moved = true;
                }
            }
            if moved {
                arrow_moved_tabs.push(format!("{tab:?}").to_lowercase());
            }
            let tab_before = *app.world().resource::<PauseTab>();
            tap_key(&mut app, KeyCode::Tab);
            if *app.world().resource::<PauseTab>() != tab_before {
                tab_switched = true;
            }
        }
        nav_lines.push(format!(
            "{surface}|keyboard|arrow_moved_tabs=[{}]|tab_switches={tab_switched}",
            arrow_moved_tabs.join(",")
        ));
        if arrow_moved_tabs.is_empty() {
            findings.push(Finding {
                id: Identity::new(
                    "nav_no_kb_focus",
                    surface,
                    "all_tabs",
                    "all",
                    "keyboard",
                    "arrow_focus_within_tab",
                ),
                value: if tab_switched {
                    "tab_switch_only_no_row_focus".into()
                } else {
                    "arrows_and_tab_move_no_row_focus".into()
                },
                status: "confirmed",
                rule: "bound 13",
                source: "client/src/title_screen.rs:3985-4017",
                owner: "ESC-MENU-1",
            });
        }

        tap_key(&mut app, KeyCode::Escape);
        let esc_closed = !app.world().resource::<HouseLabel>().settings_open;
        if door == LaunchDoor::InYard {
            tap_key(&mut app, KeyCode::Escape);
        } else {
            tap_key(&mut app, KeyCode::Digit3);
        }
        tap_pad(&mut app, GamepadButton::East);
        let east_closed = !app.world().resource::<HouseLabel>().settings_open;
        nav_lines.push(format!(
            "{surface}|back|esc_closed={esc_closed}|pad_east_closed={east_closed}"
        ));
    }
    // 4. Keybinds panel (InYard)
    {
        let mut app = build_nav_app(LaunchDoor::InYard, true, HudPresetId::Classic, false);
        tap_key(&mut app, KeyCode::KeyO);
        assert!(app.world().resource::<KeybindPanel>().open, "O opens Keybinds");
        let root = find_keybinds_root(app.world_mut());
        let controls = collect_visible_controls(app.world(), root);
        assert_eq!(
            controls.len(),
            KeybindAction::ALL.len() + 2,
            "18 action rows + Reset + Close"
        );
        let _ = ensure_pad(&mut app);
        let pad_before = style_sig(app.world(), &controls);
        let mut pad_reached = BTreeSet::new();
        for c in &controls {
            if is_lit(app.world(), c.entity) {
                pad_reached.insert(c.entity);
            }
        }
        for _ in 0..(controls.len() + 2) {
            tap_pad(&mut app, GamepadButton::DPadDown);
            for c in &controls {
                if is_lit(app.world(), c.entity) {
                    pad_reached.insert(c.entity);
                }
            }
        }
        tap_pad(&mut app, GamepadButton::DPadUp);
        for c in &controls {
            if is_lit(app.world(), c.entity) {
                pad_reached.insert(c.entity);
            }
        }
        let pad_after = style_sig(app.world(), &controls);
        let pad_style_moved = pad_before != pad_after;
        tap_pad(&mut app, GamepadButton::South);
        tap_pad(&mut app, GamepadButton::East);
        let open_after_east = app.world().resource::<KeybindPanel>().open;
        let kb_before = style_sig(app.world(), &controls);
        let mut kb_reached = BTreeSet::new();
        for key in [
            KeyCode::ArrowDown,
            KeyCode::ArrowUp,
            KeyCode::ArrowLeft,
            KeyCode::ArrowRight,
            KeyCode::Tab,
        ] {
            tap_key(&mut app, key);
            for c in &controls {
                if is_lit(app.world(), c.entity) {
                    kb_reached.insert(c.entity);
                }
            }
        }
        let kb_style_moved = kb_before != style_sig(app.world(), &controls);
        let still_open = app.world().resource::<KeybindPanel>().open;
        tap_key(&mut app, KeyCode::Escape);
        let closed_by_esc = !app.world().resource::<KeybindPanel>().open;
        nav_lines.push(format!(
            "keybinds|in_yard|pad|reached={}/{}|style_moved={pad_style_moved}|east_back={}",
            pad_reached.len(),
            controls.len(),
            !open_after_east
        ));
        nav_lines.push(format!(
            "keybinds|in_yard|keyboard|reached={}/{}|style_moved={kb_style_moved}|esc_back={closed_by_esc}|still_open={still_open}",
            kb_reached.len(),
            controls.len()
        ));
        metrics_lines.push(format!(
            "reach_parity|keybinds|in_yard|pad={}/{}|keyboard={}/{}",
            pad_reached.len(),
            controls.len(),
            kb_reached.len(),
            controls.len()
        ));
        if pad_reached.is_empty() && !pad_style_moved {
            findings.push(Finding {
                id: Identity::new("nav_no_pad_nav", "keybinds", "in_yard", "all", "pad", "all_controls"),
                value: format!(
                    "0/{}_and_{}",
                    controls.len(),
                    if open_after_east { "no_east_back" } else { "east_back" }
                ),
                status: "confirmed",
                rule: "bound 13",
                source: "client/src/keybind_remap.rs:979-1089",
                owner: "KEYBIND-NAV-1",
            });
        }
        if kb_reached.is_empty() && !kb_style_moved {
            findings.push(Finding {
                id: Identity::new("nav_no_kb_focus", "keybinds", "in_yard", "all", "keyboard", "arrow_tab_focus"),
                value: format!("0/{}", controls.len()),
                status: "confirmed",
                rule: "bound 13",
                source: "client/src/keybind_remap.rs:979-1089",
                owner: "KEYBIND-NAV-1",
            });
        }
    }

    // 5. Classic vs Minimal Title parity check (section 4.1)
    {
        let mut classic = build_nav_app(LaunchDoor::Title, true, HudPresetId::Classic, false);
        let mut minimal = build_nav_app(LaunchDoor::Title, true, HudPresetId::Minimal, false);
        let rc = classic
            .world_mut()
            .query_filtered::<Entity, With<TitleRoot>>()
            .single(classic.world())
            .unwrap();
        let rm = minimal
            .world_mut()
            .query_filtered::<Entity, With<TitleRoot>>()
            .single(minimal.world())
            .unwrap();
        let tc = collect_all_texts(classic.world(), rc);
        let tm = collect_all_texts(minimal.world(), rm);
        if tc == tm {
            findings.push(Finding {
                id: Identity::new(
                    "look_preset_identical",
                    "title",
                    "returning",
                    "classic_vs_minimal",
                    "both",
                    "title_texts_identical",
                ),
                value: format!("{}_texts_identical", tc.len()),
                status: "confirmed",
                rule: "section 4.1",
                source: "client/src/title_screen.rs:1931-1945",
                owner: "TITLE-LAYOUT-1",
            });
        }
    }

    // 6. Steps to play metric (ruling 5)
    {
        let mut app = build_nav_app(LaunchDoor::Title, true, HudPresetId::Classic, false);
        {
            let mut p = app.world_mut().resource_mut::<PersonaCreatorState>();
            p.committed = true;
            p.draft.presentation.class = ClassChoice::Legionnaire;
        }
        app.update();
        tap_key(&mut app, KeyCode::Enter);
        let kb_in_yard = *app.world().resource::<LaunchDoor>() == LaunchDoor::InYard;
        let mut app_pad = build_nav_app(LaunchDoor::Title, true, HudPresetId::Classic, false);
        {
            let mut p = app_pad.world_mut().resource_mut::<PersonaCreatorState>();
            p.committed = true;
            p.draft.presentation.class = ClassChoice::Legionnaire;
        }
        app_pad.update();
        tap_pad(&mut app_pad, GamepadButton::South);
        let pad_in_yard = *app_pad.world().resource::<LaunchDoor>() == LaunchDoor::InYard;
        metrics_lines.push(format!(
            "steps_to_play|returning|keyboard={}|pad={}",
            if kb_in_yard { "1" } else { "blocked" },
            if pad_in_yard { "1" } else { "blocked" }
        ));
    }
    {
        let mut app = build_nav_app(LaunchDoor::Title, false, HudPresetId::Classic, true);
        app.insert_resource(AgeGate { open: false });
        app.update();
        app.update();
        let mut actions = 0usize;
        tap_pad(&mut app, GamepadButton::DPadDown);
        actions += 1;
        tap_pad(&mut app, GamepadButton::South);
        actions += 1;
        tap_pad(&mut app, GamepadButton::DPadDown);
        actions += 1;
        tap_pad(&mut app, GamepadButton::DPadDown);
        actions += 1;
        tap_pad(&mut app, GamepadButton::South);
        actions += 1;
        app.update();
        let entered = *app.world().resource::<LaunchDoor>() == LaunchDoor::InYard
            || PersonaCommit::load_or_none().is_some();
        metrics_lines.push(format!(
            "steps_to_play|first_run|pad={}|keyboard=blocked_no_focus",
            if entered {
                actions.to_string()
            } else {
                "unreached".into()
            }
        ));
    }
}

#[derive(Clone, Debug)]
struct RectPx {
    label: String,
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
    log_w: i32,
    log_h: i32,
}

impl RectPx {
    fn phys_w(&self) -> i32 {
        self.x1 - self.x0
    }
    fn phys_h(&self) -> i32 {
        self.y1 - self.y0
    }
    fn overlaps(&self, other: &Self) -> bool {
        self.x0 < other.x1 && other.x0 < self.x1 && self.y0 < other.y1 && other.y0 < self.y1
    }
}


fn rect_of(world: &World, e: Entity) -> Option<RectPx> {
    let cn = world.get::<ComputedNode>(e)?;
    let tf = world.get::<bevy::ui::UiGlobalTransform>(e)?;
    let size = cn.size();
    if size.x <= 0.0 || size.y <= 0.0 {
        return None;
    }
    let half = size / 2.0;
    let center = tf.translation;
    let logical = size * cn.inverse_scale_factor;
    Some(RectPx {
        label: "plate".into(),
        x0: (center.x - half.x).round() as i32,
        y0: (center.y - half.y).round() as i32,
        x1: (center.x + half.x).round() as i32,
        y1: (center.y + half.y).round() as i32,
        log_w: logical.x.round() as i32,
        log_h: logical.y.round() as i32,
    })
}

fn measure_surface_rects(world: &World, root: Entity) -> Vec<RectPx> {
    let controls = collect_visible_controls(world, root);
    let mut rects = Vec::new();
    for c in controls {
        let Some(cn) = world.get::<ComputedNode>(c.entity) else {
            continue;
        };
        let Some(tf) = world.get::<bevy::ui::UiGlobalTransform>(c.entity) else {
            continue;
        };
        let size = cn.size();
        if size.x <= 0.0 || size.y <= 0.0 {
            continue;
        }
        let half = size / 2.0;
        let center = tf.translation;
        let logical = size * cn.inverse_scale_factor;
        let label = if c.label.is_empty() {
            "button".into()
        } else {
            c.label
        };
        rects.push(RectPx {
            label,
            x0: (center.x - half.x).round() as i32,
            y0: (center.y - half.y).round() as i32,
            x1: (center.x + half.x).round() as i32,
            y1: (center.y + half.y).round() as i32,
            log_w: logical.x.round() as i32,
            log_h: logical.y.round() as i32,
        });
    }
    rects
}

fn scroll_ancestor(world: &World, mut e: Entity, stop: Entity) -> Option<Entity> {
    while e != stop {
        if let Some(parent) = world.get::<ChildOf>(e) {
            let p = parent.parent();
            if world
                .get::<Node>(p)
                .is_some_and(|n| n.overflow.y == bevy::ui::OverflowAxis::Scroll)
            {
                return Some(p);
            }
            e = p;
        } else {
            break;
        }
    }
    None
}

fn scroll_max_y(world: &World, sc: Entity) -> f32 {
    world
        .get::<ComputedNode>(sc)
        .map(|cn| ((cn.content_size.y - cn.size.y) * cn.inverse_scale_factor).max(0.0))
        .unwrap_or(0.0)
}

/// HUD-FIT-1: distinguishes scrolled-but-reachable controls from genuinely clipped controls.
/// Returns (clipped, scrolled_reachable, overlaps).
fn count_clips_and_overlaps(world: &World, root: Entity, w: u32, h: u32) -> (usize, usize, usize) {
    let controls = collect_visible_controls(world, root);
    let mut items: Vec<(Entity, RectPx, Option<Entity>)> = Vec::new();
    for c in controls {
        let Some(mut r) = rect_of(world, c.entity) else { continue };
        r.label = if c.label.is_empty() { "button".into() } else { c.label };
        let sc = scroll_ancestor(world, c.entity, root);
        items.push((c.entity, r, sc));
    }

    let mut clipped = 0usize;
    let mut scrolled_reachable = 0usize;
    for (_, r, sc) in &items {
        if let Some(sc_e) = *sc {
            let Some(sc_r) = rect_of(world, sc_e) else {
                clipped += 1;
                continue;
            };
            // Scroll container itself must fit the real window.
            if sc_r.x0 < 0 || sc_r.y0 < 0 || sc_r.x1 > w as i32 || sc_r.y1 > h as i32 {
                clipped += 1;
                continue;
            }
            // Horizontal overflow is always a clip.
            if r.x0 < sc_r.x0 - 1 || r.x1 > sc_r.x1 + 1 || r.x0 < 0 || r.x1 > w as i32 {
                clipped += 1;
                continue;
            }
            // Control taller than the scroll viewport itself can never fit cleanly.
            if r.phys_h() > sc_r.phys_h() + 2 {
                clipped += 1;
                continue;
            }
            if r.y0 < sc_r.y0 - 1 || r.y1 > sc_r.y1 + 1 {
                // Vertically outside current scroll window: reachable only if scroll container can scroll to it.
                let max_phys = world
                    .get::<ComputedNode>(sc_e)
                    .map(|cn| (cn.content_size.y - cn.size.y).max(0.0))
                    .unwrap_or(0.0);
                let cur_phys = world
                    .get::<bevy::ui::ScrollPosition>(sc_e)
                    .zip(world.get::<ComputedNode>(sc_e))
                    .map(|(sp, cn)| sp.y / cn.inverse_scale_factor.max(1e-6))
                    .unwrap_or(0.0);
                let need_down = (r.y1 - sc_r.y1).max(0) as f32;
                let need_up = (sc_r.y0 - r.y0).max(0) as f32;
                let can_down = need_down <= (max_phys - cur_phys) + 4.0;
                let can_up = need_up <= cur_phys + 4.0;
                if can_down && can_up {
                    scrolled_reachable += 1;
                } else {
                    clipped += 1;
                }
            }
        } else if r.x0 < 0 || r.y0 < 0 || r.x1 > w as i32 || r.y1 > h as i32 {
            clipped += 1;
        }
    }

    let mut overlaps = 0usize;
    for i in 0..items.len() {
        for j in (i + 1)..items.len() {
            let (_, ref ri, sci) = items[i];
            let (_, ref rj, scj) = items[j];
            if sci == scj {
                // Same scroll container (or both unscrollable): raw layout rects must never overlap.
                if ri.overlaps(rj) {
                    overlaps += 1;
                }
            } else {
                // One inside a scroll container, one outside: intersect scrolled item with its clip rect.
                let clip = |r: &RectPx, sc: Option<Entity>| -> Option<RectPx> {
                    let Some(sc_e) = sc else { return Some(RectPx { label: r.label.clone(), ..*r }) };
                    let sr = rect_of(world, sc_e)?;
                    let x0 = r.x0.max(sr.x0);
                    let y0 = r.y0.max(sr.y0);
                    let x1 = r.x1.min(sr.x1);
                    let y1 = r.y1.min(sr.y1);
                    if x0 < x1 && y0 < y1 {
                        Some(RectPx { label: r.label.clone(), x0, y0, x1, y1, log_w: r.log_w, log_h: r.log_h })
                    } else {
                        None
                    }
                };
                if let (Some(ai), Some(aj)) = (clip(ri, sci), clip(rj, scj)) {
                    if ai.overlaps(&aj) {
                        overlaps += 1;
                    }
                }
            }
        }
    }
    (clipped, scrolled_reachable, overlaps)
}

fn check_layout_and_metrics(findings: &mut Vec<Finding>, metrics_lines: &mut Vec<String>) {
    let resolutions: [(u32, u32, f32, &str); 5] = [
        (1280, 720, 1.0, "1280x720@1x"),
        (1280, 800, 1.0, "1280x800@1x"),
        (1920, 1080, 1.0, "1920x1080@1x"),
        (2560, 1440, 2.0, "2560x1440@2x"),
        (3840, 2160, 1.0, "3840x2160@1x"),
    ];

    for (w, h, scale, res_tag) in resolutions {
        let mut app = build_layout_app(w, h, scale, DEFAULT_TEXT_SCALE, HudPresetId::Classic);
        let surfaces = [
            "title",
            "creator",
            "pause_comfort",
            "pause_controls",
            "pause_hud",
            "pause_guide",
            "settings_comfort",
            "settings_controls",
            "settings_hud",
            "settings_guide",
            "keybinds",
        ];
        for surf_name in surfaces {
            match surf_name {
                "title" => {
                    *app.world_mut().resource_mut::<LaunchDoor>() = LaunchDoor::Title;
                    app.world_mut().resource_mut::<HouseLabel>().settings_open = false;
                    app.world_mut().resource_mut::<PersonaCreatorState>().open = false;
                    app.world_mut().resource_mut::<KeybindPanel>().open = false;
                }
                "creator" => {
                    *app.world_mut().resource_mut::<LaunchDoor>() = LaunchDoor::Title;
                    app.world_mut().resource_mut::<HouseLabel>().settings_open = false;
                    app.world_mut().resource_mut::<KeybindPanel>().open = false;
                    let _ = try_open_persona_creator(
                        &mut app.world_mut().resource_mut::<PersonaCreatorState>(),
                        true,
                    );
                }
                "pause_comfort" | "pause_controls" | "pause_hud" | "pause_guide" => {
                    *app.world_mut().resource_mut::<LaunchDoor>() = LaunchDoor::InYard;
                    app.world_mut().resource_mut::<PersonaCreatorState>().open = false;
                    app.world_mut().resource_mut::<KeybindPanel>().open = false;
                    app.world_mut().resource_mut::<HouseLabel>().settings_open = true;
                    *app.world_mut().resource_mut::<PauseTab>() = match surf_name {
                        "pause_controls" => PauseTab::Controls,
                        "pause_hud" => PauseTab::Hud,
                        "pause_guide" => PauseTab::Guide,
                        _ => PauseTab::Comfort,
                    };
                }
                "settings_comfort" | "settings_controls" | "settings_hud" | "settings_guide" => {
                    *app.world_mut().resource_mut::<LaunchDoor>() = LaunchDoor::Title;
                    app.world_mut().resource_mut::<PersonaCreatorState>().open = false;
                    app.world_mut().resource_mut::<KeybindPanel>().open = false;
                    app.world_mut().resource_mut::<HouseLabel>().settings_open = true;
                    *app.world_mut().resource_mut::<PauseTab>() = match surf_name {
                        "settings_controls" => PauseTab::Controls,
                        "settings_hud" => PauseTab::Hud,
                        "settings_guide" => PauseTab::Guide,
                        _ => PauseTab::Comfort,
                    };
                }
                "keybinds" => {
                    *app.world_mut().resource_mut::<LaunchDoor>() = LaunchDoor::InYard;
                    app.world_mut().resource_mut::<PersonaCreatorState>().open = false;
                    app.world_mut().resource_mut::<HouseLabel>().settings_open = false;
                    app.world_mut().resource_mut::<KeybindPanel>().open = true;
                }
                _ => unreachable!(),
            }
            app.update();
            app.update();

            let root = match surf_name {
                "title" => app
                    .world_mut()
                    .query_filtered::<Entity, With<TitleRoot>>()
                    .single(app.world())
                    .expect("TitleRoot"),
                "creator" => app
                    .world_mut()
                    .query_filtered::<Entity, With<PersonaCreatorRoot>>()
                    .single(app.world())
                    .expect("PersonaCreatorRoot"),
                "pause_comfort" | "pause_controls" | "pause_hud" | "pause_guide"
                | "settings_comfort" | "settings_controls" | "settings_hud" | "settings_guide" => {
                    find_pause_root(app.world_mut())
                }
                "keybinds" => find_keybinds_root(app.world_mut()),
                _ => unreachable!(),
            };
            let rects = measure_surface_rects(app.world(), root);
            assert!(
                !rects.is_empty(),
                "zero measured controls for {surf_name} at {res_tag}"
            );

            let (clipped, _scrolled_reachable, overlaps) = count_clips_and_overlaps(app.world(), root, w, h);
            if clipped > 0 {
                findings.push(Finding {
                    id: Identity::new("layout_clip", surf_name, "default", res_tag, "both", "viewport_clip"),
                    value: format!("{clipped}_controls_clipped"),
                    status: "confirmed",
                    rule: "bound 11",
                    source: "client/src/title_screen.rs:2488-2500",
                    owner: "HUD-SCALE-1",
                });
            }
            if overlaps > 0 {
                findings.push(Finding {
                    id: Identity::new("layout_overlap", surf_name, "default", res_tag, "both", "sibling_overlap"),
                    value: format!("{overlaps}_pairs"),
                    status: "confirmed",
                    rule: "bound 11",
                    source: "client/src/title_screen.rs:2488-2500",
                    owner: "HUD-SCALE-1",
                });
            }

            let mut by_area: Vec<&RectPx> = rects.iter().collect();
            by_area.sort_by(|a, b| {
                (a.log_w * a.log_h)
                    .cmp(&(b.log_w * b.log_h))
                    .then_with(|| a.label.cmp(&b.label))
            });
            let smallest = by_area[0];
            let mid = by_area.len() / 2;
            let (med_w, med_h) = if by_area.len() % 2 == 1 {
                (by_area[mid].log_w, by_area[mid].log_h)
            } else {
                (
                    (by_area[mid - 1].log_w + by_area[mid].log_w) / 2,
                    (by_area[mid - 1].log_h + by_area[mid].log_h) / 2,
                )
            };
            if surf_name.starts_with("settings_") {
                let title_root = app
                    .world_mut()
                    .query_filtered::<Entity, With<TitleRoot>>()
                    .single(app.world())
                    .expect("TitleRoot");
                // The root may stay visible as the dimmer while every Title plate under it is hidden.
                let plates_hidden = app.world().get::<Children>(title_root).is_some_and(|kids| {
                    !kids.is_empty()
                        && kids.iter().all(|k| {
                            app.world().get::<Visibility>(k) == Some(&Visibility::Hidden)
                                || app.world().get::<Node>(k).is_some_and(|n| n.display == Display::None)
                        })
                });
                let title_visible = app.world().get::<Visibility>(title_root) != Some(&Visibility::Hidden)
                    && !app
                        .world()
                        .get::<Node>(title_root)
                        .is_some_and(|n| n.display == Display::None)
                    && !plates_hidden;
                let title_rects = if title_visible {
                    measure_surface_rects(app.world(), title_root)
                } else {
                    Vec::new()
                };
                let plate = rect_of(app.world(), root);
                let mut hit_labels = Vec::new();
                if let Some(plate) = plate.as_ref() {
                    for t in &title_rects {
                        if t.overlaps(plate) {
                            hit_labels.push(t.label.clone());
                        }
                    }
                }
                hit_labels.sort();
                hit_labels.dedup();
                let mut below_labels = Vec::new();
                if title_visible {
                    if let Some(plate) = plate.as_ref() {
                        for t in &title_rects {
                            if t.y0 >= plate.y1 && t.y0 < h as i32 {
                                below_labels.push(t.label.clone());
                            }
                        }
                    }
                }
                below_labels.sort();
                below_labels.dedup();
                metrics_lines.push(format!(
                    "title_under_settings|{surf_name}|{res_tag}|title_visible={title_visible}|title_controls={}|overlapping=[{}]|visible_below=[{}]",
                    title_rects.len(),
                    hit_labels.join(","),
                    below_labels.join(",")
                ));
                if !hit_labels.is_empty() || !below_labels.is_empty() {
                    findings.push(Finding {
                        id: Identity::new(
                            "layout_title_visible",
                            surf_name,
                            "title_buttons_under_settings",
                            res_tag,
                            "both",
                            "title_controls_visible_while_settings_open",
                        ),
                        value: format!(
                            "overlap=[{}];below=[{}]",
                            hit_labels.join(","),
                            below_labels.join(",")
                        ),
                        status: "confirmed",
                        rule: "bound 11",
                        source: "client/src/title_screen.rs:3601-3612",
                        owner: "UI-SETTINGS-1",
                    });
                }
            }

            metrics_lines.push(format!(
                "hit_target|{surf_name}|{res_tag}|count={}|min_log={}x{}({})|min_phys={}x{}|med_log={}x{}|clipped={clipped}|overlaps={overlaps}",
                rects.len(),
                smallest.log_w,
                smallest.log_h,
                smallest.label,
                smallest.phys_w(),
                smallest.phys_h(),
                med_w,
                med_h,
            ));
        }

        if res_tag == "1280x720@1x" || res_tag == "3840x2160@1x" {
            for ts in [TEXT_SCALE_MIN, TEXT_SCALE_MAX] {
                app.world_mut()
                    .resource_mut::<LocalSettingsState>()
                    .inner
                    .text_scale = ts;
                *app.world_mut().resource_mut::<LaunchDoor>() = LaunchDoor::Title;
                app.world_mut().resource_mut::<HouseLabel>().settings_open = false;
                app.world_mut().resource_mut::<PersonaCreatorState>().open = false;
                app.world_mut().resource_mut::<KeybindPanel>().open = false;
                app.update();
                app.update();
                let root = app
                    .world_mut()
                    .query_filtered::<Entity, With<TitleRoot>>()
                    .single(app.world())
                    .expect("TitleRoot");
                let rects = measure_surface_rects(app.world(), root);
                let clipped = rects
                    .iter()
                    .filter(|r| r.x0 < 0 || r.y0 < 0 || r.x1 > w as i32 || r.y1 > h as i32)
                    .count();
                metrics_lines.push(format!(
                    "scale_range|title|{res_tag}|hud_scale=1.00|text_scale={ts:.2}|clipped={clipped}"
                ));
            }
        }
    }
}

pub(crate) fn compute() -> Run {
    let _scratch = ScratchDir::new("run");
    let mut findings = Vec::new();
    let mut nav_lines = Vec::new();
    let mut metrics_lines = Vec::new();
    let mut exceptions = Vec::new();

    check_nav_and_census(&mut findings, &mut nav_lines, &mut metrics_lines, &mut exceptions);
    check_layout_and_metrics(&mut findings, &mut metrics_lines);

    findings.sort_by(|a, b| a.id.cmp(&b.id));
    nav_lines.sort();
    metrics_lines.sort();
    exceptions.sort_by(|a, b| (a.surface, a.subject).cmp(&(b.surface, b.subject)));

    let incomplete_lines = vec![
        "load_to_title_time | unmeasured | not measured in headless CI tests | ruling 5".into(),
        "still_matrix_review | manual | 30 packaged stills (5 surfaces x Classic/Minimal x 1080p/1440p/4K) captured by builder via POWRUSH_CAPTURE_MENU=1 | bound 11".into(),
        "keybind_journal_overlap | unverified | visual check deferred to packaged still review / KEYBIND-NAV-1 | section 4.5".into(),
        "credits_and_unfolded_stills | deferred | Credits stills with TITLE-LAYOUT-1; unfolded creator stills with CREATOR-LAYOUT-1 | CUT ruling 2".into(),
    ];
    let (opened, steps) = CREATOR_FROM_TITLE.with(|c| *c.borrow());
    let mut incomplete_lines = incomplete_lines;
    if !opened || steps < 6 {
        incomplete_lines.push(format!(
            "creator_from_title_steps | partial | opened={opened} steps_seen={steps}/6; the Title-opened creator walk did not reach all six steps | Hands r2"
        ));
    }

    Run {
        findings,
        nav_lines,
        metrics_lines,
        exceptions,
        incomplete_lines,
    }
}

pub(crate) fn run() -> &'static Run {
    static RUN: OnceLock<Run> = OnceLock::new();
    RUN.get_or_init(compute)
}

pub(crate) fn render_report(r: &Run) -> String {
    let mut out = String::new();
    out.push_str("identity | value | status | rule | source | owner\n");
    for f in &r.findings {
        out.push_str(&format!(
            "{} | {} | {} | {} | {} | {}\n",
            f.id.key(),
            f.value,
            f.status,
            f.rule,
            f.source,
            f.owner
        ));
    }
    out.push_str("\n# focus order and back transitions\n");
    for l in &r.nav_lines {
        out.push_str(l);
        out.push('\n');
    }
    out.push_str("\n# metrics (reported only, no thresholds)\n");
    for l in &r.metrics_lines {
        out.push_str(l);
        out.push('\n');
    }
    out.push_str("\n# intentional exceptions\n");
    for e in &r.exceptions {
        out.push_str(&format!(
            "{}|{} | {} | {}\n",
            e.surface, e.subject, e.reason, e.source
        ));
    }
    out.push_str("\n# partial, manual and unmeasured (never counted as a pass)\n");
    for l in &r.incomplete_lines {
        out.push_str(l);
        out.push('\n');
    }
    out
}

pub(crate) fn report_text() -> String {
    render_report(run())
}

#[test]
fn mh_baseline_matches_allowlist() {
    let r = run();
    if std::env::var_os("MH_REPORT").is_some() {
        println!("{}", report_text());
        println!(
            "counts: {:?} total={} exceptions={}",
            per_check_counts(&r.findings),
            r.findings.len(),
            r.exceptions.len()
        );
    }
    let cmp = compare(
        &r.findings,
        known::KNOWN,
        known::PINNED_TOTAL,
        known::PINNED_PER_CHECK,
    );
    assert_eq!(
        r.exceptions.as_slice(),
        known::EXCEPTIONS,
        "intentional exceptions drifted"
    );
    assert_eq!(
        r.exceptions.len(),
        known::PINNED_EXCEPTIONS,
        "intentional exceptions count drifted: got {} pinned {}",
        r.exceptions.len(),
        known::PINNED_EXCEPTIONS
    );
    assert!(
        cmp.clean(),
        "MENU-HARNESS-1 allowlist mismatch:\n{}\n{}",
        cmp.describe(),
        report_text()
    );
}

#[test]
fn mh_report_is_byte_identical_across_two_runs() {
    let a = render_report(run());
    let b = render_report(&compute());
    assert!(!a.is_empty());
    assert!(a.contains("# partial, manual and unmeasured"));
    assert!(a.contains("# metrics (reported only, no thresholds)"));
    assert_eq!(a, b, "two independent runs must produce byte-identical reports");
}

#[test]
fn mh_comparator_enforces_shrink_only_and_exact_identities() {
    let f1 = Finding {
        id: Identity::new("nav_pad_skipped", "pause", "hud", "all", "pad", "SettingsHudEditBtn"),
        value: "skipped".into(),
        status: "confirmed",
        rule: "bound 13",
        source: "client/src/title_screen.rs:4063",
        owner: "UI-SETTINGS-1",
    };
    let k1 = KnownRow {
        check: "nav_pad_skipped",
        surface: "pause",
        state: "hud",
        variant: "all",
        device: "pad",
        subject: "SettingsHudEditBtn",
        value: "skipped",
        status: "confirmed",
        owner: "UI-SETTINGS-1",
    };
    assert!(compare(std::slice::from_ref(&f1), &[k1], 1, &[("nav_pad_skipped", 1)]).clean());
    let mut f2 = f1.clone();
    f2.id.subject = "NewControl".into();
    let pair = [f1.clone(), f2];
    assert!(!compare(&pair, &[k1], 1, &[("nav_pad_skipped", 1)]).new_findings.is_empty());
    assert!(!compare(&[], &[k1], 0, &[]).stale_entries.is_empty());
    let mut fw = f1.clone();
    fw.value = "worse".into();
    assert!(!compare(&[fw], &[k1], 1, &[("nav_pad_skipped", 1)]).worse_entries.is_empty());
    assert!(!compare(&[f1.clone(), f1.clone()], &[k1], 2, &[("nav_pad_skipped", 2)]).duplicates.is_empty());
    assert!(!compare(&[f1], &[k1], 2, &[("nav_pad_skipped", 1)]).count_drift.is_empty());
}

#[test]
fn mh_capture_script_passes_bash_syntax_check() {
    let script = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../scripts/capture-packaged-frames.sh");
    let out = std::process::Command::new("bash")
        .arg("-n")
        .arg(&script)
        .output()
        .expect("run bash -n");
    assert!(
        out.status.success(),
        "bash -n failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}


#[test]
fn mh_hud_fit_all_corners_and_dpi2() {
    use crate::title_screen::{PlateScrollArea, PlateScrollKind, PlateScrollRail};
    use bevy::input::mouse::{MouseScrollUnit, MouseWheel};

    let _dir = ScratchDir::new("mh-hud-fit-corners");
    let tap_key_fast = |app: &mut App, code: KeyCode| {
        app.world_mut().write_message(KeyboardInput {
            key_code: code,
            logical_key: Key::Unidentified(NativeKey::Unidentified),
            state: ButtonState::Pressed,
            repeat: false,
            text: None,
            window: Entity::PLACEHOLDER,
        });
        app.update();
        app.world_mut().write_message(KeyboardInput {
            key_code: code,
            logical_key: Key::Unidentified(NativeKey::Unidentified),
            state: ButtonState::Released,
            repeat: false,
            text: None,
            window: Entity::PLACEHOLDER,
        });
    };

    let check_scroll_reach = |app: &mut App, root: Entity, kind: PlateScrollKind, w: u32, h: u32, ctx: &str| {
        let sc = app
            .world_mut()
            .query::<(Entity, &PlateScrollArea)>()
            .iter(app.world())
            .find(|(_, a)| a.0 == kind)
            .map(|(e, _)| e)
            .unwrap_or_else(|| panic!("missing PlateScrollArea({kind:?}) for {ctx}"));
        let max_y = scroll_max_y(app.world(), sc);
        assert!(max_y > 1.0, "scrolled corner has no scroll range for {ctx}: max_y={max_y}");

        // Gilt scroll rail must be visible and use ui_frame::FRAME_IMAGE.
        let (rail_e, rail_node, rail_vis, rail_img) = app
            .world_mut()
            .query::<(Entity, &PlateScrollRail, &Node, &Visibility, Option<&ImageNode>)>()
            .iter(app.world())
            .find(|(_, r, ..)| r.0 == kind)
            .map(|(e, _, n, v, i)| (e, n.display, *v, i.map(|x| x.image.id())))
            .unwrap_or_else(|| panic!("missing PlateScrollRail({kind:?}) for {ctx}"));
        assert_eq!(rail_node, Display::Flex, "gilt scroll rail hidden while overflowing: {ctx}");
        assert_eq!(rail_vis, Visibility::Visible, "gilt scroll rail not visible: {ctx}");
        assert_eq!(
            rail_img,
            Some(crate::ui_frame::FRAME_IMAGE.id()),
            "gilt scroll rail missing ui_frame gilt image: {ctx}"
        );
        let rail_r = rect_of(app.world(), rail_e).expect("rail rect");
        assert!(
            rail_r.x0 >= 0 && rail_r.y0 >= 0 && rail_r.x1 <= w as i32 && rail_r.y1 <= h as i32,
            "gilt scroll rail clipped for {ctx}: {rail_r:?}"
        );

        let rows_in_scroll = |world: &World| -> Vec<Entity> {
            collect_visible_controls(world, root)
                .into_iter()
                .filter(|c| scroll_ancestor(world, c.entity, root) == Some(sc))
                .map(|c| c.entity)
                .collect()
        };
        let is_in_view = |world: &World, e: Entity| -> bool {
            let (Some(sr), Some(er)) = (rect_of(world, sc), rect_of(world, e)) else {
                return false;
            };
            er.y0 >= sr.y0 - 2 && er.y1 <= sr.y1 + 2 && er.x0 >= sr.x0 - 2 && er.x1 <= sr.x1 + 2
        };

        let all_rows = rows_in_scroll(app.world());
        assert!(!all_rows.is_empty(), "empty scroll rows for {ctx}");

        // 1. Mouse wheel reach: scroll from 0 to max and verify every row enters viewport.
        app.world_mut().get_mut::<bevy::ui::ScrollPosition>(sc).unwrap().y = 0.0;
        app.update();
        let mut mouse_seen: BTreeSet<Entity> = all_rows.iter().copied().filter(|&e| is_in_view(app.world(), e)).collect();
        for _ in 0..20 {
            if mouse_seen.len() == all_rows.len() { break; }
            app.world_mut().write_message(MouseWheel {
                unit: MouseScrollUnit::Line,
                x: 0.0,
                y: -6.0,
                window: Entity::PLACEHOLDER,
                phase: bevy::input::touch::TouchPhase::Moved,
            });
            app.update();
            for &e in &all_rows {
                if is_in_view(app.world(), e) { mouse_seen.insert(e); }
            }
        }
        assert_eq!(mouse_seen.len(), all_rows.len(), "mouse wheel missed scroll rows for {ctx} ({}/{})", mouse_seen.len(), all_rows.len());

        // 2. Keyboard reach (+ focus-into-view on Pause/Settings).
        app.world_mut().get_mut::<bevy::ui::ScrollPosition>(sc).unwrap().y = 0.0;
        app.update();
        let mut kb_seen: BTreeSet<Entity> = all_rows.iter().copied().filter(|&e| is_in_view(app.world(), e)).collect();
        let step_key = KeyCode::PageDown;
        for _ in 0..16 {
            if kb_seen.len() == all_rows.len() { break; }
            tap_key_fast(app, step_key);
            for &e in &all_rows {
                if is_in_view(app.world(), e) { kb_seen.insert(e); }
            }
        }
        assert_eq!(kb_seen.len(), all_rows.len(), "keyboard missed scroll rows for {ctx} ({}/{})", kb_seen.len(), all_rows.len());
        if kind == PlateScrollKind::Pause {
            app.world_mut().get_mut::<bevy::ui::ScrollPosition>(sc).unwrap().y = 0.0;
            app.update();
            let mut scrolled_by_focus = false;
            for _ in 0..(all_rows.len() + 6) {
                tap_key_fast(app, KeyCode::ArrowDown);
                if app.world().get::<bevy::ui::ScrollPosition>(sc).unwrap().y > 0.0 {
                    scrolled_by_focus = true;
                    break;
                }
            }
            assert!(scrolled_by_focus, "keyboard ArrowDown focus did not scroll PauseScrollBody into view for {ctx}");
        }

        app.update();
        // 3. Pad reach (+ focus-into-view on Title and Pause/Settings).
        let _ = ensure_pad(app);
        app.world_mut().get_mut::<bevy::ui::ScrollPosition>(sc).unwrap().y = 0.0;
        app.update();
        let mut pad_seen: BTreeSet<Entity> = all_rows.iter().copied().filter(|&e| is_in_view(app.world(), e)).collect();
        if kind == PlateScrollKind::Title {
            for _ in 0..LaunchRow::ALL.len() {
                if pad_seen.len() == all_rows.len() { break; }
                tap_pad(app, GamepadButton::DPadDown);
                let focused = app.world().resource::<LaunchFocus>().0;
                if let Some((fe, _)) = app.world_mut().query::<(Entity, &LaunchRow)>().iter(app.world()).find(|(_, r)| **r == focused) {
                    assert!(is_in_view(app.world(), fe), "Title pad focus {focused:?} not scrolled into view for {ctx}");
                }
                for &e in &all_rows {
                    if is_in_view(app.world(), e) { pad_seen.insert(e); }
                }
            }
            for _ in 0..8 {
                if pad_seen.len() == all_rows.len() { break; }
                tap_pad(app, GamepadButton::RightTrigger);
                for &e in &all_rows {
                    if is_in_view(app.world(), e) { pad_seen.insert(e); }
                }
            }
        } else {
            // Focus-into-view via DPadDown, plus RightTrigger for any pad-skipped rows.
            for _ in 0..10 {
                if pad_seen.len() == all_rows.len() { break; }
                tap_pad(app, GamepadButton::DPadDown);
                for &e in &all_rows {
                    if is_in_view(app.world(), e) { pad_seen.insert(e); }
                }
            }
            app.world_mut().get_mut::<bevy::ui::ScrollPosition>(sc).unwrap().y = 0.0;
            app.update();
            for _ in 0..16 {
                if pad_seen.len() == all_rows.len() { break; }
                tap_pad(app, GamepadButton::RightTrigger);
                for &e in &all_rows {
                    if is_in_view(app.world(), e) { pad_seen.insert(e); }
                }
            }
        }
        assert_eq!(pad_seen.len(), all_rows.len(), "pad missed scroll rows for {ctx} ({}/{})", pad_seen.len(), all_rows.len());

        app.world_mut().get_mut::<bevy::ui::ScrollPosition>(sc).unwrap().y = 0.0;
        app.update();
    };

    let set_viewport_persisted = |app: &mut App, w: u32, h: u32, dpi: f32, user_scale: f32, auto_on: bool, text_scale: f32, preset: HudPresetId, expected_ui_scale: f32| {
        let mut s = LocalSettings::peace_defaults();
        s.hud_preset = preset.name().to_string();
        s.hud_scale = user_scale;
        s.hud_scale_auto = auto_on;
        s.text_scale = text_scale;
        s.comfort_graphics_banner_dismissed = true;
        s.persist();
        let loaded = LocalSettings::load_or_default();
        assert!((loaded.hud_scale - user_scale).abs() < 1e-4);
        assert_eq!(loaded.hud_scale_auto, auto_on);
        assert!((loaded.text_scale - text_scale).abs() < 1e-4);
        app.world_mut().resource_mut::<LocalSettingsState>().inner = loaded;
        for mut cam in app.world_mut().query::<&mut Camera>().iter_mut(app.world_mut()) {
            cam.computed.target_info = Some(RenderTargetInfo {
                physical_size: UVec2::new(w, h),
                scale_factor: dpi,
            });
        }
        for mut win in app.world_mut().query_filtered::<&mut Window, With<PrimaryWindow>>().iter_mut(app.world_mut()) {
            win.resolution = WindowResolution::new(w, h).with_scale_factor_override(dpi);
        }
        for mut sp in app.world_mut().query::<&mut bevy::ui::ScrollPosition>().iter_mut(app.world_mut()) {
            sp.y = 0.0;
        }
        app.update();
        app.update();
        let actual_scale = app.world().resource::<bevy::ui::UiScale>().0;
        assert!(
            (actual_scale - expected_ui_scale).abs() < 1e-3,
            "persisted UiScale mismatch at {w}x{h}@{dpi}x user={user_scale} auto={auto_on}: got {actual_scale}, want {expected_ui_scale}"
        );
    };

    let configs: [(u32, u32, f32, f32, f32, &str); 10] = [
        (1280, 720, 1.0, 0.7, 0.85, "1280x720@1x"),
        (1280, 720, 1.0, 0.7, 1.35, "1280x720@1x"),
        (1280, 720, 1.0, 2.0, 0.85, "1280x720@1x"),
        (1280, 720, 1.0, 2.0, 1.35, "1280x720@1x"),
        (3840, 2160, 1.0, 0.7, 0.85, "3840x2160@1x"),
        (3840, 2160, 1.0, 0.7, 1.35, "3840x2160@1x"),
        (3840, 2160, 1.0, 2.0, 0.85, "3840x2160@1x"),
        (3840, 2160, 1.0, 2.0, 1.35, "3840x2160@1x"),
        (2560, 1440, 2.0, 0.7, 0.85, "2560x1440@2x"),
        (2560, 1440, 2.0, 2.0, 1.35, "2560x1440@2x"),
    ];

    let mut checked = 0usize;
    let mut scrolled_cases = 0usize;
    let mut reach_cases = 0usize;
    for preset in [HudPresetId::Classic, HudPresetId::Minimal] {
        let mut app = build_layout_app(1280, 720, 1.0, 1.0, preset);
        app.world_mut().resource_mut::<HouseLabel>().persist_present = true;
        for &(w, h, dpi, eff_scale, text_scale, tag) in &configs {
            *app.world_mut().resource_mut::<LaunchDoor>() = LaunchDoor::Title;
            app.world_mut().resource_mut::<HouseLabel>().settings_open = false;
            set_viewport_persisted(&mut app, w, h, dpi, eff_scale, false, text_scale, preset, eff_scale);

            // 1. Title
            {
                let ctx = format!("title {tag} ui={eff_scale} txt={text_scale} {preset:?}");
                let root = app.world_mut().query_filtered::<Entity, With<TitleRoot>>().single(app.world()).unwrap();
                let (clipped, scrolled, overlaps) = count_clips_and_overlaps(app.world(), root, w, h);
                assert_eq!((clipped, overlaps), (0, 0), "corner fit failed for {ctx}: clipped={clipped} scrolled={scrolled} overlaps={overlaps}");
                if scrolled > 0 {
                    scrolled_cases += 1;
                    check_scroll_reach(&mut app, root, PlateScrollKind::Title, w, h, &ctx);
                    reach_cases += 1;
                }
                checked += 1;
            }

            // 2. Settings (from Title) & 3. Pause (from InYard), all 4 tabs each
            for (surf_prefix, door) in [("settings", LaunchDoor::Title), ("pause", LaunchDoor::InYard)] {
                *app.world_mut().resource_mut::<LaunchDoor>() = door;
                app.world_mut().resource_mut::<HouseLabel>().settings_open = true;
                for tab in [PauseTab::Comfort, PauseTab::Controls, PauseTab::Hud, PauseTab::Guide] {
                    let ctx = format!("{surf_prefix}_{tab:?} {tag} ui={eff_scale} txt={text_scale} {preset:?}");
                    *app.world_mut().resource_mut::<PauseTab>() = tab;
                    app.update();
                    app.update();
                    let root = find_pause_root(app.world_mut());
                    let (clipped, scrolled, overlaps) = count_clips_and_overlaps(app.world(), root, w, h);
                    assert_eq!((clipped, overlaps), (0, 0), "corner fit failed for {ctx}: clipped={clipped} scrolled={scrolled} overlaps={overlaps}");
                    if scrolled > 0 {
                        scrolled_cases += 1;
                        check_scroll_reach(&mut app, root, PlateScrollKind::Pause, w, h, &ctx);
                        reach_cases += 1;
                    }
                    checked += 1;
                }
            }
        }
    }
    assert_eq!(checked, 20 * 9, "expected 16 corners + 4 DPI-2 cases x 9 surfaces = 180 checks");
    assert!(scrolled_cases > 0, "expected at least some 720p UiScale=2.0 corners to exercise in-plate scrolling");
    assert_eq!(reach_cases, scrolled_cases, "every scrolled corner must run mouse, keyboard and pad reach");
    // HUD-SCALE-1: Auto-table cases (PATHS §2) and legacy-save case through persisted settings.
    let mut app = build_layout_app(1920, 1080, 1.0, 1.0, HudPresetId::Classic);
    app.world_mut().resource_mut::<HouseLabel>().persist_present = true;
    let auto_table: [(u32, u32, f32, f32); 6] = [
        (1280, 720, 1.0, 1.0),
        (1920, 1080, 1.0, 1.0),
        (2560, 1440, 1.0, 1440.0 / 1080.0),
        (3840, 2160, 1.0, 2.0),
        (3840, 2160, 1.5, 1440.0 / 1080.0),
        (3840, 2160, 2.0, 1.0),
    ];
    for &(w, h, dpi, want) in &auto_table {
        *app.world_mut().resource_mut::<LaunchDoor>() = LaunchDoor::Title;
        app.world_mut().resource_mut::<HouseLabel>().settings_open = true;
        *app.world_mut().resource_mut::<PauseTab>() = PauseTab::Hud;
        set_viewport_persisted(&mut app, w, h, dpi, 1.0, true, 1.0, HudPresetId::Classic, want);
        let root = find_pause_root(app.world_mut());
        let (clipped, _scrolled, overlaps) = count_clips_and_overlaps(app.world(), root, w, h);
        assert_eq!((clipped, overlaps), (0, 0), "Auto-table HUD tab failed at {w}x{h}@{dpi}x");
    }
    // Legacy save missing hud_scale and hud_scale_auto -> Auto on, user 1.0, preserves text_scale 1.25.
    let settings_path = std::path::PathBuf::from(std::env::var_os("POWRUSH_USER_DIR").expect("POWRUSH_USER_DIR")).join("powrush_settings.json");
    std::fs::write(
        &settings_path,
        r#"{"schema":"powrush_settings_v1","age_confirmed":true,"hud_preset":"classic","text_scale":1.25,"comfort_graphics_banner_dismissed":true}"#,
    )
    .expect("write legacy settings");
    let legacy = LocalSettings::load_or_default();
    assert!((legacy.hud_scale - 1.0).abs() < 1e-5);
    assert!(legacy.hud_scale_auto);
    assert!((legacy.text_scale - 1.25).abs() < 1e-5);
    app.world_mut().resource_mut::<LocalSettingsState>().inner = legacy;
    for mut cam in app.world_mut().query::<&mut Camera>().iter_mut(app.world_mut()) {
        cam.computed.target_info = Some(RenderTargetInfo {
            physical_size: UVec2::new(3840, 2160),
            scale_factor: 1.0,
        });
    }
    for mut win in app.world_mut().query_filtered::<&mut Window, With<PrimaryWindow>>().iter_mut(app.world_mut()) {
        win.resolution = WindowResolution::new(3840, 2160).with_scale_factor_override(1.0);
    }
    app.update();
    app.update();
    assert!((app.world().resource::<bevy::ui::UiScale>().0 - 2.0).abs() < 1e-3, "legacy save at 4K must resolve Auto 2.0");

    println!("hud_fit_reach scrolled_cases={scrolled_cases} reach_cases={reach_cases} inputs=3 input_checks={}", reach_cases * 3);
}

#[test]
fn mh_settings_over_title_hides_every_title_plate_descendant() {
    use crate::title_screen::{PlateScrollKind, PlateScrollRail, TitleGardenWantText, TitlePlate, TitlePlayBtn};
    use bevy::camera::visibility::NoCpuCulling;

    fn descendants(world: &World, root: Entity) -> Vec<Entity> {
        let mut out = Vec::new();
        let mut stack = vec![root];
        while let Some(e) = stack.pop() {
            if let Some(c) = world.get::<Children>(e) {
                for child in c.iter() {
                    out.push(child);
                    stack.push(child);
                }
            }
        }
        out
    }
    fn seen(world: &World, e: Entity) -> bool {
        world.get::<ViewVisibility>(e).is_some_and(|v| v.get())
    }

    let _dir = ScratchDir::new("mh-settings-title-visibility");
    for preset in [HudPresetId::Classic, HudPresetId::Minimal] {
        let mut app = build_layout_app(1280, 720, 1.0, 1.35, preset);
        {
            let mut s = app.world_mut().resource_mut::<LocalSettingsState>();
            s.inner.hud_scale = 2.0;
            s.inner.hud_scale_auto = false;
        }
        *app.world_mut().resource_mut::<LaunchDoor>() = LaunchDoor::Title;
        app.world_mut().resource_mut::<HouseLabel>().settings_open = false;
        app.update();
        app.update();

        let plate = app.world_mut().query_filtered::<Entity, With<TitlePlate>>().single(app.world()).unwrap();
        let root = app.world_mut().query_filtered::<Entity, With<TitleRoot>>().single(app.world()).unwrap();
        // A nested node that is explicitly visible stands for any other writer on the Title plate.
        let extra = app.world_mut().spawn((Node::default(), Visibility::Visible, ChildOf(plate))).id();
        app.update();

        let mut all = descendants(app.world(), plate);
        for e in all.iter().copied().chain([root, plate]) {
            if app.world().get::<ViewVisibility>(e).is_some() {
                app.world_mut().entity_mut(e).insert(NoCpuCulling);
            }
        }
        app.update();
        app.update();

        let rail = app.world_mut().query::<(Entity, &PlateScrollRail)>().iter(app.world())
            .find(|(_, r)| r.0 == PlateScrollKind::Title).map(|(e, _)| e).expect("Title scroll rail");
        let garden = app.world_mut().query_filtered::<Entity, With<TitleGardenWantText>>().single(app.world()).unwrap();
        let play = app.world_mut().query_filtered::<Entity, With<TitlePlayBtn>>().single(app.world()).unwrap();
        for (name, e) in [("Title scroll rail", rail), ("TitleGardenWantText", garden), ("Play", play), ("explicit child", extra)] {
            assert!(all.contains(&e), "{preset:?}: {name} is not under TitlePlate");
            assert!(seen(app.world(), e), "{preset:?}: {name} must show on Title");
        }
        let before: Vec<(Entity, bool)> = all.iter().map(|&e| (e, seen(app.world(), e))).collect();

        app.world_mut().resource_mut::<HouseLabel>().settings_open = true;
        for frame in 0..3 {
            app.update();
            all = descendants(app.world(), plate);
            assert!(!all.is_empty());
            let visible: Vec<String> = all.iter()
                .filter(|&&e| seen(app.world(), e)
                    || app.world().get::<InheritedVisibility>(e).is_some_and(|v| v.get()))
                .map(|&e| format!("{e:?} {:?} {:?}", app.world().get::<Visibility>(e),
                    app.world().get::<Text>(e).map(|t| t.as_str().to_string())))
                .collect();
            assert!(visible.is_empty(), "{preset:?} frame {frame}: Title descendants visible under Settings: {visible:?}");
            assert!(seen(app.world(), root), "{preset:?}: Title dimmer must remain");
        }

        app.world_mut().resource_mut::<HouseLabel>().settings_open = false;
        app.update();
        app.update();
        for (e, was) in before {
            if app.world().get_entity(e).is_ok() {
                assert_eq!(seen(app.world(), e), was, "{preset:?}: {e:?} did not return to its Title visibility");
            }
        }
    }
}
