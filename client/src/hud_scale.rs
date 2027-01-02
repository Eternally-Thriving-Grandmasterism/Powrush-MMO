//! HUD-SCALE-1 — Pure Auto HUD scale calculation, single runtime UiScale writer,
//! and window-to-UI coordinate conversion helpers.

use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use shared::local_settings::{DEFAULT_HUD_SCALE, HUD_SCALE_MAX, HUD_SCALE_MIN};

use crate::local_settings::LocalSettingsState;

/// Last valid Auto scale factor observed from a non-zero primary window.
/// Starts at 1.0 before any valid window size exists; kept when the window is zero-sized or minimized.
#[derive(Resource, Debug, Clone, Copy)]
pub struct LastValidAutoScale(pub f32);

impl Default for LastValidAutoScale {
    fn default() -> Self {
        Self(1.0)
    }
}

/// Pure Auto scale from logical window dimensions:
/// `clamp(min(logical_h / 1080.0, logical_w / 1920.0), 1.0, 2.0)`.
/// Continuous (never rounded to 0.05 steps). Returns `None` for zero-sized, negative or non-finite windows.
pub fn auto_hud_scale_opt(logical_w: f32, logical_h: f32) -> Option<f32> {
    if !(logical_w.is_finite() && logical_h.is_finite() && logical_w > 0.0 && logical_h > 0.0) {
        return None;
    }
    Some((logical_h / 1080.0).min(logical_w / 1920.0).clamp(1.0, 2.0))
}

/// Pure Auto scale with fallback to 1.0 when window dimensions are unavailable.
pub fn auto_hud_scale(logical_w: f32, logical_h: f32) -> f32 {
    auto_hud_scale_opt(logical_w, logical_h).unwrap_or(1.0)
}

/// Effective `UiScale = clamp(user * Auto, 0.7, 2.0)`.
/// When `auto_on` is false, Auto is 1.0. Bevy applies window DPI separately, so never multiply by DPI here.
pub fn effective_ui_scale(user_hud_scale: f32, auto_on: bool, auto_factor: f32) -> f32 {
    let user = if user_hud_scale.is_finite() {
        user_hud_scale.clamp(HUD_SCALE_MIN, HUD_SCALE_MAX)
    } else {
        DEFAULT_HUD_SCALE
    };
    let auto = if auto_on {
        if auto_factor.is_finite() && auto_factor > 0.0 {
            auto_factor.clamp(1.0, 2.0)
        } else {
            1.0
        }
    } else {
        1.0
    };
    (user * auto).clamp(HUD_SCALE_MIN, HUD_SCALE_MAX)
}

/// Sanitize an optional `UiScale` resource into a strictly positive finite factor (default 1.0).
pub fn sanitized_ui_scale(ui_scale: Option<&UiScale>) -> f32 {
    ui_scale
        .map(|s| s.0)
        .filter(|s| s.is_finite() && *s > 0.0)
        .unwrap_or(1.0)
}

/// Convert a scalar logical window px distance to Bevy UI logical px under `UiScale`.
pub fn window_px_to_ui_px(px: f32, ui_scale: f32) -> f32 {
    let eff = if ui_scale.is_finite() && ui_scale > 0.0 { ui_scale } else { 1.0 };
    px / eff
}

/// Convert a logical window coordinate/size `Vec2` to Bevy UI coordinates under `UiScale`.
pub fn window_vec2_to_ui(v: Vec2, ui_scale: f32) -> Vec2 {
    let eff = if ui_scale.is_finite() && ui_scale > 0.0 { ui_scale } else { 1.0 };
    v / eff
}

/// Convert a logical window `Rect` to Bevy UI coordinates under `UiScale`.
pub fn window_rect_to_ui(r: Rect, ui_scale: f32) -> Rect {
    let eff = if ui_scale.is_finite() && ui_scale > 0.0 { ui_scale } else { 1.0 };
    Rect::from_corners(r.min / eff, r.max / eff)
}

/// Convert a Bevy UI coordinate/size `Vec2` back to logical window coordinates under `UiScale`.
pub fn ui_vec2_to_window(v: Vec2, ui_scale: f32) -> Vec2 {
    let eff = if ui_scale.is_finite() && ui_scale > 0.0 { ui_scale } else { 1.0 };
    v * eff
}

/// Single runtime writer for Bevy `UiScale`.
/// Registered in `LocalSettingsPlugin` (Startup + Update). Writes only on change.
pub fn sync_hud_ui_scale(
    settings: Res<LocalSettingsState>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut last_auto: ResMut<LastValidAutoScale>,
    mut ui_scale: ResMut<UiScale>,
) {
    if let Ok(win) = windows.single() {
        if let Some(auto) = auto_hud_scale_opt(win.width(), win.height()) {
            if (last_auto.0 - auto).abs() > 1e-5 {
                last_auto.0 = auto;
            }
        }
    }
    let want = effective_ui_scale(
        settings.inner.hud_scale,
        settings.inner.hud_scale_auto,
        last_auto.0,
    );
    if (ui_scale.0 - want).abs() > 1e-5 {
        ui_scale.0 = want;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::window::WindowResolution;

    #[test]
    fn auto_table_matches_cut_rulings() {
        assert!((auto_hud_scale(1280.0, 720.0) - 1.0).abs() < 1e-5);
        assert!((auto_hud_scale(1920.0, 1080.0) - 1.0).abs() < 1e-5);
        assert!((auto_hud_scale(2560.0, 1440.0) - (1440.0 / 1080.0)).abs() < 1e-5);
        assert!((auto_hud_scale(3840.0, 2160.0) - 2.0).abs() < 1e-5);
        // 4K at DPI 1.5 -> logical 2560x1440 -> 1.333...
        assert!((auto_hud_scale(2560.0, 1440.0) - 1.3333334).abs() < 1e-4);
        // 4K at DPI 2 -> logical 1920x1080 -> 1.0
        assert!((auto_hud_scale(1920.0, 1080.0) - 1.0).abs() < 1e-5);
        // Width-limited narrow window
        assert!((auto_hud_scale(1920.0, 2160.0) - 1.0).abs() < 1e-5);
        // Zero / minimized returns None
        assert_eq!(auto_hud_scale_opt(0.0, 0.0), None);
        assert_eq!(auto_hud_scale_opt(1920.0, 0.0), None);
        assert_eq!(auto_hud_scale_opt(f32::NAN, 1080.0), None);
    }

    #[test]
    fn effective_ui_scale_clamps_and_respects_auto_off() {
        assert!((effective_ui_scale(1.0, true, 2.0) - 2.0).abs() < 1e-5);
        assert!((effective_ui_scale(2.0, true, 2.0) - 2.0).abs() < 1e-5);
        assert!((effective_ui_scale(0.7, true, 1.0) - 0.7).abs() < 1e-5);
        assert!((effective_ui_scale(0.7, true, 2.0) - 1.4).abs() < 1e-5);
        assert!((effective_ui_scale(0.7, false, 2.0) - 0.7).abs() < 1e-5);
        assert!((effective_ui_scale(2.0, false, 1.333) - 2.0).abs() < 1e-5);
        assert!((effective_ui_scale(f32::NAN, true, 1.0) - 1.0).abs() < 1e-5);
    }

    #[test]
    fn window_to_ui_conversion_round_trips_and_matches_identity_at_1() {
        let p = Vec2::new(640.0, 360.0);
        assert_eq!(window_vec2_to_ui(p, 1.0), p);
        assert_eq!(ui_vec2_to_window(p, 1.0), p);
        for s in [0.7_f32, 1.3333334, 2.0] {
            let ui = window_vec2_to_ui(p, s);
            assert!((ui * s - p).length() < 1e-3);
            assert!((ui_vec2_to_window(ui, s) - p).length() < 1e-3);
            assert!((window_px_to_ui_px(100.0, s) * s - 100.0).abs() < 1e-3);
        }
    }

    #[test]
    fn minimized_window_keeps_last_valid_auto_scale() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<LocalSettingsState>()
            .init_resource::<LastValidAutoScale>()
            .init_resource::<UiScale>()
            .add_systems(Update, sync_hud_ui_scale);
        let win = app.world_mut().spawn((
            Window {
                resolution: WindowResolution::new(3840, 2160).with_scale_factor_override(1.0),
                ..default()
            },
            PrimaryWindow,
        )).id();
        app.update();
        assert!((app.world().resource::<UiScale>().0 - 2.0).abs() < 1e-5);

        // Minimize to 0x0: must keep last valid Auto (2.0), not snap to 1.0.
        app.world_mut().get_mut::<Window>(win).unwrap().resolution =
            WindowResolution::new(0, 0).with_scale_factor_override(1.0);
        app.update();
        assert!((app.world().resource::<UiScale>().0 - 2.0).abs() < 1e-5);
    }
}
