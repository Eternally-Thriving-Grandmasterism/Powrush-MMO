/*!
 * Hands Memory — v22.12.0
 *
 * Tend the same climate and the hands get surer. Not XP.
 * Contact: info@Rathor.ai | Yoi ⚡
 */

use bevy::prelude::*;

use crate::harvest_feel::SoftRbePool;
use crate::living_practice_loop::SoftPlayerRealm;
use crate::world_answer::{AnswerKind, WorldAnswer};

/// Tend count where the hands are as sure as this hour allows.
const HANDS_CAP: u32 = 8;

#[derive(Resource, Debug)]
pub struct HandsMemory {
    pub tends: [u32; 5],
}

impl Default for HandsMemory {
    fn default() -> Self {
        Self { tends: [0; 5] }
    }
}

impl HandsMemory {
    pub fn idx(realm: Option<u8>) -> usize {
        realm.unwrap_or(0).min(4) as usize
    }

    pub fn mul(&self, realm: Option<u8>) -> f32 {
        let n = self.tends[Self::idx(realm)].min(HANDS_CAP);
        1.0 + n as f32 * 0.05
    }

    pub fn note_tend(&mut self, realm: Option<u8>) {
        let i = Self::idx(realm);
        self.tends[i] = self.tends[i].saturating_add(1);
    }
}

pub struct HandsMemoryPlugin;

impl Plugin for HandsMemoryPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HandsMemory>()
            .add_systems(
                Update,
                (note_skilled_tend, apply_skill_bonus, note_hands_remember).chain(),
            );
    }
}

fn note_skilled_tend(
    answer: Res<WorldAnswer>,
    realm: Res<SoftPlayerRealm>,
    mut hands: ResMut<HandsMemory>,
) {
    if answer.is_changed() && answer.kind == AnswerKind::Tend {
        hands.note_tend(realm.current);
    }
}

fn apply_skill_bonus(
    answer: Res<WorldAnswer>,
    realm: Res<SoftPlayerRealm>,
    hands: Res<HandsMemory>,
    mut pool: ResMut<SoftRbePool>,
) {
    if !answer.is_changed() || answer.kind != AnswerKind::Tend {
        return;
    }
    let extra = (hands.mul(realm.current) - 1.0) * 0.15;
    if extra > 0.0 {
        pool.harmony += extra;
        pool.joy += extra * 0.4;
    }
}

/// `{place} · the hands remember` — one line for the existing journey feed.
fn hands_remember_line(place: &str) -> String {
    format!("{place} · the hands remember")
}

/// True only when this climate's tend count has landed on the cap.
fn hands_remember_at_cap(count: u32) -> bool {
    count == HANDS_CAP
}

/// After a Tend, if this climate's hands just reached the cap, name the Place
/// once in the Abundance Journey feed. No travel or no echo means no line.
fn note_hands_remember(
    answer: Res<WorldAnswer>,
    realm: Res<SoftPlayerRealm>,
    hands: Res<HandsMemory>,
    travel: Option<Res<crate::hex_travel::HexTravelState>>,
    mut echo: Option<ResMut<crate::abundance_journey_echo::AbundanceJourneyEcho>>,
) {
    if !answer.is_changed() || answer.kind != AnswerKind::Tend {
        return;
    }
    let count = hands.tends[HandsMemory::idx(realm.current)];
    if !hands_remember_at_cap(count) {
        return;
    }
    let Some(place) = travel.as_ref().map(|state| state.chip_name()) else {
        return;
    };
    let Some(echo) = echo.as_mut() else {
        return;
    };
    let text = hands_remember_line(place);
    if echo.lines.iter().any(|existing| existing.text == text) {
        return;
    }
    echo.push(crate::abundance_journey_echo::JourneyKind::Note, text);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hands_remember_line_names_the_place() {
        assert_eq!(
            hands_remember_line("Heartwood"),
            "Heartwood · the hands remember"
        );
    }

    #[test]
    fn hands_remember_predicate_is_true_only_at_the_cap() {
        assert!(!hands_remember_at_cap(7));
        assert!(hands_remember_at_cap(8));
        assert!(!hands_remember_at_cap(9));
        assert_eq!(HANDS_CAP, 8);
    }

    #[test]
    fn hands_remember_copy_skips_market_words_and_peace_well_words() {
        let line = hands_remember_line("Heartwood");
        let low = line.to_lowercase();
        for banned in ["threshold", "gold", "market", "xp", "level"] {
            assert!(!low.contains(banned), "{banned}");
        }
        // Peace well slab words (`skirmish_well_word`): Idle, Glowing, Tended, Resting, Stressed.
        for well in ["Idle", "Glowing", "Tended", "Resting", "Stressed"] {
            assert!(!low.contains(&well.to_lowercase()), "{well}");
        }
    }

    // HANDS-MEMORY-EDGE-TESTS-1: climate slots, the 0.05 per tend curve and its cap, the three
    // systems through a real Schedule (change-gated), and the once-only "hands remember" line.
    // Tests only.
    use crate::abundance_journey_echo::{AbundanceJourneyEcho, JourneyKind};
    use crate::hex_travel::HexTravelState;
    use shared::hex_travel::PlaceId;

    fn world_with(realm: Option<u8>, hands: [u32; 5]) -> World {
        let mut world = World::new();
        world.insert_resource(WorldAnswer::default());
        world.insert_resource(SoftPlayerRealm { current: realm });
        world.insert_resource(HandsMemory { tends: hands });
        world.insert_resource(SoftRbePool::default());
        world.insert_resource(HexTravelState {
            current: PlaceId::Heartwood,
        });
        world.insert_resource(AbundanceJourneyEcho::default());
        world
    }

    fn tend(world: &mut World, kind: AnswerKind) {
        world.resource_mut::<WorldAnswer>().kind = kind;
    }

    fn chain() -> Schedule {
        let mut schedule = Schedule::default();
        schedule.add_systems((note_skilled_tend, apply_skill_bonus, note_hands_remember).chain());
        schedule
    }

    fn lines(world: &World) -> Vec<(String, JourneyKind)> {
        world
            .resource::<AbundanceJourneyEcho>()
            .lines
            .iter()
            .map(|l| (l.text.clone(), l.kind))
            .collect()
    }

    #[test]
    fn hme1_realm_slots_clamp_and_share_the_unknown_slot() {
        assert_eq!(HandsMemory::idx(None), 0);
        for r in 0u8..=4 {
            assert_eq!(HandsMemory::idx(Some(r)), r as usize);
        }
        for r in [5u8, 9, 255] {
            assert_eq!(
                HandsMemory::idx(Some(r)),
                4,
                "realm {r} lands in the last slot"
            );
        }
        let mut h = HandsMemory::default();
        h.note_tend(None);
        h.note_tend(Some(0));
        h.note_tend(Some(200));
        assert_eq!(h.tends, [2, 0, 0, 0, 1]);
    }

    #[test]
    fn hme1_mul_grows_five_percent_a_tend_and_stops_at_the_cap() {
        let mut h = HandsMemory::default();
        assert_eq!(h.mul(Some(2)), 1.0);
        for n in 1..=HANDS_CAP {
            h.note_tend(Some(2));
            assert!(
                (h.mul(Some(2)) - (1.0 + n as f32 * 0.05)).abs() < 1e-6,
                "{n} tends"
            );
        }
        let at_cap = h.mul(Some(2));
        assert!((at_cap - 1.4).abs() < 1e-6);
        for _ in 0..50 {
            h.note_tend(Some(2));
        }
        assert_eq!(
            h.mul(Some(2)),
            at_cap,
            "past the cap the hands are no surer"
        );
        assert_eq!(h.mul(Some(1)), 1.0, "other climates keep their own count");
        assert_eq!(h.tends[2], HANDS_CAP + 50, "the count itself keeps going");
        // No wrap at the top of the counter.
        h.tends[3] = u32::MAX;
        h.note_tend(Some(3));
        assert_eq!(h.tends[3], u32::MAX);
        assert_eq!(h.mul(Some(3)), at_cap);
    }

    #[test]
    fn hme1_only_a_fresh_tend_answer_counts_for_the_current_climate() {
        for kind in [
            AnswerKind::Idle,
            AnswerKind::Take,
            AnswerKind::Flow,
            AnswerKind::Reserve,
        ] {
            let mut world = world_with(Some(3), [0; 5]);
            tend(&mut world, kind);
            chain().run(&mut world);
            assert_eq!(world.resource::<HandsMemory>().tends, [0; 5], "{kind:?}");
            assert_eq!(world.resource::<SoftRbePool>().harmony, 0.0);
        }
        let mut world = world_with(Some(3), [0; 5]);
        let mut schedule = chain();
        tend(&mut world, AnswerKind::Tend);
        schedule.run(&mut world);
        assert_eq!(world.resource::<HandsMemory>().tends, [0, 0, 0, 1, 0]);
        schedule.run(&mut world);
        assert_eq!(
            world.resource::<HandsMemory>().tends[3],
            1,
            "an unchanged answer is not a new tend"
        );
        tend(&mut world, AnswerKind::Tend);
        schedule.run(&mut world);
        assert_eq!(world.resource::<HandsMemory>().tends[3], 2);
    }

    #[test]
    fn hme1_skill_bonus_follows_this_climates_hands_and_stops_at_the_cap() {
        // (tends already in this climate before the tend, harmony gained, joy gained)
        // The bonus is read after the tend lands, so n prior tends means mul(n + 1).
        let bonus = |prior: u32, others: [u32; 5], realm: Option<u8>| {
            let mut world = world_with(realm, others);
            world.resource_mut::<HandsMemory>().tends[HandsMemory::idx(realm)] = prior;
            tend(&mut world, AnswerKind::Tend);
            chain().run(&mut world);
            let pool = world.resource::<SoftRbePool>();
            (pool.harmony, pool.joy)
        };
        let (h, j) = bonus(0, [0; 5], Some(1));
        assert!(
            (h - 0.05 * 0.15).abs() < 1e-6 && (j - 0.05 * 0.15 * 0.4).abs() < 1e-6,
            "first tend: {h} {j}"
        );
        let (h, j) = bonus(3, [0; 5], Some(1));
        assert!(
            (h - 4.0 * 0.05 * 0.15).abs() < 1e-6 && (j - h * 0.4).abs() < 1e-6,
            "{h} {j}"
        );
        let (h, j) = bonus(7, [0; 5], Some(1));
        assert!(
            (h - 0.4 * 0.15).abs() < 1e-6 && (j - h * 0.4).abs() < 1e-6,
            "{h} {j}"
        );
        let capped = bonus(100, [0; 5], Some(1));
        assert!(
            (capped.0 - 0.06).abs() < 1e-6 && (capped.1 - 0.024).abs() < 1e-6,
            "{capped:?}"
        );
        // Another climate's practice doesn't leak: a first tend here is still a first tend.
        let (h, _) = bonus(0, [8, 0, 8, 8, 8], Some(1));
        assert!((h - 0.05 * 0.15).abs() < 1e-6, "{h}");
    }

    #[test]
    fn hme1_hands_remember_line_lands_once_at_the_cap_and_names_the_place() {
        let mut world = world_with(Some(2), [0; 5]);
        let place = world.resource::<HexTravelState>().chip_name();
        let mut schedule = chain();
        for n in 1..=HANDS_CAP + 3 {
            tend(&mut world, AnswerKind::Tend);
            schedule.run(&mut world);
            let want = if n < HANDS_CAP { 0 } else { 1 };
            assert_eq!(lines(&world).len(), want, "after tend {n}");
        }
        assert_eq!(
            lines(&world),
            vec![(format!("{place} · the hands remember"), JourneyKind::Note)]
        );
        assert!(world.resource::<AbundanceJourneyEcho>().dirty);
        assert_eq!(world.resource::<HandsMemory>().tends[2], HANDS_CAP + 3);
    }

    #[test]
    fn hme1_hands_remember_needs_the_cap_landing_in_this_climate_and_an_unchanged_feed_stays_put() {
        // Count 8 is already in the slot but the answer is not a tend: nothing is said.
        let mut world = world_with(Some(1), [0, HANDS_CAP, 0, 0, 0]);
        tend(&mut world, AnswerKind::Take);
        chain().run(&mut world);
        assert!(lines(&world).is_empty());
        // Cap reached in a different climate: this climate's count (7 -> 8) is what speaks.
        let mut world = world_with(Some(1), [HANDS_CAP, 7, 0, 0, 0]);
        tend(&mut world, AnswerKind::Tend);
        chain().run(&mut world);
        assert_eq!(lines(&world).len(), 1);
        let mut world = world_with(Some(1), [HANDS_CAP, 6, HANDS_CAP, 0, 0]);
        tend(&mut world, AnswerKind::Tend);
        chain().run(&mut world);
        assert!(lines(&world).is_empty(), "7th tend here is not the cap");
        // The same line already in the feed is not stacked again.
        let mut world = world_with(Some(1), [0, 7, 0, 0, 0]);
        let place = world.resource::<HexTravelState>().chip_name();
        world
            .resource_mut::<AbundanceJourneyEcho>()
            .push(JourneyKind::Note, format!("{place} · the hands remember"));
        tend(&mut world, AnswerKind::Tend);
        chain().run(&mut world);
        assert_eq!(lines(&world).len(), 1);
    }

    #[test]
    fn hme1_hands_remember_is_silent_without_travel_or_echo_and_never_panics() {
        let mut world = world_with(Some(1), [0, 7, 0, 0, 0]);
        world.remove_resource::<HexTravelState>();
        tend(&mut world, AnswerKind::Tend);
        chain().run(&mut world);
        assert!(lines(&world).is_empty(), "no place to name, no line");
        assert_eq!(
            world.resource::<HandsMemory>().tends[1],
            8,
            "the tend still counted"
        );
        let mut world = world_with(Some(1), [0, 7, 0, 0, 0]);
        world.remove_resource::<AbundanceJourneyEcho>();
        tend(&mut world, AnswerKind::Tend);
        chain().run(&mut world);
        assert_eq!(world.resource::<HandsMemory>().tends[1], 8);
    }

    #[test]
    fn hme1_bonus_and_line_wait_for_a_real_tend_and_the_plugin_orders_count_before_both() {
        // Practiced hands do not pay out on a non-Tend answer, nor again on an unchanged one.
        let mut world = world_with(Some(1), [0, 5, 0, 0, 0]);
        tend(&mut world, AnswerKind::Take);
        chain().run(&mut world);
        assert_eq!(world.resource::<SoftRbePool>().harmony, 0.0);
        let mut world = world_with(Some(1), [0, 5, 0, 0, 0]);
        let mut schedule = chain();
        tend(&mut world, AnswerKind::Tend);
        schedule.run(&mut world);
        let once = world.resource::<SoftRbePool>().harmony;
        assert!(once > 0.0);
        schedule.run(&mut world);
        assert_eq!(
            world.resource::<SoftRbePool>().harmony,
            once,
            "same answer, no second payout"
        );
        // Likewise the line: with the cap count held and the feed emptied, an unchanged answer says nothing.
        let mut world = world_with(Some(1), [0, 7, 0, 0, 0]);
        let mut schedule = chain();
        tend(&mut world, AnswerKind::Tend);
        schedule.run(&mut world);
        assert_eq!(lines(&world).len(), 1);
        world.resource_mut::<AbundanceJourneyEcho>().lines.clear();
        schedule.run(&mut world);
        assert!(lines(&world).is_empty());
        // The real plugin runs count -> bonus -> line inside one frame.
        let mut app = App::new();
        app.insert_resource(WorldAnswer::default());
        app.insert_resource(SoftPlayerRealm { current: Some(1) });
        app.insert_resource(SoftRbePool::default());
        app.insert_resource(HexTravelState {
            current: PlaceId::Heartwood,
        });
        app.insert_resource(AbundanceJourneyEcho::default());
        app.add_plugins(HandsMemoryPlugin);
        app.world_mut().resource_mut::<HandsMemory>().tends[1] = HANDS_CAP - 1;
        app.world_mut().resource_mut::<WorldAnswer>().kind = AnswerKind::Tend;
        app.update();
        assert_eq!(app.world().resource::<HandsMemory>().tends[1], HANDS_CAP);
        let harmony = app.world().resource::<SoftRbePool>().harmony;
        assert!(
            (harmony - 0.4 * 0.15).abs() < 1e-6,
            "bonus read after the count landed: {harmony}"
        );
        assert_eq!(
            lines(app.world()).len(),
            1,
            "the cap line lands the same frame"
        );
    }
}
