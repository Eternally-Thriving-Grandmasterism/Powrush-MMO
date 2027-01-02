//! MENU-HARNESS-1 adapter inside `keybind_remap::tests`.
//! Verifies private keybind panel controls (18 action rows + Reset + Close)
//! and records the day-one pad/arrow gap against `crate::menu_harness::known`.

use super::*;
use crate::menu_harness::known;

#[test]
fn mh_keybinds_control_inventory_and_gap_pinned() {
    let mut a = app();
    tap(&mut a, TOGGLE_DEFAULT);
    assert!(a.world().resource::<KeybindPanel>().open, "O opens keybinds");

    let rows = a
        .world_mut()
        .query_filtered::<Entity, With<KeybindRowBtn>>()
        .iter(a.world())
        .count();
    let reset = a
        .world_mut()
        .query_filtered::<Entity, With<KeybindResetBtn>>()
        .iter(a.world())
        .count();
    let close = a
        .world_mut()
        .query_filtered::<Entity, With<KeybindCloseBtn>>()
        .iter(a.world())
        .count();
    assert_eq!((rows, reset, close), (KeybindAction::ALL.len(), 1, 1));

    // Esc closes; arrow keys do not move focus or close.
    tap(&mut a, KeyCode::ArrowDown);
    assert!(a.world().resource::<KeybindPanel>().open);
    tap(&mut a, KeyCode::Escape);
    assert!(!a.world().resource::<KeybindPanel>().open);

    assert!(
        known::KNOWN
            .iter()
            .any(|k| k.check == "nav_no_pad_nav" && k.surface == "keybinds"),
        "Keybinds pad gap must remain pinned in known::KNOWN until KEYBIND-NAV-1"
    );
}
