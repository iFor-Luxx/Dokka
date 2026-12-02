//! Constructor de la barra: crea los dibujos una sola vez.
//!
//! Vive aquí para que `state.rs` no pase de 300 líneas; no cambia nada más.

use std::sync::Arc;

use dokka_components::battery_panel::BatteryPanelIcons;
use dokka_components::control_center_panel::ControlCenterIcons;
use dokka_components::language_panel::LanguageIcons;
use dokka_components::menu_panel::{MenuChecks, MenuChevrons};
use dokka_components::music_panel::MusicPanelIcons;
use dokka_components::nav_pill::NavPillIcons;
use dokka_components::network_panel::NetworkIcons;
use dokka_components::search_panel::SearchPanelIcons;
use dokka_components::update_card::UpdateCardIcons;
use dokka_components::volume_panel::VolumePanelIcons;
use dokka_icons::{TrayIcons, menubar_icon, update_tray_icon};
use dokka_model::{MenubarPreferences, NetworkKind, NetworkState, NowPlayingInfo, VolumeState};
use dokka_theme::Theme;

use super::gallery_badges::gallery_badges;
use crate::Menubar;

impl Menubar {
    pub fn new(theme: Arc<Theme>) -> Self {
        let icon = Arc::new(menubar_icon(theme.menubar.text));
        let gallery_badges = gallery_badges(&theme);
        Self {
            volume_icons: VolumePanelIcons::new(&theme),
            network_icons: NetworkIcons::new(&theme),
            language_icons: LanguageIcons::new(&theme),
            music_icons: MusicPanelIcons::new(&theme),
            control_icons: ControlCenterIcons::new(&theme),
            search_icons: SearchPanelIcons::new(&theme),
            battery_icons: BatteryPanelIcons::new(&theme),
            batteries: Vec::new(),
            chevrons: MenuChevrons::new(&theme),
            checks: MenuChecks::new(&theme),
            nav_pill: NavPillIcons::new(&theme),
            tray_icons: TrayIcons::new(&theme),
            update_icon: Arc::new(update_tray_icon(theme.menubar.text)),
            update_card_icons: UpdateCardIcons::new(&theme),
            theme,
            icon,
            app_name: String::new(),
            clock: String::new(),
            icon_hovered: false,
            clock_hovered: false,
            nav_hovered: None,
            menu: None,
            calendar: None,
            today: (0, 1, 1),
            language_code: "ES".to_owned(),
            tray: None,
            tray_hovered: None,
            volume: VolumeState {
                level: 0.0,
                is_muted: false,
            },
            volume_hovered: None,
            audio_outputs: Vec::new(),
            network: NetworkState {
                kind: NetworkKind::Offline,
                name: String::new(),
                has_internet: false,
                vpn: None,
            },
            network_hovered: None,
            languages: Vec::new(),
            language_hovered: None,
            track: None,
            artwork: None,
            now_playing: NowPlayingInfo {
                title: String::new(),
                artist: String::new(),
                is_playing: false,
            },
            background_apps: Vec::new(),
            background_hovered: None,
            search_query: String::new(),
            search_results: Vec::new(),
            search_highlighted: None,
            search_cursor: false,
            dragging_slider: false,
            dragging_brightness: false,
            control_idle_ticks: 0,
            control_cursor_inside: false,
            brightness: None,
            toggles: Default::default(),
            control_editing: false,
            gallery_badges,
            gallery_category: 0,
            gallery_query: String::new(),
            gallery_list_scroll: 0.0,
            gallery_grid_scroll: 0.0,
            gallery_cursor: false,
            control_drag: None,
            control_pending: None,
            control_motion: Default::default(),
            shown: MenubarPreferences::default(),
            control_dismiss: None,
            control_menu: None,
            update_notice: None,
            update_panel: None,
            update_seen: false,
            update_button: None,
            update_hovered: false,
            update_requested: None,
            week_monday: false,
        }
    }
}
