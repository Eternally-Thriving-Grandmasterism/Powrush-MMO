/*!
 * Abundance Journey Echo — soft session + durable memory (v21.96.0)
 *
 * Binds Living Practice seals and RBE allocate choices into a visible,
 * non-extractive journey log. Complements My Mercy Journey (M).
 *
 * Persistence: local `data/powrush_abundance_journey.json` (sovereign offline).
 * Loads on startup. Writes only when the serialized journey changes, through
 * `shared::user_persist::write_named` (tmp + rename + `.bak`).
 *
 * Toggle: **J** (Journey — ergonomic left-hand)
 *
 * TOLC 8 · no scarcity · Contact: info@Rathor.ai · Yoi ⚡
 */

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::hud_anchor_registry::{HudSlab, JOURNEY};
use crate::living_practice_loop::LivingPracticeLoop;
use crate::title_screen::{TITLE_BORDER, TITLE_PLATE_BG, TITLE_TEXT_PRIMARY, TITLE_TEXT_SECONDARY};
use crate::rbe_allocate_choice::{AllocatePath, RbeAllocateChoice};
use crate::soft_play_bindings;
use crate::difficulty::{slot, AreaDifficulty};
use crate::first_session_guidance::FirstSessionGuidance;
use crate::goals_book::{derive_goals, goals_text, GoalsSnapshot, GOALS_PAD_BUTTON};
use crate::hex_travel::HexTravelState;
use crate::hour_sacred::HourSacred;
use crate::living_practice_loop::SoftPlayerRealm;
use crate::wellsworn::WellswornState;
use crate::wood_expedition::{wood_live, WoodView};
use shared::hex_travel::PlaceId;

const PERSIST_PATH: &str = "data/powrush_abundance_journey.json";
const JOURNEY_ECHO_FOOTER: &str = "J or right stick to close · kept on this device";
/// GOALS-BOOK-1 — the plate's heading and the two section labels.
pub const JOURNEY_HEADING: &str = "GOALS AND JOURNEY";
const DONE_LABEL: &str = "WHAT YOU HAVE DONE";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JourneyLine {
    pub text: String,
    pub kind: JourneyKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum JourneyKind {
    PracticeSeal,
    FlowOutward,
    StewardReserve,
    Note,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct JourneyPersistBlob {
    schema: String,
    lines: Vec<JourneyLine>,
    practice_sealed: bool,
    flow_total: f32,
    reserve_total: f32,
    choices_made: u32,
}

#[derive(Resource, Debug, Default)]
pub struct AbundanceJourneyEcho {
    pub lines: Vec<JourneyLine>,
    pub panel_open: bool,
    pub last_practice_sealed: bool,
    pub last_choices_seen: u32,
    /// Dirty flag for soft disk write.
    pub dirty: bool,
    pub loaded: bool,
    /// Last serialized JSON written, or the startup serialization when no
    /// file was loaded. Compared so an unchanged journey does not rewrite.
    last_saved: Option<String>,
}

impl AbundanceJourneyEcho {
    pub fn push(&mut self, kind: JourneyKind, text: impl Into<String>) {
        let text = text.into();
        // JOURNEY-CLEAN-1: the same line twice in a row is one row, so a note can't flood the list.
        if self.lines.last().is_some_and(|l| l.text == text) {
            return;
        }
        self.lines.push(JourneyLine { text, kind });
        self.cap_lines();
        self.dirty = true;
    }

    /// JOURNEY-CAP-1. Keep the newest `JOURNEY_LINES_MAX` lines, however long the list came in.
    fn cap_lines(&mut self) {
        let extra = self.lines.len().saturating_sub(JOURNEY_LINES_MAX);
        self.lines.drain(..extra);
    }
}

/// Lines the journey keeps (and saves). Older lines drop off the front.
const JOURNEY_LINES_MAX: usize = 24;

fn persist_path() -> PathBuf {
    shared::user_persist::persist_path(PERSIST_PATH)
}

fn journey_blob(echo: &AbundanceJourneyEcho, allocate: &RbeAllocateChoice) -> JourneyPersistBlob {
    JourneyPersistBlob {
        schema: "powrush_abundance_journey_v1".into(),
        lines: echo.lines.clone(),
        practice_sealed: echo.last_practice_sealed,
        flow_total: allocate.flow_total,
        reserve_total: allocate.reserve_total,
        choices_made: allocate.choices_made,
    }
}

/// True when `json` is not the last serialized save.
///
/// `None` means nothing has been saved yet, so the next blob should write.
fn should_write_journey(last_saved: Option<&str>, json: &str) -> bool {
    match last_saved {
        Some(saved) => saved != json,
        None => true,
    }
}

fn load_blob() -> Option<(JourneyPersistBlob, String)> {
    let raw = shared::user_persist::read_named(PERSIST_PATH).ok()?;
    let blob = serde_json::from_str(&raw).ok()?;
    Some((blob, raw))
}

/// Atomic write via `write_named` (tmp + rename + `.bak`). Returns whether
/// the write succeeded. The warn line stays the failure log.
fn save_blob(json: &str) -> bool {
    match shared::user_persist::write_named(PERSIST_PATH, json) {
        Ok(()) => {
            let path = persist_path();
            info!(target: "powrush::journey", path = %path.display(), "journey echo saved");
            true
        }
        Err(e) => {
            warn!(target: "powrush::journey", "journey persist write failed: {e}");
            false
        }
    }
}

/// Lines the Journey body shows before the '+N more' hint.
const JOURNEY_ECHO_SHOWN: usize = 6;

/// CARD PLAYTEST-HUD-COPY-1 — overflow hint when a list is cut short.
/// Empty when everything fits, so short lists read exactly as before.
pub(crate) fn more_hint(total: usize, shown: usize) -> String {
    if total > shown {
        format!("\n+{} more", total - shown)
    } else {
        String::new()
    }
}

#[derive(Component)]
pub struct JourneyEchoRoot;

#[derive(Component)]
pub struct JourneyEchoBody;

/// GOALS-BOOK-1 — the goals text on the Journey plate.
#[derive(Component)]
pub struct GoalsBookBody;

pub struct AbundanceJourneyEchoPlugin;

impl Plugin for AbundanceJourneyEchoPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AbundanceJourneyEcho>()
            .add_systems(Startup, (load_journey_persist, spawn_echo_panel).chain())
            .add_systems(
                Update,
                (
                    absorb_practice_and_allocate,
                    toggle_echo_panel,
                    update_echo_visibility,
                    update_echo_body,
                    update_goals_body,
                    save_journey_persist,
                ),
            );
    }
}

fn load_journey_persist(
    mut echo: ResMut<AbundanceJourneyEcho>,
    mut allocate: ResMut<RbeAllocateChoice>,
) {
    if echo.loaded {
        return;
    }
    echo.loaded = true;
    let loaded = if let Some((blob, raw)) = load_blob() {
        if blob.schema.starts_with("powrush_abundance_journey") {
            echo.lines = blob.lines;
            echo.cap_lines();
            echo.last_practice_sealed = blob.practice_sealed;
            echo.last_choices_seen = blob.choices_made;
            allocate.flow_total = blob.flow_total;
            allocate.reserve_total = blob.reserve_total;
            allocate.choices_made = blob.choices_made;
            if blob.practice_sealed {
                info!(target: "powrush::journey", "restored practice seal from disk");
            }
            info!(
                target: "powrush::journey",
                lines = echo.lines.len(),
                flow = allocate.flow_total,
                reserve = allocate.reserve_total,
                "journey echo loaded"
            );
            Some(raw)
        } else {
            None
        }
    } else {
        None
    };
    // Seed from the file text when the schema is ours, otherwise from the
    // serialized startup state. An idle boot then matches and writes nothing.
    match loaded {
        Some(raw) => echo.last_saved = Some(raw),
        None => {
            if let Ok(json) = serde_json::to_string_pretty(&journey_blob(&echo, &allocate)) {
                echo.last_saved = Some(json);
            }
        }
    }
}

fn save_journey_persist(
    mut echo: ResMut<AbundanceJourneyEcho>,
    allocate: Res<RbeAllocateChoice>,
) {
    if allocate.is_changed() {
        echo.dirty = true;
    }
    if !echo.dirty {
        return;
    }
    let blob = journey_blob(&echo, &allocate);
    if let Ok(json) = serde_json::to_string_pretty(&blob) {
        if should_write_journey(echo.last_saved.as_deref(), &json) && save_blob(&json) {
            echo.last_saved = Some(json);
        }
    }
    echo.dirty = false;
}

pub(crate) fn spawn_echo_panel(mut commands: Commands) {
    commands
        .spawn((
            (
                Node {
                    position_type: PositionType::Absolute,
                    top: JOURNEY.top(),
                    left: JOURNEY.left(),
                    width: Val::Px(360.0),
                    max_height: Val::Px(520.0),
                    padding: UiRect::all(Val::Px(14.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(6.0),
                    border: UiRect::all(Val::Px(1.5)),
                    overflow: Overflow::clip_y(),
                    overflow_clip_margin: OverflowClipMargin::border_box(),
                    ..default()
                },
                BackgroundColor(TITLE_PLATE_BG),
                BorderColor::all(TITLE_BORDER),
                crate::ui_frame::plate_frame(),
                Visibility::Hidden,
            ),
            JourneyEchoRoot,
            HudSlab(JOURNEY.id),
        ))
        .with_children(|p| {
            p.spawn((
Text::new(JOURNEY_HEADING),
TextFont { font_size: FontSize::Px(15.0 / 1.2), ..default() },
TextColor(TITLE_TEXT_SECONDARY),
));
            p.spawn((
                (
Text::new(goals_text(&derive_goals(&GoalsSnapshot::default()))),
TextFont { font_size: FontSize::Px(12.5 / 1.2), ..default() },
TextColor(TITLE_TEXT_PRIMARY),
),
                GoalsBookBody,
            ));
            p.spawn((
Text::new(DONE_LABEL),
TextFont { font_size: FontSize::Px(11.0 / 1.2), ..default() },
TextColor(TITLE_TEXT_SECONDARY),
));
            p.spawn((
                (
Text::new("• Acts of thriving will echo here"),
TextFont { font_size: FontSize::Px(12.5 / 1.2), ..default() },
TextColor(TITLE_TEXT_PRIMARY),
),
                JourneyEchoBody,
            ));
            p.spawn((
Text::new(JOURNEY_ECHO_FOOTER),
TextFont { font_size: FontSize::Px(11.0 / 1.2), ..default() },
TextColor(TITLE_TEXT_SECONDARY),
));
        });
}

fn absorb_practice_and_allocate(
    practice: Res<LivingPracticeLoop>,
    allocate: Res<RbeAllocateChoice>,
    mut echo: ResMut<AbundanceJourneyEcho>,
) {
    if practice.principle_sealed && !echo.last_practice_sealed {
        echo.last_practice_sealed = true;
        echo.push(
            JourneyKind::PracticeSeal,
            "Sealed Caps Across Climates — same principle, three climates",
        );
    }

    if allocate.choices_made > echo.last_choices_seen {
        echo.last_choices_seen = allocate.choices_made;
        match allocate.last_choice {
            Some(AllocatePath::FlowOutward) => echo.push(
                JourneyKind::FlowOutward,
                format!(
                    "Flowed outward · lattice share (total {:.1})",
                    allocate.flow_total
                ),
            ),
            Some(AllocatePath::StewardReserve) => echo.push(
                JourneyKind::StewardReserve,
                format!(
                    "Stewarded reserve · future thriving (total {:.1})",
                    allocate.reserve_total
                ),
            ),
            None => {}
        }
    }
}

pub(crate) fn toggle_echo_panel(
    keyboard: Res<ButtonInput<KeyCode>>,
    pads: Query<&Gamepad>,
    mut echo: ResMut<AbundanceJourneyEcho>,
) {
    // GOALS-BOOK-1 — J, or a press of the right stick on any pad.
    if keyboard.just_pressed(soft_play_bindings::JOURNEY_ECHO) || pads.iter().any(|g| g.just_pressed(GOALS_PAD_BUTTON)) {
        echo.panel_open = !echo.panel_open;
    }
}

fn update_echo_visibility(
    echo: Res<AbundanceJourneyEcho>,
    mut q: Query<&mut Visibility, With<JourneyEchoRoot>>,
) {
    for mut vis in &mut q {
        vis.set_if_neq(if echo.panel_open { Visibility::Visible } else { Visibility::Hidden });
    }
}

/// JOURNEY-CLEAN-1: the rows "What you have done" shows, newest first: player text only, each text once.
/// Old saves keep their machine rows on disk; they are only left off the screen.
fn shown_lines(lines: &[JourneyLine]) -> Vec<&JourneyLine> {
    let mut shown: Vec<&JourneyLine> = Vec::new();
    for l in lines.iter().rev() {
        if crate::player_words::is_player_text(&l.text) && !shown.iter().any(|s| s.text == l.text) {
            shown.push(l);
        }
    }
    shown
}

pub(crate) fn update_echo_body(
    echo: Res<AbundanceJourneyEcho>,
    mut q: Query<&mut Text, With<JourneyEchoBody>>,
) {
    if !echo.is_changed() {
        return;
    }
    let lines = shown_lines(&echo.lines);
    let body = if lines.is_empty() {
        "• Acts of thriving will echo here".to_string()
    } else {
        lines
            .iter()
            .take(JOURNEY_ECHO_SHOWN)
            .map(|l| {
                let mark = match l.kind {
                    JourneyKind::PracticeSeal => "(•)",
                    JourneyKind::FlowOutward => "→",
                    JourneyKind::StewardReserve => "◊",
                    JourneyKind::Note => "•",
                };
                format!("{} {}", mark, l.text)
            })
            .collect::<Vec<_>>()
            .join("\n")
            + &more_hint(lines.len(), JOURNEY_ECHO_SHOWN)
    };
    for mut text in &mut q {
        **text = body.clone();
    }
}

/// GOALS-ALWAYS-1 — everything the goals list reads, as one system parameter: the plate and the Now card's goal line build the same snapshot.
#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct GoalState<'w> {
    pub guidance: Option<Res<'w, FirstSessionGuidance>>,
    wood: Option<Res<'w, WoodView>>,
    hour: Option<Res<'w, HourSacred>>,
    well: Option<Res<'w, WellswornState>>,
    diff: Option<Res<'w, AreaDifficulty>>,
    travel: Option<Res<'w, HexTravelState>>,
    realm: Option<Res<'w, SoftPlayerRealm>>,
    lineage: Option<Res<'w, crate::player_lineage::PlayerLineage>>,
    chain: Option<Res<'w, crate::homeland::HomelandChain>>,
    /// NEXT-GOAL-1: the combat level and whether a foe is in strike reach.
    skills: Option<Res<'w, crate::skill_xp::SkillXp>>,
    fight: (Option<Res<'w, crate::combat_core::CombatState>>, Option<Res<'w, crate::human_presence::SoftPresence>>),
    /// LEVEL-3-GOAL-1: the class's kit, so the Level 3 step names its keys 2 and 3.
    kit: Option<Res<'w, crate::class_kits::KitState>>,
}

impl GoalState<'_> {
    pub(crate) fn snapshot(&self) -> GoalsSnapshot {
        let mut snap = GoalsSnapshot::default();
        if let Some(g) = self.guidance.as_deref() { snap.objective = g.objective.clone(); snap.nodes_required = g.nodes_required(); }
        let place = self.travel.as_ref().map(|t| t.current);
        snap.place = place.unwrap_or(PlaceId::Sanctuary);
        let realm_id = self.realm.as_ref().and_then(|r| r.current);
        snap.tree_ready = self.wood.as_deref().is_some_and(|w| w.standing && w.unit == 0) && wood_live(place, realm_id);
        if let Some(h) = self.hour.as_deref() { snap.hour_two_held = h.complete; snap.hour_three_held = h.hour_three_complete && h.complete; }
        if let Some(w) = self.well.as_deref() { snap.well_rank = w.rank; snap.well_step = w.step; }
        if let Some(d) = self.diff.as_deref() { snap.heartwood_clears = d.clears[slot(PlaceId::Heartwood)]; }
        // HOMELAND-PILOT-1: a Human carries the homeland chain everywhere (the Prowler step is fought in Heartwood).
        if self.lineage.as_deref().is_none_or(|l| l.current == crate::player_lineage::Lineage::Human) { snap.reach = self.chain.as_deref().map(|c| c.step); }
        // NEXT-GOAL-1: the combat step reads the combat level and whether a live foe is in strike reach here.
        if let Some(s) = self.skills.as_deref() { snap.combat = Some(crate::skill_xp::level_for_xp(s.xp[crate::skill_xp::COMBAT])); }
        if let (Some(c), Some(p)) = (self.fight.0.as_deref(), self.fight.1.as_deref()) { snap.in_fight = crate::combat_core::in_reach(snap.place, c, p.position.x, p.position.z); }
        if let Some(k) = self.kit.as_deref() { // LEVEL-3-GOAL-1
            let keys = crate::class_kits::key_actions(crate::class_kits::live_kit(k.class));
            snap.kit_keys = [crate::class_kits::key_name(keys[1]), crate::class_kits::key_name(keys[2])];
            snap.keys_open = !k.keys_closed; // FIND-PICKUP-2: the goal reads the key state itself
        }
        snap
    }
}

/// GOALS-ALWAYS-1 — the cue beside the goal line once the first tend is done, and the line it frames. Proposed words, for Sherif's veto.
pub const GOALS_CUE: &str = "J Goals";
/// HUD-NOW-1: a card line is 44 characters at most, so the cue is left off a title it would push past that.
pub const CARD_LINE_MAX: usize = 44;
pub fn goal_line(title: &str, cue: bool) -> String {
    let with = format!("{title} · {GOALS_CUE}");
    if cue && with.chars().count() <= CARD_LINE_MAX { with } else { title.to_string() }
}

/// GOALS-BOOK-1 — rebuild the goals text from live state while the plate is open.
fn update_goals_body(
    echo: Res<AbundanceJourneyEcho>,
    state: GoalState,
    starting_quests: Option<Res<crate::starting_quests::StartingQuestState>>,
    mut q: Query<&mut Text, With<GoalsBookBody>>,
) {
    if !echo.panel_open { return; }
    let mut body = goals_text(&derive_goals(&state.snapshot()));
    // QUEST-THE-WELL-1: the J Goals journal lists the Prism Choir Stations quest.
    // QUEST-TAUN-1: the J Goals journal lists the Nexus Relay Beacons quest.
    if let Some(entry) = starting_quests.as_deref().and_then(|sq| sq.well_journal_entry(state.snapshot().place)) {
        body = format!("{entry}\n{body}");
    }
    if let Some(entry) = starting_quests.as_deref().and_then(|sq| sq.taun_journal_entry(state.snapshot().place)) {
        body = format!("{entry}\n{body}");
    }
    // QUEST-TBS-1: the J Goals journal lists the Psionic Relay Nodes quest.
    if let Some(entry) = starting_quests.as_deref().and_then(|sq| sq.tbs_journal_entry(state.snapshot().place)) {
        body = format!("{entry}\n{body}");
    }
    // QUEST-STALACTITE-1: the J Goals journal lists the Conduit Relay Check quest.
    if let Some(entry) = starting_quests.as_deref().and_then(|sq| sq.stalactite_journal_entry(state.snapshot().place)) {
        body = format!("{entry}\n{body}");
    }
    // UNBOUND-QUEST-1: the J Goals journal lists the Unbound Salvage quest.
    if let Some(entry) = starting_quests.as_deref().and_then(|sq| sq.unbound_journal_entry(state.snapshot().place)) {
        body = format!("{entry}\n{body}");
    }
    for mut text in &mut q {
        if text.as_str() != body { **text = body.clone(); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// LEVEL-3-GOAL-1 L3G-S1 — the live snapshot names the class's own keys 2 and 3 (a Vaultlance at Level 2 reads Lance and Step),
    /// even while those keys are still shut; no kit leaves the default Plate and Wall.
    #[test]
    fn l3g_s1_the_snapshot_names_the_class_keys_while_they_are_shut() {
        use bevy::ecs::system::RunSystemOnce;
        let title = |kit: Option<crate::class_kits::KitState>| {
            let mut app = App::new();
            let mut s = crate::skill_xp::SkillXp::default();
            s.xp[crate::skill_xp::COMBAT] = crate::skill_xp::xp_for_level(2);
            app.insert_resource(s);
            if let Some(k) = kit { app.insert_resource(k); }
            app.world_mut().run_system_once(|state: GoalState| state.snapshot()).unwrap()
        };
        let shut = crate::class_kits::KitState { class: shared::persona::ClassChoice::Vaultlance, keys_closed: true, ..Default::default() };
        let snap = title(Some(shut));
        assert_eq!((snap.kit_keys, snap.combat), (["Lance", "Step"], Some(2)));
        assert_eq!(crate::goals_book::combat_goal(&snap).unwrap().title, "Level 3 opens Lance and Step");
        assert_eq!(title(None).kit_keys, ["Plate", "Wall"]);
        let kept = title(Some(crate::class_kits::KitState { keys_kept: true, ..Default::default() }));
        assert!(kept.keys_open, "a kept save's open keys reach the step");
        assert_eq!(crate::goals_book::combat_goal(&kept), None, "FIND-PICKUP-2: keys already open, no Level 3 step");
    }

    /// CARD PLAYTEST-HUD-COPY-1 — '+N more' only when the list is cut.
    #[test]
    fn more_hint_names_hidden_count_only_on_overflow() {
        assert_eq!(more_hint(0, JOURNEY_ECHO_SHOWN), "");
        assert_eq!(more_hint(JOURNEY_ECHO_SHOWN, JOURNEY_ECHO_SHOWN), "");
        assert_eq!(more_hint(JOURNEY_ECHO_SHOWN + 3, JOURNEY_ECHO_SHOWN), "\n+3 more");
        assert_eq!(more_hint(9, 8), "\n+1 more");
    }

    /// CARD HUD-ANCHOR-REGISTRY-2B — Journey position is the registry, Style is the coded literal.
    #[test]
    fn journey_style_byte_identical_to_coded_place() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_systems(Startup, spawn_echo_panel);
        app.update();
        let mut q = app
            .world_mut()
            .query_filtered::<&Node, With<JourneyEchoRoot>>();
        let style = q.single(app.world()).unwrap().clone();
        let coded = Node {
            position_type: PositionType::Absolute,
            top: Val::Percent(12.0),
            left: Val::Percent(2.0),
            width: Val::Px(360.0),
            max_height: Val::Px(520.0),
            padding: UiRect::all(Val::Px(14.0)),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(6.0),
            border: UiRect::all(Val::Px(1.5)),
            overflow: Overflow::clip_y(),
            overflow_clip_margin: OverflowClipMargin::border_box(),
            ..default()
        };
        assert_eq!(style, coded);
        assert_eq!(style.top, JOURNEY.top());
        assert_eq!(style.left, JOURNEY.left());
        assert_eq!(style.margin, UiRect::default());
        assert_eq!(style.width, Val::Px(JOURNEY.width));
    }

    #[test]
    fn push_caps_at_24() {
        let mut e = AbundanceJourneyEcho::default();
        for i in 0..30 {
            e.push(JourneyKind::Note, format!("n{i}"));
        }
        assert!(e.lines.len() <= 24);
    }

    #[test]
    fn blob_roundtrip_shape() {
        let blob = JourneyPersistBlob {
            schema: "powrush_abundance_journey_v1".into(),
            lines: vec![JourneyLine {
                text: "test".into(),
                kind: JourneyKind::Note,
            }],
            practice_sealed: true,
            flow_total: 2.0,
            reserve_total: 1.0,
            choices_made: 3,
        };
        let json = serde_json::to_string(&blob).unwrap();
        let back: JourneyPersistBlob = serde_json::from_str(&json).unwrap();
        assert_eq!(back.choices_made, 3);
        assert!(back.practice_sealed);
    }

    #[test]
    fn journey_echo_footer_is_plain_one_line() {
        assert!(JOURNEY_ECHO_FOOTER.starts_with("J "));
        assert!(!JOURNEY_ECHO_FOOTER.contains("TOLC"));
        assert!(JOURNEY_ECHO_FOOTER.chars().count() <= 48);

        let chars: Vec<char> = JOURNEY_ECHO_FOOTER.chars().collect();
        assert!(
            !chars
                .windows(3)
                .any(|w| w[0] == '(' && w[1].is_ascii_uppercase() && w[2] == ')'),
            "footer names a parenthesised key"
        );

        let mut singles = Vec::new();
        let mut token = String::new();
        for c in chars {
            if c.is_ascii_alphabetic() {
                token.push(c);
            } else if token.chars().count() == 1
                && token.chars().next().is_some_and(|ch| ch.is_ascii_uppercase())
            {
                singles.push(std::mem::take(&mut token));
            } else {
                token.clear();
            }
        }
        if token.chars().count() == 1
            && token.chars().next().is_some_and(|ch| ch.is_ascii_uppercase())
        {
            singles.push(token);
        }
        assert_eq!(singles, vec!["J".to_string()]);
    }

    #[test]
    fn should_write_journey_skips_same_json_and_writes_when_new() {
        let same = r#"{"schema":"powrush_abundance_journey_v1"}"#;
        assert!(!should_write_journey(Some(same), same));
        assert!(should_write_journey(
            Some(same),
            r#"{"schema":"powrush_abundance_journey_v1","choices_made":1}"#
        ));
        assert!(should_write_journey(None, same));
    }

    struct ScratchDir(std::path::PathBuf);

    impl ScratchDir {
        fn new(tag: &str) -> Self {
            let dir = std::env::temp_dir().join(format!(
                "powrush-lr03-{}-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_nanos())
                    .unwrap_or(0),
                tag
            ));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).expect("scratch");
            // A live powrush_* file keeps persist_dir from adopting cwd data/.
            std::fs::write(dir.join("powrush_seal.json"), b"{}\n").expect("seal");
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

    fn journey_file(dir: &std::path::Path) -> std::path::PathBuf {
        dir.join(shared::user_persist::persist_file_name(PERSIST_PATH))
    }

    fn journey_sibling(dir: &std::path::Path, suffix: &str) -> std::path::PathBuf {
        let file = journey_file(dir);
        let mut name = file.file_name().expect("file name").to_os_string();
        name.push(suffix);
        file.with_file_name(name)
    }

    fn journey_app() -> bevy::prelude::App {
        let mut app = bevy::prelude::App::new();
        app.init_resource::<AbundanceJourneyEcho>()
            .init_resource::<RbeAllocateChoice>()
            .init_resource::<crate::living_practice_loop::LivingPracticeLoop>()
            .add_systems(bevy::prelude::Startup, load_journey_persist)
            .add_systems(
                bevy::prelude::Update,
                (absorb_practice_and_allocate, save_journey_persist).chain(),
            );
        crate::test_env::single_thread(&mut app);
        app
    }

    /// CARD LR-03 — idle boot, including allocate change ticks that do not
    /// alter the blob, must not create the journey file.
    #[test]
    fn idle_boot_does_not_write_journey_file() {
        let scratch = ScratchDir::new("idle");
        with_user_dir(scratch.path(), || {
            let mut app = journey_app();
            for _ in 0..8 {
                app.update();
            }
            {
                let mut allocate = app.world_mut().resource_mut::<RbeAllocateChoice>();
                allocate.surplus_signal = 4.0;
                allocate.panel_open = true;
                allocate.eligible = true;
            }
            for _ in 0..4 {
                app.update();
            }
            let path = journey_file(scratch.path());
            assert!(!path.exists(), "idle boot created {}", path.display());
            assert!(!journey_sibling(scratch.path(), ".bak").exists());
            assert!(!journey_sibling(scratch.path(), ".tmp").exists());
            let echo = app.world().resource::<AbundanceJourneyEcho>();
            assert!(echo.last_saved.is_some());
            assert!(!echo.dirty);
        });
    }

    /// CARD LR-03 — a practice seal and a later allocation each write in the
    /// same frame, through write_named (second write leaves `.bak`, no `.tmp`).
    #[test]
    fn practice_seal_and_allocate_save_same_frame() {
        let scratch = ScratchDir::new("change");
        with_user_dir(scratch.path(), || {
            let mut app = journey_app();
            app.update();
            assert!(!journey_file(scratch.path()).exists());

            app.world_mut()
                .resource_mut::<crate::living_practice_loop::LivingPracticeLoop>()
                .principle_sealed = true;
            app.update();

            let path = journey_file(scratch.path());
            let first = std::fs::read_to_string(&path).expect("seal write");
            assert!(first.contains("powrush_abundance_journey_v1"));
            assert!(first.contains("Sealed Caps Across Climates"));
            assert!(!journey_sibling(scratch.path(), ".bak").exists());
            assert!(!journey_sibling(scratch.path(), ".tmp").exists());
            assert_eq!(
                app.world().resource::<AbundanceJourneyEcho>().last_saved.as_deref(),
                Some(first.as_str())
            );

            {
                let mut allocate = app.world_mut().resource_mut::<RbeAllocateChoice>();
                allocate.surplus_signal = 2.0;
                allocate.apply(crate::rbe_allocate_choice::AllocatePath::FlowOutward, 1.0);
            }
            app.update();

            let second = std::fs::read_to_string(&path).expect("allocate write");
            assert!(second.contains("Flowed outward"));
            assert_ne!(second, first);
            let bak = std::fs::read_to_string(journey_sibling(scratch.path(), ".bak"))
                .expect("write_named keeps previous good as .bak");
            assert_eq!(bak, first);
            assert!(!journey_sibling(scratch.path(), ".tmp").exists());
            assert_eq!(
                app.world().resource::<AbundanceJourneyEcho>().last_saved.as_deref(),
                Some(second.as_str())
            );
        });
    }

    /// CARD LR-03 — a loaded file is the last_saved seed. Idle frames after
    /// reload must not rewrite it (no new `.bak`).
    #[test]
    fn reload_of_saved_journey_does_not_rewrite() {
        let scratch = ScratchDir::new("reload");
        let path = journey_file(scratch.path());
        with_user_dir(scratch.path(), || {
            let mut app = journey_app();
            app.update();
            app.world_mut()
                .resource_mut::<AbundanceJourneyEcho>()
                .push(JourneyKind::Note, "kept line");
            app.update();
            assert!(path.is_file());
        });
        let before = std::fs::read(&path).expect("saved");
        let bak = journey_sibling(scratch.path(), ".bak");
        let _ = std::fs::remove_file(&bak);
        with_user_dir(scratch.path(), || {
            let mut app = journey_app();
            for _ in 0..8 {
                app.update();
            }
            let echo = app.world().resource::<AbundanceJourneyEcho>();
            assert_eq!(echo.lines.len(), 1);
            assert_eq!(echo.lines[0].text, "kept line");
            assert_eq!(
                echo.last_saved.as_deref(),
                Some(std::str::from_utf8(&before).unwrap())
            );
            assert!(!echo.dirty);
        });
        assert_eq!(std::fs::read(&path).unwrap(), before);
        assert!(!bak.exists(), "idle reload must not write");
        assert!(!journey_sibling(scratch.path(), ".tmp").exists());
    }
    fn hp3_bare(assets: bool) -> App {
        let mut app = App::new(); app.add_plugins(MinimalPlugins);
        if assets { app.add_plugins(bevy::asset::AssetPlugin::default()).init_asset::<Image>(); }
        app.add_systems(Startup, spawn_echo_panel).update(); app
    }
    fn hp3_open(w: u32, h: u32, s: f32, scale: f32) -> App {
        let mut app = App::new(); app.insert_resource(crate::local_settings::LocalSettingsState { inner: shared::local_settings::LocalSettings { text_scale: scale, ..shared::local_settings::LocalSettings::peace_defaults() }, dirty: false }).add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default(), bevy::input::InputPlugin, bevy::text::TextPlugin, bevy::ui::UiPlugin, crate::ui_font::UiFontPlugin)).init_asset::<Image>().init_asset::<TextureAtlasLayout>().add_message::<bevy::picking::pointer::PointerInput>().add_message::<bevy::picking::backend::PointerHits>().init_resource::<bevy::picking::hover::HoverMap>().init_resource::<bevy::picking::events::PointerState>().insert_resource(AbundanceJourneyEcho { panel_open: true, ..default() }).add_systems(Startup, spawn_echo_panel).add_systems(Update, (update_echo_visibility, update_echo_body));
        app.world_mut().spawn((Camera2d, bevy::ui::IsDefaultUiCamera, Camera { computed: bevy::camera::ComputedCameraValues { target_info: Some(bevy::camera::RenderTargetInfo { physical_size: UVec2::new(w, h), scale_factor: s }), ..default() }, ..default() }));
        (app.update(), app.update()); app
    }
    fn hp3_root(app: &mut App) -> Entity { let w = app.world_mut(); w.query_filtered::<Entity, With<JourneyEchoRoot>>().single(w).unwrap() }
    #[test] fn hud_plate_hp3_a_journey_carries_sliced_frame() {
        for assets in [false, true] {
            let mut app = hp3_bare(assets); let root = hp3_root(&mut app);
            if assets { assert!(app.world().resource::<Assets<Image>>().get(crate::ui_frame::FRAME_IMAGE.id()).is_none(), "HP3-a assets"); }
            assert_eq!(app.world().get::<ImageNode>(root).cloned().map(|i| (i.image.id(), i.visual_box, i.image_mode)), Some((crate::ui_frame::FRAME_IMAGE.id(), VisualBox::PaddingBox, NodeImageMode::Sliced(crate::ui_frame::frame_slicer()))), "HP3-a journey frame missing assets={assets}");
        }
    }
    #[test] fn hud_plate_hp3_b_journey_open_padding_box_covers_frame() {
        for scale in [0.85_f32, shared::local_settings::TEXT_SCALE_MAX] {
            let mut app = hp3_open(1280, 720, 1., scale); let root = hp3_root(&mut app);
            let (n, vis) = (app.world().get::<ComputedNode>(root).unwrap(), app.world().get::<Visibility>(root).unwrap()); let pad = n.padding_box().size() * n.inverse_scale_factor;
            assert!(*vis == Visibility::Visible && pad.x >= 24. && pad.y >= 24. && (pad / crate::ui_frame::FRAME_PX as f32).min_element().min(crate::ui_frame::frame_slicer().max_corner_scale) == 1., "HP3-b journey {scale} {pad}");
        }
    }
    #[test] fn hud_plate_hp3_c_journey_layout_matches_without_image() {
        for (w, h, s) in [(1280u32, 720u32, 1f32), (2560, 1440, 2.)] {
            let mut app = hp3_open(w, h, s, 1.); let root = hp3_root(&mut app);
            let at = |app: &App| (app.world().get::<ComputedNode>(root).unwrap().size(), app.world().get::<bevy::ui::UiGlobalTransform>(root).unwrap().translation); let framed = at(&app);
            app.world_mut().entity_mut(root).remove::<ImageNode>(); app.update(); assert_eq!(at(&app), framed, "HP3-c journey {w}x{h}");
        }
    }
    #[test] fn hud_plate_hp3_d_journey_text_children_carry_no_image_and_one_root() {
        let mut app = hp3_bare(false); let root = hp3_root(&mut app); let w = app.world();
        assert_eq!(w.get::<Children>(root).unwrap().iter().map(|c| (w.get::<Text>(c).is_some(), w.get::<ImageNode>(c).is_some())).collect::<Vec<_>>(), vec![(true, false); 5], "HP3-d journey");
        let w = app.world_mut(); assert_eq!(w.query::<&ImageNode>().iter(w).count(), 1, "HP3-d root count");
    }

    /// PANEL-VIS-NEQ-1 PV1–PV4. Last tape of (Visibility, changed) on JourneyEchoRoot; settle 2 then clear. No journey file I/O.
    #[derive(Resource, Default)] struct PvTape(Vec<(Visibility, bool)>);
    fn pv_tape(q: Query<Ref<Visibility>, With<JourneyEchoRoot>>, mut t: ResMut<PvTape>) { t.0.extend(q.iter().map(|v| (*v, v.is_changed()))); }
    fn pv_run(app: &mut App, n: usize) -> Vec<(Visibility, bool)> { for _ in 0..n { app.update(); } std::mem::take(&mut app.world_mut().resource_mut::<PvTape>().0) }
    fn pv_settle(mut app: App) -> App { app.update(); app.update(); app.world_mut().resource_mut::<PvTape>().0.clear(); app }
    fn pv_set(app: &mut App, v: Visibility) { let e = app.world_mut().query_filtered::<Entity, With<JourneyEchoRoot>>().single(app.world()).unwrap(); *app.world_mut().get_mut::<Visibility>(e).unwrap() = v; }
    const PV: Visibility = Visibility::Visible;
    const PH: Visibility = Visibility::Hidden;
    fn pv_app(open: bool, hud: Option<(crate::hud_presets::HudPresetId, crate::title_screen::LaunchDoor)>) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).insert_resource(AbundanceJourneyEcho { panel_open: open, ..Default::default() }).init_resource::<PvTape>().add_systems(Startup, spawn_echo_panel).add_systems(Update, update_echo_visibility).add_systems(Last, pv_tape);
        if let Some((id, door)) = hud { app.add_plugins(crate::hud_presets::HudLayoutPlugin).insert_resource(crate::hud_presets::ActiveHudPreset { id: Some(id) }).insert_resource(door).init_resource::<crate::hex_travel::PlacesPlate>(); }
        pv_settle(app)
    }
    fn pv_open(app: &mut App, open: bool) { app.world_mut().resource_mut::<AbundanceJourneyEcho>().panel_open = open; }
    #[test] fn panel_vis_neq_1_pv1_journey_closed_steady_unmarked() { let mut app = pv_app(false, None); assert_eq!(pv_run(&mut app, 3), vec![(PH, false); 3], "PV1 journey closed steady hidden"); }
    #[test] fn panel_vis_neq_1_pv2_journey_open_close_once_each() {
        let mut app = pv_app(false, None); pv_open(&mut app, true);
        assert_eq!(pv_run(&mut app, 2), vec![(PV, true), (PV, false)], "PV2 journey opens: Visible once, then quiet");
        pv_open(&mut app, false);
        assert_eq!(pv_run(&mut app, 2), vec![(PH, true), (PH, false)], "PV2 journey closes: Hidden once, then quiet");
    }
    #[test] fn panel_vis_neq_1_pv3_journey_direct_hidden_restored_once() { let mut app = pv_app(true, None); pv_set(&mut app, PH); assert_eq!(pv_run(&mut app, 2), vec![(PV, true), (PV, false)], "PV3 journey direct Hidden write while open: restored once, then quiet"); }
    #[test] fn panel_vis_neq_1_pv4_journey_real_hud_layout() {
        let mut app = pv_app(true, Some((crate::hud_presets::HudPresetId::Classic, crate::title_screen::LaunchDoor::InYard)));
        assert_eq!(pv_run(&mut app, 2), vec![(PV, false); 2], "PV4 Classic InYard open: steady Visible, quiet (Push, never yields)");
        app.world_mut().resource_mut::<crate::hex_travel::PlacesPlate>().open = true;
        assert_eq!(pv_run(&mut app, 2), vec![(PH, true); 2], "PV4 Places open (R5): Hidden, changed every frame on main and branch alike");
        app.world_mut().resource_mut::<crate::hex_travel::PlacesPlate>().open = false;
        assert_eq!(pv_run(&mut app, 2), vec![(PV, true), (PV, false)], "PV4 Places closed: restored once, then quiet");
    }

    /// CARD SAVE-FIXTURE-5 — the journey blob as the playable-preview tag (11c577ef) wrote it loads through
    /// the boot system `load_journey_persist`, and the first frames leave the file byte-identical.
    #[test]
    fn save_fixture_5_playable_preview_journey_loads() {
        let raw = include_str!("../../tests/fixtures/save-preview/data/powrush_abundance_journey.json");
        let saved: serde_json::Value = serde_json::from_str(raw).unwrap();
        let scratch = ScratchDir::new("save-fixture-5");
        std::fs::write(journey_file(scratch.path()), raw).unwrap();
        with_user_dir(scratch.path(), || {
            let mut app = journey_app();
            for _ in 0..4 {
                app.update();
            }
            let echo = app.world().resource::<AbundanceJourneyEcho>();
            let kinds: Vec<_> = echo.lines.iter().map(|l| l.kind).collect();
            assert_eq!(kinds, vec![JourneyKind::PracticeSeal, JourneyKind::FlowOutward, JourneyKind::StewardReserve]);
            for (i, line) in echo.lines.iter().enumerate() {
                assert_eq!(saved["lines"][i]["text"].as_str(), Some(line.text.as_str()));
            }
            assert!(echo.last_practice_sealed && !echo.dirty);
            assert_eq!(echo.last_choices_seen, 2);
            let a = app.world().resource::<RbeAllocateChoice>();
            assert_eq!((a.flow_total, a.reserve_total, a.choices_made), (1.0, 1.0, 2));
            assert_eq!(std::fs::read_to_string(journey_file(scratch.path())).unwrap(), raw, "boot leaves the tag bytes as written");
            assert!(!journey_sibling(scratch.path(), ".bak").exists());
        });
    }

    /// JOURNEY-CLEAN-1 (G4): a line pushed twice in a row is one row; the shown rows are player text, each once.
    #[test]
    fn jc2_journey_rows_are_player_text_and_never_repeat() {
        let mut e = AbundanceJourneyEcho::default();
        e.push(JourneyKind::Note, "Swore the oath");
        e.push(JourneyKind::Note, "Swore the oath");
        assert_eq!(e.lines.len(), 1);
        for _ in 0..6 { e.lines.push(JourneyLine { text: "Mercy Transporter carried abundance · journey/os✓ journey/portable✓ lattice/os✓ lattice/portable✓".into(), kind: JourneyKind::Note }); }
        e.push(JourneyKind::Note, "Felled a tree");
        e.push(JourneyKind::Note, "Swore the oath");
        let shown: Vec<&str> = shown_lines(&e.lines).iter().map(|l| l.text.as_str()).collect();
        assert_eq!(shown, vec!["Swore the oath", "Felled a tree"], "newest first, sync rows off, repeats once");
        assert_eq!(e.lines.len(), 9, "old rows stay in the save; only the screen drops them");
    }

    fn thirty_lines() -> Vec<JourneyLine> {
        (0..30).map(|i| JourneyLine { text: format!("n{i}"), kind: JourneyKind::Note }).collect()
    }

    /// JOURNEY-CAP-1 (JC1): a push onto an over-full list lands back at the 24-line cap, newest last.
    #[test]
    fn jc1_push_onto_an_overfull_list_returns_to_the_cap() {
        let mut e = AbundanceJourneyEcho { lines: thirty_lines(), ..Default::default() };
        e.push(JourneyKind::Note, "new");
        assert_eq!(e.lines.len(), 24, "30 lines + 1 push is cut to the cap, not to 30");
        assert_eq!((e.lines[0].text.as_str(), e.lines[23].text.as_str()), ("n7", "new"));
    }

    /// JC2: a saved journey with more than 24 lines (another build, a hand edit) loads capped to its newest 24,
    /// and the next save writes 24.
    #[test]
    fn jc2_oversize_saved_journey_loads_capped_and_saves_capped() {
        let scratch = ScratchDir::new("jc2");
        let blob = JourneyPersistBlob { schema: "powrush_abundance_journey_v1".into(), lines: thirty_lines(), ..Default::default() };
        std::fs::write(journey_file(scratch.path()), serde_json::to_string_pretty(&blob).unwrap()).unwrap();
        with_user_dir(scratch.path(), || {
            let mut app = journey_app();
            for _ in 0..4 {
                app.update();
            }
            let echo = app.world().resource::<AbundanceJourneyEcho>();
            assert_eq!((echo.lines.len(), echo.lines[0].text.as_str(), echo.lines[23].text.as_str()), (24, "n6", "n29"));
            let saved: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(journey_file(scratch.path())).unwrap()).unwrap();
            assert_eq!(saved["lines"].as_array().unwrap().len(), 24, "the next save writes the capped list");
        });
    }

    /// LEAD-TESTS-2 (pins `jc2`). `jc2`'s "the next save writes 24" rests on `save_journey_persist` marking the journey dirty when
    /// `allocate.is_changed()`. One `update` (load, then the first save) writes the capped list; afterwards a change to the allocate
    /// totals alone, with no push and no load, is what writes again. Remove that `is_changed` line and this fails on the second step.
    #[test]
    fn lt2_the_capped_list_is_saved_because_allocate_changed() {
        let scratch = ScratchDir::new("lt2-jc2");
        let blob = JourneyPersistBlob { schema: "powrush_abundance_journey_v1".into(), lines: thirty_lines(), ..Default::default() };
        std::fs::write(journey_file(scratch.path()), serde_json::to_string_pretty(&blob).unwrap()).unwrap();
        with_user_dir(scratch.path(), || {
            let on_disk = || serde_json::from_str::<serde_json::Value>(&std::fs::read_to_string(journey_file(scratch.path())).unwrap()).unwrap();
            let mut app = journey_app();
            app.update();
            assert_eq!(on_disk()["lines"].as_array().unwrap().len(), 24, "the first frame after the load saves the capped list");
            app.world_mut().resource_mut::<RbeAllocateChoice>().flow_total = 7.5;
            app.update();
            assert_eq!(on_disk()["flow_total"].as_f64(), Some(7.5), "a change to the allocate totals alone writes the file again");
        });
    }

    /// JOURNAL-MINIMAP-LAYOUT-1. Logical rect (left, top, right, bottom) of one UI root.
    fn jml1_rect<M: Component>(app: &mut App) -> (f32, f32, f32, f32) {
        let w = app.world_mut();
        let e = w
            .query_filtered::<Entity, With<M>>()
            .single(w)
            .expect("one root");
        let n = app.world().get::<bevy::ui::ComputedNode>(e).expect("computed");
        let t = app
            .world()
            .get::<bevy::ui::UiGlobalTransform>(e)
            .expect("transform")
            .translation;
        let inv = n.inverse_scale_factor;
        let size = n.size() * inv;
        let c = t * inv;
        (
            c.x - size.x * 0.5,
            c.y - size.y * 0.5,
            c.x + size.x * 0.5,
            c.y + size.y * 0.5,
        )
    }

    fn jml1_app(preset: crate::hud_presets::HudPresetId) -> App {
        jml1_app_at(preset, 1280, 720)
    }

    /// JOURNAL-MINIMAP-LAYOUT-1 r2. Same app at a chosen window size. The
    /// primary window drives the preset layout's view width.
    fn jml1_app_at(preset: crate::hud_presets::HudPresetId, w: u32, h: u32) -> App {
        let mut app = App::new();
        app.set_error_handler(bevy::ecs::error::warn);
        app.insert_resource(crate::local_settings::LocalSettingsState {
            inner: shared::local_settings::LocalSettings::peace_defaults(),
            dirty: false,
        })
        .add_plugins((
            MinimalPlugins,
            bevy::asset::AssetPlugin::default(),
            bevy::input::InputPlugin,
            bevy::text::TextPlugin,
            bevy::ui::UiPlugin,
            crate::ui_font::UiFontPlugin,
            crate::hud_presets::HudLayoutPlugin,
        ))
        .add_systems(
            Startup,
            (
                crate::map_minimap::spawn_maps,
                crate::aim_assist::spawn_aim_ui,
                crate::hud_first_run::spawn_menu_chip,
            ),
        )
        .init_asset::<Image>()
        .init_asset::<TextureAtlasLayout>()
        .init_asset::<Mesh>()
        .init_asset::<StandardMaterial>()
        .insert_resource(AbundanceJourneyEcho {
            panel_open: true,
            ..default()
        })
        .add_systems(Startup, spawn_echo_panel);
        app.world_mut().spawn((
            Camera2d,
            bevy::ui::IsDefaultUiCamera,
            Camera {
                computed: bevy::camera::ComputedCameraValues {
                    target_info: Some(bevy::camera::RenderTargetInfo {
                        physical_size: UVec2::new(w, h),
                        scale_factor: 1.0,
                    }),
                    ..default()
                },
                ..default()
            },
        ));
        app.world_mut().spawn((
            bevy::window::Window {
                resolution: bevy::window::WindowResolution::new(w, h),
                ..default()
            },
            bevy::window::PrimaryWindow,
        ));
        app
        .insert_resource(crate::hud_presets::ActiveHudPreset { id: Some(preset) })
        .insert_resource(crate::title_screen::LaunchDoor::InYard);
        for _ in 0..4 {
            app.update();
        }
        app
    }

    /// JOURNAL-MINIMAP-LAYOUT-1. The open J Goals plate stays left of the minimap,
    /// and its left edge stays right of the Now card (right edge 436 at 1280).
    #[test]
    fn jml1_journal_clears_minimap_and_now_card_at_1280x720() {
        for preset in [
            crate::hud_presets::HudPresetId::Classic,
            crate::hud_presets::HudPresetId::Minimal,
        ] {
            let mut app = jml1_app(preset);
            let j = jml1_rect::<JourneyEchoRoot>(&mut app);
            let m = jml1_rect::<crate::map_minimap::MinimapRoot>(&mut app);
            assert!(
                j.2 < m.0,
                "{preset:?}: journal right {} must be left of minimap left {}",
                j.2,
                m.0
            );
            assert!(
                j.0 > 436.0,
                "{preset:?}: journal left {} must clear the Now card (right 436)",
                j.0
            );
            assert!((j.2 - j.0 - 360.0).abs() < 1.0, "{preset:?}: journal width kept");
        }
    }

    fn jml1_overlap(a: (f32, f32, f32, f32), b: (f32, f32, f32, f32)) -> bool {
        a.0 < b.2 && b.0 < a.2 && a.1 < b.3 && b.1 < a.3
    }

    /// JOURNAL-MINIMAP-LAYOUT-1 r2. The open J Goals plate clears the minimap,
    /// the left status slabs / Now card, and the aim pill, stays inside the
    /// window, and occupant_rect reports the rendered place and width.
    fn jml1_check(preset: crate::hud_presets::HudPresetId, w: u32, h: u32, left_hud_right: f32) {
        let mut app = jml1_app_at(preset, w, h);
        let j = jml1_rect::<JourneyEchoRoot>(&mut app);
        let m = jml1_rect::<crate::map_minimap::MinimapRoot>(&mut app);
        let a = jml1_rect::<crate::aim_assist::AimBadge>(&mut app);
        assert!(
            j.2 <= m.0,
            "{preset:?} {w}x{h}: journal right {} must be left of minimap left {}",
            j.2,
            m.0
        );
        assert!(
            j.0 >= left_hud_right,
            "{preset:?} {w}x{h}: journal left {} must clear the left HUD (right {left_hud_right})",
            j.0
        );
        assert!(
            !jml1_overlap(j, m),
            "{preset:?} {w}x{h}: journal {j:?} overlaps minimap {m:?}"
        );
        assert!(
            !jml1_overlap(j, a),
            "{preset:?} {w}x{h}: journal {j:?} overlaps aim pill {a:?}"
        );
        assert!(
            j.0 >= 0.0 && j.1 >= 0.0 && j.2 <= w as f32 && j.3 <= h as f32,
            "{preset:?} {w}x{h}: journal {j:?} must stay inside the window"
        );
        let layout = crate::hud_presets::preset(preset);
        let (anchor, occupant) = layout
            .anchors
            .iter()
            .find_map(|anchor| {
                anchor
                    .occupants
                    .iter()
                    .find(|occupant| occupant.id == crate::hud_anchor_registry::ID_JOURNEY)
                    .map(|occupant| (anchor, occupant))
            })
            .expect("journey occupant");
        let o = crate::hud_presets::occupant_rect(
            anchor,
            occupant,
            crate::hud_presets::HudHeightModel::B,
            w as f32,
            h as f32,
        );
        assert!(
            (o.x0 as f32 - j.0).abs() < 1.0
                && (o.x1 as f32 - j.2).abs() < 1.0
                && (o.y0 as f32 - j.1).abs() < 1.0,
            "{preset:?} {w}x{h}: occupant_rect {o:?} must match rendered journal {j:?}"
        );
    }

    /// JOURNAL-MINIMAP-LAYOUT-1 r2. Classic and Minimal at 1280x720 and
    /// 1024x640, plus widths between where Minimal used to overlap.
    #[test]
    fn jml1_journal_clears_minimap_now_card_and_aim_pill_at_both_windows() {
        use crate::hud_presets::HudPresetId;
        for (w, h) in [(1280, 720), (1024, 640), (1100, 720), (1150, 720)] {
            // Classic left status slabs reach right 536; the Now card ends at 436.
            jml1_check(HudPresetId::Classic, w, h, 436.0);
            jml1_check(HudPresetId::Classic, w, h, 536.0);
            // Minimal EDGE_STATUS slabs reach right 536.
            jml1_check(HudPresetId::Minimal, w, h, 536.0);
        }
    }

    /// JOURNAL-MINIMAP-LAYOUT-1. The aim pill starts below the minimap bottom,
    /// and [Tab] Menu starts below the aim pill.
    #[test]
    fn jml1_aim_pill_and_menu_clear_minimap_bottom_at_1280x720() {
        let mut app = jml1_app(crate::hud_presets::HudPresetId::Classic);
        let m = jml1_rect::<crate::map_minimap::MinimapRoot>(&mut app);
        let a = jml1_rect::<crate::aim_assist::AimBadge>(&mut app);
        let menu = jml1_rect::<crate::hud_first_run::SystemMenuChip>(&mut app);
        assert!(
            a.1 > m.3,
            "aim pill top {} must be below minimap bottom {}",
            a.1,
            m.3
        );
        assert!(
            menu.1 > a.3,
            "menu top {} must be below aim pill bottom {}",
            menu.1,
            a.3
        );
    }
}

/// GOALS-BOOK-1 tests.
#[cfg(test)]
mod goals_tests {
    use super::*;
    use bevy::input::gamepad::GamepadButton;
    use crate::first_session_guidance::GuidanceObjective;

    fn toggle_app() -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).init_resource::<ButtonInput<KeyCode>>().init_resource::<AbundanceJourneyEcho>().add_systems(Update, toggle_echo_panel);
        let pad = app.world_mut().spawn(Gamepad::default()).id();
        (app, pad)
    }
    fn open(app: &App) -> bool { app.world().resource::<AbundanceJourneyEcho>().panel_open }

    /// GB11 — J opens and closes the plate; the right stick press does the same on a pad; other pad buttons and keys do not.
    #[test]
    fn gb11_j_and_the_right_stick_open_the_list() {
        let (mut app, pad) = toggle_app();
        app.update();
        assert!(!open(&app));
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::KeyJ);
        app.update();
        assert!(open(&app), "J opens");
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().clear();
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().release(KeyCode::KeyJ);
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().clear();
        app.world_mut().get_mut::<Gamepad>(pad).unwrap().digital_mut().press(GamepadButton::RightThumb);
        app.update();
        assert!(!open(&app), "the right stick press closes it");
        app.world_mut().get_mut::<Gamepad>(pad).unwrap().digital_mut().clear();
        app.world_mut().get_mut::<Gamepad>(pad).unwrap().digital_mut().release(GamepadButton::RightThumb);
        app.world_mut().get_mut::<Gamepad>(pad).unwrap().digital_mut().clear();
        app.world_mut().get_mut::<Gamepad>(pad).unwrap().digital_mut().press(GamepadButton::RightThumb);
        app.update();
        assert!(open(&app), "and opens it");
    }

    #[test]
    fn gb12_no_other_pad_button_or_key_opens_it() {
        for b in [GamepadButton::South, GamepadButton::East, GamepadButton::West, GamepadButton::North, GamepadButton::Start, GamepadButton::Select,
                  GamepadButton::LeftThumb, GamepadButton::LeftTrigger, GamepadButton::RightTrigger, GamepadButton::DPadUp, GamepadButton::DPadDown] {
            let (mut app, pad) = toggle_app();
            app.world_mut().get_mut::<Gamepad>(pad).unwrap().digital_mut().press(b);
            app.update();
            assert!(!open(&app), "{b:?}");
        }
        let (mut app, _) = toggle_app();
        for k in [KeyCode::KeyM, KeyCode::KeyH, KeyCode::KeyL, KeyCode::Tab] { app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(k); }
        app.update();
        assert!(!open(&app));
    }

    fn body_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(AbundanceJourneyEcho { panel_open: true, ..default() })
            .init_resource::<FirstSessionGuidance>()
            .init_resource::<HourSacred>()
            .init_resource::<WellswornState>()
            .init_resource::<AreaDifficulty>()
            .insert_resource(HexTravelState { current: PlaceId::Sanctuary })
            .add_systems(Update, update_goals_body);
        app.world_mut().spawn((Text::new(""), GoalsBookBody));
        app
    }
    fn goals_now(app: &mut App) -> String {
        app.update();
        app.world_mut().query_filtered::<&Text, With<GoalsBookBody>>().single(app.world()).unwrap().0.clone()
    }

    /// GB13 — the plate's goals come from the live game state: the guidance step, the book, the oath rank, the Heartwood clears and the tree.
    #[test]
    fn gb13_the_plate_reads_live_state() {
        let mut app = body_app();
        let text = goals_now(&mut app);
        assert!(text.contains("• Tend a glow") && text.contains("Gives: What you tend goes into your inventory"), "{text}");
        assert!(text.contains("• Draw from the Verdant well") && !text.contains("Prowler"), "{text}");
        app.world_mut().resource_mut::<FirstSessionGuidance>().objective = GuidanceObjective::PlantHouse;
        assert!(goals_now(&mut app).contains("• Plant a House stake"));
        {
            let mut h = app.world_mut().resource_mut::<HourSacred>();
            h.complete = true; h.hour_three_complete = true;
        }
        app.world_mut().resource_mut::<FirstSessionGuidance>().objective = GuidanceObjective::FreeExploration;
        let text = goals_now(&mut app);
        assert!(text.contains("• Defeat the Heartwood Prowler") && text.contains("(done) The first hours: the book is yours"), "{text}");
        app.world_mut().resource_mut::<AreaDifficulty>().clears[slot(PlaceId::Heartwood)] = 1;
        app.world_mut().resource_mut::<WellswornState>().rank = Some(crate::wellsworn::WellswornRank::Sworn);
        let text = goals_now(&mut app);
        assert!(text.starts_with("No goals waiting") && text.contains("(done) Defeated the Heartwood Prowler") && text.contains("(done) Swore the Wellsworn oath"), "{text}");
        app.insert_resource(WoodView { unit: 0, standing: true });
        app.world_mut().resource_mut::<WellswornState>().rank = None;
        assert!(goals_now(&mut app).contains("• Chop your tree for wood"));
    }

    /// GB14 — the goals text is only rebuilt while the plate is open; closed, nothing runs.
    #[test]
    fn gb14_closed_plate_does_no_work() {
        let mut app = body_app();
        app.world_mut().resource_mut::<AbundanceJourneyEcho>().panel_open = false;
        assert_eq!(goals_now(&mut app), "");
    }

    /// GB15 — the plate is one surface: same slab, heading says goals, footer names both ways to close it.
    #[test]
    fn gb15_the_plate_heading_and_footer() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins).add_systems(Startup, spawn_echo_panel);
        app.update();
        let texts: Vec<String> = app.world_mut().query::<&Text>().iter(app.world()).map(|t| t.0.clone()).collect();
        assert!(texts.iter().any(|t| t == JOURNEY_HEADING), "{texts:?}");
        assert!(texts.iter().any(|t| t.starts_with("J or right stick to close")), "{texts:?}");
        assert!(texts.iter().any(|t| t.contains("Tend") && t.contains("Gives:")), "the goals show before any state is read");
        assert_eq!(app.world_mut().query::<&JourneyEchoRoot>().iter(app.world()).count(), 1);
        assert_eq!(app.world_mut().query::<&HudSlab>().iter(app.world()).count(), 1, "no second slab");
        assert_eq!(include_str!("lib.rs").matches("pub mod goals_book;").count(), 1);
    }
}
