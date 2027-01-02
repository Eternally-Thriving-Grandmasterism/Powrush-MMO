//! MENU-HARNESS-1 adapter inside `launch_menu::tests`.
//! Extends the Title pad tests with exact focus-order, keyboard-gap, and
//! first-run creator Esc/East verification against `crate::menu_harness::known`.

use super::*;
use crate::menu_harness::known;

#[test]
fn mh_launch_title_pad_order_and_kb_gaps_match_allowlist() {
    let _lock = crate::test_env::lock();
    let _dir = scratch("mh-launch");
    let mut app = h1();
    app.world_mut().resource_mut::<HouseLabel>().persist_present = true;
    app.update();

    let mut ring = vec![focus(&app)];
    for _ in 0..(LaunchRow::ALL.len() - 1) {
        pad(&mut app, GamepadButton::DPadDown);
        ring.push(focus(&app));
    }
    assert_eq!(ring, LaunchRow::ALL.to_vec(), "Title pad ring matches LaunchRow::ALL");

    // Keyboard arrows do not move Title focus today (recorded in known::KNOWN).
    let before = focus(&app);
    tap(&mut app, KeyCode::ArrowDown);
    assert_eq!(focus(&app), before, "ArrowDown does not move LaunchFocus");
    assert!(
        known::KNOWN
            .iter()
            .any(|k| k.check == "nav_no_kb_focus" && k.surface == "title"),
        "Title keyboard focus gap must remain pinned in known::KNOWN until ESC-MENU-1"
    );
}
