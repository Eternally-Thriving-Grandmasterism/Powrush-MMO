//! shared/climate_script.rs
//! Two first-hour teaching climates. Hands, not a manifesto.
//! Mercy restore vs extract-only. Contact: info@Rathor.ai

use crate::climate_node::{AllocKind, LivedHour, NodeState};

/// Tend twice, then flow. The tired node breathes.
pub fn run_mercy_restore() -> LivedHour {
    let mut hour = LivedHour::new_demo();
    let _ = hour.tend(1);
    let _ = hour.tend(1);
    let _ = hour.allocate(AllocKind::Flow);
    hour
}

/// Tend twice. No flow. The node stays tired.
pub fn run_extract_only() -> LivedHour {
    let mut hour = LivedHour::new_demo();
    let _ = hour.tend(1);
    let _ = hour.tend(1);
    hour
}

pub fn mercy_restore_holds(hour: &LivedHour, node_id: u32) -> bool {
    if hour.allocation.flow == 0 {
        return false;
    }
    hour.nodes.iter().any(|n| {
        n.id == node_id && matches!(n.state, NodeState::Glowing | NodeState::Resting)
    })
}

pub fn extract_only_holds(hour: &LivedHour, node_id: u32) -> bool {
    if hour.allocation.flow > 0 {
        return false;
    }
    hour.nodes.iter().any(|n| {
        n.id == node_id && matches!(n.state, NodeState::Resting | NodeState::Stressed)
    })
}

pub fn mercy_line() -> &'static str {
    "flow restored the well"
}

pub fn extract_line() -> &'static str {
    "extract left it tired"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mercy_restore_script_breathes() {
        let hour = run_mercy_restore();
        assert!(mercy_restore_holds(&hour, 1));
        assert!(!extract_only_holds(&hour, 1));
        assert_eq!(hour.allocation.flow, 1);
        assert!(matches!(
            hour.nodes[0].state,
            NodeState::Glowing | NodeState::Resting
        ));
    }

    #[test]
    fn extract_only_script_tires() {
        let hour = run_extract_only();
        assert!(extract_only_holds(&hour, 1));
        assert!(!mercy_restore_holds(&hour, 1));
        assert_eq!(hour.allocation.flow, 0);
        assert!(matches!(
            hour.nodes[0].state,
            NodeState::Resting | NodeState::Stressed
        ));
    }

    #[test]
    fn lines_are_sentences() {
        assert!(mercy_line().len() < 32);
        assert!(extract_line().len() < 32);
    }

    // CLIMATE-SCRIPT-EDGE-TESTS-1 (Lane B, tests only): the two teaching scripts end states in full, the two
    // holds predicates over every node state, flow count and node id, their mutual exclusion, the exact lines and
    // the save round trip. The 0.25, 0.35 and 0.40 fatigue steps live in climate_node and are COUNCIL CHOICE.

    use crate::climate_node::{AllocKind, ClimateNode, LivedHour};

    const STATES: [NodeState; 5] = [NodeState::Idle, NodeState::Glowing, NodeState::Tended, NodeState::Resting, NodeState::Stressed];

    fn hour_with(state: NodeState, flow: u32) -> LivedHour {
        let mut h = LivedHour::new_demo();
        h.nodes = vec![ClimateNode { id: 1, state, fatigue: 0.0 }];
        h.allocation.flow = flow;
        h
    }

    fn key(h: &LivedHour) -> String { h.to_json().unwrap() }

    #[test]
    fn cs1_the_mercy_script_ends_with_one_take_spent_on_one_flow_and_the_tired_node_breathing() {
        let h = run_mercy_restore();
        assert_eq!((h.v, h.nodes.len()), (crate::climate_node::LIVED_HOUR_V, 3));
        assert_eq!((h.allocation.flow, h.allocation.reserve), (1, 0));
        assert!(h.satchel.is_empty(), "the one take was spent");
        let n = &h.nodes[0];
        assert!(matches!(n.state, NodeState::Glowing | NodeState::Resting));
        assert!((n.fatigue - 0.2).abs() < 1e-5, "0.25 + 0.35 - 0.40 is 0.2: {}", n.fatigue);
        assert_eq!((h.nodes[1].state, h.nodes[1].fatigue), (NodeState::Glowing, 0.0), "node 2 is untouched");
        assert_eq!((h.nodes[2].state, h.nodes[2].fatigue, h.nodes[2].id), (NodeState::Idle, 0.0, 3), "node 3 is untouched");
        let mut ticked = h.clone();
        ticked.tick();
        assert_eq!(ticked.nodes[0].state, NodeState::Glowing, "one more tick and the node glows again");
    }

    #[test]
    fn cs2_the_extract_script_ends_with_the_take_unspent_and_the_node_tired() {
        let h = run_extract_only();
        assert_eq!((h.allocation.flow, h.allocation.reserve), (0, 0));
        assert_eq!(h.satchel.count(), 1, "the one take is still in the satchel; the second tend took nothing");
        assert_eq!((h.nodes[0].state, h.nodes[0].id), (NodeState::Resting, 1));
        assert!((h.nodes[0].fatigue - 0.6).abs() < 1e-6, "0.25 + 0.35: {}", h.nodes[0].fatigue);
        assert_eq!((h.nodes[1].state, h.nodes[2].state), (NodeState::Glowing, NodeState::Idle));
        let mut ticked = h.clone();
        ticked.tick();
        assert_eq!(ticked.nodes[0].state, NodeState::Resting, "one tick does not rest it back to glowing");
    }

    #[test]
    fn cs3_the_scripts_are_repeatable_and_differ_by_exactly_the_flow() {
        assert_eq!(key(&run_mercy_restore()), key(&run_mercy_restore()));
        assert_eq!(key(&run_extract_only()), key(&run_extract_only()));
        let (m, e) = (run_mercy_restore(), run_extract_only());
        assert_ne!(key(&m), key(&e));
        assert_eq!(serde_json::to_string(&m.nodes[1..]).unwrap(), serde_json::to_string(&e.nodes[1..]).unwrap(), "nodes 2 and 3 are the same in both");
        let mut by_hand = run_extract_only();
        assert!(by_hand.allocate(AllocKind::Flow));
        assert_eq!(key(&by_hand), key(&m), "mercy is the extract script plus one flow");
        assert!(!by_hand.allocate(AllocKind::Flow), "the satchel is empty now, so a second flow is refused");
    }

    #[test]
    fn cs4_mercy_restore_holds_needs_flow_the_node_and_a_glowing_or_resting_state() {
        for st in STATES {
            for flow in [0u32, 1, 5] {
                let want = flow > 0 && matches!(st, NodeState::Glowing | NodeState::Resting);
                assert_eq!(mercy_restore_holds(&hour_with(st, flow), 1), want, "{st:?} flow {flow}");
                assert!(!mercy_restore_holds(&hour_with(st, flow), 2), "no node 2 in {st:?} flow {flow}");
            }
        }
        let mut dup = hour_with(NodeState::Idle, 1);
        dup.nodes.push(ClimateNode { id: 1, state: NodeState::Glowing, fatigue: 0.0 });
        assert!(mercy_restore_holds(&dup, 1), "any node with that id may satisfy it");
        let mut reserve_only = hour_with(NodeState::Glowing, 0);
        reserve_only.allocation.reserve = 3;
        assert!(!mercy_restore_holds(&reserve_only, 1), "reserve is not flow");
        let mut none = hour_with(NodeState::Glowing, 1);
        none.nodes.clear();
        assert!(!mercy_restore_holds(&none, 1) && !mercy_restore_holds(&none, 0));
    }

    #[test]
    fn cs5_extract_only_holds_needs_no_flow_the_node_and_a_resting_or_stressed_state() {
        for st in STATES {
            for flow in [0u32, 1, 5] {
                let want = flow == 0 && matches!(st, NodeState::Resting | NodeState::Stressed);
                assert_eq!(extract_only_holds(&hour_with(st, flow), 1), want, "{st:?} flow {flow}");
                assert!(!extract_only_holds(&hour_with(st, flow), 2), "no node 2 in {st:?} flow {flow}");
            }
        }
        let mut reserve_only = hour_with(NodeState::Stressed, 0);
        reserve_only.allocation.reserve = 3;
        assert!(extract_only_holds(&reserve_only, 1), "a banked reserve does not break extract-only");
        let mut dup = hour_with(NodeState::Glowing, 0);
        dup.nodes.push(ClimateNode { id: 1, state: NodeState::Stressed, fatigue: 0.9 });
        assert!(extract_only_holds(&dup, 1));
        for st in STATES { for flow in [0u32, 1, 2] {
            let h = hour_with(st, flow);
            assert!(!(mercy_restore_holds(&h, 1) && extract_only_holds(&h, 1)), "never both: {st:?} flow {flow}");
        } }
    }

    #[test]
    fn cs6_the_lines_are_exact_honest_and_the_scripts_survive_a_save() {
        assert_eq!((mercy_line(), extract_line()), ("flow restored the well", "extract left it tired"));
        assert_ne!(mercy_line(), extract_line());
        for l in [mercy_line(), extract_line()] {
            assert!(l.is_ascii() && !l.ends_with('.') && l.chars().next().unwrap().is_lowercase(), "{l}");
            let lower = l.to_lowercase();
            for bad in ["kill", "dps", "damage", "gold", "f-key", "hivelord", "punish", "manifesto"] { assert!(!lower.contains(bad), "{l}: {bad}"); }
        }
        for h in [run_mercy_restore(), run_extract_only()] {
            let back = LivedHour::from_json(&h.to_json().unwrap()).unwrap();
            assert_eq!(key(&back), key(&h));
            assert_eq!((mercy_restore_holds(&back, 1), extract_only_holds(&back, 1)), (mercy_restore_holds(&h, 1), extract_only_holds(&h, 1)));
        }
    }
}
