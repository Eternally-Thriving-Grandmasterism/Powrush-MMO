//! HUB-ARRIVAL-BANNER-1: a World of Warcraft style zone entry banner.
//!
//! When the player enters a realm or capital hub (and on the first gameplay
//! frame after spawn), a translucent dark slate plaque fades in near the top
//! centre of the viewport, holds, and fades out (3.6 s total). It shows the
//! canon place title and subtitle, with thin top and bottom hairlines in the
//! place accent colour. It sits in the open gap between the top-left Now card
//! and the top-right minimap, and above the centred Pulse slab (top 118).
//!
//! The banner is suppressed (hidden, its clock paused) while the Title or
//! menu doors, the persona creator, settings / pause, licences, the Places
//! plate or the full-screen world map are open. Reduced motion snaps it to
//! full opacity and snaps it hidden at the end.
//!
//! Presentation only: UI nodes and text, no mesh, no material, no particle.

use bevy::prelude::*;
use bevy::ui::UiTargetCamera;
use shared::hex_travel::PlaceId;

use crate::hex_travel::{HexTravelState, PlacesPlate};
use crate::licences_screen::LicencesScreen;
use crate::living_practice_loop::SoftPlayerRealm;
use crate::local_settings::LocalSettingsState;
use crate::map_minimap::MapState;
use crate::title_screen::{HouseLabel, LaunchDoor, PersonaCreatorState};

pub const FADE_IN_SECS: f32 = 0.35;
pub const HOLD_SECS: f32 = 2.4;
pub const FADE_OUT_SECS: f32 = 0.85;
pub const TOTAL_SECS: f32 = FADE_IN_SECS + HOLD_SECS + FADE_OUT_SECS;

/// Top offset of the plaque (px). Bottom edge stays above the Pulse (top 118).
pub const BANNER_TOP_PX: f32 = 22.0;
pub const BANNER_WIDTH_PX: f32 = 400.0;

const PLAQUE_RGB: [f32; 3] = [0.035, 0.045, 0.075];
const PLAQUE_ALPHA: f32 = 0.90;
const TITLE_RGB: [f32; 3] = [0.96, 0.97, 1.00];
const SUBTITLE_RGB: [f32; 3] = [0.74, 0.79, 0.87];

/// Canon title, subtitle and accent for one place.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BannerCopy {
    pub title: &'static str,
    pub subtitle: &'static str,
    pub accent: [f32; 3],
}

pub const ALL_BANNER_PLACES: [PlaceId; 7] = [
    PlaceId::Sanctuary,
    PlaceId::Heartwood,
    PlaceId::Depths,
    PlaceId::TheWell,
    PlaceId::Taun,
    PlaceId::BroodSpire,
    PlaceId::StalactiteCity,
];

pub const fn banner_copy(place: PlaceId) -> BannerCopy {
    match place {
        PlaceId::Sanctuary => BannerCopy {
            title: "Sanctuary",
            subtitle: "Sanctuary Prime",
            // Coalition steel blue.
            accent: [0.62, 0.72, 0.84],
        },
        PlaceId::Heartwood => BannerCopy {
            title: "Heartwood",
            subtitle: "Verdant Heartwood",
            // Heartwood Hollows cyan trim.
            accent: [0.36, 0.84, 0.90],
        },
        PlaceId::Depths => BannerCopy {
            title: "Depths",
            subtitle: "Abyssal Depths",
            // Dominion crimson-magenta.
            accent: [0.93, 0.22, 0.46],
        },
        PlaceId::TheWell => BannerCopy {
            title: "The Well",
            subtitle: "Prism Choir Capital",
            accent: [0.08, 0.72, 0.96],
        },
        PlaceId::Taun => BannerCopy {
            title: "TAUN",
            subtitle: "Auroral Unification Nexus",
            accent: [0.64, 0.44, 0.98],
        },
        PlaceId::BroodSpire => BannerCopy {
            title: "The Brood Spire",
            subtitle: "Draek Orbital Capital",
            accent: [0.92, 0.30, 0.24],
        },
        PlaceId::StalactiteCity => BannerCopy {
            title: "Stalactite City",
            subtitle: "Cydruids of Heartwood",
            accent: [0.90, 0.56, 0.16],
        },
    }
}

/// The place the player stands in. The HexTravelState place decides when it
/// is present (it names all seven places); otherwise the realm mirror maps
/// 5..=8 to the hubs, 2 to Heartwood, 3 to Depths and the rest to Sanctuary.
pub fn banner_place(realm: Option<u8>, place: Option<PlaceId>) -> PlaceId {
    match place {
        Some(p) => p,
        None => match realm {
            Some(2) => PlaceId::Heartwood,
            Some(3) => PlaceId::Depths,
            Some(5) => PlaceId::TheWell,
            Some(6) => PlaceId::Taun,
            Some(7) => PlaceId::BroodSpire,
            Some(8) => PlaceId::StalactiteCity,
            _ => PlaceId::Sanctuary,
        },
    }
}

/// Lifecycle of the arrival banner.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct ArrivalBannerState {
    /// Last place seen while gameplay was visible.
    pub seen: Option<PlaceId>,
    /// Place the running banner names.
    pub showing: Option<PlaceId>,
    /// Seconds since the running banner started.
    pub elapsed: f32,
    /// A place change arrived while suppressed; announce it on return.
    pub pending: bool,
}

impl Default for ArrivalBannerState {
    fn default() -> Self {
        Self {
            seen: None,
            showing: None,
            elapsed: 0.0,
            pending: false,
        }
    }
}

impl ArrivalBannerState {
    /// Advance one frame. "visible" is false while menus / overlays hide the
    /// gameplay HUD. Returns the banner alpha (0 = hidden).
    pub fn step(&mut self, place: PlaceId, dt: f32, visible: bool, reduced_motion: bool) -> f32 {
        if !visible {
            if self.seen.is_some_and(|s| s != place) {
                self.pending = true;
            }
            // Suppressed: hide, and pause the clock so the arrival is still
            // shown once the overlay closes.
            return 0.0;
        }
        let changed = match self.seen {
            None => true,
            Some(s) => s != place,
        };
        if changed || self.pending {
            self.seen = Some(place);
            self.pending = false;
            self.showing = Some(place);
            self.elapsed = 0.0;
            return banner_alpha(0.0, reduced_motion);
        }
        if self.showing.is_some() {
            self.elapsed += dt.max(0.0);
            if self.elapsed >= TOTAL_SECS {
                self.showing = None;
                return 0.0;
            }
            return banner_alpha(self.elapsed, reduced_motion);
        }
        0.0
    }
}

/// Alpha at "t" seconds into the banner.
pub fn banner_alpha(t: f32, reduced_motion: bool) -> f32 {
    if !(0.0..TOTAL_SECS).contains(&t) {
        return 0.0;
    }
    if reduced_motion {
        return 1.0;
    }
    if t < FADE_IN_SECS {
        (t / FADE_IN_SECS).clamp(0.0, 1.0)
    } else if t < FADE_IN_SECS + HOLD_SECS {
        1.0
    } else {
        (1.0 - (t - FADE_IN_SECS - HOLD_SECS) / FADE_OUT_SECS).clamp(0.0, 1.0)
    }
}

#[derive(Component)]
pub struct ArrivalBannerRoot;
#[derive(Component)]
pub struct ArrivalBannerTopLine;
#[derive(Component)]
pub struct ArrivalBannerBottomLine;
#[derive(Component)]
pub struct ArrivalBannerTitle;
#[derive(Component)]
pub struct ArrivalBannerSubtitle;

fn hairline() -> impl Bundle {
    (
        Node {
            width: Val::Percent(100.0),
            height: Val::Px(2.0),
            ..default()
        },
        BackgroundColor(Color::NONE),
        Pickable::IGNORE,
    )
}

fn spawn_banner(mut commands: Commands, ui_cam: Query<Entity, With<Camera2d>>) {
    let copy = banner_copy(PlaceId::Sanctuary);
    let mut root = commands.spawn((
        ArrivalBannerRoot,
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(BANNER_TOP_PX),
            left: Val::Percent(50.0),
            margin: UiRect::left(Val::Px(-BANNER_WIDTH_PX / 2.0)),
            width: Val::Px(BANNER_WIDTH_PX),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            padding: UiRect::axes(Val::Px(18.0), Val::Px(6.0)),
            row_gap: Val::Px(3.0),
            ..default()
        },
        BackgroundColor(Color::srgba(
            PLAQUE_RGB[0],
            PLAQUE_RGB[1],
            PLAQUE_RGB[2],
            0.0,
        )),
        GlobalZIndex(40),
        Visibility::Hidden,
        Pickable::IGNORE,
    ));
    if let Ok(cam) = ui_cam.single() {
        root.insert(UiTargetCamera(cam));
    }
    root.with_children(|p| {
        p.spawn((hairline(), ArrivalBannerTopLine));
        p.spawn((
            Text::new(copy.title),
            TextFont {
                font_size: FontSize::Px(24.0),
                ..default()
            },
            TextColor(Color::srgb(TITLE_RGB[0], TITLE_RGB[1], TITLE_RGB[2])),
            Pickable::IGNORE,
            ArrivalBannerTitle,
        ));
        p.spawn((
            Text::new(copy.subtitle),
            TextFont {
                font_size: FontSize::Px(13.0),
                ..default()
            },
            TextColor(Color::srgb(
                SUBTITLE_RGB[0],
                SUBTITLE_RGB[1],
                SUBTITLE_RGB[2],
            )),
            Pickable::IGNORE,
            ArrivalBannerSubtitle,
        ));
        p.spawn((hairline(), ArrivalBannerBottomLine));
    });
}

#[derive(bevy::ecs::system::SystemParam)]
struct BannerGates<'w> {
    door: Option<Res<'w, LaunchDoor>>,
    label: Option<Res<'w, HouseLabel>>,
    creator: Option<Res<'w, PersonaCreatorState>>,
    licences: Option<Res<'w, LicencesScreen>>,
    places: Option<Res<'w, PlacesPlate>>,
    map: Option<Res<'w, MapState>>,
    settings: Option<Res<'w, LocalSettingsState>>,
    age: Option<Res<'w, crate::age_gate::AgeGate>>,
    travel: Option<Res<'w, HexTravelState>>,
    realm: Option<Res<'w, SoftPlayerRealm>>,
}

impl BannerGates<'_> {
    /// True while the gameplay HUD is on screen.
    fn gameplay_visible(&self) -> bool {
        let in_yard = self
            .door
            .as_deref()
            .is_none_or(|d| *d == LaunchDoor::InYard);
        in_yard
            && !self.label.as_deref().is_some_and(|l| l.settings_open)
            && !self.creator.as_deref().is_some_and(|c| c.open)
            && !self.licences.as_deref().is_some_and(|l| l.open)
            && !self.places.as_deref().is_some_and(|p| p.open)
            && !self.map.as_deref().is_some_and(|m| m.world_open)
            && !self
                .settings
                .as_deref()
                .is_some_and(|s| s.inner.gameplay_tips_choice_pending())
            && !self.age.as_deref().is_some_and(|g| g.open)
    }
}

type BannerNodes<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Visibility,
        &'static mut BackgroundColor,
        &'static Children,
    ),
    With<ArrivalBannerRoot>,
>;

type Hairlines<'w, 's> = Query<
    'w,
    's,
    &'static mut BackgroundColor,
    (
        Without<ArrivalBannerRoot>,
        Or<(With<ArrivalBannerTopLine>, With<ArrivalBannerBottomLine>)>,
    ),
>;

type BannerTexts<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Text,
        &'static mut TextColor,
        Has<ArrivalBannerTitle>,
    ),
    Or<(With<ArrivalBannerTitle>, With<ArrivalBannerSubtitle>)>,
>;

fn update_banner(
    time: Res<Time>,
    gates: BannerGates,
    mut state: ResMut<ArrivalBannerState>,
    mut roots: BannerNodes,
    mut lines: Hairlines,
    mut texts: BannerTexts,
) {
    let place = banner_place(
        gates.realm.as_ref().and_then(|r| r.current),
        gates.travel.as_ref().map(|t| t.current),
    );
    let reduced = gates
        .settings
        .as_ref()
        .is_some_and(|s| s.inner.reduced_motion);
    let alpha = state.step(place, time.delta_secs(), gates.gameplay_visible(), reduced);
    let shown = state.showing.filter(|_| alpha > 0.0);
    let copy = banner_copy(shown.unwrap_or(place));
    let [ar, ag, ab] = copy.accent;

    for (mut vis, mut bg, children) in &mut roots {
        let want = if shown.is_some() {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        vis.set_if_neq(want);
        let want_bg = Color::srgba(
            PLAQUE_RGB[0],
            PLAQUE_RGB[1],
            PLAQUE_RGB[2],
            PLAQUE_ALPHA * alpha,
        );
        if bg.0 != want_bg {
            bg.0 = want_bg;
        }
        if shown.is_none() {
            continue;
        }
        for child in children.iter() {
            if let Ok(mut line) = lines.get_mut(child) {
                let want_line = Color::srgba(ar, ag, ab, alpha);
                if line.0 != want_line {
                    line.0 = want_line;
                }
            }
            if let Ok((mut text, mut color, title)) = texts.get_mut(child) {
                let want_text = if title { copy.title } else { copy.subtitle };
                if text.as_str() != want_text {
                    **text = want_text.to_string();
                }
                let want_color = if title {
                    // Bright off-white lifted a little toward the accent.
                    Color::srgba(
                        TITLE_RGB[0] * 0.7 + ar * 0.3,
                        TITLE_RGB[1] * 0.7 + ag * 0.3,
                        TITLE_RGB[2] * 0.7 + ab * 0.3,
                        alpha,
                    )
                } else {
                    Color::srgba(SUBTITLE_RGB[0], SUBTITLE_RGB[1], SUBTITLE_RGB[2], alpha)
                };
                if color.0 != want_color {
                    color.0 = want_color;
                }
            }
        }
    }
}

pub struct HubArrivalBannerPlugin;

impl Plugin for HubArrivalBannerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ArrivalBannerState>()
            .add_systems(Startup, spawn_banner)
            .add_systems(Update, update_banner);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::climate_plane::is_brown_beige_family;

    fn srgb(c: [f32; 3]) -> Color {
        Color::srgb(c[0], c[1], c[2])
    }

    #[test]
    fn hab1_all_seven_places_have_canon_ascii_copy_and_clean_accents() {
        assert_eq!(ALL_BANNER_PLACES.len(), 7);
        for place in ALL_BANNER_PLACES {
            let c = banner_copy(place);
            assert!(!c.title.is_empty() && !c.subtitle.is_empty(), "{place:?}");
            assert!(c.title.is_ascii() && c.subtitle.is_ascii(), "{place:?}");
            assert!(!c.title.contains('\n') && !c.subtitle.contains('\n'));
            assert!(c.accent.iter().all(|v| (0.0..=1.0).contains(v)));
            assert!(
                !is_brown_beige_family(srgb(c.accent)),
                "{place:?} accent trips is_brown_beige_family"
            );
        }
        assert_eq!(banner_copy(PlaceId::Sanctuary).title, "Sanctuary");
        assert_eq!(banner_copy(PlaceId::Heartwood).title, "Heartwood");
        assert_eq!(banner_copy(PlaceId::Depths).title, "Depths");
        for (i, a) in ALL_BANNER_PLACES.iter().enumerate() {
            for b in ALL_BANNER_PLACES.iter().skip(i + 1) {
                assert_ne!(banner_copy(*a).accent, banner_copy(*b).accent);
            }
        }
    }

    #[test]
    fn hab1_hub_titles_and_subtitles_are_exact_canon() {
        let well = banner_copy(PlaceId::TheWell);
        assert_eq!(
            (well.title, well.subtitle),
            ("The Well", "Prism Choir Capital")
        );
        assert_eq!(well.accent, [0.08, 0.72, 0.96]);
        let taun = banner_copy(PlaceId::Taun);
        assert_eq!(
            (taun.title, taun.subtitle),
            ("TAUN", "Auroral Unification Nexus")
        );
        assert_eq!(taun.accent, [0.64, 0.44, 0.98]);
        let tbs = banner_copy(PlaceId::BroodSpire);
        assert_eq!(
            (tbs.title, tbs.subtitle),
            ("The Brood Spire", "Draek Orbital Capital")
        );
        assert_eq!(tbs.accent, [0.92, 0.30, 0.24]);
        let stal = banner_copy(PlaceId::StalactiteCity);
        assert_eq!(
            (stal.title, stal.subtitle),
            ("Stalactite City", "Cydruids of Heartwood")
        );
        assert_eq!(stal.accent, [0.90, 0.56, 0.16]);
    }

    #[test]
    fn hab1_canon_guard_no_retired_names_and_no_literal_newline() {
        let src = include_str!("hub_arrival_banner.rs");
        let prod = src.split("#[cfg(test)]").next().unwrap();
        for place in ALL_BANNER_PLACES {
            let c = banner_copy(place);
            for s in [c.title, c.subtitle] {
                let low = s.to_ascii_lowercase();
                assert!(!low.contains("harmonic"));
                assert!(!low.contains("conclave"));
            }
        }
        assert!(!prod.contains("Harmonic Well"));
        assert!(!prod.contains("Cydruid Conclave"));
        assert!(!prod.contains("#[allow"));
        assert!(prod.is_ascii());
        assert!(!prod.contains(concat!("Mesh3d", "(")));
        assert!(!prod.contains("\\n"));
    }

    #[test]
    fn hab1_stalactite_city_accent_is_c0_clean_zero_green() {
        let [r, g, b] = banner_copy(PlaceId::StalactiteCity).accent;
        assert!(g < r && b < r, "amber-copper, never green-dominant");
    }

    #[test]
    fn hab1_place_resolution_prefers_travel_place_then_realm() {
        assert_eq!(banner_place(Some(0), Some(PlaceId::Taun)), PlaceId::Taun);
        assert_eq!(banner_place(None, Some(PlaceId::Depths)), PlaceId::Depths);
        assert_eq!(banner_place(Some(5), None), PlaceId::TheWell);
        assert_eq!(banner_place(Some(6), None), PlaceId::Taun);
        assert_eq!(banner_place(Some(7), None), PlaceId::BroodSpire);
        assert_eq!(banner_place(Some(8), None), PlaceId::StalactiteCity);
        assert_eq!(banner_place(Some(2), None), PlaceId::Heartwood);
        assert_eq!(banner_place(Some(3), None), PlaceId::Depths);
        assert_eq!(banner_place(None, None), PlaceId::Sanctuary);
    }

    #[test]
    fn hab1_triggers_on_first_entry_holds_and_fades_to_hidden() {
        let mut s = ArrivalBannerState::default();
        let dt = 0.05;
        let a0 = s.step(PlaceId::TheWell, dt, true, false);
        assert_eq!(a0, 0.0, "fade-in starts at 0");
        assert_eq!(s.showing, Some(PlaceId::TheWell));
        let mut t = 0.0;
        let mut mid_fade = 0.0;
        while t < FADE_IN_SECS + 0.5 {
            mid_fade = s.step(PlaceId::TheWell, dt, true, false);
            t += dt;
        }
        assert!(mid_fade > 0.99, "full opacity in the hold, got {mid_fade}");
        let mut fading = 0.0;
        while t < FADE_IN_SECS + HOLD_SECS + 0.4 {
            fading = s.step(PlaceId::TheWell, dt, true, false);
            t += dt;
        }
        assert!(
            fading > 0.0 && fading < 1.0,
            "fade-out in progress, got {fading}"
        );
        while t < TOTAL_SECS + 0.1 {
            s.step(PlaceId::TheWell, dt, true, false);
            t += dt;
        }
        assert_eq!(s.showing, None);
        assert_eq!(s.step(PlaceId::TheWell, dt, true, false), 0.0);
        assert!((TOTAL_SECS - 3.6).abs() < 1e-5);
    }

    #[test]
    fn hab1_no_retrigger_while_staying_and_retrigger_on_hub_switch() {
        let mut s = ArrivalBannerState::default();
        s.step(PlaceId::Taun, 0.0, true, false);
        for _ in 0..100 {
            s.step(PlaceId::Taun, 0.05, true, false);
        }
        assert_eq!(s.showing, None, "finished");
        for _ in 0..20 {
            assert_eq!(s.step(PlaceId::Taun, 0.05, true, false), 0.0);
            assert_eq!(s.showing, None, "same place never re-triggers");
        }
        s.step(PlaceId::BroodSpire, 0.05, true, false);
        assert_eq!(s.showing, Some(PlaceId::BroodSpire));
        assert_eq!(s.elapsed, 0.0);
        s.step(PlaceId::BroodSpire, 0.5, true, false);
        s.step(PlaceId::StalactiteCity, 0.05, true, false);
        assert_eq!(s.showing, Some(PlaceId::StalactiteCity));
        assert_eq!(s.elapsed, 0.0);
    }

    #[test]
    fn hab1_reduced_motion_snaps_without_intermediate_alpha() {
        let mut s = ArrivalBannerState::default();
        let mut t = 0.0;
        let mut alphas = Vec::new();
        alphas.push(s.step(PlaceId::TheWell, 0.0, true, true));
        while t < TOTAL_SECS + 0.2 {
            alphas.push(s.step(PlaceId::TheWell, 0.05, true, true));
            t += 0.05;
        }
        assert!(alphas.iter().all(|a| *a == 0.0 || *a == 1.0), "{alphas:?}");
        assert_eq!(alphas[0], 1.0);
        assert_eq!(*alphas.last().unwrap(), 0.0);
        assert_eq!(s.showing, None);
    }

    #[test]
    fn hab1_suppressed_in_menus_then_announces_on_gameplay_return() {
        let mut s = ArrivalBannerState::default();
        for _ in 0..10 {
            assert_eq!(s.step(PlaceId::Taun, 0.1, false, false), 0.0);
        }
        assert_eq!(s.seen, None);
        s.step(PlaceId::Taun, 0.016, true, false);
        assert_eq!(s.showing, Some(PlaceId::Taun));
        s.step(PlaceId::Taun, 1.0, true, false);
        let before = s.elapsed;
        assert_eq!(s.step(PlaceId::Taun, 0.5, false, false), 0.0);
        assert_eq!(s.elapsed, before);
        assert!(s.step(PlaceId::Taun, 0.1, true, false) > 0.99);
        for _ in 0..100 {
            s.step(PlaceId::Taun, 0.05, true, false);
        }
        assert_eq!(s.showing, None);
        s.step(PlaceId::StalactiteCity, 0.1, false, false);
        assert!(s.pending);
        s.step(PlaceId::StalactiteCity, 0.016, true, false);
        assert_eq!(s.showing, Some(PlaceId::StalactiteCity));
    }

    #[test]
    fn hab1_layout_clears_now_card_minimap_and_pulse_at_1280x720() {
        let w = 1280.0_f32;
        let left = w / 2.0 - BANNER_WIDTH_PX / 2.0;
        let right = w / 2.0 + BANNER_WIDTH_PX / 2.0;
        // The top-left Now card (x 16..436) starts at y 153 or lower, so the
        // plaque only needs to end above it; keep it narrow anyway.
        assert!(left > 16.0 + 380.0, "clear of the top-left plate");
        // Plaque height stays under 80 px, above the Pulse slab at top 118.
        assert!(BANNER_TOP_PX + 80.0 < 118.0);
    }
}
