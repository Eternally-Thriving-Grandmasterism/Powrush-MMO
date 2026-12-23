//! UI-MODAL-ESC-1 — one modal panel at a time, and one Esc press closes only
//! the panel that is open.
//!
//! Playtest-Judge 92-94 findings #4 and #5: Inventory stayed visible under the
//! World Map, the Codex and the pause plate, and Esc after Warden Vance's
//! dialogue opened the pause plate instead of only closing the dialogue.
//!
//! - `modal_escape` (Update, before the pause toggle) closes Inventory, the
//!   NPC dialogue, or any other modal left open on Esc and consumes that press,
//!   so the pause plate never opens on the same frame. With nothing open the
//!   press is left alone and the pause toggle opens or closes pause as before.
//! - `modal_exclusivity` (PostUpdate, after every key and click handler) closes
//!   every other modal whenever one modal opens, so panels never stack. HUD
//!   chips, the action bar and the minimap are untouched.

use bevy::prelude::*;

use crate::codex_bestiary::CodexState;
use crate::endgame_loop::EndgameState;
use crate::guild_command_deck::CommandDeckState;
use crate::guild_group::GroupState;
use crate::human_inventory::HumanInventory;
use crate::keybind_remap::KeybindPanel;
use crate::map_minimap::MapState;
use crate::salvage::SalvageConfirmState;
use crate::starting_quests::StartingQuestState;
use crate::title_screen::{esc_yard_pause, HouseLabel, LaunchDoor};
use crate::world_stream_lod::WorldStreamLodState;

/// The modal panels and overlays that share one slot on screen.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Modal {
    Inventory,
    WorldMap,
    Codex,
    Group,
    CommandDeck,
    WarEndgame,
    HorizonSurvey,
    Dialogue,
    Keybinds,
    Pause,
}

pub const MODALS: [Modal; 10] = [
    Modal::Inventory,
    Modal::WorldMap,
    Modal::Codex,
    Modal::Group,
    Modal::CommandDeck,
    Modal::WarEndgame,
    Modal::HorizonSurvey,
    Modal::Dialogue,
    Modal::Keybinds,
    Modal::Pause,
];

#[derive(bevy::ecs::system::SystemParam)]
pub struct ModalPanels<'w> {
    inventory: Option<ResMut<'w, HumanInventory>>,
    map: Option<ResMut<'w, MapState>>,
    codex: Option<ResMut<'w, CodexState>>,
    group: Option<ResMut<'w, GroupState>>,
    deck: Option<ResMut<'w, CommandDeckState>>,
    endgame: Option<ResMut<'w, EndgameState>>,
    survey: Option<ResMut<'w, WorldStreamLodState>>,
    quests: Option<ResMut<'w, StartingQuestState>>,
    keybinds: Option<ResMut<'w, KeybindPanel>>,
    label: Option<ResMut<'w, HouseLabel>>,
}

impl ModalPanels<'_> {
    pub fn is_open(&self, m: Modal) -> bool {
        match m {
            Modal::Inventory => self.inventory.as_deref().is_some_and(|i| i.open),
            Modal::WorldMap => self.map.as_deref().is_some_and(|s| s.world_open),
            Modal::Codex => self.codex.as_deref().is_some_and(|s| s.open),
            Modal::Group => self.group.as_deref().is_some_and(|s| s.open),
            Modal::CommandDeck => self.deck.as_deref().is_some_and(|s| s.open),
            Modal::WarEndgame => self.endgame.as_deref().is_some_and(|s| s.open),
            Modal::HorizonSurvey => self.survey.as_deref().is_some_and(|s| s.open),
            Modal::Dialogue => self.quests.as_deref().is_some_and(|q| q.dialogue_open),
            Modal::Keybinds => self.keybinds.as_deref().is_some_and(|k| k.open),
            Modal::Pause => self.label.as_deref().is_some_and(|l| l.settings_open),
        }
    }

    fn set_open(&mut self, m: Modal, open: bool) {
        match m {
            Modal::Inventory => {
                if let Some(i) = self.inventory.as_deref_mut() {
                    i.open = open;
                }
            }
            Modal::WorldMap => {
                if let Some(s) = self.map.as_deref_mut() {
                    s.world_open = open;
                }
            }
            Modal::Codex => {
                if let Some(s) = self.codex.as_deref_mut() {
                    s.open = open;
                }
            }
            Modal::Group => {
                if let Some(s) = self.group.as_deref_mut() {
                    s.open = open;
                }
            }
            Modal::CommandDeck => {
                if let Some(s) = self.deck.as_deref_mut() {
                    s.open = open;
                }
            }
            Modal::WarEndgame => {
                if let Some(s) = self.endgame.as_deref_mut() {
                    s.open = open;
                }
            }
            Modal::HorizonSurvey => {
                if let Some(s) = self.survey.as_deref_mut() {
                    s.open = open;
                }
            }
            Modal::Dialogue => {
                if let Some(q) = self.quests.as_deref_mut() {
                    q.dialogue_open = open;
                }
            }
            Modal::Keybinds => {
                if let Some(k) = self.keybinds.as_deref_mut() {
                    if k.open && !open {
                        k.capture = crate::keybind_remap::CaptureState::Idle;
                    }
                    k.open = open;
                }
            }
            Modal::Pause => {
                if let Some(l) = self.label.as_deref_mut() {
                    l.settings_open = open;
                }
            }
        }
    }

    pub fn open_set(&self) -> [bool; 10] {
        MODALS.map(|m| self.is_open(m))
    }

    /// Closes every modal except `keep`.
    pub fn close_all_except(&mut self, keep: Option<Modal>) {
        for m in MODALS {
            if Some(m) != keep && self.is_open(m) {
                self.set_open(m, false);
            }
        }
    }
}

/// Open / closed state of each modal at the end of the previous frame's pass.
#[derive(Resource, Debug, Default)]
pub struct ModalMemory {
    prev: [bool; 10],
    primed: bool,
}

/// Esc closes the open modal (Inventory, NPC dialogue, or any panel whose own
/// handler did not already take the press) and consumes it, so the pause plate
/// does not open on the same press. Pause itself keeps its own Esc toggle.
pub(crate) fn modal_escape(
    kb: Option<ResMut<ButtonInput<KeyCode>>>,
    door: Option<Res<LaunchDoor>>,
    salvage: Option<Res<SalvageConfirmState>>,
    salvage_esc: Option<Res<SalvageEscAnswered>>,
    mut panels: ModalPanels,
) {
    let Some(mut kb) = kb else {
        return;
    };
    if !kb.just_pressed(KeyCode::Escape) {
        return;
    }
    if door.is_some_and(|d| *d != LaunchDoor::InYard) {
        return;
    }
    // A salvage confirmation inside Inventory answers Esc itself. If the
    // salvage handler already cancelled it on this press, it leaves a mark.
    if salvage_esc.as_deref().is_some_and(|m| m.0) {
        // The salvage prompt took this Esc: consume it so pause does not open.
        kb.reset(KeyCode::Escape);
        return;
    }
    if panels.is_open(Modal::Inventory) && salvage.as_deref().is_some_and(|s| s.is_open()) {
        return;
    }
    let closable = MODALS
        .iter()
        .any(|m| *m != Modal::Pause && panels.is_open(*m));
    if !closable {
        return;
    }
    for m in MODALS {
        if m != Modal::Pause && panels.is_open(m) {
            panels.set_open(m, false);
        }
    }
    kb.reset(KeyCode::Escape);
}

/// Pure rule: given last frame's open flags and this frame's, return the modal
/// that should stay open alone, if a modal opened this frame.
pub fn newly_opened(prev: &[bool; 10], now: &[bool; 10]) -> Option<Modal> {
    // Pause wins ties: a pause plate opened by a menu button is never hidden
    // under a panel. Otherwise later entries win if several open on one frame.
    let pause = MODALS.iter().position(|x| *x == Modal::Pause).unwrap_or(0);
    if now[pause] && !prev[pause] {
        return Some(Modal::Pause);
    }
    let order = [
        Modal::Dialogue,
        Modal::Inventory,
        Modal::WorldMap,
        Modal::Codex,
        Modal::Group,
        Modal::CommandDeck,
        Modal::WarEndgame,
        Modal::HorizonSurvey,
        Modal::Keybinds,
    ];
    let mut pick = None;
    for m in order {
        let i = MODALS.iter().position(|x| *x == m).unwrap_or(0);
        if now[i] && !prev[i] {
            pick = Some(m);
        }
    }
    pick
}

/// Whenever one modal opens, close every other open modal.
fn modal_exclusivity(mut panels: ModalPanels, mut memory: ResMut<ModalMemory>) {
    let now = panels.open_set();
    if memory.primed {
        if let Some(keep) = newly_opened(&memory.prev, &now) {
            panels.close_all_except(Some(keep));
        } else {
            // Nothing opened: if older paths left several panels stacked and one
            // of them is a modal, keep the latest in MODALS order.
            let open: Vec<Modal> = MODALS
                .iter()
                .copied()
                .filter(|m| panels.is_open(*m))
                .collect();
            if open.len() > 1 {
                panels.close_all_except(open.last().copied());
            }
        }
    }
    memory.prev = panels.open_set();
    memory.primed = true;
}

/// CREATOR-PLAYER-POLISH-1: set when `salvage_when_open` cancels a salvage
/// confirmation with Esc, so `modal_escape` leaves Inventory open on that press
/// whichever of the two runs first.
#[derive(Resource, Debug, Default)]
pub struct SalvageEscAnswered(pub bool);

fn clear_salvage_esc_mark(mark: Option<ResMut<SalvageEscAnswered>>) {
    if let Some(mut m) = mark {
        if m.0 {
            m.0 = false;
        }
    }
}

pub struct UiModalEscPlugin;

impl Plugin for UiModalEscPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ModalMemory>()
            .init_resource::<SalvageEscAnswered>()
            .add_systems(
                Update,
                modal_escape
                    .before(esc_yard_pause)
                    .after(crate::human_inventory::salvage_when_open),
            )
            .add_systems(Last, clear_salvage_esc_mark)
            .add_systems(PostUpdate, modal_exclusivity);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::input::keyboard::{Key, KeyboardInput};
    use bevy::input::ButtonState;

    fn harness() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins((bevy::input::InputPlugin, crate::input::InputPlugin))
            .add_plugins((
                crate::keybind_remap::KeybindRemapPlugin,
                crate::map_minimap::MapMinimapPlugin,
                crate::codex_bestiary::CodexBestiaryPlugin,
                crate::guild_group::GuildGroupPlugin,
                crate::guild_command_deck::GuildCommandDeckPlugin,
                crate::endgame_loop::EndgameLoopPlugin,
                crate::world_stream_lod::WorldStreamLodPlugin,
                crate::human_inventory::HumanInventoryPlugin,
                UiModalEscPlugin,
            ))
            .insert_resource(crate::local_settings::LocalSettingsState {
                inner: shared::local_settings::LocalSettings::peace_defaults(),
                dirty: false,
            })
            .init_resource::<crate::player_lineage::PlayerLineage>()
            .init_resource::<crate::human_presence::SoftPresence>()
            .init_resource::<crate::first_harvest_epiphany::FirstHarvestEpiphany>()
            .init_resource::<crate::human_soft_panels::HumanSoftPanels>()
            .init_resource::<crate::rbe_allocate_choice::RbeAllocateChoice>()
            .init_resource::<crate::harvest_feel::SoftRbePool>()
            .init_resource::<crate::loot_drops::FoundFinds>()
            .insert_resource(crate::lived_hour_bind::LivedHourBind::default())
            .init_resource::<StartingQuestState>()
            .init_resource::<HouseLabel>()
            .init_resource::<SalvageConfirmState>()
            .insert_resource(LaunchDoor::InYard)
            .insert_resource(crate::input::PlayerInput::default())
            .init_resource::<crate::title_screen::PeaceRebindState>()
            // The yard pause toggle, on the same Esc press.
            .add_systems(
                Update,
                (|kb: Res<ButtonInput<KeyCode>>,
                  door: Res<LaunchDoor>,
                  mut label: ResMut<HouseLabel>| {
                    if kb.just_pressed(KeyCode::Escape) {
                        crate::title_screen::apply_yard_pause_press(*door, &mut label, None);
                    }
                })
                .in_set(PauseProbe),
            )
            .configure_sets(Update, PauseProbe.after(modal_escape));
        app.update();
        app.update();
        app
    }

    #[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
    struct PauseProbe;

    fn press_key(app: &mut App, key_code: KeyCode) {
        for state in [ButtonState::Pressed, ButtonState::Released] {
            app.world_mut().write_message(KeyboardInput {
                key_code,
                logical_key: Key::Unidentified(bevy::input::keyboard::NativeKey::Unidentified),
                state,
                text: None,
                repeat: false,
                window: Entity::PLACEHOLDER,
            });
            app.update();
        }
    }

    fn set_open(app: &mut App, m: Modal, open: bool) {
        let w = app.world_mut();
        match m {
            Modal::Inventory => w.resource_mut::<HumanInventory>().open = open,
            Modal::WorldMap => w.resource_mut::<MapState>().world_open = open,
            Modal::Codex => w.resource_mut::<CodexState>().open = open,
            Modal::Group => w.resource_mut::<GroupState>().open = open,
            Modal::CommandDeck => w.resource_mut::<CommandDeckState>().open = open,
            Modal::WarEndgame => w.resource_mut::<EndgameState>().open = open,
            Modal::HorizonSurvey => w.resource_mut::<WorldStreamLodState>().open = open,
            Modal::Dialogue => w.resource_mut::<StartingQuestState>().dialogue_open = open,
            Modal::Keybinds => w.resource_mut::<KeybindPanel>().open = open,
            Modal::Pause => w.resource_mut::<HouseLabel>().settings_open = open,
        }
    }

    fn open_list(app: &App) -> Vec<Modal> {
        let w = app.world();
        MODALS
            .iter()
            .copied()
            .filter(|m| match m {
                Modal::Inventory => w.resource::<HumanInventory>().open,
                Modal::WorldMap => w.resource::<MapState>().world_open,
                Modal::Codex => w.resource::<CodexState>().open,
                Modal::Group => w.resource::<GroupState>().open,
                Modal::CommandDeck => w.resource::<CommandDeckState>().open,
                Modal::WarEndgame => w.resource::<EndgameState>().open,
                Modal::HorizonSurvey => w.resource::<WorldStreamLodState>().open,
                Modal::Dialogue => w.resource::<StartingQuestState>().dialogue_open,
                Modal::Keybinds => w.resource::<KeybindPanel>().open,
                Modal::Pause => w.resource::<HouseLabel>().settings_open,
            })
            .collect()
    }

    fn key_for(m: Modal) -> Option<KeyCode> {
        match m {
            Modal::Inventory => Some(crate::soft_play_bindings::INVENTORY),
            Modal::WorldMap => Some(crate::map_minimap::MAP_KEY),
            Modal::Codex => Some(crate::codex_bestiary::CODEX_KEY),
            Modal::Group => Some(crate::guild_group::GROUP_KEY),
            Modal::WarEndgame => Some(crate::endgame_loop::ENDGAME_KEY),
            Modal::HorizonSurvey => Some(crate::world_stream_lod::WORLD_LOD_KEY),
            Modal::Pause => Some(KeyCode::Escape),
            _ => None,
        }
    }

    #[test]
    fn ume1_opening_any_panel_closes_inventory_and_every_other_modal() {
        for opener in [
            Modal::WorldMap,
            Modal::Codex,
            Modal::Group,
            Modal::WarEndgame,
            Modal::HorizonSurvey,
            Modal::Pause,
        ] {
            let mut app = harness();
            // Inventory plus one more stale modal are open.
            set_open(&mut app, Modal::Inventory, true);
            app.update();
            if opener == Modal::Pause {
                // Esc over Inventory closes Inventory only; the pause plate is
                // opened here the way a menu button opens it.
                set_open(&mut app, Modal::Pause, true);
                app.update();
            } else {
                press_key(&mut app, key_for(opener).unwrap());
            }
            assert_eq!(
                open_list(&app),
                vec![opener],
                "opening {opener:?} over Inventory"
            );
        }
        // Command Deck opens from its key only once earned; open it directly.
        let mut app = harness();
        set_open(&mut app, Modal::Inventory, true);
        set_open(&mut app, Modal::Codex, true);
        app.update();
        set_open(&mut app, Modal::CommandDeck, true);
        app.update();
        assert_eq!(open_list(&app), vec![Modal::CommandDeck]);
    }

    #[test]
    fn ume1_inventory_key_closes_other_open_panels() {
        for other in [
            Modal::WorldMap,
            Modal::Codex,
            Modal::Group,
            Modal::WarEndgame,
            Modal::HorizonSurvey,
            Modal::Dialogue,
        ] {
            let mut app = harness();
            set_open(&mut app, other, true);
            app.update();
            press_key(&mut app, crate::soft_play_bindings::INVENTORY);
            assert_eq!(open_list(&app), vec![Modal::Inventory], "I over {other:?}");
        }
    }

    #[test]
    fn ume1_dialogue_opening_closes_panels_and_panels_close_dialogue() {
        let mut app = harness();
        set_open(&mut app, Modal::Inventory, true);
        app.update();
        set_open(&mut app, Modal::Dialogue, true);
        app.update();
        assert_eq!(open_list(&app), vec![Modal::Dialogue]);
        press_key(&mut app, crate::map_minimap::MAP_KEY);
        assert_eq!(open_list(&app), vec![Modal::WorldMap]);
    }

    #[test]
    fn ume1_esc_closes_dialogue_and_each_modal_without_opening_pause() {
        for m in [
            Modal::Inventory,
            Modal::WorldMap,
            Modal::Codex,
            Modal::Group,
            Modal::WarEndgame,
            Modal::HorizonSurvey,
            Modal::Dialogue,
        ] {
            let mut app = harness();
            set_open(&mut app, m, true);
            app.update();
            press_key(&mut app, KeyCode::Escape);
            assert_eq!(
                open_list(&app),
                Vec::<Modal>::new(),
                "Esc closes {m:?}, no pause"
            );
            // The next Esc, with nothing open, opens pause.
            press_key(&mut app, KeyCode::Escape);
            assert_eq!(
                open_list(&app),
                vec![Modal::Pause],
                "Esc opens pause after {m:?}"
            );
            // Esc while pause is open closes pause.
            press_key(&mut app, KeyCode::Escape);
            assert_eq!(open_list(&app), Vec::<Modal>::new(), "Esc closes pause");
        }
    }

    #[test]
    fn ume1_newly_opened_rule() {
        let none = [false; 10];
        assert_eq!(newly_opened(&none, &none), None);
        let mut now = none;
        now[0] = true;
        assert_eq!(newly_opened(&none, &now), Some(Modal::Inventory));
        let mut later = now;
        later[1] = true;
        assert_eq!(newly_opened(&now, &later), Some(Modal::WorldMap));
        // Closing is not opening.
        assert_eq!(newly_opened(&later, &now), None);
    }

    fn texts_of(app: &mut App) -> Vec<String> {
        let w = app.world_mut();
        let mut q = w.query::<&Text>();
        q.iter(w).map(|t| t.0.clone()).collect()
    }

    #[test]
    fn ume1_horizon_survey_panel_copy_is_canon_in_world() {
        let copy = crate::world_stream_lod::survey_panel_copy();
        let joined = copy.join("\n");
        for bad in [
            "Hysteresis",
            "hysteresis",
            "Detail Budget",
            "Active Chunks",
            "World Streaming",
            "LOD",
            "Chunk (",
            "Streaming",
            "Culled",
            "Biome-Logical",
        ] {
            assert!(
                !joined.contains(bad),
                "dev telemetry {bad:?} in survey copy"
            );
        }
        assert!(joined.contains("Horizon & Region Survey"));
        assert!(joined.contains("Vista Detail"));
        assert!(joined.contains("Verdant Heartwood Horizon"));
        assert!(joined.contains("The Threshold Horizon"));
        assert!(joined.contains("Crystal Spires Horizon"));
    }

    #[test]
    fn ume1_group_charter_copy_is_in_world() {
        let line = crate::guild_group::CHARTER_STYLE_LINE;
        assert!(!line.to_lowercase().contains("role-play"));
        assert!(!line.to_lowercase().contains("role play"));
        assert!(!line.contains("one group system"));
        for style in ["Guild", "Corporation", "Clan", "Gang"] {
            assert!(line.contains(style), "{style} named in charter line");
        }
        let _ = texts_of;
    }

    // --- CREATOR-PLAYER-POLISH-1: Clerk's Merge 97 follow-ups -----------------------------

    #[test]
    fn cpp1_esc_on_salvage_confirmation_keeps_inventory_open() {
        for stage in 0..2 {
            let mut app = harness();
            set_open(&mut app, Modal::Inventory, true);
            app.update();
            // The staged +1 / +2 drop must be owned, or the prompt auto-cancels.
            {
                let w = app.world_mut();
                if w.get_resource::<crate::loot_plus::LootPlusState>()
                    .is_none()
                {
                    w.init_resource::<crate::loot_plus::LootPlusState>();
                }
                let mut plus = w.resource_mut::<crate::loot_plus::LootPlusState>();
                plus.plus1_drops = 1;
                plus.plus2_drops = 1;
            }
            app.world_mut().resource_mut::<SalvageConfirmState>().stage = if stage == 0 {
                crate::salvage::SalvagePromptStage::Step1(crate::salvage::SalvageTarget::PlusDrop(
                    1,
                ))
            } else {
                crate::salvage::SalvagePromptStage::Step2HighQuality(
                    crate::salvage::SalvageTarget::PlusDrop(2),
                )
            };
            app.update();
            press_key(&mut app, KeyCode::Escape);
            assert!(
                !app.world().resource::<SalvageConfirmState>().is_open(),
                "stage {stage}: Esc cancels the salvage confirmation"
            );
            assert_eq!(
                open_list(&app),
                vec![Modal::Inventory],
                "stage {stage}: Esc on the salvage prompt never also closes Inventory"
            );
            assert!(
                !app.world()
                    .resource::<crate::ui_modal_esc::SalvageEscAnswered>()
                    .0,
                "stage {stage}: the mark is cleared at the end of the frame"
            );
            // The next Esc, with no prompt, closes Inventory as before.
            press_key(&mut app, KeyCode::Escape);
            assert_eq!(open_list(&app), Vec::<Modal>::new());
        }
    }

    /// WAH1-6: opening WorldMap, Codex, Group, CommandDeck, WarEndgame, or HorizonSurvey
    /// while Keybinds (O) is open replaces Keybinds cleanly and never stacks.
    #[test]
    fn wah1_panels_replace_keybinds_and_never_stack() {
        let mut app = harness();
        for (key, panel) in [
            (crate::map_minimap::MAP_KEY, Modal::WorldMap),
            (crate::codex_bestiary::CODEX_KEY, Modal::Codex),
            (crate::guild_group::GROUP_KEY, Modal::Group),
            (crate::endgame_loop::ENDGAME_KEY, Modal::WarEndgame),
        ] {
            press_key(&mut app, crate::keybind_remap::TOGGLE_DEFAULT);
            assert_eq!(open_list(&app), vec![Modal::Keybinds]);

            press_key(&mut app, key);
            assert_eq!(
                open_list(&app),
                vec![panel],
                "{panel:?} must replace Keybinds on keypress and never stack"
            );

            press_key(&mut app, KeyCode::Escape);
            assert_eq!(open_list(&app), Vec::<Modal>::new());
        }
        // CommandDeck and HorizonSurvey also replace Keybinds when opened.
        for panel in [Modal::CommandDeck, Modal::HorizonSurvey] {
            set_open(&mut app, Modal::Keybinds, true);
            app.update();
            set_open(&mut app, panel, true);
            app.update();
            assert_eq!(open_list(&app), vec![panel]);
            set_open(&mut app, panel, false);
            app.update();
        }
    }

    #[test]
    fn cpp1_keybinds_is_exclusive_and_closes_on_esc() {
        // Inventory open, then O: Keybinds opens and Inventory closes.
        let mut app = harness();
        set_open(&mut app, Modal::Inventory, true);
        app.update();
        press_key(&mut app, crate::keybind_remap::TOGGLE_DEFAULT);
        assert_eq!(open_list(&app), vec![Modal::Keybinds], "O over Inventory");
        // Esc closes Keybinds without opening pause.
        press_key(&mut app, KeyCode::Escape);
        assert_eq!(open_list(&app), Vec::<Modal>::new(), "Esc closes Keybinds");

        // Keybinds open, then I: Inventory opens and Keybinds closes.
        let mut app = harness();
        press_key(&mut app, crate::keybind_remap::TOGGLE_DEFAULT);
        assert_eq!(open_list(&app), vec![Modal::Keybinds]);
        press_key(&mut app, crate::soft_play_bindings::INVENTORY);
        assert_eq!(open_list(&app), vec![Modal::Inventory], "I over Keybinds");

        // Keybinds open, then the World Map: only the World Map stays.
        let mut app = harness();
        press_key(&mut app, crate::keybind_remap::TOGGLE_DEFAULT);
        press_key(&mut app, crate::map_minimap::MAP_KEY);
        // WORLD-ART-HERO-1: World Map replaces idle Keybinds and never stacks.
        assert_eq!(
            open_list(&app),
            vec![Modal::WorldMap],
            "Y replaces Keybinds"
        );

        // Keybinds opened directly over the Codex leaves only Keybinds.
        let mut app = harness();
        set_open(&mut app, Modal::Codex, true);
        app.update();
        set_open(&mut app, Modal::Keybinds, true);
        app.update();
        assert_eq!(open_list(&app), vec![Modal::Keybinds]);
    }

    #[test]
    fn cpp1_newly_opened_pause_wins_same_frame_ties() {
        let none = [false; 10];
        let idx = |m: Modal| MODALS.iter().position(|x| *x == m).unwrap();
        for other in MODALS.iter().copied().filter(|m| *m != Modal::Pause) {
            let mut now = none;
            now[idx(Modal::Pause)] = true;
            now[idx(other)] = true;
            assert_eq!(
                newly_opened(&none, &now),
                Some(Modal::Pause),
                "Pause opened on the same frame as {other:?}"
            );
        }
        // Without Pause, later entries still win.
        let mut a = none;
        a[idx(Modal::Inventory)] = true;
        let mut b = a;
        b[idx(Modal::WorldMap)] = true;
        assert_eq!(newly_opened(&a, &b), Some(Modal::WorldMap));
    }
}
