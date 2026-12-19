/*!
 * Mercy Transporters — soft autonomous care helpers (v21.96.0)
 *
 * Toggle: **T** (Transport — ergonomic). Force cloud flush: **Shift+T**.
 *
 * PATSAGi + TOLC 8 · Contact: info@Rathor.ai · Yoi ⚡
 */

use bevy::prelude::*;

use crate::abundance_journey_echo::{AbundanceJourneyEcho, JourneyKind};
use crate::lattice_flow_share::LatticeFlowShare;
use crate::rbe_allocate_choice::RbeAllocateChoice;
use crate::soft_play_bindings;
use crate::steam_abundance_mirror::SteamAbundanceMirror;

const CARE_INTERVAL_SECS: f64 = 45.0;

#[derive(Resource, Debug)]
pub struct MercyTransporters {
    pub enabled: bool,
    pub carries: u32,
    pub last_carry_note: Option<String>,
    pub last_care_at: f64,
    pub last_seen_exports: u32,
    pub last_seen_choices: u32,
}

impl Default for MercyTransporters {
    fn default() -> Self {
        Self {
            enabled: true,
            carries: 0,
            last_carry_note: None,
            last_care_at: 0.0,
            last_seen_exports: 0,
            last_seen_choices: 0,
        }
    }
}

impl MercyTransporters {
    pub fn status_line(&self) -> String {
        if !self.enabled {
            "Mercy Transporters  resting (T to wake)".to_string()
        } else if self.carries == 0 {
            "Mercy Transporters  ready · caring for durable foundations".to_string()
        } else {
            format!(
                "Mercy Transporters  {} carries · {}",
                self.carries,
                self.last_carry_note
                    .as_deref()
                    .unwrap_or("abundance held with care")
            )
        }
    }
}

pub struct MercyTransportersPlugin;

impl Plugin for MercyTransportersPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MercyTransporters>().add_systems(
            Update,
            (
                toggle_transporters,
                soft_nudge_on_progress,
                soft_idle_care,
                observe_successful_carries,
            ),
        );
    }
}

fn toggle_transporters(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut transporters: ResMut<MercyTransporters>,
    mut echo: ResMut<AbundanceJourneyEcho>,
    ctx: (Option<Res<crate::title_screen::LaunchDoor>>, Option<Res<crate::title_screen::HouseLabel>>, Option<Res<crate::licences_screen::LicencesScreen>>, Option<Res<crate::hex_travel::PlacesPlate>>),
    edit: Option<Res<crate::hud_edit_mode::HudEditMode>>,
) {
    // Plain T toggles transporters; Shift+T is reserved for force cloud flush.
    let shift = keyboard.pressed(KeyCode::ShiftLeft) || keyboard.pressed(KeyCode::ShiftRight);
    if crate::title_screen::keys_captured(ctx.0.as_deref(), ctx.1.as_deref(), ctx.2.as_deref(), ctx.3.as_deref()) || edit.as_deref().is_some_and(|e| e.active) || !keyboard.just_pressed(soft_play_bindings::MERCY_TRANSPORTERS) || shift {
        return;
    }
    transporters.enabled = !transporters.enabled;
    let note = if transporters.enabled {
        "Mercy Transporters woke — caring for durable foundations"
    } else {
        "Mercy Transporters resting — you hold the logistics yourself"
    };
    echo.push(JourneyKind::Note, note);
    info!(target: "powrush::mercy_transport", enabled = transporters.enabled, "{note}");
}

fn soft_nudge_on_progress(
    allocate: Res<RbeAllocateChoice>,
    lattice: Res<LatticeFlowShare>,
    mut transporters: ResMut<MercyTransporters>,
    mut mirror: ResMut<SteamAbundanceMirror>,
) {
    if !transporters.enabled {
        return;
    }
    let progressed = allocate.choices_made > transporters.last_seen_choices
        || lattice.last_exported_choices > transporters.last_seen_choices;
    if !progressed {
        return;
    }
    transporters.last_seen_choices = allocate
        .choices_made
        .max(lattice.last_exported_choices);
    mirror.force_pending = true;
    info!(
        target: "powrush::mercy_transport",
        choices = transporters.last_seen_choices,
        "Transporter nudged durable abundance stage"
    );
}

fn soft_idle_care(
    time: Res<Time>,
    mut transporters: ResMut<MercyTransporters>,
    mut mirror: ResMut<SteamAbundanceMirror>,
) {
    if !transporters.enabled {
        return;
    }
    let now = time.elapsed_secs_f64();
    if now - transporters.last_care_at < CARE_INTERVAL_SECS {
        return;
    }
    transporters.last_care_at = now;
    if mirror.exports == 0 || !mirror.last_stage_ok {
        mirror.force_pending = true;
        info!(target: "powrush::mercy_transport", "Idle care — soft durability nudge");
    }
}

fn observe_successful_carries(
    mirror: Res<SteamAbundanceMirror>,
    mut transporters: ResMut<MercyTransporters>,
) {
    if !transporters.enabled {
        return;
    }
    if mirror.exports <= transporters.last_seen_exports {
        return;
    }
    if !mirror.last_stage_ok {
        transporters.last_seen_exports = mirror.exports;
        return;
    }
    transporters.last_seen_exports = mirror.exports;
    transporters.carries = transporters.carries.saturating_add(1);
    let note = mirror
        .last_note
        .clone()
        .unwrap_or_else(|| "abundance staged".into());
    let line = format!(
        "Mercy Transporter carried abundance to durable foundations · {}",
        note
    );
    // JOURNEY-CLEAN-1: the sync note stays in the log and the status line, never in the journey.
    transporters.last_carry_note = Some(line.clone());
    info!(target: "powrush::mercy_transport", carries = transporters.carries, "{line}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_enabled() {
        let t = MercyTransporters::default();
        assert!(t.enabled);
    }

    // MERCY-TRANSPORTERS-EDGE-TESTS-1: status line ladder, the progress nudge, the 45 s idle
    // care, carry bookkeeping and the plain-T toggle, each through the real system. Tests only.
    use bevy::ecs::system::RunSystemOnce;
    use std::time::Duration;

    fn mirror(exports: u32, ok: bool, note: Option<&str>) -> SteamAbundanceMirror {
        SteamAbundanceMirror {
            enabled: true,
            stage_root: std::path::PathBuf::new(),
            last_staged_choices: 0,
            last_stage_ok: ok,
            last_note: note.map(str::to_string),
            force_pending: false,
            exports,
            missing_source_logged: false,
        }
    }

    fn base(t: MercyTransporters, m: SteamAbundanceMirror) -> World {
        let mut world = World::new();
        world.insert_resource(t);
        world.insert_resource(m);
        world.insert_resource(AbundanceJourneyEcho::default());
        world
    }

    fn notes(world: &World) -> Vec<String> {
        let echo = world.resource::<AbundanceJourneyEcho>();
        assert!(echo.lines.iter().all(|l| l.kind == JourneyKind::Note));
        echo.lines.iter().map(|l| l.text.clone()).collect()
    }

    #[test]
    fn mte1_default_and_status_ladder() {
        let t = MercyTransporters::default();
        assert_eq!(
            (
                t.enabled,
                t.carries,
                t.last_carry_note.clone(),
                t.last_care_at,
                t.last_seen_exports,
                t.last_seen_choices
            ),
            (true, 0, None, 0.0, 0, 0)
        );
        assert_eq!(
            t.status_line(),
            "Mercy Transporters  ready · caring for durable foundations"
        );
        let resting = MercyTransporters {
            enabled: false,
            carries: 5,
            last_carry_note: Some("x".into()),
            ..Default::default()
        };
        assert_eq!(
            resting.status_line(),
            "Mercy Transporters  resting (T to wake)",
            "resting wins over carries"
        );
        let bare = MercyTransporters {
            carries: 3,
            ..Default::default()
        };
        assert_eq!(
            bare.status_line(),
            "Mercy Transporters  3 carries · abundance held with care"
        );
        let noted = MercyTransporters {
            carries: 1,
            last_carry_note: Some("staged ok".into()),
            ..Default::default()
        };
        assert_eq!(
            noted.status_line(),
            "Mercy Transporters  1 carries · staged ok"
        );
    }

    fn nudge(t: MercyTransporters, choices: u32, exported: u32) -> World {
        let mut world = base(t, mirror(0, true, None));
        world.insert_resource(RbeAllocateChoice {
            choices_made: choices,
            ..Default::default()
        });
        world.insert_resource(LatticeFlowShare {
            last_exported_choices: exported,
            ..Default::default()
        });
        world.run_system_once(soft_nudge_on_progress).unwrap();
        world
    }

    #[test]
    fn mte1_nudge_only_on_new_choices_and_takes_the_larger_count() {
        let seen = |n: u32| MercyTransporters {
            last_seen_choices: n,
            ..Default::default()
        };
        let w = nudge(seen(3), 3, 3);
        assert!(
            !w.resource::<SteamAbundanceMirror>().force_pending,
            "no progress, no nudge"
        );
        let w = nudge(seen(3), 1, 2);
        assert!(
            !w.resource::<SteamAbundanceMirror>().force_pending,
            "going back is not progress"
        );
        assert_eq!(w.resource::<MercyTransporters>().last_seen_choices, 3);
        let w = nudge(seen(3), 4, 2);
        assert!(w.resource::<SteamAbundanceMirror>().force_pending);
        assert_eq!(w.resource::<MercyTransporters>().last_seen_choices, 4);
        let w = nudge(seen(3), 1, 6);
        assert!(
            w.resource::<SteamAbundanceMirror>().force_pending,
            "a lattice export alone counts"
        );
        assert_eq!(w.resource::<MercyTransporters>().last_seen_choices, 6);
        let w = nudge(
            MercyTransporters {
                enabled: false,
                ..seen(0)
            },
            9,
            9,
        );
        assert!(
            !w.resource::<SteamAbundanceMirror>().force_pending,
            "resting transporters don't nudge"
        );
        assert_eq!(w.resource::<MercyTransporters>().last_seen_choices, 0);
    }

    fn care(t: MercyTransporters, m: SteamAbundanceMirror, now: f32) -> World {
        let mut world = base(t, m);
        let mut time = Time::<()>::default();
        time.advance_by(Duration::from_secs_f32(now));
        world.insert_resource(time);
        world.run_system_once(soft_idle_care).unwrap();
        world
    }

    #[test]
    fn mte1_idle_care_waits_45_seconds_and_nudges_only_an_unstaged_mirror() {
        let at = |last: f64| MercyTransporters {
            last_care_at: last,
            ..Default::default()
        };
        let w = care(at(10.0), mirror(0, false, None), 54.0);
        assert!(
            !w.resource::<SteamAbundanceMirror>().force_pending,
            "44 s is not yet"
        );
        assert_eq!(w.resource::<MercyTransporters>().last_care_at, 10.0);
        let w = care(at(10.0), mirror(0, false, None), 55.0);
        assert!(
            w.resource::<SteamAbundanceMirror>().force_pending,
            "45 s exactly is care time"
        );
        assert_eq!(w.resource::<MercyTransporters>().last_care_at, 55.0);
        let w = care(at(0.0), mirror(2, false, None), 60.0);
        assert!(
            w.resource::<SteamAbundanceMirror>().force_pending,
            "last stage failed"
        );
        let w = care(at(0.0), mirror(0, true, None), 60.0);
        assert!(
            w.resource::<SteamAbundanceMirror>().force_pending,
            "nothing exported yet"
        );
        let w = care(at(0.0), mirror(2, true, None), 60.0);
        assert!(
            !w.resource::<SteamAbundanceMirror>().force_pending,
            "healthy mirror is left alone"
        );
        assert_eq!(
            w.resource::<MercyTransporters>().last_care_at,
            60.0,
            "but the clock still resets"
        );
        let w = care(
            MercyTransporters {
                enabled: false,
                ..at(0.0)
            },
            mirror(0, false, None),
            600.0,
        );
        assert!(!w.resource::<SteamAbundanceMirror>().force_pending);
        assert_eq!(w.resource::<MercyTransporters>().last_care_at, 0.0);
    }

    fn observe(t: MercyTransporters, m: SteamAbundanceMirror) -> World {
        let mut world = base(t, m);
        world.run_system_once(observe_successful_carries).unwrap();
        world
    }

    #[test]
    fn mte1_carries_count_only_new_successful_exports() {
        let seen = |n: u32| MercyTransporters {
            last_seen_exports: n,
            ..Default::default()
        };
        let w = observe(seen(2), mirror(2, true, Some("n")));
        assert_eq!(
            w.resource::<MercyTransporters>().carries,
            0,
            "no new export"
        );
        assert!(notes(&w).is_empty());
        let w = observe(seen(2), mirror(3, false, Some("n")));
        let t = w.resource::<MercyTransporters>();
        assert_eq!(
            (t.carries, t.last_seen_exports, t.last_carry_note.clone()),
            (0, 3, None),
            "a failed stage is seen, not carried"
        );
        assert!(notes(&w).is_empty());
        let w = observe(seen(2), mirror(5, true, Some("stage ok")));
        let t = w.resource::<MercyTransporters>();
        let line =
            "Mercy Transporter carried abundance to durable foundations · stage ok".to_string();
        assert_eq!(
            (t.carries, t.last_seen_exports, t.last_carry_note.clone()),
            (1, 5, Some(line.clone())),
            "several exports at once are one carry"
        );
        assert!(notes(&w).is_empty(), "JOURNEY-CLEAN-1: a carry pushes no journey row");
        let w = observe(seen(0), mirror(1, true, None));
        assert_eq!(
            w.resource::<MercyTransporters>().last_carry_note.as_deref(),
            Some("Mercy Transporter carried abundance to durable foundations · abundance staged")
        );
        assert!(notes(&w).is_empty());
        let w = observe(
            MercyTransporters {
                carries: u32::MAX,
                ..seen(0)
            },
            mirror(1, true, None),
        );
        assert_eq!(
            w.resource::<MercyTransporters>().carries,
            u32::MAX,
            "never wraps"
        );
        let w = observe(
            MercyTransporters {
                enabled: false,
                ..seen(0)
            },
            mirror(4, true, None),
        );
        let t = w.resource::<MercyTransporters>();
        assert_eq!(
            (t.carries, t.last_seen_exports),
            (0, 0),
            "resting transporters watch nothing"
        );
        assert!(notes(&w).is_empty());
    }

    /// JOURNEY-CLEAN-1 (G4): the real carry system with the real sync note keeps it on the status line and pushes no journey row.
    #[test]
    fn jc1_a_carry_never_pushes_a_journey_row() {
        let w = observe(MercyTransporters::default(), mirror(1, true, Some("journey/os✓ journey/portable✓ lattice/os✓ lattice/portable✓")));
        assert!(w.resource::<MercyTransporters>().last_carry_note.as_deref().is_some_and(|n| n.ends_with("· journey/os✓ journey/portable✓ lattice/os✓ lattice/portable✓")));
        assert!(w.resource::<AbundanceJourneyEcho>().lines.is_empty());
    }

    fn press(world: &mut World, keys: &[KeyCode]) {
        let mut input = ButtonInput::<KeyCode>::default();
        for k in keys {
            input.press(*k);
        }
        world.insert_resource(input);
        world.run_system_once(toggle_transporters).unwrap();
    }

    #[test]
    fn mte1_plain_t_toggles_with_a_note_and_shift_t_is_left_for_the_flush() {
        let mut world = base(MercyTransporters::default(), mirror(0, true, None));
        press(&mut world, &[]);
        assert!(
            world.resource::<MercyTransporters>().enabled,
            "no key, no change"
        );
        press(&mut world, &[KeyCode::ShiftLeft, KeyCode::KeyT]);
        press(&mut world, &[KeyCode::ShiftRight, KeyCode::KeyT]);
        assert!(
            world.resource::<MercyTransporters>().enabled,
            "Shift+T is the cloud flush"
        );
        assert!(notes(&world).is_empty());
        press(&mut world, &[KeyCode::KeyT]);
        assert!(!world.resource::<MercyTransporters>().enabled);
        press(&mut world, &[KeyCode::KeyT]);
        assert!(world.resource::<MercyTransporters>().enabled);
        assert_eq!(
            notes(&world),
            vec![
                "Mercy Transporters resting — you hold the logistics yourself".to_string(),
                "Mercy Transporters woke — caring for durable foundations".to_string(),
            ]
        );
    }
}
