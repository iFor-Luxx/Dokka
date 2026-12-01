//! Insignias blancas de la galería de controles, en el orden de sus categorías.

use std::sync::Arc;

use dokka_icons::{
    control_center_calculator_icon, control_center_clock_icon, control_center_desktop_icon,
    control_center_lock_icon, control_center_play_icon, control_center_screen_clip_icon,
    control_center_sun_icon, control_center_task_view_icon, control_center_volume_icon,
    control_center_wifi_icon,
};
use dokka_scene::Drawing;
use dokka_theme::Theme;

/// Una insignia por categoría, dibujada una sola vez.
pub(crate) fn gallery_badges(theme: &Theme) -> Vec<Arc<Drawing>> {
    let badge = theme.tray.circle_active_icon;
    [
        control_center_task_view_icon(badge),
        control_center_play_icon(badge),
        control_center_screen_clip_icon(badge),
        control_center_wifi_icon(badge),
        control_center_desktop_icon(badge),
        control_center_lock_icon(badge),
        control_center_sun_icon(badge),
        control_center_clock_icon(badge),
        control_center_volume_icon(badge),
        control_center_calculator_icon(badge),
    ]
    .into_iter()
    .map(Arc::new)
    .collect()
}
