//! Igualdad de la huella: el shell solo repinta si cambia.

use std::sync::Arc;

use dokka_scene::Bitmap;

use super::painted::MenubarPainted;

impl PartialEq for MenubarPainted {
    fn eq(&self, other: &Self) -> bool {
        self.app == other.app
            && self.clock == other.clock
            && self.today == other.today
            && self.language == other.language
            && self.shown == other.shown
            && self.control_editing == other.control_editing
            && self.gallery_category == other.gallery_category
            && self.gallery_query == other.gallery_query
            && self.gallery_list_scroll == other.gallery_list_scroll
            && self.gallery_grid_scroll == other.gallery_grid_scroll
            && self.gallery_cursor == other.gallery_cursor
            && self.menu_open == other.menu_open
            && self.icon_hovered == other.icon_hovered
            && self.highlighted == other.highlighted
            && self.calendar_open == other.calendar_open
            && self.month_offset == other.month_offset
            && self.nav_hovered == other.nav_hovered
            && self.clock_hovered == other.clock_hovered
            && self.tray_open == other.tray_open
            && self.tray_hovered == other.tray_hovered
            && self.control_closing == other.control_closing
            && self.control_motion == other.control_motion
            && self.volume_level == other.volume_level
            && self.volume_muted == other.volume_muted
            && self.brightness == other.brightness
            && self.volume_hovered == other.volume_hovered
            && self.audio_outputs == other.audio_outputs
            && self.volume_swell_lift == other.volume_swell_lift
            && self.control_volume_swell_lift == other.control_volume_swell_lift
            && self.control_brightness_swell_lift == other.control_brightness_swell_lift
            && self.volume_mute_position == other.volume_mute_position
            && self.volume_mute_lift == other.volume_mute_lift
            && self.volume_mixer_open == other.volume_mixer_open
            && self.volume_held == other.volume_held
            && self.volume_apps == other.volume_apps
            && same_icons(&self.volume_app_icons, &other.volume_app_icons)
            && self.volume_menu_app == other.volume_menu_app
            && self.volume_menu_highlighted == other.volume_menu_highlighted
            && self.volume_menu_open == other.volume_menu_open
            && self.volume_menu_motion == other.volume_menu_motion
            && self.volume_menu_visible == other.volume_menu_visible
            && self.volume_menu_settled == other.volume_menu_settled
            && self.volume_menu_plate == other.volume_menu_plate
            && self.volume_menu_flex == other.volume_menu_flex
            && self.network_kind == other.network_kind
            && self.network_name == other.network_name
            && self.network_online == other.network_online
            && self.network_vpn == other.network_vpn
            && self.network_hovered == other.network_hovered
            && self.languages == other.languages
            && self.language_hovered == other.language_hovered
            && self.track == other.track
            && same_artwork(&self.artwork, &other.artwork)
            && self.batteries == other.batteries
            && self.energy == other.energy
            && same_icons(&self.app_icons, &other.app_icons)
            && self.battery_highlighted == other.battery_highlighted
            && self.background_ids == other.background_ids
            && self.background_names == other.background_names
            && same_icons(&self.background_icons, &other.background_icons)
            && self.background_hovered == other.background_hovered
            && self.search_query == other.search_query
            && self.search_results == other.search_results
            && self.search_highlighted == other.search_highlighted
            && self.search_cursor == other.search_cursor
            && self.update_notice == other.update_notice
            && self.update_open == other.update_open
            && self.update_hovered == other.update_hovered
            && self.update_button == other.update_button
            && self.week_monday == other.week_monday
    }
}

/// `true` si es la misma carátula: el mismo objeto en memoria.
/// Un `Arc` distinto, aunque con los mismos píxeles, pide repintar.
fn same_artwork(first: &Option<Arc<Bitmap>>, second: &Option<Arc<Bitmap>>) -> bool {
    match (first, second) {
        (Some(first), Some(second)) => Arc::ptr_eq(first, second),
        (None, None) => true,
        _ => false,
    }
}

/// `true` si son los mismos iconos: mismo objeto por fila, sin comparar píxeles.
fn same_icons(first: &[Option<Arc<Bitmap>>], second: &[Option<Arc<Bitmap>>]) -> bool {
    if first.len() != second.len() {
        return false;
    }
    first
        .iter()
        .zip(second.iter())
        .all(|(a, b)| same_artwork(a, b))
}
