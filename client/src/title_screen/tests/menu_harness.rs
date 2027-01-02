//! MENU-HARNESS-1 adapter inside `title_screen::tests`.
//! Verifies private pause/creator focus skip lists and 3840x2160 ComputedNode
//! layout against `crate::menu_harness::known`.

use super::*;
use crate::menu_harness::known;

#[test]
fn mh_title_pause_and_creator_skips_match_allowlist() {
    let _dir = NameRiteUserDir::new("mh-title");
    let mut app = pf_boot(false);
    pf_tap(&mut app, GamepadButton::Start);
    assert!(pf_open(&app), "Start opens pause");

    // Controls tab: all 10 Peace bind rows stay unlit across a full DPad sweep.
    *app.world_mut().resource_mut::<PauseTab>() = PauseTab::Controls;
    app.update();
    for _ in 0..24 {
        pf_tap(&mut app, GamepadButton::DPadDown);
        assert!(
            app.world_mut()
                .query::<(&SettingsPeaceBindBtn, &BackgroundColor)>()
                .iter(app.world())
                .all(|(_, bg)| bg.0 != TITLE_BTN_ACTIVE_BG),
            "Peace bind rows are skipped by pause_pad_nav today"
        );
    }
    // HUD tab: Edit HUD stays unlit across a full DPad sweep.
    *app.world_mut().resource_mut::<PauseTab>() = PauseTab::Hud;
    app.update();
    for _ in 0..16 {
        pf_tap(&mut app, GamepadButton::DPadDown);
        assert_ne!(
            pf_bg::<SettingsHudEditBtn>(&mut app),
            TITLE_BTN_ACTIVE_BG,
            "Edit HUD is skipped by pause_pad_nav today"
        );
    }

    assert!(
        known::KNOWN
            .iter()
            .any(|k| k.check == "nav_pad_skipped" && k.subject == "SettingsPeaceBindBtn"),
        "SettingsPeaceBindBtn skip must be pinned in known::KNOWN"
    );
    assert!(
        known::KNOWN
            .iter()
            .any(|k| k.check == "nav_pad_skipped" && k.subject == "SettingsHudEditBtn"),
        "SettingsHudEditBtn skip must be pinned in known::KNOWN"
    );
}

#[test]
fn mh_title_pause_computed_node_at_4k() {
    let mut app = bf2_pause(3840, 2160, 1.0);
    let world = app.world_mut();
    let tabs: Vec<Vec2> = world
        .query_filtered::<&ComputedNode, With<PauseTabBtn>>()
        .iter(world)
        .map(|n| n.size())
        .collect();
    assert_eq!(tabs.len(), 4, "all 4 pause tabs laid out at 3840x2160");
    assert!(
        tabs.iter().all(|s| s.x > 0.0 && s.y > 0.0),
        "all 4 pause tabs have non-zero ComputedNode size at 4K: {tabs:?}"
    );
}
