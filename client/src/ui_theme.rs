//! RACE-CLASS-UI-THEME-1 (Sherif t3585u, t3587u).
//! Playable peoples set the UI chrome border. Playable class sets a separate accent.
//! Colours stay inside the canon practice accents in docs/ART_BIBLE.md.
//! Human chrome is the existing gold, so the default look does not change.

use bevy::prelude::*;
use shared::persona::{ClassChoice, MechanicalRace, PersonaCommit};

use crate::title_screen::{LaunchDoor, PersonaCreatorState};
use crate::ui_kit::TITLE_BORDER;

#[derive(Component)]
pub struct RaceChrome;

#[derive(Component)]
pub struct ClassAccentChrome;

/// Border and fill a chrome node had before any peoples theme was applied.
#[derive(Component, Clone, Copy)]
pub struct RaceChromeRest {
    pub border: BorderColor,
    pub fill: Option<BackgroundColor>,
}

/// Peoples trim on the Now card, which repaints its own border every frame.
#[derive(Component)]
pub struct RaceThemeBar;

/// Class trim on the creator preview and the Now card.
#[derive(Component)]
pub struct ClassThemeBar;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PeoplesChrome {
    pub border: Color,
    pub fill: Color,
}

pub fn peoples_chrome(race: MechanicalRace) -> PeoplesChrome {
    match race {
        // Warm grey-gold, Sanctuary. Same gold the plates already use.
        MechanicalRace::Human => PeoplesChrome {
            border: TITLE_BORDER,
            fill: Color::srgb(0.07, 0.05, 0.09),
        },
        // Teal / leaf-metal trim.
        MechanicalRace::Cydruid => PeoplesChrome {
            border: Color::srgb(0.30, 0.70, 0.64),
            fill: Color::srgb(0.05, 0.08, 0.08),
        },
        // Iridescent violet / pink, with pale gold kept for text.
        MechanicalRace::Quellorian => PeoplesChrome {
            border: Color::srgb(0.78, 0.52, 0.80),
            fill: Color::srgb(0.08, 0.05, 0.09),
        },
        // Violet light in the plate seams.
        MechanicalRace::Draek => PeoplesChrome {
            border: Color::srgb(0.58, 0.40, 0.86),
            fill: Color::srgb(0.06, 0.04, 0.09),
        },
        // Prism cool.
        MechanicalRace::Ambrosian => PeoplesChrome {
            border: Color::srgb(0.52, 0.78, 0.88),
            fill: Color::srgb(0.04, 0.07, 0.09),
        },
    }
}

/// Class accent. Unset keeps the current gold, so an unchosen class changes nothing.
pub fn class_accent(class: ClassChoice) -> Color {
    match class {
        ClassChoice::Unset => TITLE_BORDER,
        // Bronze plate.
        ClassChoice::Legionnaire => Color::srgb(0.80, 0.64, 0.30),
        // Cool steel.
        ClassChoice::Arcblade => Color::srgb(0.42, 0.66, 0.86),
        // High violet.
        ClassChoice::Vaultlance => Color::srgb(0.66, 0.46, 0.84),
        // Warm resonance.
        ClassChoice::Resonator => Color::srgb(0.86, 0.50, 0.40),
        // Field green.
        ClassChoice::Harrier => Color::srgb(0.46, 0.72, 0.48),
        // Hearth gold.
        ClassChoice::Hearthkeeper => Color::srgb(0.90, 0.74, 0.42),
    }
}

pub fn race_trim_bar() -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            bottom: Val::Px(0.0),
            width: Val::Percent(50.0),
            height: Val::Px(3.0),
            ..default()
        },
        BackgroundColor(TITLE_BORDER),
        RaceThemeBar,
    )
}

pub fn class_trim_bar() -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(0.0),
            bottom: Val::Px(0.0),
            width: Val::Percent(50.0),
            height: Val::Px(3.0),
            ..default()
        },
        BackgroundColor(TITLE_BORDER),
        ClassThemeBar,
    )
}

pub struct UiThemePlugin;

impl Plugin for UiThemePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (tag_class_button, remember_race_chrome, apply_ui_theme).chain());
    }
}

fn tag_class_button(
    mut commands: Commands,
    buttons: Query<Entity, (With<crate::title_screen::PersonaClassBtn>, Without<ClassAccentChrome>)>,
) {
    for entity in &buttons {
        commands.entity(entity).insert(ClassAccentChrome);
    }
}

type FreshRaceChrome<'w, 's> = Query<'w, 's, (Entity, &'static BorderColor, Option<&'static BackgroundColor>), (With<RaceChrome>, Without<RaceChromeRest>)>;

fn remember_race_chrome(mut commands: Commands, nodes: FreshRaceChrome) {
    for (entity, border, fill) in &nodes {
        commands.entity(entity).insert(RaceChromeRest {
            border: *border,
            fill: fill.copied(),
        });
    }
}

type RaceChromeQuery<'w, 's> = Query<
    'w,
    's,
    (&'static mut BorderColor, Option<&'static mut BackgroundColor>, &'static RaceChromeRest),
    (With<RaceChrome>, Without<ClassAccentChrome>, Without<RaceThemeBar>, Without<ClassThemeBar>),
>;
type RaceBarQuery<'w, 's> = Query<'w, 's, &'static mut BackgroundColor, (With<RaceThemeBar>, Without<ClassThemeBar>, Without<RaceChrome>)>;
type ClassBarQuery<'w, 's> = Query<'w, 's, &'static mut BackgroundColor, (With<ClassThemeBar>, Without<RaceThemeBar>, Without<RaceChrome>)>;

fn apply_ui_theme(
    door: Res<LaunchDoor>,
    persona: Option<Res<PersonaCreatorState>>,
    mut saved: Local<Option<(MechanicalRace, ClassChoice)>>,
    mut race_q: RaceChromeQuery,
    mut class_q: Query<&mut BorderColor, With<ClassAccentChrome>>,
    mut race_bars: RaceBarQuery,
    mut class_bars: ClassBarQuery,
) {
    let creator_open = persona.as_ref().is_some_and(|p| p.open);
    let (race, class) = if creator_open {
        let p = persona.as_ref().unwrap();
        (p.draft.mechanical_race, p.draft.presentation.class)
    } else {
        if saved.is_none() || door.is_changed() {
            *saved = PersonaCommit::load_or_none().map(|c| (c.persona.mechanical_race, c.persona.presentation.class));
        }
        saved.unwrap_or((MechanicalRace::Human, ClassChoice::Unset))
    };
    let chrome = peoples_chrome(race);
    for (mut border, fill, rest) in &mut race_q {
        if race == MechanicalRace::Human {
            border.set_if_neq(rest.border);
            if let (Some(mut fill), Some(rest_fill)) = (fill, rest.fill) {
                fill.set_if_neq(rest_fill);
            }
        } else {
            border.set_if_neq(BorderColor::all(chrome.border));
            if let Some(mut fill) = fill {
                fill.set_if_neq(BackgroundColor(chrome.fill));
            }
        }
    }
    for mut bar in &mut race_bars {
        bar.set_if_neq(BackgroundColor(chrome.border));
    }
    let accent = class_accent(class);
    for mut border in &mut class_q {
        border.set_if_neq(BorderColor::all(accent));
    }
    for mut bar in &mut class_bars {
        bar.set_if_neq(BackgroundColor(accent));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rgb(c: Color) -> [u8; 3] {
        let s = c.to_srgba();
        [(s.red * 255.0).round() as u8, (s.green * 255.0).round() as u8, (s.blue * 255.0).round() as u8]
    }

    fn luma(c: Color) -> f32 {
        let s = c.to_srgba();
        0.2126 * s.red + 0.7152 * s.green + 0.0722 * s.blue
    }

    #[test]
    fn race_class_ui_theme_1_every_peoples_has_a_distinct_chrome() {
        let races = [
            MechanicalRace::Human,
            MechanicalRace::Cydruid,
            MechanicalRace::Quellorian,
            MechanicalRace::Draek,
            MechanicalRace::Ambrosian,
        ];
        let mut seen = Vec::new();
        let text = luma(crate::ui_kit::TITLE_TEXT_PRIMARY);
        for race in races {
            let chrome = peoples_chrome(race);
            let key = rgb(chrome.border);
            assert!(!seen.contains(&key), "{race:?} repeats a chrome border");
            seen.push(key);
            assert!(luma(chrome.border) > 0.28, "{race:?} border is too dark for the plate");
            assert!(luma(chrome.border) - luma(chrome.fill) > 0.20, "{race:?} border does not separate from its fill");
            assert!(text - luma(chrome.fill) > 0.55, "{race:?} fill is too light for the cream text");
        }
        assert_eq!(peoples_chrome(MechanicalRace::Human).border, TITLE_BORDER);
    }

    #[test]
    fn race_class_ui_theme_1_every_class_has_a_distinct_accent() {
        let classes = [
            ClassChoice::Legionnaire,
            ClassChoice::Arcblade,
            ClassChoice::Vaultlance,
            ClassChoice::Resonator,
            ClassChoice::Harrier,
            ClassChoice::Hearthkeeper,
        ];
        let mut seen = Vec::new();
        for class in classes {
            let key = rgb(class_accent(class));
            assert!(!seen.contains(&key), "{class:?} repeats a class accent");
            seen.push(key);
            assert!(luma(class_accent(class)) > 0.28, "{class:?} accent is too dark");
        }
        assert_eq!(class_accent(ClassChoice::Unset), TITLE_BORDER);
    }
}
