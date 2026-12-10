//! Foto de la huella: lo que el shell compara para repintar.

use super::painted::MenubarPainted;

impl crate::Menubar {
    /// Huella de lo dibujado: el shell solo repinta si cambia.
    pub fn painted(&self) -> MenubarPainted {
        MenubarPainted {
            app: self.app_name.clone(),
            clock: self.clock.clone(),
            today: self.today,
            language: self.language_code.clone(),
            shown: self.shown,
            control_editing: self.control_editing,
            gallery_category: self.gallery_category,
            gallery_query: self.gallery_query.clone(),
            gallery_list_scroll: self.gallery_list_scroll,
            gallery_grid_scroll: self.gallery_grid_scroll,
            gallery_cursor: self.gallery_cursor,
            menu_open: self.menu.is_some(),
            icon_hovered: self.icon_hovered,
            highlighted: self.highlighted(),
            calendar_open: self.calendar.is_some(),
            month_offset: self.calendar_month_offset(),
            nav_hovered: self.nav_hovered,
            clock_hovered: self.clock_hovered,
            tray_open: self.tray_kind(),
            tray_hovered: self.tray_hovered,
            control_closing: self.is_control_closing(),
            control_motion: self.control_motion.serial(),
            volume_level: self.volume.level,
            volume_muted: self.volume.is_muted,
            brightness: self.brightness,
            volume_hovered: self.volume_hovered,
            audio_outputs: self.audio_outputs.clone(),
            volume_swell_lift: self.volume_swell.lift(),
            control_volume_swell_lift: self.control_volume_swell.lift(),
            control_brightness_swell_lift: self.control_brightness_swell.lift(),
            volume_mute_position: self.volume_mute.position(),
            volume_mute_lift: self.volume_mute.lift(),
            volume_mixer_open: self.volume_mixer_open.value(),
            volume_held: self.volume_held,
            volume_apps: self.audio_apps.clone(),
            volume_app_icons: self.volume_app_icons.clone(),
            volume_menu_app: self.volume_menu.as_ref().map(|menu| menu.app),
            volume_menu_highlighted: self.volume_menu.as_ref().and_then(|menu| menu.highlighted),
            volume_menu_open: self
                .volume_menu
                .as_ref()
                .is_some_and(|menu| menu.drop.is_open()),
            volume_menu_motion: self.volume_menu.as_ref().map_or(0, |menu| menu.motion),
            volume_menu_visible: self
                .volume_menu
                .as_ref()
                .is_some_and(|m| m.drop.is_visible()),
            volume_menu_settled: self
                .volume_menu
                .as_ref()
                .is_some_and(|m| m.drop.is_settled()),
            volume_menu_plate: self.volume_menu.as_ref().and_then(|menu| menu.plate),
            volume_menu_flex: self
                .volume_menu
                .as_ref()
                .map(|m| m.flex)
                .unwrap_or((1.0, 0.0, 0.0)),
            network_kind: self.network.kind,
            network_name: self.network.name.clone(),
            network_online: self.network.has_internet,
            network_vpn: self.network.vpn.clone(),
            network_hovered: self.network_hovered,
            languages: self.languages.clone(),
            language_hovered: self.language_hovered,
            track: self.track.clone(),
            artwork: self.artwork.clone(),
            batteries: self.batteries.clone(),
            energy: self.energy.clone(),
            app_icons: self
                .energy_apps
                .iter()
                .map(|app| app.icon.clone())
                .collect(),
            battery_highlighted: self.battery_highlighted,
            background_ids: self.background_apps.iter().map(|app| app.id).collect(),
            background_names: self
                .background_apps
                .iter()
                .map(|app| app.name.clone())
                .collect(),
            background_icons: self
                .background_apps
                .iter()
                .map(|app| app.icon.clone())
                .collect(),
            background_hovered: self.background_hovered,
            search_query: self.search_query.clone(),
            search_results: self
                .search_results
                .iter()
                .map(|item| item.name.clone())
                .collect(),
            search_highlighted: self.search_highlighted,
            search_cursor: self.search_cursor,
            update_notice: self.update_notice.clone(),
            update_open: self.update_panel.is_some(),
            update_hovered: self.update_hovered,
            update_button: self.update_button,
            week_monday: self.week_monday,
        }
    }
}
