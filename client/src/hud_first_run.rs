//! HUD-FIRST-RUN-POLISH-1: right-rail system shortcuts use progressive disclosure.
//!
//! A fresh save shows one collapsed `[Tab] Menu` chip under the `[X] Codex` and
//! Aim chips instead of the three system chips (`['] Group`, `[\] Command`,
//! `[=] War & Endgame`). Each system chip joins the menu only once its system is
//! usable: Group once the player has founded a group, Command once the Command
//! Deck is commissioned (earned, not granted, Sherif t3424u), and War & Endgame
//! once Sanctuary Muster is complete or the player reaches Level 2.
//!
//! Hovering or clicking the collapsed chip, or pressing Tab while no panel is
//! open, fans the revealed chips out under it; they fold away again after about
//! 3 s idle. The hotkeys `' `, `\` and `=` keep working directly.
//!
//! Pause menu > HUD > "System shortcuts · Auto / Always / Never":
//! Auto (default) is the menu above, Always shows all three chips as before,
//! Never hides the chips and the menu chip.

#[cfg(test)]
use bevy::input::keyboard::Key;
#[cfg(test)]
use bevy::input::keyboard::KeyboardInput;
#[cfg(test)]
use bevy::input::ButtonState;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui::Pressed;

use crate::endgame_loop::{EndgameBadge, EndgameState};
use crate::guild_command_deck::{CommandDeckBadge, CommandDeckState};
use crate::guild_group::{GroupBadge, GroupState};
use crate::human_inventory::HumanInventory;
use crate::local_settings::LocalSettingsState;
use crate::racial_starters::RacialIntroState;
use crate::starting_quests::StartingQuestState;
use crate::title_screen::{HouseLabel, LaunchDoor};
use crate::ui_kit;

/// Collapsed menu chip label.
pub const MENU_CHIP_TEXT: &str = "[Tab] Menu";
/// Seconds the revealed chips stay fanned out after the last hover, click or Tab.
pub const EXPAND_IDLE_SECS: f32 = 3.0;
/// Menu toggle key. Tab cycles tabs only while a panel is open, and this menu
/// reads it only while every panel is closed.
pub const MENU_KEY: KeyCode = KeyCode::Tab;

/// Chip geometry shared with the existing right-rail chips.
pub const CHIP_RIGHT: f32 = 14.0;
pub const MENU_TOP: f32 = 352.0;
pub const CHIP_STEP: f32 = 32.0;
const CHIP_H: f32 = 26.0;
const _: () = assert!(CHIP_STEP >= CHIP_H, "stacked chips never touch");

const PANEL_BG: Color = Color::srgba(0.05, 0.04, 0.09, 0.82);
const GOLD: Color = Color::srgb(0.84, 0.69, 0.32);
const GOLD_SOFT: Color = Color::srgb(0.93, 0.82, 0.52);

/// The "System shortcuts" HUD setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ShortcutMode {
    #[default]
    Auto,
    Always,
    Never,
}

impl ShortcutMode {
    pub fn from_setting(raw: &str) -> Self {
        match shared::local_settings::canonical_system_shortcuts(raw).as_str() {
            "always" => Self::Always,
            "never" => Self::Never,
            _ => Self::Auto,
        }
    }
}

/// Which systems the player can use right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Revealed {
    pub group: bool,
    pub command: bool,
    pub endgame: bool,
}

impl Revealed {
    /// Revealed systems in rail order: Group, Command, War & Endgame.
    pub fn ordered(self) -> [bool; 3] {
        [self.group, self.command, self.endgame]
    }
}

/// Menu state for the collapsed chip.
#[derive(Resource, Debug, Clone, Copy, Default)]
pub struct SystemMenu {
    /// Seconds left before the fanned-out chips fold away.
    pub idle_left: f32,
    /// Tab or a click opened it (hover alone also opens it).
    pub pinned_open: bool,
    pub hovered: bool,
}

impl SystemMenu {
    pub fn expanded(&self) -> bool {
        self.hovered || (self.pinned_open && self.idle_left > 0.0)
    }
}

#[derive(Component)]
pub struct SystemMenuChip;
#[derive(Component)]
pub struct SystemMenuChipText;

/// One chip's visibility for a frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RailPlan {
    pub menu_chip: bool,
    /// Group, Command, War & Endgame.
    pub chips: [bool; 3],
    /// Top offset (px) for each system chip.
    pub tops: [i32; 3],
}

/// Pure layout rule, tested by `hfr1_*`.
pub fn rail_plan(mode: ShortcutMode, revealed: Revealed, expanded: bool) -> RailPlan {
    let base = [352, 384, 416];
    match mode {
        ShortcutMode::Always => RailPlan {
            menu_chip: false,
            chips: [true; 3],
            tops: base,
        },
        ShortcutMode::Never => RailPlan {
            menu_chip: false,
            chips: [false; 3],
            tops: base,
        },
        ShortcutMode::Auto => {
            let order = revealed.ordered();
            let mut chips = [false; 3];
            let mut tops = base;
            let mut slot = 0;
            for i in 0..3 {
                if order[i] {
                    chips[i] = expanded;
                    tops[i] = (MENU_TOP + CHIP_STEP * (slot + 1) as f32) as i32;
                    slot += 1;
                }
            }
            RailPlan {
                menu_chip: true,
                chips,
                tops,
            }
        }
    }
}

pub struct HudFirstRunPlugin;

impl Plugin for HudFirstRunPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SystemMenu>()
            .add_systems(Startup, spawn_menu_chip)
            .add_systems(Update, menu_input)
            // PostUpdate runs after every Update visibility sync, so the rail rule has the last word.
            .add_systems(PostUpdate, apply_rail_plan);
    }
}

pub(crate) fn spawn_menu_chip(mut commands: Commands) {
    commands
        .spawn((
            SystemMenuChip,
            bevy::ui_widgets::Button,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(MENU_TOP),
                right: Val::Px(CHIP_RIGHT),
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
                SystemMenuChipText,
                Text::new(MENU_CHIP_TEXT),
                ui_kit::font(13.0),
                TextColor(GOLD_SOFT),
            ));
        });
}

#[derive(bevy::ecs::system::SystemParam)]
pub struct RailGates<'w> {
    door: Option<Res<'w, LaunchDoor>>,
    label: Option<Res<'w, HouseLabel>>,
    intro: Option<Res<'w, RacialIntroState>>,
    quests: Option<Res<'w, StartingQuestState>>,
    inventory: Option<Res<'w, HumanInventory>>,
    group: Option<Res<'w, GroupState>>,
    deck: Option<Res<'w, CommandDeckState>>,
    endgame: Option<Res<'w, EndgameState>>,
}

impl RailGates<'_> {
    /// In the yard with no pause plate, intro or dialogue.
    pub fn hud_live(&self) -> bool {
        self.door
            .as_deref()
            .is_none_or(|d| *d == LaunchDoor::InYard)
            && !self.label.as_deref().is_some_and(|l| l.settings_open)
            && !self.intro.as_deref().is_some_and(|i| i.active())
            && !self.quests.as_deref().is_some_and(|q| q.dialogue_open)
    }

    /// Any full panel is open, so Tab belongs to that panel.
    pub fn panel_open(&self) -> bool {
        self.inventory.as_deref().is_some_and(|i| i.open)
            || self.group.as_deref().is_some_and(|g| g.open)
            || self.deck.as_deref().is_some_and(|d| d.open)
            || self.endgame.as_deref().is_some_and(|e| e.open)
    }
}

pub fn revealed_now(
    group: Option<&GroupState>,
    deck: Option<&CommandDeckState>,
    quests: Option<&StartingQuestState>,
    skills: Option<&crate::skill_xp::SkillXp>,
) -> Revealed {
    Revealed {
        group: group.is_some_and(|g| g.founded),
        command: deck.is_some_and(|d| d.commissioned),
        endgame: crate::endgame_arena::endgame_deployment_unlocked(quests, skills),
    }
}

fn menu_input(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    gates: RailGates,
    settings: Option<Res<LocalSettingsState>>,
    mut menu: ResMut<SystemMenu>,
    chip: Query<(Has<Hovered>, Has<Pressed>), With<SystemMenuChip>>,
) {
    let mode = settings
        .as_deref()
        .map(|s| ShortcutMode::from_setting(&s.inner.system_shortcuts))
        .unwrap_or_default();
    let live = mode == ShortcutMode::Auto && gates.hud_live() && !gates.panel_open();
    let hovered = live && chip.iter().any(|(hovered, _)| hovered);
    let clicked = live && chip.iter().any(|(_, pressed)| pressed);
    let tab = live && keys.just_pressed(MENU_KEY);
    menu.hovered = hovered;
    if clicked || tab {
        if menu.pinned_open && clicked {
            menu.pinned_open = false;
            menu.idle_left = 0.0;
        } else {
            menu.pinned_open = !menu.pinned_open || clicked;
            menu.idle_left = EXPAND_IDLE_SECS;
        }
    } else if menu.pinned_open {
        if hovered {
            menu.idle_left = EXPAND_IDLE_SECS;
        } else {
            menu.idle_left -= time.delta_secs();
            if menu.idle_left <= 0.0 {
                menu.pinned_open = false;
            }
        }
    }
    if !live {
        menu.pinned_open = false;
        menu.idle_left = 0.0;
    }
}

type ChipQ<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Visibility,
        &'static mut Node,
        Has<GroupBadge>,
        Has<CommandDeckBadge>,
        Has<EndgameBadge>,
        Has<SystemMenuChip>,
    ),
    Or<(
        With<GroupBadge>,
        With<CommandDeckBadge>,
        With<EndgameBadge>,
        With<SystemMenuChip>,
    )>,
>;

fn apply_rail_plan(
    gates: RailGates,
    menu: Res<SystemMenu>,
    settings: Option<Res<LocalSettingsState>>,
    group: Option<Res<GroupState>>,
    deck: Option<Res<CommandDeckState>>,
    skills: Option<Res<crate::skill_xp::SkillXp>>,
    mut chips: ChipQ,
) {
    let mode = settings
        .as_deref()
        .map(|s| ShortcutMode::from_setting(&s.inner.system_shortcuts))
        .unwrap_or_default();
    let revealed = revealed_now(
        group.as_deref(),
        deck.as_deref(),
        gates.quests.as_deref(),
        skills.as_deref(),
    );
    let plan = rail_plan(mode, revealed, menu.expanded());
    let live = gates.hud_live() && !gates.panel_open();
    for (mut vis, mut node, is_group, is_deck, is_end, is_menu) in chips.iter_mut() {
        if is_menu {
            vis.set_if_neq(if live && plan.menu_chip {
                Visibility::Visible
            } else {
                Visibility::Hidden
            });
            continue;
        }
        let idx = if is_group {
            0
        } else if is_deck {
            1
        } else if is_end {
            2
        } else {
            continue;
        };
        if !plan.chips[idx] || !live {
            // Only ever hides: the owning panel's own sync decides when a chip shows.
            vis.set_if_neq(Visibility::Hidden);
        }
        if mode == ShortcutMode::Auto {
            let want = Val::Px(plan.tops[idx] as f32);
            if node.top != want {
                node.top = want;
            }
        } else {
            let want = Val::Px([352.0, 384.0, 416.0][idx]);
            if node.top != want {
                node.top = want;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hfr1_fresh_save_auto_shows_only_collapsed_menu_chip() {
        let plan = rail_plan(ShortcutMode::Auto, Revealed::default(), false);
        assert!(plan.menu_chip);
        assert_eq!(
            plan.chips, [false; 3],
            "zero locked-system chips on a fresh save"
        );
        let opened = rail_plan(ShortcutMode::Auto, Revealed::default(), true);
        assert_eq!(
            opened.chips, [false; 3],
            "expanding a fresh menu reveals nothing locked"
        );
        assert_eq!(MENU_CHIP_TEXT, "[Tab] Menu");
    }

    #[test]
    fn hfr1_always_shows_all_chips_and_never_hides_them() {
        let always = rail_plan(ShortcutMode::Always, Revealed::default(), false);
        assert_eq!(always.chips, [true; 3]);
        assert!(!always.menu_chip);
        assert_eq!(always.tops, [352, 384, 416]);
        let never = rail_plan(
            ShortcutMode::Never,
            Revealed {
                group: true,
                command: true,
                endgame: true,
            },
            true,
        );
        assert_eq!(never.chips, [false; 3]);
        assert!(!never.menu_chip);
        assert_eq!(ShortcutMode::from_setting(""), ShortcutMode::Auto);
        assert_eq!(ShortcutMode::from_setting("Always"), ShortcutMode::Always);
        assert_eq!(ShortcutMode::from_setting("never"), ShortcutMode::Never);
        assert_eq!(ShortcutMode::from_setting("bogus"), ShortcutMode::Auto);
    }

    #[test]
    fn hfr1_each_unlock_reveals_its_chip_when_expanded() {
        let g = rail_plan(
            ShortcutMode::Auto,
            Revealed {
                group: true,
                ..default()
            },
            true,
        );
        assert_eq!(g.chips, [true, false, false]);
        assert_eq!(g.tops[0], 384);
        let c = rail_plan(
            ShortcutMode::Auto,
            Revealed {
                command: true,
                ..default()
            },
            true,
        );
        assert_eq!(c.chips, [false, true, false]);
        assert_eq!(c.tops[1], 384);
        let e = rail_plan(
            ShortcutMode::Auto,
            Revealed {
                endgame: true,
                ..default()
            },
            true,
        );
        assert_eq!(e.chips, [false, false, true]);
        let all = rail_plan(
            ShortcutMode::Auto,
            Revealed {
                group: true,
                command: true,
                endgame: true,
            },
            true,
        );
        assert_eq!(all.chips, [true; 3]);
        assert_eq!(all.tops, [384, 416, 448]);
        let folded = rail_plan(
            ShortcutMode::Auto,
            Revealed {
                group: true,
                command: true,
                endgame: true,
            },
            false,
        );
        assert_eq!(
            folded.chips, [false; 3],
            "revealed chips fold away while collapsed"
        );
        assert!(folded.menu_chip);
    }

    #[test]
    fn hfr1_rail_clears_minimap_codex_and_aim_chip_at_1280x800() {
        // Codex hint top 262, Aim chip top 292, chips are about 26 px tall.
        const { assert!(MENU_TOP >= crate::aim_assist::AIM_BADGE_TOP + CHIP_H) };
        let all = rail_plan(
            ShortcutMode::Auto,
            Revealed {
                group: true,
                command: true,
                endgame: true,
            },
            true,
        );
        assert!(
            all.tops[2] as f32 + CHIP_H < 800.0 * 0.75,
            "rail ends well above the bottom hint bar"
        );
    }

    #[test]
    fn hfr1_menu_expands_then_folds_after_idle() {
        let mut m = SystemMenu::default();
        assert!(!m.expanded());
        m.pinned_open = true;
        m.idle_left = EXPAND_IDLE_SECS;
        assert!(m.expanded());
        m.idle_left = 0.0;
        m.pinned_open = false;
        assert!(!m.expanded());
        m.hovered = true;
        assert!(m.expanded());
        assert!((EXPAND_IDLE_SECS - 3.0).abs() < f32::EPSILON);
    }

    fn hfr1_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(bevy::input::InputPlugin)
            .add_plugins((
                crate::guild_group::GuildGroupPlugin,
                crate::guild_command_deck::GuildCommandDeckPlugin,
                crate::endgame_loop::EndgameLoopPlugin,
                HudFirstRunPlugin,
            ))
            .insert_resource(LocalSettingsState {
                inner: shared::local_settings::LocalSettings::peace_defaults(),
                dirty: false,
            })
            .init_resource::<StartingQuestState>()
            .init_resource::<HouseLabel>()
            .insert_resource(LaunchDoor::InYard);
        for _ in 0..3 {
            app.update();
        }
        app
    }

    fn vis<M: Component>(app: &mut App) -> Visibility {
        let w = app.world_mut();
        *w.query_filtered::<&Visibility, With<M>>()
            .single(w)
            .expect("one chip")
    }

    fn set_mode(app: &mut App, mode: &str) {
        app.world_mut()
            .resource_mut::<LocalSettingsState>()
            .inner
            .system_shortcuts = mode.to_string();
        app.update();
    }

    /// HUD-FIRST-RUN-POLISH-1: live visibility of the right-rail chips in the running app.
    #[test]
    fn hfr1_live_fresh_save_rail_follows_auto_always_never_and_unlocks() {
        let mut app = hfr1_app();
        assert_eq!(
            vis::<SystemMenuChip>(&mut app),
            Visibility::Visible,
            "fresh Auto: menu chip"
        );
        assert_eq!(vis::<GroupBadge>(&mut app), Visibility::Hidden);
        assert_eq!(vis::<CommandDeckBadge>(&mut app), Visibility::Hidden);
        assert_eq!(vis::<EndgameBadge>(&mut app), Visibility::Hidden);

        set_mode(&mut app, "always");
        assert_eq!(vis::<SystemMenuChip>(&mut app), Visibility::Hidden);
        assert_eq!(vis::<GroupBadge>(&mut app), Visibility::Visible);
        assert_eq!(vis::<CommandDeckBadge>(&mut app), Visibility::Visible);
        assert_eq!(vis::<EndgameBadge>(&mut app), Visibility::Visible);

        set_mode(&mut app, "never");
        assert_eq!(vis::<SystemMenuChip>(&mut app), Visibility::Hidden);
        assert_eq!(vis::<GroupBadge>(&mut app), Visibility::Hidden);
        assert_eq!(vis::<CommandDeckBadge>(&mut app), Visibility::Hidden);
        assert_eq!(vis::<EndgameBadge>(&mut app), Visibility::Hidden);

        set_mode(&mut app, "auto");
        // Unlock all three systems, then open the menu with Tab.
        app.world_mut().resource_mut::<GroupState>().founded = true;
        app.world_mut()
            .resource_mut::<CommandDeckState>()
            .commissioned = true;
        app.world_mut()
            .resource_mut::<StartingQuestState>()
            .completed_ids
            .push("sanctuary_lights");
        for state in [ButtonState::Pressed, ButtonState::Released] {
            app.world_mut().write_message(KeyboardInput {
                key_code: MENU_KEY,
                logical_key: Key::Tab,
                state,
                repeat: false,
                text: None,
                window: Entity::PLACEHOLDER,
            });
            app.update();
        }
        assert!(
            app.world().resource::<SystemMenu>().expanded(),
            "Tab opens the menu"
        );
        assert_eq!(vis::<GroupBadge>(&mut app), Visibility::Visible);
        assert_eq!(vis::<CommandDeckBadge>(&mut app), Visibility::Visible);
        assert_eq!(vis::<EndgameBadge>(&mut app), Visibility::Visible);
        let top = |app: &mut App| {
            let w = app.world_mut();
            w.query_filtered::<&Node, With<EndgameBadge>>()
                .single(w)
                .map(|n| n.top)
                .unwrap()
        };
        assert_eq!(top(&mut app), Val::Px(448.0));

        // Idle for more than 3 s folds the chips away again.
        for _ in 0..16 {
            std::thread::sleep(std::time::Duration::from_millis(250));
            app.update();
        }
        assert!(
            !app.world().resource::<SystemMenu>().expanded(),
            "folds after idle"
        );
        assert_eq!(vis::<GroupBadge>(&mut app), Visibility::Hidden);
        assert_eq!(vis::<SystemMenuChip>(&mut app), Visibility::Visible);
    }
}
