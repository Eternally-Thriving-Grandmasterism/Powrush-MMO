/*!
 * Resonance Flavors — soft asymmetric mastery coloring (v21.96.0)
 *
 * Cycle: **G** (Gestalt / resonance — ergonomic left-hand)
 *
 * PATSAGi + TOLC 8 · Contact: info@Rathor.ai · Yoi ⚡
 */

use bevy::prelude::*;

use crate::abundance_journey_echo::{AbundanceJourneyEcho, JourneyKind};
use crate::living_practice_loop::LivingPracticeText;
use crate::hour_sacred::HourSacred;
use crate::soft_play_bindings;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ResonanceFlavor {
    #[default]
    BalancedFlow,
    DurableSteward,
    AdaptiveHorizon,
}

impl ResonanceFlavor {
    pub fn title(self) -> &'static str {
        match self {
            ResonanceFlavor::BalancedFlow => "Balanced Flow",
            ResonanceFlavor::DurableSteward => "Durable Steward",
            ResonanceFlavor::AdaptiveHorizon => "Adaptive Horizon",
        }
    }

    pub fn line(self) -> &'static str {
        match self {
            ResonanceFlavor::BalancedFlow => {
                "Share-leaning care · harmonic allocation · others may thrive now"
            }
            ResonanceFlavor::DurableSteward => {
                "Foundation-leaning reserve · enduring bases · future thriving held"
            }
            ResonanceFlavor::AdaptiveHorizon => {
                "Exploratory ingenuity · sparse yields · choose under uncertainty"
            }
        }
    }

    pub fn accent(self) -> Color {
        match self {
            ResonanceFlavor::BalancedFlow => Color::srgb(0.72, 0.98, 0.86),
            ResonanceFlavor::DurableSteward => Color::srgb(0.78, 0.88, 1.0),
            ResonanceFlavor::AdaptiveHorizon => Color::srgb(1.0, 0.92, 0.70),
        }
    }

    pub fn next(self) -> Self {
        match self {
            ResonanceFlavor::BalancedFlow => ResonanceFlavor::DurableSteward,
            ResonanceFlavor::DurableSteward => ResonanceFlavor::AdaptiveHorizon,
            ResonanceFlavor::AdaptiveHorizon => ResonanceFlavor::BalancedFlow,
        }
    }

    pub fn soft_allocate_hint(self) -> &'static str {
        match self {
            ResonanceFlavor::BalancedFlow => "Resonance leans Flow outward (still fully free)",
            ResonanceFlavor::DurableSteward => "Resonance leans Steward reserve (still fully free)",
            ResonanceFlavor::AdaptiveHorizon => "Resonance explores both paths under uncertainty",
        }
    }
}

#[derive(Resource, Debug)]
pub struct ResonanceState {
    pub current: ResonanceFlavor,
    pub shifts: u32,
}

impl Default for ResonanceState {
    fn default() -> Self {
        Self {
            current: ResonanceFlavor::BalancedFlow,
            shifts: 0,
        }
    }
}

pub struct ResonanceFlavorsPlugin;

impl Plugin for ResonanceFlavorsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ResonanceState>().add_systems(
            Update,
            (cycle_resonance, tint_practice_strip_by_resonance),
        );
    }
}

fn cycle_resonance(
    keyboard: Res<ButtonInput<KeyCode>>,
    hour: Res<HourSacred>,
    mut state: ResMut<ResonanceState>,
    mut echo: ResMut<AbundanceJourneyEcho>,
) {
    // Slice 4: Charter G is Voice sash. Peace already swallows G.
    let _ = (keyboard, hour, &mut *state, &mut *echo);
}


fn tint_practice_strip_by_resonance(
    state: Res<ResonanceState>,
    mut query: Query<&mut TextColor, With<LivingPracticeText>>,
) {
    if !state.is_changed() {
        return;
    }
    let accent = state.current.accent();
    for mut color in &mut query {
        if color.0 != Color::srgb(1.0, 0.95, 0.55) {
            color.0 = accent;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cycles_all_three() {
        let a = ResonanceFlavor::BalancedFlow;
        assert_eq!(a.next(), ResonanceFlavor::DurableSteward);
        assert_eq!(a.next().next(), ResonanceFlavor::AdaptiveHorizon);
        assert_eq!(a.next().next().next(), ResonanceFlavor::BalancedFlow);
    }

    // RESONANCE-FLAVORS-EDGE-TESTS-1: defaults, the three-cycle, accents, the soft hints and the
    // practice-strip tint (change-gated, highlight kept). Tests only.
    const ALL: [ResonanceFlavor; 3] = [
        ResonanceFlavor::BalancedFlow,
        ResonanceFlavor::DurableSteward,
        ResonanceFlavor::AdaptiveHorizon,
    ];
    const HIGHLIGHT: Color = Color::srgb(1.0, 0.95, 0.55);

    #[test]
    fn rfe1_defaults_start_balanced_with_no_shifts() {
        assert_eq!(ResonanceFlavor::default(), ResonanceFlavor::BalancedFlow);
        let state = ResonanceState::default();
        assert_eq!(
            (state.current, state.shifts),
            (ResonanceFlavor::BalancedFlow, 0)
        );
    }

    #[test]
    fn rfe1_next_is_a_single_three_cycle() {
        for f in ALL {
            assert_ne!(f.next(), f, "{f:?} never maps to itself");
            assert_eq!(f.next().next().next(), f, "{f:?} returns after three steps");
            assert_ne!(f.next().next(), f, "{f:?} is not a two-cycle");
        }
        let mut seen = vec![];
        let mut f = ResonanceFlavor::BalancedFlow;
        for _ in 0..3 {
            seen.push(f);
            f = f.next();
        }
        assert_eq!(
            seen,
            ALL.to_vec(),
            "visits every flavor once, in declared order"
        );
    }

    #[test]
    fn rfe1_each_flavor_has_its_own_words_and_hint() {
        for (i, a) in ALL.iter().enumerate() {
            for texts in [a.title(), a.line(), a.soft_allocate_hint()] {
                assert!(!texts.trim().is_empty());
            }
            for b in &ALL[i + 1..] {
                assert_ne!(a.title(), b.title());
                assert_ne!(a.line(), b.line());
                assert_ne!(a.soft_allocate_hint(), b.soft_allocate_hint());
            }
        }
        // The hints keep the choice free for the two path-leaning flavors.
        assert!(ResonanceFlavor::BalancedFlow
            .soft_allocate_hint()
            .contains("still fully free"));
        assert!(ResonanceFlavor::DurableSteward
            .soft_allocate_hint()
            .contains("still fully free"));
    }

    #[test]
    fn rfe1_accents_are_pinned_distinct_and_never_the_highlight() {
        assert_eq!(
            ResonanceFlavor::BalancedFlow.accent(),
            Color::srgb(0.72, 0.98, 0.86)
        );
        assert_eq!(
            ResonanceFlavor::DurableSteward.accent(),
            Color::srgb(0.78, 0.88, 1.0)
        );
        assert_eq!(
            ResonanceFlavor::AdaptiveHorizon.accent(),
            Color::srgb(1.0, 0.92, 0.70)
        );
        for (i, a) in ALL.iter().enumerate() {
            assert_ne!(a.accent(), HIGHLIGHT, "{a:?} would be skipped by the tint");
            for b in &ALL[i + 1..] {
                assert_ne!(a.accent(), b.accent());
            }
        }
    }

    fn strip_world(current: ResonanceFlavor) -> (World, Vec<Entity>, Entity) {
        let mut world = World::new();
        world.insert_resource(ResonanceState { current, shifts: 0 });
        let lines: Vec<Entity> = [Color::WHITE, Color::srgb(0.2, 0.3, 0.4), HIGHLIGHT]
            .into_iter()
            .map(|c| world.spawn((LivingPracticeText, TextColor(c))).id())
            .collect();
        let other = world.spawn(TextColor(Color::BLACK)).id();
        (world, lines, other)
    }

    fn tint_of(world: &World, e: Entity) -> Color {
        world.get::<TextColor>(e).unwrap().0
    }

    #[test]
    fn rfe1_tint_paints_strip_lines_but_keeps_the_highlight_and_other_text() {
        let (mut world, lines, other) = strip_world(ResonanceFlavor::DurableSteward);
        let mut schedule = Schedule::default();
        schedule.add_systems(tint_practice_strip_by_resonance);
        schedule.run(&mut world);
        let accent = ResonanceFlavor::DurableSteward.accent();
        assert_eq!(tint_of(&world, lines[0]), accent);
        assert_eq!(tint_of(&world, lines[1]), accent);
        assert_eq!(
            tint_of(&world, lines[2]),
            HIGHLIGHT,
            "the bright line is left alone"
        );
        assert_eq!(
            tint_of(&world, other),
            Color::BLACK,
            "text outside the strip is untouched"
        );
    }

    #[test]
    fn rfe1_tint_runs_only_when_the_state_changed() {
        let (mut world, lines, _) = strip_world(ResonanceFlavor::BalancedFlow);
        let mut schedule = Schedule::default();
        schedule.add_systems(tint_practice_strip_by_resonance);
        schedule.run(&mut world);
        assert_eq!(
            tint_of(&world, lines[0]),
            ResonanceFlavor::BalancedFlow.accent()
        );
        // Something else recolors a line; with no state change the next frame must not fight it.
        let theirs = Color::srgb(0.9, 0.1, 0.1);
        world.get_mut::<TextColor>(lines[0]).unwrap().0 = theirs;
        schedule.run(&mut world);
        assert_eq!(
            tint_of(&world, lines[0]),
            theirs,
            "unchanged state: no repaint"
        );
        // A real shift repaints it with the new accent.
        world.resource_mut::<ResonanceState>().current = ResonanceFlavor::AdaptiveHorizon;
        schedule.run(&mut world);
        assert_eq!(
            tint_of(&world, lines[0]),
            ResonanceFlavor::AdaptiveHorizon.accent()
        );
        assert_eq!(tint_of(&world, lines[2]), HIGHLIGHT);
    }

    #[test]
    fn rfe1_cycle_resonance_leaves_state_alone() {
        // Charter G is the Voice sash now; the system must not shift flavors or count shifts.
        let mut world = World::new();
        world.insert_resource(ButtonInput::<KeyCode>::default());
        world.insert_resource(HourSacred::default());
        world.insert_resource(ResonanceState {
            current: ResonanceFlavor::DurableSteward,
            shifts: 4,
        });
        world.insert_resource(AbundanceJourneyEcho::default());
        let mut keys = world.resource_mut::<ButtonInput<KeyCode>>();
        keys.press(KeyCode::KeyG);
        let mut schedule = Schedule::default();
        schedule.add_systems(cycle_resonance);
        schedule.run(&mut world);
        let state = world.resource::<ResonanceState>();
        assert_eq!(
            (state.current, state.shifts),
            (ResonanceFlavor::DurableSteward, 4)
        );
    }
}
