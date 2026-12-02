//! Insignias de la galería de controles, en el orden de sus categorías:
//! las diez primeras blancas (categoría elegida, sobre el azul) y las diez
//! siguientes oscuras (resto, sobre gris suave).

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
    let mut all = badges_in(theme.tray.circle_active_icon);
    all.extend(badges_in(theme.tray.text));
    all
}

fn badges_in(color: dokka_scene::Color) -> Vec<Arc<Drawing>> {
    [
        control_center_task_view_icon(color),
        control_center_play_icon(color),
        control_center_screen_clip_icon(color),
        control_center_wifi_icon(color),
        control_center_desktop_icon(color),
        control_center_lock_icon(color),
        control_center_sun_icon(color),
        control_center_clock_icon(color),
        control_center_volume_icon(color),
        control_center_calculator_icon(color),
    ]
    .into_iter()
    .map(Arc::new)
    .collect()
}
