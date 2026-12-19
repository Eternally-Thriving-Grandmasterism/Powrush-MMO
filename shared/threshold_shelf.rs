//! U7 — Threshold shelf (look + tend).
//!
//! The Threshold is a local Heartwood roof shelf, not a place row or save
//! slot. Looking and tending change only session-local shelf state; the house
//! book and embassy remain in the house pack.

use crate::climate_node::NodeState;
use crate::heartwood_lamp::{
    dist_xz, in_heartwood_lamp_disk, in_heartwood_water, try_place_building, LAMP_DISK_CENTER,
    LAMP_DISK_RADIUS, WATER_POND_CENTER, WATER_POND_RADIUS,
};
use crate::hex_travel::PlaceId;
use crate::hour_two::HourTwoPack;

pub const THRESHOLD_SHELF_CENTER: [f32; 3] = [0.0, 2.72, 6.0];
pub const THRESHOLD_SHELF_SIZE: [f32; 3] = [4.4, 0.18, 0.72];
pub const THRESHOLD_SHELF_FOOTPRINT_RADIUS: f32 = 2.23;
pub const THRESHOLD_SHELF_USE_RADIUS: f32 = 2.4;
pub const THRESHOLD_NODE_CENTER: [f32; 3] = [0.0, 3.08, 6.0];
pub const THRESHOLD_NODE_RADIUS: f32 = 0.34;
pub const THRESHOLD_PEACE_VERBS: [&str; 4] = ["Tend", "Flow", "Reserve", "Mend"];
pub const THRESHOLD_TENDED_SIGMA: f32 = 0.30;
pub const THRESHOLD_STRESSED_SIGMA: f32 = 0.55;
/// One Tend must carry sigma past `THRESHOLD_TENDED_SIGMA`, so the face leaves
/// Idle on the first Use instead of only moving a counter.
pub const THRESHOLD_TEND_SIGMA_STEP: f32 = 0.25;

#[derive(Debug, Clone, PartialEq)]
pub struct ThresholdPeaceNode {
    /// Session-local tiredness. It never aliases persisted hex climate.
    pub sigma: f32,
    pub tends: u32,
}

impl Default for ThresholdPeaceNode {
    fn default() -> Self {
        Self {
            sigma: 0.15,
            tends: 0,
        }
    }
}

impl ThresholdPeaceNode {
    /// Same well speech the Sanctuary wells already use — sigma picks the face.
    pub fn face(&self) -> NodeState {
        if self.sigma >= THRESHOLD_STRESSED_SIGMA {
            NodeState::Stressed
        } else if self.sigma >= THRESHOLD_TENDED_SIGMA {
            NodeState::Tended
        } else {
            NodeState::Idle
        }
    }

    pub fn speech(&self) -> String {
        format!(
            "Threshold node · {} · Tend / Flow / Reserve / Mend",
            self.face().label()
        )
    }

    /// One Tend. Session sigma only: no satchel, no pool, no tons, no stock.
    pub fn tend(&mut self) -> String {
        self.tends = self.tends.saturating_add(1);
        self.sigma = (self.sigma + THRESHOLD_TEND_SIGMA_STEP).clamp(0.0, 1.0);
        self.speech()
    }
}

/// What one Peace Use (E) resolves to. At the pipe it is a session Tend; the
/// global harvest Take keeps the edge everywhere else.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThresholdUse {
    Tend,
    HarvestTake,
}

/// Body within Use reach of the existing shelf. Heartwood only — Sanctuary
/// never reaches the pipe, and the reach never covers the lamp disk or water.
pub fn threshold_use_in_reach(place: PlaceId, x: f32, z: f32) -> bool {
    place == PlaceId::Heartwood
        && dist_xz(x, z, THRESHOLD_SHELF_CENTER[0], THRESHOLD_SHELF_CENTER[2])
            <= THRESHOLD_SHELF_USE_RADIUS
}

pub fn resolve_threshold_use(in_reach: bool) -> ThresholdUse {
    if in_reach {
        ThresholdUse::Tend
    } else {
        ThresholdUse::HarvestTake
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThresholdVerb {
    Look,
    Tend,
}

pub const THRESHOLD_VERBS: [ThresholdVerb; 2] = [ThresholdVerb::Look, ThresholdVerb::Tend];

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ThresholdShelfState {
    pub looked: bool,
    pub tends: u32,
}

impl ThresholdShelfState {
    pub fn apply(&mut self, verb: ThresholdVerb) -> &'static str {
        match verb {
            ThresholdVerb::Look => {
                self.looked = true;
                "Threshold shelf · E tend"
            }
            ThresholdVerb::Tend => {
                self.looked = true;
                self.tends = self.tends.saturating_add(1);
                "Threshold tended · the roof holds"
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThresholdReceipt {
    pub line: &'static str,
    pub hour_three_complete: bool,
    pub embassy_seated: bool,
}

/// Session-only action. The immutable house argument makes replacing the house
/// embassy with a Heartwood stub impossible at this hook.
pub fn visit_threshold(
    shelf: &mut ThresholdShelfState,
    verb: ThresholdVerb,
    house: &HourTwoPack,
) -> ThresholdReceipt {
    let line = shelf.apply(verb);
    ThresholdReceipt {
        line,
        hour_three_complete: house.hour_three_complete,
        embassy_seated: house.embassy.seated,
    }
}

pub fn threshold_shelf_is_valid() -> bool {
    let x = THRESHOLD_SHELF_CENTER[0];
    let y = THRESHOLD_SHELF_CENTER[1];
    let z = THRESHOLD_SHELF_CENTER[2];
    y > 2.0
        && dist_xz(x, z, LAMP_DISK_CENTER[0], LAMP_DISK_CENTER[1])
            - THRESHOLD_SHELF_FOOTPRINT_RADIUS
            > LAMP_DISK_RADIUS
        && !in_heartwood_lamp_disk(x, z)
        && !in_heartwood_water(x, z)
        && dist_xz(x, z, WATER_POND_CENTER[0], WATER_POND_CENTER[1])
            > THRESHOLD_SHELF_FOOTPRINT_RADIUS + WATER_POND_RADIUS
        && try_place_building(PlaceId::Heartwood, x, z).is_ok()
}

pub fn threshold_node_is_valid() -> bool {
    let x = THRESHOLD_NODE_CENTER[0];
    let y = THRESHOLD_NODE_CENTER[1];
    let z = THRESHOLD_NODE_CENTER[2];
    y > THRESHOLD_SHELF_CENTER[1]
        && dist_xz(x, z, LAMP_DISK_CENTER[0], LAMP_DISK_CENTER[1]) - THRESHOLD_NODE_RADIUS
            > LAMP_DISK_RADIUS
        && dist_xz(x, z, WATER_POND_CENTER[0], WATER_POND_CENTER[1]) - THRESHOLD_NODE_RADIUS
            > WATER_POND_RADIUS
        && !in_heartwood_lamp_disk(x, z)
        && !in_heartwood_water(x, z)
        && try_place_building(PlaceId::Heartwood, x, z).is_ok()
}

pub fn threshold_is_market() -> bool {
    false
}

pub fn threshold_is_socket_or_public_bind() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::climate_node::LivedHour;
    use crate::hex_protocol::Op;
    use crate::hex_travel::{confirm_leave, places_eligible, PlaceId};
    use crate::shard_climate::ShardClimate;
    use crate::stranger_loop_proof::hour_three_held_fixture;
    use crate::week_audit::WeekAudit;

    #[test]
    fn shelf_fills_roof_outside_lamp_and_water() {
        assert!(threshold_shelf_is_valid());
        assert!(threshold_node_is_valid());
        assert_eq!(THRESHOLD_VERBS, [ThresholdVerb::Look, ThresholdVerb::Tend]);
        assert!(!threshold_is_market());
        assert!(!threshold_is_socket_or_public_bind());
    }

    #[test]
    fn peace_node_speaks_four_existing_verbs_from_sigma() {
        let mut node = ThresholdPeaceNode::default();
        assert_eq!(node.face(), NodeState::Idle);
        let idle = node.speech();
        for verb in THRESHOLD_PEACE_VERBS {
            assert!(idle.contains(verb), "speech omitted {verb}: {idle}");
        }
        assert_eq!(idle.matches('/').count(), THRESHOLD_PEACE_VERBS.len() - 1);
        assert_eq!(THRESHOLD_PEACE_VERBS.len(), 4);
        assert_eq!(Op::Take.as_str(), "take", "global Take remains available");
        assert!(!THRESHOLD_PEACE_VERBS.contains(&"Take"));
        assert!(!node.speech().contains("Credit"));
        assert!(!node.speech().contains("Lethal"));

        // Keeping on tending reads tired, still from sigma alone.
        let _ = node.tend();
        let stressed = node.tend();
        assert_eq!(node.face(), NodeState::Stressed);
        assert!(stressed.contains("Stressed"));

        let mut week = WeekAudit::default();
        week.sync_from_climate(3, 2);
        assert!(week.slab_line().contains("3 tons"));
    }

    /// Steward walk: face the node, one E, the spoken line must leave Idle.
    #[test]
    fn one_tend_leaves_idle_on_the_spoken_line() {
        let mut node = ThresholdPeaceNode::default();
        let idle = node.speech();
        assert!(idle.contains("Idle"));

        let after_one_e = node.tend();

        assert_ne!(after_one_e, idle, "one E must change the spoken line");
        assert!(
            !after_one_e.contains("Idle"),
            "Idle on the slab after one Tend is a fail: {after_one_e}"
        );
        assert_eq!(node.face(), NodeState::Tended);
        assert_eq!(after_one_e, node.speech(), "the slab keeps the tended face");
        // Same four verbs, no fifth.
        for verb in THRESHOLD_PEACE_VERBS {
            assert!(after_one_e.contains(verb));
        }
        assert_eq!(
            after_one_e.matches('/').count(),
            THRESHOLD_PEACE_VERBS.len() - 1
        );
        assert!(!after_one_e.contains("Take"));
    }

    /// That E is a Tend at the pipe; Take stays the choice away from it.
    #[test]
    fn use_at_the_pipe_is_tend_and_take_lives_elsewhere() {
        let (sx, sz) = (THRESHOLD_SHELF_CENTER[0], THRESHOLD_SHELF_CENTER[2]);
        assert!(threshold_use_in_reach(PlaceId::Heartwood, sx, sz));
        assert_eq!(
            resolve_threshold_use(threshold_use_in_reach(PlaceId::Heartwood, sx, sz)),
            ThresholdUse::Tend
        );

        // Sanctuary never reaches the pipe — the global Take keeps the edge.
        assert!(!threshold_use_in_reach(PlaceId::Sanctuary, sx, sz));
        assert_eq!(
            resolve_threshold_use(threshold_use_in_reach(PlaceId::Sanctuary, sx, sz)),
            ThresholdUse::HarvestTake
        );
        // Far side of Heartwood is still ordinary yard.
        assert_eq!(
            resolve_threshold_use(threshold_use_in_reach(PlaceId::Heartwood, sx, sz - 9.0)),
            ThresholdUse::HarvestTake
        );

        // The Use reach never covers the lamp disk or the water bath.
        assert!(!threshold_use_in_reach(
            PlaceId::Heartwood,
            LAMP_DISK_CENTER[0],
            LAMP_DISK_CENTER[1]
        ));
        assert!(!threshold_use_in_reach(
            PlaceId::Heartwood,
            WATER_POND_CENTER[0],
            WATER_POND_CENTER[1]
        ));
    }

    /// A Tend carries no stock: no satchel, no allocation, no tons, no restored.
    #[test]
    fn tend_at_the_pipe_moves_no_stock_and_no_book() {
        let house = hour_three_held_fixture();
        let before = house.clone();
        let mut hour = LivedHour::new_demo();
        let mut climate = ShardClimate::default();
        let mut week = WeekAudit::default();
        week.sync_from_climate(climate.tons_moved, climate.restored_count);
        let stock_before = (
            hour.satchel.count(),
            hour.allocation.flow,
            hour.allocation.reserve,
            climate.tons_moved,
            climate.restored_count,
            climate.reserve_pool,
        );

        let mut node = ThresholdPeaceNode::default();
        let _ = node.tend();

        assert_eq!(
            (
                hour.satchel.count(),
                hour.allocation.flow,
                hour.allocation.reserve,
                climate.tons_moved,
                climate.restored_count,
                climate.reserve_pool,
            ),
            stock_before,
            "Tend at the pipe must not move stock as if Taken"
        );
        assert_eq!(week.tons_moved, 0);
        assert_eq!(house, before, "Tend must not write the house book");
        assert!(house.hour_three_complete && house.embassy.seated);

        // Take is still a live choice; it is simply not this Use.
        let _ = hour.tend(1);
        assert_eq!(hour.satchel.count(), 1);
        climate.on_glowing_take();
        assert!(climate.stress > 0.15);
    }

    #[test]
    fn look_and_tend_keep_book_places_and_sanctuary_return() {
        let house = hour_three_held_fixture();
        let before = house.clone();
        let mut shelf = ThresholdShelfState::default();
        let mut node = ThresholdPeaceNode::default();

        let looked = visit_threshold(&mut shelf, ThresholdVerb::Look, &house);
        let tended = visit_threshold(&mut shelf, ThresholdVerb::Tend, &house);
        let speech = node.tend();

        assert!(shelf.looked);
        assert_eq!(shelf.tends, 1);
        assert_eq!(node.tends, 1);
        assert!(speech.contains("Tend / Flow / Reserve / Mend"));
        assert!(looked.hour_three_complete && tended.hour_three_complete);
        assert!(looked.embassy_seated && tended.embassy_seated);
        assert_eq!(house, before, "Threshold must not write the house book");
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

    const TS_FACES: [NodeState; 3] = [NodeState::Idle, NodeState::Tended, NodeState::Stressed];

    /// Compares two f32 values at run time, so a changed constant fails the test rather than the build.
    fn ts_lt(a: f32, b: f32) -> bool {
        a < b
    }

    fn ts_node(sigma: f32) -> ThresholdPeaceNode {
        ThresholdPeaceNode { sigma, tends: 0 }
    }

    /// ts1: the face is chosen from sigma alone with inclusive lower edges:
    /// under 0.30 Idle, 0.30 up to under 0.55 Tended, 0.55 and over Stressed.
    /// Out-of-range sigma follows the same ladder, and NaN reads Idle (every
    /// comparison is false).
    #[test]
    fn ts1_face_ladder_edges_are_inclusive() {
        for (sigma, face) in [
            (0.0, NodeState::Idle), (0.15, NodeState::Idle), (0.2999, NodeState::Idle), (-1.0, NodeState::Idle),
            (THRESHOLD_TENDED_SIGMA, NodeState::Tended), (0.4, NodeState::Tended), (0.5499, NodeState::Tended),
            (THRESHOLD_STRESSED_SIGMA, NodeState::Stressed), (0.65, NodeState::Stressed), (1.0, NodeState::Stressed), (9.0, NodeState::Stressed),
            (f32::NAN, NodeState::Idle), (f32::INFINITY, NodeState::Stressed), (f32::NEG_INFINITY, NodeState::Idle),
        ] {
            assert_eq!(ts_node(sigma).face(), face, "sigma {sigma}");
        }
        assert_eq!((THRESHOLD_TENDED_SIGMA, THRESHOLD_STRESSED_SIGMA), (0.30, 0.55));
        assert!(ts_lt(THRESHOLD_TENDED_SIGMA, THRESHOLD_STRESSED_SIGMA));
        // The default node starts Idle with a spare margin under the Tended line.
        let d = ThresholdPeaceNode::default();
        assert_eq!((d.sigma, d.tends, d.face()), (0.15, 0, NodeState::Idle));
    }

    /// ts2: the speech is "Threshold node · <face> · Tend / Flow / Reserve /
    /// Mend" for every face, naming the face label and the four peace verbs in
    /// that order.
    #[test]
    fn ts2_speech_names_face_and_four_verbs_in_order() {
        assert_eq!(THRESHOLD_PEACE_VERBS, ["Tend", "Flow", "Reserve", "Mend"]);
        for (sigma, face) in [(0.0, NodeState::Idle), (0.4, NodeState::Tended), (0.9, NodeState::Stressed)] {
            assert_eq!(ts_node(sigma).speech(), format!("Threshold node · {} · Tend / Flow / Reserve / Mend", face.label()));
        }
        assert!(TS_FACES.iter().all(|f| !f.label().is_empty()));
    }

    /// ts3: one Tend adds the step to sigma, counts one, clamps at 1.0 and
    /// returns the new speech. The default node needs exactly two Tends to
    /// reach Stressed (0.15 -> 0.40 -> 0.65), and it never recovers on its
    /// own (this node has no tick or restore).
    #[test]
    fn ts3_tend_step_clamp_and_count() {
        assert_eq!(THRESHOLD_TEND_SIGMA_STEP, 0.25);
        assert!(ts_lt(THRESHOLD_TENDED_SIGMA, 0.15 + THRESHOLD_TEND_SIGMA_STEP), "the first Tend leaves Idle");
        let mut n = ThresholdPeaceNode::default();
        let mut faces = Vec::new();
        for i in 1..=6u32 {
            let said = n.tend();
            assert_eq!(said, n.speech());
            assert_eq!(n.tends, i);
            assert!((0.0..=1.0).contains(&n.sigma), "sigma {}", n.sigma);
            faces.push(n.face());
        }
        assert_eq!(faces, [NodeState::Tended, NodeState::Stressed, NodeState::Stressed, NodeState::Stressed, NodeState::Stressed, NodeState::Stressed]);
        assert_eq!(n.sigma, 1.0, "clamped at the top");
        let mut low = ts_node(-5.0);
        low.tend();
        assert_eq!(low.sigma, 0.0, "a tend from below zero clamps to 0 first");
        let mut max = ThresholdPeaceNode { sigma: 0.0, tends: u32::MAX };
        max.tend();
        assert_eq!(max.tends, u32::MAX, "tends saturates");
    }

    /// ts4: use reach. Only Heartwood reaches, within 2.4 of the shelf centre
    /// (the edge is inclusive, 2.41 is out) in every direction; Sanctuary and
    /// the Depths landing never do, at the very same spot.
    #[test]
    fn ts4_use_reach_boundary_and_places() {
        let (cx, cz) = (THRESHOLD_SHELF_CENTER[0], THRESHOLD_SHELF_CENTER[2]);
        assert_eq!(THRESHOLD_SHELF_USE_RADIUS, 2.4);
        for (dx, dz, want) in [
            (0.0, 0.0, true), (2.39, 0.0, true), (2.4, 0.0, true), (2.41, 0.0, false),
            (-2.39, 0.0, true), (-2.4, 0.0, true), (-2.41, 0.0, false),
            (0.0, 2.39, true), (0.0, 2.4, true), (0.0, 2.41, false),
            (0.0, -2.39, true), (0.0, -2.41, false),
            (1.6, 1.6, true), (1.8, 1.8, false), (100.0, 100.0, false),
        ] {
            assert_eq!(threshold_use_in_reach(PlaceId::Heartwood, cx + dx, cz + dz), want, "dx {dx} dz {dz}");
        }
        for place in [PlaceId::Sanctuary, PlaceId::Depths] {
            assert!(!threshold_use_in_reach(place, cx, cz), "{place:?}");
        }
        assert!(!threshold_use_in_reach(PlaceId::Heartwood, f32::NAN, cz), "NaN is out of reach");
        assert_eq!(resolve_threshold_use(true), ThresholdUse::Tend);
        assert_eq!(resolve_threshold_use(false), ThresholdUse::HarvestTake);
    }

    /// ts5: the shelf and node constants agree with each other: the footprint
    /// covers the shelf's half length, the Use reach covers the footprint, the
    /// node centre sits above the shelf and inside the reach, and the shelf is
    /// on the roof side (z beyond the lamp disk and water, centred in x).
    #[test]
    fn ts5_shelf_and_node_constants_agree() {
        assert!(!ts_lt(THRESHOLD_SHELF_FOOTPRINT_RADIUS, THRESHOLD_SHELF_SIZE[0] / 2.0));
        assert!(ts_lt(THRESHOLD_SHELF_FOOTPRINT_RADIUS, THRESHOLD_SHELF_USE_RADIUS));
        assert!(ts_lt(THRESHOLD_SHELF_CENTER[1], THRESHOLD_NODE_CENTER[1]));
        assert_eq!((THRESHOLD_NODE_CENTER[0], THRESHOLD_NODE_CENTER[2]), (THRESHOLD_SHELF_CENTER[0], THRESHOLD_SHELF_CENTER[2]));
        assert!(threshold_use_in_reach(PlaceId::Heartwood, THRESHOLD_NODE_CENTER[0], THRESHOLD_NODE_CENTER[2]));
        assert!(ts_lt(LAMP_DISK_RADIUS, THRESHOLD_SHELF_CENTER[2] - THRESHOLD_SHELF_FOOTPRINT_RADIUS), "clear of the lamp disk");
        assert!(ts_lt(0.0, THRESHOLD_NODE_RADIUS) && ts_lt(THRESHOLD_NODE_RADIUS, THRESHOLD_SHELF_SIZE[2]));
        assert!(THRESHOLD_SHELF_SIZE.iter().all(|d| ts_lt(0.0, *d)));
        assert!(!in_heartwood_lamp_disk(THRESHOLD_SHELF_CENTER[0], THRESHOLD_SHELF_CENTER[2]));
        assert!(!in_heartwood_water(THRESHOLD_SHELF_CENTER[0], THRESHOLD_SHELF_CENTER[2]));
    }

    /// ts6: shelf verbs. Look sets `looked` and says the E-tend hint without
    /// counting; Tend sets `looked` too, counts one and says the tended line;
    /// the counter saturates; the verb list is exactly Look then Tend.
    #[test]
    fn ts6_shelf_state_apply() {
        assert_eq!(THRESHOLD_VERBS, [ThresholdVerb::Look, ThresholdVerb::Tend]);
        let mut s = ThresholdShelfState::default();
        assert_eq!((s.looked, s.tends), (false, 0));
        assert_eq!(s.apply(ThresholdVerb::Look), "Threshold shelf · E tend");
        assert_eq!((s.looked, s.tends), (true, 0));
        assert_eq!(s.apply(ThresholdVerb::Look), "Threshold shelf · E tend");
        assert_eq!(s.tends, 0, "looking never counts");
        assert_eq!(s.apply(ThresholdVerb::Tend), "Threshold tended · the roof holds");
        assert_eq!((s.looked, s.tends), (true, 1));

        let mut cold = ThresholdShelfState::default();
        cold.apply(ThresholdVerb::Tend);
        assert_eq!((cold.looked, cold.tends), (true, 1), "a Tend with no Look still marks looked");
        let mut full = ThresholdShelfState { looked: true, tends: u32::MAX };
        full.apply(ThresholdVerb::Tend);
        assert_eq!(full.tends, u32::MAX);
    }

    /// ts7: `visit_threshold` reports the house flags as they are and never
    /// changes the house: all four combinations of the two flags are copied
    /// through, for both verbs.
    #[test]
    fn ts7_visit_reports_house_flags_and_writes_nothing() {
        for (h3, seated) in [(false, false), (true, false), (false, true), (true, true)] {
            let mut house = HourTwoPack { hour_three_complete: h3, ..HourTwoPack::default() };
            house.embassy.seated = seated;
            let before = house.clone();
            let mut shelf = ThresholdShelfState::default();
            for verb in THRESHOLD_VERBS {
                let r = visit_threshold(&mut shelf, verb, &house);
                assert_eq!((r.hour_three_complete, r.embassy_seated), (h3, seated), "{verb:?}");
                assert_eq!(r.line, ThresholdShelfState::default().apply(verb), "{verb:?}");
            }
            assert_eq!(house, before);
            assert_eq!((shelf.looked, shelf.tends), (true, 1));
        }
    }

    /// ts8: the two "never" switches stay false, and the placement checks pass
    /// on the same spot they are written for (shelf and node valid together).
    #[test]
    fn ts8_never_switches_and_placement_hold_together() {
        assert!(!threshold_is_market());
        assert!(!threshold_is_socket_or_public_bind());
        assert!(threshold_shelf_is_valid() && threshold_node_is_valid());
        assert!(crate::heartwood_lamp::try_place_building(PlaceId::Heartwood, THRESHOLD_SHELF_CENTER[0], THRESHOLD_SHELF_CENTER[2]).is_ok());
        for (x, z) in [(LAMP_DISK_CENTER[0], LAMP_DISK_CENTER[1]), (WATER_POND_CENTER[0], WATER_POND_CENTER[1])] {
            assert!(!threshold_use_in_reach(PlaceId::Heartwood, x, z));
        }
    }
}
