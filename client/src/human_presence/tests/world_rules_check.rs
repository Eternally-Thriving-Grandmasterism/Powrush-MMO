//! WORLD-RULES-CHECK-1 - sampled live-locomotion holds and drop checks.
//!
//! Child of the existing `human_presence` tests, so it reuses their private
//! fixture. Each case inserts the field trunks, realm, place, preset and the
//! homeland solids that the bare fixture leaves out, so the push-outs that
//! run in play also run here. Rescue is never counted as a walking return.

use super::*;

const WRC_PRESETS: [shared::local_settings::GraphicsPreset; 5] =
    shared::local_settings::GraphicsPreset::ALL;

fn wrc_app(preset: shared::local_settings::GraphicsPreset) -> App {
    let mut app = le1_rescue_app();
    let mut inner = shared::local_settings::LocalSettings::default();
    inner.set_graphics_preset(preset);
    app.insert_resource(crate::local_settings::LocalSettingsState {
        inner,
        dirty: false,
    });
    app.insert_resource(crate::living_practice_loop::SoftPlayerRealm { current: Some(0) });
    app.insert_resource(crate::hex_travel::HexTravelState {
        current: shared::hex_travel::PlaceId::Sanctuary,
    });
    let trunks: Vec<(Vec2, f32)> = crate::vegetation::cleared_plants(preset, None)
        .unwrap_or_default()
        .iter()
        .filter(|p| p.kind == crate::vegetation::VegKind::Tree)
        .map(|p| {
            (
                Vec2::new(p.x, p.z),
                crate::vegetation::TRUNK_RADIUS * p.scale,
            )
        })
        .collect();
    app.insert_resource(crate::vegetation::FieldTrunks(trunks));
    app.insert_resource(crate::homeland::HomelandSolids(
        crate::homeland::solid_discs().to_vec(),
    ));
    app
}

fn wrc_hip(shelf: usize) -> f32 {
    STAND + crate::terrain::SHELF_Y[shelf] - crate::terrain::PLAY_FLOOR_Y
}

/// An angle away from every court ramp, in radians.
const WRC_OFF_RAMP: f32 = 60.0_f32 * std::f32::consts::PI / 180.0;

/// 600-tick holds on every riser and preset, inward and outward.
/// Inward from below an outer riser never reaches the shelf above by walking.
/// Outward from above a riser drops to the shelf below.
#[test]
fn wrc_live_holds_every_riser_every_preset() {
    let mut lines = Vec::new();
    for preset in WRC_PRESETS {
        for lip in 1..crate::terrain::SHELF_COUNT {
            let plan = crate::terrain::terrain_plan(preset);
            let a = WRC_OFF_RAMP;
            let (c, s) = (a.cos(), a.sin());
            let rim = crate::terrain::rim_radius(c, s, lip - 1, plan);
            // Inward hold from the shelf below.
            let mut app = wrc_app(preset);
            let r0 = rim + PLAYER_TRUNK_RADIUS + 0.5;
            le1_place(&mut app, Vec3::new(c * r0, wrc_hip(lip), s * r0));
            mf_stick(&mut app, -c, s, false);
            for _ in 0..600 {
                jb_step(&mut app);
            }
            let p = app.world().resource::<SoftPresence>().position;
            let r = p.xz().length();
            let climbed = p.y > wrc_hip(lip) + 0.3;
            let rescues = app.world().resource::<LedgeRescue>().rescues;
            lines.push(format!(
                "inward {preset:?} riser {lip} r {r:.2} y {:.2} climbed {climbed} rescues {rescues}",
                p.y
            ));
            if lip >= 2 {
                assert!(
                    !climbed,
                    "inward hold climbed riser {lip} on {preset:?}: y {}",
                    p.y
                );
                assert_eq!(
                    rescues, 0,
                    "rescue fired outside shelf 1, riser {lip} {preset:?}"
                );
            }
            // Outward hold from the shelf above.
            let mut app = wrc_app(preset);
            let r1 = (rim - 1.0).max(1.0);
            le1_place(&mut app, Vec3::new(c * r1, wrc_hip(lip - 1), s * r1));
            mf_stick(&mut app, c, -s, false);
            for _ in 0..600 {
                jb_step(&mut app);
            }
            let p = app.world().resource::<SoftPresence>().position;
            lines.push(format!(
                "outward {preset:?} riser {lip} r {:.2} y {:.2}",
                p.xz().length(),
                p.y
            ));
            assert!(
                p.xz().length() > rim,
                "outward hold did not leave the upper shelf, riser {lip} {preset:?}"
            );
        }
    }
    if std::env::var_os("WRC_REPORT").is_some() {
        println!("{}", lines.join("\n"));
    }
}

/// Sampled live drop-and-return on the four outer risers: 8 fixed angles on
/// Medium, and 2 angles on each other preset. The body is placed on the shelf
/// below and walks inward for 600 ticks; it must not end on the shelf above,
/// and no rescue may fire there.
#[test]
fn wrc_live_outer_risers_have_no_walking_return() {
    let mut cases = 0;
    for preset in WRC_PRESETS {
        let angles: Vec<usize> = if preset == shared::local_settings::GraphicsPreset::Medium {
            (0..8).map(|i| i * 8).collect()
        } else {
            vec![8, 40]
        };
        for lip in 2..crate::terrain::SHELF_COUNT {
            for k in &angles {
                let a = std::f32::consts::TAU * *k as f32 / 64.0;
                let (c, s) = (a.cos(), a.sin());
                let plan = crate::terrain::terrain_plan(preset);
                let rim = crate::terrain::rim_radius(c, s, lip - 1, plan);
                let mut app = wrc_app(preset);
                let r0 = rim + PLAYER_TRUNK_RADIUS + 0.5;
                le1_place(&mut app, Vec3::new(c * r0, wrc_hip(lip), s * r0));
                mf_stick(&mut app, -c, s, false);
                for _ in 0..600 {
                    jb_step(&mut app);
                }
                let p = app.world().resource::<SoftPresence>().position;
                assert!(
                    p.xz().length() > rim - PLAYER_TRUNK_RADIUS - 0.05
                        || p.y < wrc_hip(lip - 1) - 0.3,
                    "angle {k} climbed riser {lip} on {preset:?}: {:?}",
                    p
                );
                assert_eq!(
                    app.world().resource::<LedgeRescue>().rescues,
                    0,
                    "rescue on outer riser {lip} angle {k} {preset:?}"
                );
                cases += 1;
            }
        }
    }
    assert_eq!(cases, 4 * (8 + 4 * 2));
}
