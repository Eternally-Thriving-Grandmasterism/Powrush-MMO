//! U8 — Heartwood Wards (seal dress).
//!
//! Wards are house / charter dress on Heartwood only. They are not a Places
//! row, not Market, and not a save slot. Look and tend change session-local
//! dress; the house book stays with the house pack.

use crate::heartwood_lamp::{
    dist_xz, in_heartwood_lamp_disk, in_heartwood_water, try_place_building, LAMP_DISK_CENTER,
    LAMP_DISK_RADIUS, WATER_POND_CENTER, WATER_POND_RADIUS,
};
use crate::hex_travel::PlaceId;
use crate::hour_two::HourTwoPack;

/// Well · Grove · Ember. Cosmetic strings only. No combat stats.
pub const WARD_SEALS: [&str; 3] = ["Well", "Grove", "Ember"];
pub const WARDS_NOTICE: &str = "Wards · E tend · Well · Grove · Ember";

/// Ground posts outside the empty lamp disk and the water bath.
/// Ring the Lip pond at footprint-clear distance (pond center 8,0 r=2).
pub const WARD_POST_CENTERS: [[f32; 3]; 3] = [
    [8.0, 0.95, 4.0],
    [11.0, 0.95, 0.0],
    [8.0, 0.95, -4.0],
];
pub const WARD_POST_SIZE: [f32; 3] = [0.28, 1.4, 0.28];
pub const WARD_FOOTPRINT_RADIUS: f32 = 0.22;
pub const WARD_USE_RADIUS: f32 = 2.2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WardVerb {
    Look,
    Tend,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WardDress {
    pub looked: bool,
    pub tends: u32,
}

impl WardDress {
    pub fn apply(&mut self, verb: WardVerb) -> &'static str {
        match verb {
            WardVerb::Look => {
                self.looked = true;
                WARDS_NOTICE
            }
            WardVerb::Tend => {
                self.looked = true;
                self.tends = self.tends.saturating_add(1);
                WARDS_NOTICE
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WardReceipt {
    pub line: &'static str,
    pub hour_three_complete: bool,
    pub embassy_seated: bool,
}

/// Session-only. The house argument is borrowed, so this hook cannot replace
/// the embassy with a Heartwood stub.
pub fn visit_wards(dress: &mut WardDress, verb: WardVerb, house: &HourTwoPack) -> WardReceipt {
    WardReceipt {
        line: dress.apply(verb),
        hour_three_complete: house.hour_three_complete,
        embassy_seated: house.embassy.seated,
    }
}

fn post_clear(center: [f32; 3]) -> bool {
    let (x, y, z) = (center[0], center[1], center[2]);
    y > 0.4
        && dist_xz(x, z, LAMP_DISK_CENTER[0], LAMP_DISK_CENTER[1]) - WARD_FOOTPRINT_RADIUS
            > LAMP_DISK_RADIUS
        && !in_heartwood_lamp_disk(x, z)
        && !in_heartwood_water(x, z)
        && dist_xz(x, z, WATER_POND_CENTER[0], WATER_POND_CENTER[1])
            > WARD_FOOTPRINT_RADIUS + WATER_POND_RADIUS
        && try_place_building(PlaceId::Heartwood, x, z).is_ok()
}

pub fn wards_are_valid() -> bool {
    WARD_POST_CENTERS.iter().copied().all(post_clear) && WARD_SEALS == ["Well", "Grove", "Ember"]
}

pub fn wards_are_market() -> bool {
    false
}

pub fn wards_are_socket_or_public_bind() -> bool {
    false
}

pub fn wards_mesh_on_sanctuary() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hex_travel::{confirm_leave, places_eligible, PlaceId};
    use crate::stranger_loop_proof::hour_three_held_fixture;

    #[test]
    fn posts_are_heartwood_dress_outside_lamp_and_water() {
        assert!(wards_are_valid());
        assert!(!wards_are_market());
        assert!(!wards_are_socket_or_public_bind());
        assert!(!wards_mesh_on_sanctuary());
    }

    #[test]
    fn look_and_tend_keep_book_places_and_sanctuary_return() {
        let house = hour_three_held_fixture();
        let before = house.clone();
        let mut dress = WardDress::default();
        let looked = visit_wards(&mut dress, WardVerb::Look, &house);
        let tended = visit_wards(&mut dress, WardVerb::Tend, &house);
        assert_eq!(looked.line, WARDS_NOTICE);
        assert_eq!(tended.line, WARDS_NOTICE);
        assert!(dress.looked);
        assert_eq!(dress.tends, 1);
        assert!(looked.hour_three_complete && tended.hour_three_complete);
        assert!(looked.embassy_seated && tended.embassy_seated);
        assert_eq!(house, before, "Wards must not write the house book");
        assert!(places_eligible(house.complete, house.hour_three_complete));
        assert_eq!(
            confirm_leave(
                house.complete,
                house.hour_three_complete,
                PlaceId::Heartwood,
                PlaceId::Sanctuary,
            ),
            Ok(PlaceId::Sanctuary)
        );
    }

    // HEARTWOOD-WARDS-TESTS-1: dress, receipt, post-placement and constant edge cases.
    // Tests only; the geometry constants are checked against each other, never changed.

    use crate::hour_two::HourTwoPack;

    #[test]
    fn hwt1_default_dress_is_unlooked_and_untended() {
        let dress = WardDress::default();
        assert!(!dress.looked);
        assert_eq!(dress.tends, 0);
    }

    #[test]
    fn hwt2_look_sets_looked_only_and_is_idempotent() {
        let mut dress = WardDress::default();
        assert_eq!(dress.apply(WardVerb::Look), WARDS_NOTICE);
        let once = dress.clone();
        for _ in 0..5 {
            dress.apply(WardVerb::Look);
        }
        assert_eq!(dress, once);
        assert!(dress.looked);
        assert_eq!(dress.tends, 0, "looking is not tending");
    }

    #[test]
    fn hwt3_tend_counts_and_implies_looked() {
        let mut dress = WardDress::default();
        assert_eq!(dress.apply(WardVerb::Tend), WARDS_NOTICE);
        assert!(dress.looked, "a tend without a look still marks looked");
        for _ in 0..9 {
            dress.apply(WardVerb::Tend);
        }
        assert_eq!(dress.tends, 10);
        dress.apply(WardVerb::Look);
        assert_eq!(dress.tends, 10, "a look after tends keeps the count");
    }

    #[test]
    fn hwt4_tend_saturates_at_u32_max() {
        let mut dress = WardDress { looked: false, tends: u32::MAX - 1 };
        dress.apply(WardVerb::Tend);
        assert_eq!(dress.tends, u32::MAX);
        dress.apply(WardVerb::Tend);
        assert_eq!(dress.tends, u32::MAX, "no overflow panic, no wrap to 0");
        assert!(dress.looked);
    }

    #[test]
    fn hwt5_receipt_mirrors_house_flags_and_never_writes_the_house() {
        for hour_three in [false, true] {
            for seated in [false, true] {
                let mut house = HourTwoPack {
                    hour_three_complete: hour_three,
                    ..HourTwoPack::default()
                };
                house.embassy.seated = seated;
                let before = house.clone();
                for verb in [WardVerb::Look, WardVerb::Tend] {
                    let mut dress = WardDress::default();
                    let receipt = visit_wards(&mut dress, verb, &house);
                    assert_eq!(
                        receipt,
                        WardReceipt {
                            line: WARDS_NOTICE,
                            hour_three_complete: hour_three,
                            embassy_seated: seated,
                        }
                    );
                    assert_eq!(dress.tends, u32::from(verb == WardVerb::Tend));
                }
                assert_eq!(house, before);
            }
        }
    }

    #[test]
    fn hwt6_notice_names_every_seal_in_order() {
        let mut from = 0;
        for seal in WARD_SEALS {
            let at = WARDS_NOTICE[from..].find(seal).map(|i| i + from);
            assert!(at.is_some(), "{seal} missing from the notice after byte {from}");
            from = at.unwrap() + seal.len();
        }
        assert!(WARDS_NOTICE.starts_with("Wards"));
        assert!(WARDS_NOTICE.contains("E tend"));
    }

    #[test]
    fn hwt7_seals_are_unique_non_empty_and_carry_no_stats() {
        for (i, a) in WARD_SEALS.iter().enumerate() {
            assert!(!a.is_empty());
            for b in &WARD_SEALS[i + 1..] {
                assert_ne!(a, b);
            }
        }
        let low = WARDS_NOTICE.to_lowercase();
        for banned in ["dps", "damage", "attack", "gold", "market", "price", "sell", "kill"] {
            assert!(!low.contains(banned), "notice mentions {banned}");
        }
    }

    #[test]
    fn hwt8_every_post_is_clear_on_its_own() {
        for (i, c) in WARD_POST_CENTERS.iter().enumerate() {
            assert!(post_clear(*c), "post {i} at {c:?}");
            assert!(!in_heartwood_lamp_disk(c[0], c[2]));
            assert!(!in_heartwood_water(c[0], c[2]));
            assert_eq!(try_place_building(PlaceId::Heartwood, c[0], c[2]), Ok(()));
        }
    }

    #[test]
    fn hwt9_posts_are_distinct_and_their_use_zones_do_not_overlap() {
        for (i, a) in WARD_POST_CENTERS.iter().enumerate() {
            for b in &WARD_POST_CENTERS[i + 1..] {
                let d = dist_xz(a[0], a[2], b[0], b[2]);
                assert!(d > 0.0, "two posts share a spot");
                assert!(d > 2.0 * WARD_USE_RADIUS, "use zones overlap: {a:?} {b:?}");
            }
        }
    }

    #[test]
    fn hwt10_use_zone_stays_clear_of_the_lamp_disk() {
        for c in WARD_POST_CENTERS {
            let d = dist_xz(c[0], c[2], LAMP_DISK_CENTER[0], LAMP_DISK_CENTER[1]);
            assert!(d - WARD_USE_RADIUS > LAMP_DISK_RADIUS, "post {c:?}");
        }
    }

    #[test]
    fn hwt11_post_size_fits_its_footprint_and_stands_on_the_ground() {
        let half_x = WARD_POST_SIZE[0] / 2.0;
        let half_z = WARD_POST_SIZE[2] / 2.0;
        let half_diag = (half_x * half_x + half_z * half_z).sqrt();
        assert!(half_diag <= WARD_FOOTPRINT_RADIUS, "post corner {half_diag} pokes past the footprint");
        assert!(WARD_POST_SIZE.iter().all(|v| *v > 0.0));
        for c in WARD_POST_CENTERS {
            // Centre height is half the post height: the post base sits on y = 0.25.
            let base = c[1] - WARD_POST_SIZE[1] / 2.0;
            assert!(base >= 0.0, "post base below ground at {c:?}");
        }
        const { assert!(WARD_FOOTPRINT_RADIUS < WARD_USE_RADIUS) };
    }

    #[test]
    fn hwt12_post_clear_refuses_each_bad_spot() {
        let good = WARD_POST_CENTERS[1];
        // Height gate is strict: y must be above 0.4.
        assert!(!post_clear([good[0], 0.4, good[2]]));
        assert!(!post_clear([good[0], 0.0, good[2]]));
        assert!(!post_clear([good[0], -1.0, good[2]]));
        assert!(post_clear([good[0], 0.41, good[2]]));
        // Inside the lamp disk, on its rim, and with the footprint touching it.
        assert!(!post_clear([0.0, 0.95, 0.0]));
        assert!(!post_clear([LAMP_DISK_RADIUS, 0.95, 0.0]));
        assert!(!post_clear([0.0, 0.95, LAMP_DISK_RADIUS + WARD_FOOTPRINT_RADIUS * 0.5]));
        // In the pond, and with the footprint touching the pond edge.
        assert!(!post_clear([WATER_POND_CENTER[0], 0.95, WATER_POND_CENTER[1]]));
        assert!(!post_clear([WATER_POND_CENTER[0], 0.95, WATER_POND_RADIUS + 0.1]));
        // Non-finite centres never pass.
        assert!(!post_clear([f32::NAN, 0.95, 0.0]));
        assert!(!post_clear([good[0], f32::NAN, good[2]]));
        assert!(!post_clear([good[0], 0.95, f32::NAN]));
    }

    #[test]
    fn hwt13_validity_and_guards_are_stable_across_calls() {
        for _ in 0..3 {
            assert!(wards_are_valid());
            assert!(!wards_are_market());
            assert!(!wards_are_socket_or_public_bind());
            assert!(!wards_mesh_on_sanctuary());
        }
    }
}
