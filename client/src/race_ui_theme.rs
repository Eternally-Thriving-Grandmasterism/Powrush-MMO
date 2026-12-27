//! RACE-UI-THEME-1 (Sherif, 2026-12-26 5:40-5:41 AM ET, t3585u and t3587u).
//! Distinct HUD chrome for each playable race (Human, Ambrosian, Cydruid,
//! Quellorian, Draek) plus a class accent badge, in the spirit of
//! StarCraft II and World of Warcraft.
//!
//! Themes follow the playable race (MechanicalRace) and the playable class
//! (ClassChoice) only. The optional Heritage ancestry tag (the
//! creator "2 - Heritage") is never read here and is never colour-coded.
//! Cydruid chrome is machined iron-slate, brushed bronze and amber/cyan:
//! no leaf, bark, green-skin or jade.

use bevy::prelude::*;
use shared::persona::{ClassChoice, MechanicalRace, PersonaCommit};

use crate::climate_visible::ClimateStateRoot;
use crate::hub_liaisons::LiaisonCardRoot;
use crate::human_inventory::WatchStripRoot;
use crate::map_minimap::{MinimapRoot, WorldMapRoot, WorldMapTitle, ZoneLabel};
use crate::title_screen::{LaunchDoor, PersonaCreatorState};
use crate::ui_theme::{ClassThemeBar, RaceChrome, RaceThemeBar};

pub const PLAYABLE_RACES: [MechanicalRace; 5] = [
    MechanicalRace::Human,
    MechanicalRace::Ambrosian,
    MechanicalRace::Cydruid,
    MechanicalRace::Quellorian,
    MechanicalRace::Draek,
];

pub const PLAYABLE_CLASSES: [ClassChoice; 6] = [
    ClassChoice::Harrier,
    ClassChoice::Vaultlance,
    ClassChoice::Hearthkeeper,
    ClassChoice::Resonator,
    ClassChoice::Arcblade,
    ClassChoice::Legionnaire,
];

/// One playable race's HUD chrome.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RaceUiTheme {
    /// Outer frame colour.
    pub bg: Color,
    /// Panel fill behind the text.
    pub panel_bg: Color,
    /// Frame border.
    pub border: Color,
    /// Secondary trim (outline ring, class-neutral highlights).
    pub accent: Color,
    /// Header / title text.
    pub title_color: Color,
    /// Short race tag.
    pub tag_label: &'static str,
}

pub fn race_ui_theme(race: MechanicalRace) -> RaceUiTheme {
    match race {
        // Coalition: deep slate-navy with warm coalition gold and steel trim.
        MechanicalRace::Human => RaceUiTheme {
            bg: Color::srgb(0.30, 0.38, 0.52),
            panel_bg: Color::srgb(0.045, 0.065, 0.120),
            border: Color::srgb(0.88, 0.72, 0.34),
            accent: Color::srgb(0.62, 0.72, 0.84),
            title_color: Color::srgb(0.96, 0.86, 0.58),
            tag_label: "Human - Coalition",
        },
        // Prism Choir: deep plum-pearl with luminous rose-pearl and prism-gold trim.
        MechanicalRace::Ambrosian => RaceUiTheme {
            bg: Color::srgb(0.46, 0.26, 0.44),
            panel_bg: Color::srgb(0.120, 0.045, 0.115),
            border: Color::srgb(0.97, 0.66, 0.82),
            accent: Color::srgb(0.98, 0.82, 0.46),
            title_color: Color::srgb(0.99, 0.80, 0.90),
            tag_label: "Ambrosian - Prism Choir",
        },
        // Heartwood Hollows: dark machined iron-slate with brushed bronze and amber/cyan trim.
        MechanicalRace::Cydruid => RaceUiTheme {
            bg: Color::srgb(0.26, 0.28, 0.32),
            panel_bg: Color::srgb(0.060, 0.066, 0.080),
            border: Color::srgb(0.80, 0.56, 0.30),
            accent: Color::srgb(0.36, 0.84, 0.90),
            title_color: Color::srgb(0.98, 0.80, 0.46),
            tag_label: "Cydruid - Heartwood Hollows",
        },
        // Alliance: deep midnight-indigo with ivory-lavender and pale-gold trim.
        MechanicalRace::Quellorian => RaceUiTheme {
            bg: Color::srgb(0.22, 0.20, 0.48),
            panel_bg: Color::srgb(0.040, 0.036, 0.140),
            border: Color::srgb(0.84, 0.80, 0.98),
            accent: Color::srgb(0.94, 0.88, 0.66),
            title_color: Color::srgb(0.90, 0.87, 1.00),
            tag_label: "Quellorian - Alliance",
        },
        // Dominion: volcanic obsidian with crimson-magenta and corrupted-gold trim.
        MechanicalRace::Draek => RaceUiTheme {
            bg: Color::srgb(0.40, 0.10, 0.16),
            panel_bg: Color::srgb(0.070, 0.026, 0.036),
            border: Color::srgb(0.93, 0.22, 0.46),
            accent: Color::srgb(0.74, 0.60, 0.24),
            title_color: Color::srgb(1.00, 0.62, 0.70),
            tag_label: "Draek - Dominion",
        },
    }
}

/// One playable class's accent badge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClassBadge {
    pub accent: Color,
    /// Crisp short crest label.
    pub crest: &'static str,
}

pub fn class_badge(class: ClassChoice) -> ClassBadge {
    match class {
        ClassChoice::Unset => ClassBadge { accent: Color::srgb(0.84, 0.69, 0.32), crest: "" },
        ClassChoice::Harrier => ClassBadge { accent: Color::srgb(0.95, 0.56, 0.20), crest: "Harrier" },
        ClassChoice::Vaultlance => ClassBadge { accent: Color::srgb(0.70, 0.50, 0.98), crest: "Vaultlance" },
        ClassChoice::Hearthkeeper => ClassBadge { accent: Color::srgb(0.98, 0.84, 0.40), crest: "Hearthkeeper" },
        ClassChoice::Resonator => ClassBadge { accent: Color::srgb(0.98, 0.46, 0.56), crest: "Resonator" },
        ClassChoice::Arcblade => ClassBadge { accent: Color::srgb(0.40, 0.70, 0.98), crest: "Arcblade" },
        ClassChoice::Legionnaire => ClassBadge { accent: Color::srgb(0.86, 0.86, 0.90), crest: "Legionnaire" },
    }
}

/// Crest line for the Now card: "Race / Class", or just the race while no class is chosen.
pub fn crest_line(race: MechanicalRace, class: ClassChoice) -> String {
    let badge = class_badge(class);
    if badge.crest.is_empty() {
        race.as_str().to_string()
    } else {
        format!("{} / {}", race.as_str(), badge.crest)
    }
}

/// WCAG relative luminance.
pub fn relative_luminance(c: Color) -> f32 {
    let s = c.to_srgba();
    let lin = |v: f32| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
    0.2126 * lin(s.red) + 0.7152 * lin(s.green) + 0.0722 * lin(s.blue)
}

pub fn contrast_ratio(a: Color, b: Color) -> f32 {
    let (x, y) = (relative_luminance(a), relative_luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

/// The race and class the HUD chrome is skinned for.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct ActiveRaceUiTheme {
    pub race: MechanicalRace,
    pub class: ClassChoice,
}

impl Default for ActiveRaceUiTheme {
    fn default() -> Self {
        Self { race: MechanicalRace::Human, class: ClassChoice::Unset }
    }
}

/// Compact Race / Class crest on the Now card.
#[derive(Component)]
pub struct RaceClassCrest;

/// Class accent stripe along the top edge of a HUD frame.
#[derive(Component)]
pub struct ClassAccentStripe;

pub struct RaceUiThemePlugin;

impl Plugin for RaceUiThemePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ActiveRaceUiTheme>().add_systems(
            Last,
            (sync_active_race_ui_theme, dress_now_card, apply_race_ui_theme).chain(),
        );
    }
}

fn sync_active_race_ui_theme(
    door: Option<Res<LaunchDoor>>,
    persona: Option<Res<PersonaCreatorState>>,
    mut saved: Local<Option<(MechanicalRace, ClassChoice)>>,
    mut active: ResMut<ActiveRaceUiTheme>,
) {
    let creator_open = persona.as_ref().is_some_and(|p| p.open);
    let (race, class) = if creator_open {
        let p = persona.as_ref().unwrap();
        (p.draft.mechanical_race, p.draft.presentation.class)
    } else {
        let door_changed = door.as_ref().is_some_and(|d| d.is_changed());
        if saved.is_none() || door_changed {
            *saved = PersonaCommit::load_or_none().map(|c| (c.persona.mechanical_race, c.persona.presentation.class));
        }
        saved.unwrap_or((MechanicalRace::Human, ClassChoice::Unset))
    };
    active.set_if_neq(ActiveRaceUiTheme { race, class });
}

fn stripe_node() -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(0.0),
        top: Val::Px(0.0),
        width: Val::Percent(100.0),
        height: Val::Px(2.0),
        ..default()
    }
}

type UndressedNowCard<'w, 's> = Query<'w, 's, Entity, (With<ClimateStateRoot>, Without<NowCardDressed>)>;

#[derive(Component)]
struct NowCardDressed;

/// Adds the crest badge and the class stripe to the Now card once, without
/// touching its layout: both are absolutely placed children.
fn dress_now_card(mut commands: Commands, cards: UndressedNowCard) {
    for card in &cards {
        commands.entity(card).insert(NowCardDressed).with_children(|p| {
            p.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    top: Val::Px(-19.0),
                    padding: UiRect::axes(Val::Px(5.0), Val::Px(0.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                Text::new(""),
                crate::ui_kit::font(10.0),
                TextColor(Color::WHITE),
                BackgroundColor(Color::NONE),
                BorderColor::all(Color::NONE),
                Visibility::Inherited,
                RaceClassCrest,
            ));
            p.spawn((stripe_node(), BackgroundColor(Color::NONE), ClassAccentStripe));
        });
    }
}

fn outline(color: Color) -> Outline {
    Outline { width: Val::Px(1.0), offset: Val::Px(0.0), color }
}

fn paint_frame(
    border: &mut BorderColor,
    bg: Option<&mut BackgroundColor>,
    ol: Option<&mut Outline>,
    theme: &RaceUiTheme,
) {
    if *border != BorderColor::all(theme.border) {
        *border = BorderColor::all(theme.border);
    }
    if let Some(bg) = bg {
        let want = BackgroundColor(theme.panel_bg.with_alpha(bg.0.alpha()));
        if *bg != want {
            *bg = want;
        }
    }
    if let Some(ol) = ol {
        let want = outline(theme.accent);
        if *ol != want {
            *ol = want;
        }
    }
}

#[derive(Component)]
struct MinimapDressed;

#[derive(Component)]
struct WatchDressed;

type FrameChrome = (
    &'static mut BorderColor,
    Option<&'static mut BackgroundColor>,
    Option<&'static mut Outline>,
);

type NowFrame = (With<ClimateStateRoot>, Without<RaceClassCrest>, Without<ClassAccentStripe>, Without<RaceThemeBar>, Without<ClassThemeBar>);
type MinimapFrame = (With<MinimapRoot>, Without<ClimateStateRoot>, Without<RaceClassCrest>, Without<ClassAccentStripe>, Without<RaceThemeBar>, Without<ClassThemeBar>);
type WatchFrame = (With<WatchStripRoot>, Without<ClimateStateRoot>, Without<MinimapRoot>, Without<RaceClassCrest>, Without<ClassAccentStripe>, Without<RaceThemeBar>, Without<ClassThemeBar>);
type OtherRaceFrame = (With<RaceChrome>, Without<ClimateStateRoot>, Without<MinimapRoot>, Without<WatchStripRoot>, Without<RaceClassCrest>, Without<ClassAccentStripe>, Without<RaceThemeBar>, Without<ClassThemeBar>);
type PanelFrame = (Without<RaceChrome>, Without<ClimateStateRoot>, Without<MinimapRoot>, Without<WatchStripRoot>, Without<RaceClassCrest>, Without<ClassAccentStripe>, Without<RaceThemeBar>, Without<ClassThemeBar>);
type RaceBar = (With<RaceThemeBar>, Without<ClassThemeBar>, Without<RaceClassCrest>, Without<ClassAccentStripe>);
type ClassBar = (With<ClassThemeBar>, Without<RaceThemeBar>, Without<RaceClassCrest>, Without<ClassAccentStripe>);
type Stripe = (With<ClassAccentStripe>, Without<RaceThemeBar>, Without<ClassThemeBar>, Without<RaceClassCrest>);
type Crest = (With<RaceClassCrest>, Without<ClassAccentStripe>, Without<RaceThemeBar>, Without<ClassThemeBar>, Without<ZoneLabel>, Without<WorldMapTitle>);
type MinimapItem = (FrameChrome, Entity, Has<MinimapDressed>);
type WatchItem = (FrameChrome, Entity, Has<WatchDressed>);
type ZoneOrMapTitle = Or<(With<ZoneLabel>, With<WorldMapTitle>)>;
type CrestItem = (&'static mut Text, &'static mut TextColor, &'static mut BorderColor, &'static mut BackgroundColor);

#[derive(bevy::ecs::system::SystemParam)]
struct ChromeQueries<'w, 's> {
    now: Query<'w, 's, FrameChrome, NowFrame>,
    minimap: Query<'w, 's, MinimapItem, MinimapFrame>,
    watch: Query<'w, 's, WatchItem, WatchFrame>,
    race_chrome: Query<'w, 's, FrameChrome, OtherRaceFrame>,
    world_map: Query<'w, 's, &'static Children, With<WorldMapRoot>>,
    liaison: Query<'w, 's, &'static Children, With<LiaisonCardRoot>>,
    panels: Query<'w, 's, FrameChrome, PanelFrame>,
}

#[derive(bevy::ecs::system::SystemParam)]
struct TextQueries<'w, 's> {
    zone: Query<'w, 's, &'static mut TextColor, ZoneOrMapTitle>,
    race_bars: Query<'w, 's, &'static mut BackgroundColor, RaceBar>,
    class_bars: Query<'w, 's, &'static mut BackgroundColor, ClassBar>,
    stripes: Query<'w, 's, &'static mut BackgroundColor, Stripe>,
    crests: Query<'w, 's, CrestItem, Crest>,
}

fn apply_race_ui_theme(
    mut commands: Commands,
    active: Res<ActiveRaceUiTheme>,
    mut chrome: ChromeQueries,
    mut texts: TextQueries,
) {
    let theme = race_ui_theme(active.race);
    let badge = class_badge(active.class);

    for mut c in &mut chrome.now {
        paint_frame(&mut c.0, c.1.as_deref_mut(), c.2.as_deref_mut(), &theme);
    }
    for (mut c, entity, dressed) in &mut chrome.minimap {
        paint_frame(&mut c.0, c.1.as_deref_mut(), c.2.as_deref_mut(), &theme);
        if c.2.is_none() {
            commands.entity(entity).insert(outline(theme.accent));
        }
        if !dressed {
            commands.entity(entity).insert(MinimapDressed).with_child((stripe_node(), BackgroundColor(badge.accent), ClassAccentStripe));
        }
    }
    for (mut c, entity, dressed) in &mut chrome.watch {
        paint_frame(&mut c.0, c.1.as_deref_mut(), c.2.as_deref_mut(), &theme);
        if c.2.is_none() {
            commands.entity(entity).insert(outline(theme.accent));
        }
        if !dressed {
            commands.entity(entity).insert(WatchDressed).with_child((stripe_node(), BackgroundColor(badge.accent), ClassAccentStripe));
        }
    }
    // Other peoples-themed plates from RACE-CLASS-UI-THEME-1 (tips bar, creator plate, preview frame).
    for mut c in &mut chrome.race_chrome {
        paint_frame(&mut c.0, c.1.as_deref_mut(), c.2.as_deref_mut(), &theme);
    }
    for children in chrome.world_map.iter().chain(chrome.liaison.iter()) {
        for child in children.iter() {
            if let Ok(mut c) = chrome.panels.get_mut(child) {
                paint_frame(&mut c.0, c.1.as_deref_mut(), c.2.as_deref_mut(), &theme);
            }
        }
    }
    for mut color in &mut texts.zone {
        color.set_if_neq(TextColor(theme.title_color));
    }
    for mut bar in &mut texts.race_bars {
        bar.set_if_neq(BackgroundColor(theme.border));
    }
    for mut bar in &mut texts.class_bars {
        bar.set_if_neq(BackgroundColor(badge.accent));
    }
    for mut stripe in &mut texts.stripes {
        stripe.set_if_neq(BackgroundColor(badge.accent));
    }
    let line = crest_line(active.race, active.class);
    for (mut text, mut color, mut border, mut bg) in &mut texts.crests {
        if text.as_str() != line {
            **text = line.clone();
        }
        color.set_if_neq(TextColor(badge.accent));
        border.set_if_neq(BorderColor::all(badge.accent));
        bg.set_if_neq(BackgroundColor(theme.bg.with_alpha(0.9)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rgb(c: Color) -> [u8; 3] {
        let s = c.to_srgba();
        [(s.red * 255.0).round() as u8, (s.green * 255.0).round() as u8, (s.blue * 255.0).round() as u8]
    }

    fn frame(border: Color, bg: Color) -> impl Bundle {
        (Node::default(), BorderColor::all(border), BackgroundColor(bg))
    }

    #[test]
    fn rut1_five_races_have_pairwise_distinct_palettes() {
        for (i, a) in PLAYABLE_RACES.iter().enumerate() {
            for b in PLAYABLE_RACES.iter().skip(i + 1) {
                let (ta, tb) = (race_ui_theme(*a), race_ui_theme(*b));
                assert_ne!(rgb(ta.border), rgb(tb.border), "{a:?} and {b:?} share a border");
                assert_ne!(rgb(ta.accent), rgb(tb.accent), "{a:?} and {b:?} share an accent");
                assert_ne!(rgb(ta.panel_bg), rgb(tb.panel_bg), "{a:?} and {b:?} share a panel background");
                assert_ne!(rgb(ta.bg), rgb(tb.bg), "{a:?} and {b:?} share a frame colour");
                assert_ne!(ta.tag_label, tb.tag_label, "{a:?} and {b:?} share a tag");
            }
        }
    }

    #[test]
    fn rut1_every_playable_class_has_a_distinct_accent_and_crest() {
        let mut accents = Vec::new();
        let mut crests = Vec::new();
        for class in PLAYABLE_CLASSES {
            let badge = class_badge(class);
            assert_eq!(badge.crest, class.as_str());
            let key = rgb(badge.accent);
            assert!(!accents.contains(&key), "{class:?} repeats a class accent");
            assert!(!crests.contains(&badge.crest), "{class:?} repeats a crest");
            accents.push(key);
            crests.push(badge.crest);
        }
        assert_eq!(accents.len(), 6);
        assert_eq!(crest_line(MechanicalRace::Draek, ClassChoice::Resonator), "Draek / Resonator");
        assert_eq!(crest_line(MechanicalRace::Human, ClassChoice::Unset), "Human");
    }

    #[test]
    fn rut1_text_and_borders_keep_readable_contrast() {
        let text = crate::ui_kit::TITLE_TEXT_PRIMARY;
        for race in PLAYABLE_RACES {
            let t = race_ui_theme(race);
            assert!(contrast_ratio(text, t.panel_bg) >= 7.0, "{race:?} text contrast {}", contrast_ratio(text, t.panel_bg));
            assert!(contrast_ratio(t.border, t.panel_bg) >= 3.0, "{race:?} border contrast {}", contrast_ratio(t.border, t.panel_bg));
            assert!(contrast_ratio(t.accent, t.panel_bg) >= 3.0, "{race:?} accent contrast {}", contrast_ratio(t.accent, t.panel_bg));
            assert!(contrast_ratio(t.title_color, t.panel_bg) >= 4.5, "{race:?} title contrast {}", contrast_ratio(t.title_color, t.panel_bg));
            for class in PLAYABLE_CLASSES {
                let a = class_badge(class).accent;
                assert!(contrast_ratio(a, t.panel_bg) >= 3.0, "{class:?} accent on {race:?} contrast {}", contrast_ratio(a, t.panel_bg));
            }
        }
    }

    #[test]
    fn rut1_no_heritage_ancestry_colour_coding() {
        let src = include_str!("race_ui_theme.rs").split("#[cfg(test)]").next().unwrap();
        assert!(!src.contains("PeopleChoice"), "theme must not read the Heritage ancestry tag");
        assert!(!src.contains("PeoplePreset"));
        assert!(!src.contains(".people"), "theme must not read presentation.people");
        // Cydruid chrome is machined slate, bronze and amber/cyan: never leaf, bark, green-skin or jade.
        let c = race_ui_theme(MechanicalRace::Cydruid);
        for colour in [c.bg, c.panel_bg, c.border, c.accent, c.title_color] {
            let s = colour.to_srgba();
            assert!(!(s.green > s.red + 0.08 && s.green > s.blue + 0.08), "Cydruid chrome reads green: {colour:?}");
        }
        for class in PLAYABLE_CLASSES {
            let s = class_badge(class).accent.to_srgba();
            assert!(!(s.green > s.red + 0.08 && s.green > s.blue + 0.08), "{class:?} accent reads green");
        }
    }

    fn theme_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.init_resource::<ActiveRaceUiTheme>();
        app.add_systems(Last, (dress_now_card, apply_race_ui_theme).chain());
        let w = app.world_mut();
        w.spawn((frame(Color::WHITE, Color::BLACK), ClimateStateRoot));
        w.spawn((frame(Color::WHITE, Color::BLACK), MinimapRoot));
        w.spawn((frame(Color::WHITE, Color::BLACK), WatchStripRoot));
        w.spawn((ZoneLabel, Text::new("Sanctuary"), TextColor(Color::WHITE)));
        let panel = w.spawn(frame(Color::WHITE, Color::BLACK)).id();
        w.spawn(WorldMapRoot).add_child(panel);
        let card = w.spawn(frame(Color::WHITE, Color::BLACK)).id();
        w.spawn(LiaisonCardRoot).add_child(card);
        app
    }

    fn border_of<M: Component>(app: &mut App) -> [u8; 3] {
        let w = app.world_mut();
        let b = w.query_filtered::<&BorderColor, With<M>>().single(w).unwrap();
        rgb(b.left)
    }

    fn bg_of<M: Component>(app: &mut App) -> [u8; 3] {
        let w = app.world_mut();
        let b = w.query_filtered::<&BackgroundColor, With<M>>().single(w).unwrap();
        rgb(b.0)
    }

    #[test]
    fn rut1_hud_frames_follow_race_and_class_live() {
        let mut app = theme_app();
        app.update();
        let mut seen_now = Vec::new();
        let mut seen_crest = Vec::new();
        for (race, class) in [
            (MechanicalRace::Ambrosian, ClassChoice::Resonator),
            (MechanicalRace::Cydruid, ClassChoice::Harrier),
            (MechanicalRace::Draek, ClassChoice::Legionnaire),
            (MechanicalRace::Quellorian, ClassChoice::Arcblade),
            (MechanicalRace::Human, ClassChoice::Vaultlance),
        ] {
            app.world_mut().resource_mut::<ActiveRaceUiTheme>().set_if_neq(ActiveRaceUiTheme { race, class });
            app.update();
            let t = race_ui_theme(race);
            for got in [border_of::<ClimateStateRoot>(&mut app), border_of::<MinimapRoot>(&mut app), border_of::<WatchStripRoot>(&mut app)] {
                assert_eq!(got, rgb(t.border), "{race:?} frame border");
            }
            assert_eq!(bg_of::<ClimateStateRoot>(&mut app), rgb(t.panel_bg), "{race:?} Now card fill");
            assert_eq!(bg_of::<WatchStripRoot>(&mut app), rgb(t.panel_bg), "{race:?} vitality strip fill");
            let w = app.world_mut();
            let mut panels = Vec::new();
            for root in [w.query_filtered::<&Children, With<WorldMapRoot>>().single(w).unwrap().to_vec(), w.query_filtered::<&Children, With<LiaisonCardRoot>>().single(w).unwrap().to_vec()] {
                for child in root {
                    panels.push(rgb(w.get::<BorderColor>(child).unwrap().left));
                }
            }
            assert_eq!(panels.len(), 2, "world map panel and liaison card");
            assert!(panels.iter().all(|p| *p == rgb(t.border)), "{race:?} world map and liaison borders {panels:?}");
            let crest = w.query_filtered::<(&Text, &TextColor), With<RaceClassCrest>>().single(w).map(|(t, c)| (t.as_str().to_string(), rgb(c.0))).unwrap();
            assert_eq!(crest.0, crest_line(race, class));
            assert_eq!(crest.1, rgb(class_badge(class).accent));
            let stripes: Vec<[u8; 3]> = w.query_filtered::<&BackgroundColor, With<ClassAccentStripe>>().iter(w).map(|b| rgb(b.0)).collect();
            assert_eq!(stripes.len(), 3, "Now card, minimap and vitality strip carry a class stripe");
            assert!(stripes.iter().all(|s| *s == rgb(class_badge(class).accent)), "{class:?} stripes {stripes:?}");
            let zone = w.query_filtered::<&TextColor, With<ZoneLabel>>().single(w).unwrap();
            assert_eq!(rgb(zone.0), rgb(t.title_color));
            assert!(!seen_now.contains(&rgb(t.border)));
            seen_now.push(rgb(t.border));
            seen_crest.push(crest.0.clone());
        }
        assert_eq!(seen_crest.len(), 5);
    }

    #[test]
    fn rut1_class_change_alone_moves_the_badge_not_the_race_border() {
        let mut app = theme_app();
        app.world_mut().resource_mut::<ActiveRaceUiTheme>().set_if_neq(ActiveRaceUiTheme { race: MechanicalRace::Draek, class: ClassChoice::Harrier });
        app.update();
        let before = border_of::<MinimapRoot>(&mut app);
        app.world_mut().resource_mut::<ActiveRaceUiTheme>().set_if_neq(ActiveRaceUiTheme { race: MechanicalRace::Draek, class: ClassChoice::Arcblade });
        app.update();
        assert_eq!(border_of::<MinimapRoot>(&mut app), before);
        let w = app.world_mut();
        let crest = w.query_filtered::<&Text, With<RaceClassCrest>>().single(w).unwrap();
        assert_eq!(crest.as_str(), "Draek / Arcblade");
    }
}
