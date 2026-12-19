//! Lived-hour teaching climates — Slice 18 (v23.2.25)
//!
//! Witness mercy-restore vs extract-only on the existing well slab.
//! Does not rewrite harvest_feel.
//!
//! CARD FLESH-CLIMATE-SCRIPT — the existing mercy / extract sentences may
//! name the Place (`HexTravelState::chip_name`). Absent travel keeps each
//! bare line. No climate HUD. Fog / Low caps stay outside this file.
//! Peak memory, cited: walked · tended · week was the bill · yard remembered.
//! Contact: info@Rathor.ai

use bevy::prelude::*;

use shared::climate_script::{extract_line, extract_only_holds, mercy_line, mercy_restore_holds};

use crate::lived_hour_bind::LivedHourBind;

#[derive(Resource, Debug, Default)]
pub struct TeachingClaim {
    pub extract_seen: bool,
    pub mercy_seen: bool,
    pub node_id: Option<u32>,
    pub line: Option<&'static str>,
}

impl TeachingClaim {
    pub fn sentence_for(&self, climate_id: u32) -> Option<&'static str> {
        if self.node_id == Some(climate_id) {
            self.line
        } else {
            None
        }
    }
}

/// CARD FLESH-CLIMATE-SCRIPT — `{place} · {bare}` for the three chip names.
/// Any other place, or no travel, returns `bare` byte for byte.
fn climate_script_line(bare: &'static str, place: Option<&str>) -> &'static str {
    match place {
        Some("Sanctuary Prime") if bare == mercy_line() => "Sanctuary Prime · flow restored the well",
        Some("Sanctuary Prime") if bare == extract_line() => "Sanctuary Prime · extract left it tired",
        Some("Heartwood") if bare == mercy_line() => "Heartwood · flow restored the well",
        Some("Heartwood") if bare == extract_line() => "Heartwood · extract left it tired",
        Some("Depths") if bare == mercy_line() => "Depths · flow restored the well",
        Some("Depths") if bare == extract_line() => "Depths · extract left it tired",
        _ => bare,
    }
}

pub struct ClimateScriptPlugin;

impl Plugin for ClimateScriptPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TeachingClaim>()
            .add_systems(Update, witness_teaching_climates);
    }
}

fn witness_teaching_climates(
    mut bind: ResMut<LivedHourBind>,
    mut claim: ResMut<TeachingClaim>,
    travel: Option<Res<crate::hex_travel::HexTravelState>>,
) {
    let place = travel.as_ref().map(|state| state.chip_name());
    let id = bind.focus_id.unwrap_or(1);
    if extract_only_holds(&bind.hour, id) {
        claim.extract_seen = true;
        if !claim.mercy_seen || claim.node_id != Some(id) {
            claim.node_id = Some(id);
            let line = climate_script_line(extract_line(), place);
            claim.line = Some(line);
            if bind.last_line != line {
                bind.last_line = line.to_string();
            }
        }
    }
    if mercy_restore_holds(&bind.hour, id) {
        claim.mercy_seen = true;
        claim.node_id = Some(id);
        let line = climate_script_line(mercy_line(), place);
        claim.line = Some(line);
        if bind.last_line != line {
            bind.last_line = line.to_string();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::climate_script::{run_extract_only, run_mercy_restore};

    #[test]
    fn extract_script_is_a_sentence() {
        let hour = run_extract_only();
        assert!(extract_only_holds(&hour, 1));
        assert_eq!(extract_line(), "extract left it tired");
    }

    #[test]
    fn mercy_script_is_a_sentence() {
        let hour = run_mercy_restore();
        assert!(mercy_restore_holds(&hour, 1));
        assert_eq!(mercy_line(), "flow restored the well");
    }

    #[test]
    fn sentence_stays_on_the_well() {
        let mut claim = TeachingClaim {
            extract_seen: true,
            mercy_seen: false,
            node_id: Some(1),
            line: Some(extract_line()),
        };
        assert_eq!(claim.sentence_for(1), Some(extract_line()));
        assert_eq!(claim.sentence_for(2), None);
    }

    /// CARD FLESH-CLIMATE-SCRIPT — Place prefixes the slab sentence; no travel keeps it exact.
    #[test]
    fn flesh_climate_script_line_names_chip_or_keeps_bare_line() {
        use shared::hex_travel::PlaceId;

        assert_eq!(climate_script_line(mercy_line(), None), mercy_line());
        assert_eq!(climate_script_line(extract_line(), None), extract_line());
        assert_eq!(climate_script_line(mercy_line(), None), "flow restored the well");
        assert_eq!(
            climate_script_line(extract_line(), None),
            "extract left it tired"
        );

        let cases = [
            (PlaceId::Sanctuary, "Sanctuary Prime"),
            (PlaceId::Heartwood, "Heartwood"),
            (PlaceId::Depths, "Depths"),
        ];
        for (id, name) in cases {
            assert_eq!(id.chip_name(), name);
            let travel = crate::hex_travel::HexTravelState { current: id };
            assert_eq!(travel.chip_name(), id.chip_name());
            let mercy = climate_script_line(mercy_line(), Some(travel.chip_name()));
            let extract = climate_script_line(extract_line(), Some(id.chip_name()));
            assert_eq!(mercy, format!("{name} · flow restored the well"));
            assert_eq!(extract, format!("{name} · extract left it tired"));
            assert!(mercy.ends_with(mercy_line()));
            assert!(extract.ends_with(extract_line()));
        }

        for sample in [
            climate_script_line(mercy_line(), Some(PlaceId::Heartwood.chip_name())),
            climate_script_line(extract_line(), None),
        ] {
            let low = sample.to_lowercase();
            assert!(!low.contains("gold"), "{sample}");
            assert!(!low.contains("market"), "{sample}");
            assert!(!low.contains("xp"), "{sample}");
            assert!(!low.contains("hud"), "{sample}");
            assert!(!low.contains("ultra"), "{sample}");
            assert!(!sample.contains("Threshold"), "{sample}");
        }
    }

    // CLIMATE-SCRIPT-EDGE-TESTS-1: the `witness_teaching_climates` system, which had no test:
    // what it claims, when it keeps an earlier sentence, how it names the Place, and that it
    // writes the bind only when the line changes. Tests only.
    use crate::hex_travel::HexTravelState;
    use crate::lived_hour_bind::LivedHourBind;
    use shared::climate_node::LivedHour;
    use shared::hex_travel::{PlaceId, LOCAL_HEXES};

    fn cse1_bind(hour: LivedHour, focus_id: Option<u32>) -> LivedHourBind {
        LivedHourBind {
            hour,
            climate: Default::default(),
            standing: Default::default(),
            week: Default::default(),
            last_line: String::new(),
            guidance_hidden: false,
            focus_id,
            climate_slab: None,
        }
    }

    fn cse1_world(bind: LivedHourBind, claim: TeachingClaim, place: Option<PlaceId>) -> World {
        let mut world = World::new();
        world.insert_resource(bind);
        world.insert_resource(claim);
        if let Some(current) = place {
            world.insert_resource(HexTravelState { current });
        }
        world
    }

    fn cse1_once(world: &mut World) {
        world.run_system_once(witness_teaching_climates).unwrap();
    }

    fn cse1_tired_second_node() -> LivedHour {
        let mut hour = run_extract_only();
        let _ = hour.tend(2);
        let _ = hour.tend(2);
        hour
    }

    use bevy::ecs::system::RunSystemOnce;

    #[test]
    fn cse1_a_default_claim_is_empty() {
        let claim = TeachingClaim::default();
        assert!(!claim.extract_seen && !claim.mercy_seen);
        assert_eq!((claim.node_id, claim.line), (None, None));
        assert_eq!(claim.sentence_for(1), None);
        // A claimed line is only spoken for its own node, and a node with no line speaks nothing.
        let none_line = TeachingClaim {
            node_id: Some(3),
            ..Default::default()
        };
        assert_eq!(none_line.sentence_for(3), None);
    }

    #[test]
    fn cse1_extract_only_claims_the_tired_line_and_writes_the_slab_line() {
        let mut world = cse1_world(
            cse1_bind(run_extract_only(), None),
            TeachingClaim::default(),
            None,
        );
        cse1_once(&mut world);
        let claim = world.resource::<TeachingClaim>();
        assert!(claim.extract_seen && !claim.mercy_seen);
        assert_eq!((claim.node_id, claim.line), (Some(1), Some(extract_line())));
        assert_eq!(claim.sentence_for(1), Some(extract_line()));
        assert_eq!(claim.sentence_for(2), None);
        assert_eq!(world.resource::<LivedHourBind>().last_line, extract_line());
    }

    #[test]
    fn cse1_mercy_restore_claims_the_restored_line_and_writes_the_slab_line() {
        let mut world = cse1_world(
            cse1_bind(run_mercy_restore(), None),
            TeachingClaim::default(),
            None,
        );
        cse1_once(&mut world);
        let claim = world.resource::<TeachingClaim>();
        assert!(claim.mercy_seen && !claim.extract_seen);
        assert_eq!((claim.node_id, claim.line), (Some(1), Some(mercy_line())));
        assert_eq!(world.resource::<LivedHourBind>().last_line, mercy_line());
    }

    #[test]
    fn cse1_every_place_prefixes_both_lines_and_the_bind_gets_the_same_sentence() {
        for place in LOCAL_HEXES {
            let name = place.chip_name();
            let mut world = cse1_world(
                cse1_bind(run_extract_only(), None),
                TeachingClaim::default(),
                Some(place),
            );
            cse1_once(&mut world);
            let want = format!("{name} · {}", extract_line());
            assert_eq!(
                world.resource::<TeachingClaim>().line,
                Some(want.as_str()),
                "{place:?}"
            );
            assert_eq!(world.resource::<LivedHourBind>().last_line, want);
            let mut world = cse1_world(
                cse1_bind(run_mercy_restore(), None),
                TeachingClaim::default(),
                Some(place),
            );
            cse1_once(&mut world);
            let want = format!("{name} · {}", mercy_line());
            assert_eq!(
                world.resource::<TeachingClaim>().line,
                Some(want.as_str()),
                "{place:?}"
            );
            assert_eq!(world.resource::<LivedHourBind>().last_line, want);
        }
    }

    #[test]
    fn cse1_focus_picks_the_node_and_unlit_nodes_claim_nothing() {
        // Focus on a node that is Idle, one that is missing, and one that is still Glowing.
        for focus in [3, 99, 2] {
            let mut world = cse1_world(
                cse1_bind(run_extract_only(), Some(focus)),
                TeachingClaim::default(),
                None,
            );
            cse1_once(&mut world);
            let claim = world.resource::<TeachingClaim>();
            assert!(
                !claim.extract_seen
                    && !claim.mercy_seen
                    && claim.node_id.is_none()
                    && claim.line.is_none(),
                "focus {focus}"
            );
            assert_eq!(
                world.resource::<LivedHourBind>().last_line,
                "",
                "focus {focus}"
            );
        }
        // Focus on the tired second node claims node 2, not node 1.
        let mut world = cse1_world(
            cse1_bind(cse1_tired_second_node(), Some(2)),
            TeachingClaim::default(),
            None,
        );
        cse1_once(&mut world);
        let claim = world.resource::<TeachingClaim>();
        assert_eq!((claim.node_id, claim.line), (Some(2), Some(extract_line())));
        assert_eq!(claim.sentence_for(2), Some(extract_line()));
        assert_eq!(claim.sentence_for(1), None);
        // No focus means node 1.
        let mut world = cse1_world(
            cse1_bind(cse1_tired_second_node(), None),
            TeachingClaim::default(),
            None,
        );
        cse1_once(&mut world);
        assert_eq!(world.resource::<TeachingClaim>().node_id, Some(1));
    }

    #[test]
    fn cse1_extract_never_overwrites_a_mercy_line_on_the_same_node_but_does_on_another() {
        // Mercy already seen on node 1: a later extract-only frame on node 1 keeps the mercy line.
        let held = TeachingClaim {
            mercy_seen: true,
            node_id: Some(1),
            line: Some(mercy_line()),
            ..Default::default()
        };
        let mut bind = cse1_bind(run_extract_only(), None);
        bind.last_line = mercy_line().to_string();
        let mut world = cse1_world(bind, held, None);
        cse1_once(&mut world);
        let claim = world.resource::<TeachingClaim>();
        assert!(claim.extract_seen && claim.mercy_seen);
        assert_eq!(
            (claim.node_id, claim.line),
            (Some(1), Some(mercy_line())),
            "mercy line kept"
        );
        assert_eq!(world.resource::<LivedHourBind>().last_line, mercy_line());
        // Mercy seen, but the focus moved to another tired node: the extract line takes over.
        let held = TeachingClaim {
            mercy_seen: true,
            node_id: Some(1),
            line: Some(mercy_line()),
            ..Default::default()
        };
        let mut world = cse1_world(cse1_bind(cse1_tired_second_node(), Some(2)), held, None);
        cse1_once(&mut world);
        let claim = world.resource::<TeachingClaim>();
        assert_eq!((claim.node_id, claim.line), (Some(2), Some(extract_line())));
        // Mercy not yet seen on a different node held earlier: extract replaces it too.
        let stale = TeachingClaim {
            extract_seen: true,
            node_id: Some(2),
            line: Some("stale"),
            ..Default::default()
        };
        let mut world = cse1_world(cse1_bind(run_extract_only(), None), stale, None);
        cse1_once(&mut world);
        assert_eq!(world.resource::<TeachingClaim>().line, Some(extract_line()));
        // Same node, mercy not seen: the extract line is refreshed (here with a new Place).
        let same = TeachingClaim {
            extract_seen: true,
            node_id: Some(1),
            line: Some("stale"),
            ..Default::default()
        };
        let mut world = cse1_world(
            cse1_bind(run_extract_only(), None),
            same,
            Some(PlaceId::Heartwood),
        );
        cse1_once(&mut world);
        let want = format!("Heartwood · {}", extract_line());
        assert_eq!(world.resource::<TeachingClaim>().line, Some(want.as_str()));
    }

    #[test]
    fn cse1_only_the_three_chip_names_prefix_a_known_line() {
        for place in [
            Some("Market"),
            Some("Sanctuary"),
            Some("heartwood"),
            Some(""),
            None,
        ] {
            assert_eq!(
                climate_script_line(mercy_line(), place),
                mercy_line(),
                "{place:?}"
            );
            assert_eq!(
                climate_script_line(extract_line(), place),
                extract_line(),
                "{place:?}"
            );
        }
        // A chip name with a line that is neither the mercy nor the extract sentence is left alone.
        for place in LOCAL_HEXES.map(|p| p.chip_name()) {
            assert_eq!(
                climate_script_line("a third sentence", Some(place)),
                "a third sentence"
            );
        }
    }

    #[test]
    fn cse1_mercy_always_takes_the_claim_over() {
        let held = TeachingClaim {
            extract_seen: true,
            node_id: Some(1),
            line: Some(extract_line()),
            ..Default::default()
        };
        let mut bind = cse1_bind(run_mercy_restore(), None);
        bind.last_line = extract_line().to_string();
        let mut world = cse1_world(bind, held, None);
        cse1_once(&mut world);
        let claim = world.resource::<TeachingClaim>();
        assert!(
            claim.extract_seen && claim.mercy_seen,
            "extract_seen is never cleared"
        );
        assert_eq!(claim.line, Some(mercy_line()));
        assert_eq!(world.resource::<LivedHourBind>().last_line, mercy_line());
    }

    #[test]
    fn cse1_the_bind_is_only_written_when_the_line_changes() {
        #[derive(Resource, Default)]
        struct Seen(Vec<bool>);
        fn probe(bind: Res<LivedHourBind>, mut seen: ResMut<Seen>) {
            seen.0.push(bind.is_changed());
        }
        let mut world = cse1_world(
            cse1_bind(run_extract_only(), None),
            TeachingClaim::default(),
            None,
        );
        world.init_resource::<Seen>();
        let mut schedule = Schedule::default();
        schedule.add_systems((witness_teaching_climates, probe).chain());
        schedule.run(&mut world);
        schedule.run(&mut world);
        schedule.run(&mut world);
        assert_eq!(
            world.resource::<Seen>().0,
            [true, false, false],
            "same sentence, no rewrite"
        );
        // A new line (the Place changes) is written once, then quiet again.
        world.insert_resource(HexTravelState {
            current: PlaceId::Depths,
        });
        world.insert_resource(TeachingClaim::default());
        schedule.run(&mut world);
        schedule.run(&mut world);
        assert_eq!(world.resource::<Seen>().0[3..], [true, false]);
        assert_eq!(
            world.resource::<LivedHourBind>().last_line,
            format!("Depths · {}", extract_line())
        );
        // The same holds on the mercy path.
        let mut world = cse1_world(
            cse1_bind(run_mercy_restore(), None),
            TeachingClaim::default(),
            None,
        );
        world.init_resource::<Seen>();
        let mut schedule = Schedule::default();
        schedule.add_systems((witness_teaching_climates, probe).chain());
        for _ in 0..3 {
            schedule.run(&mut world);
        }
        assert_eq!(
            world.resource::<Seen>().0,
            [true, false, false],
            "mercy: same sentence, no rewrite"
        );
    }

    #[test]
    fn cse1_the_plugin_registers_the_claim_and_the_system() {
        let mut app = App::new();
        app.insert_resource(cse1_bind(run_mercy_restore(), None));
        app.add_plugins(ClimateScriptPlugin);
        assert!(app.world().contains_resource::<TeachingClaim>());
        app.update();
        let claim = app.world().resource::<TeachingClaim>();
        assert!(claim.mercy_seen);
        assert_eq!(claim.line, Some(mercy_line()));
    }
}
