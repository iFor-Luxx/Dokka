use std::sync::Arc;

use dokka_icons::{
    control_center_airplane_icon, control_center_bar_icon, control_center_battery_saver_icon,
    control_center_bluetooth_icon, control_center_calculator_icon, control_center_clock_icon,
    control_center_dark_mode_icon, control_center_desktop_icon,
    control_center_do_not_disturb_icon, control_center_ethernet_icon, control_center_globe_icon,
    control_center_keep_awake_icon, control_center_lock_icon, control_center_muted_icon,
    control_center_next_icon, control_center_pause_icon, control_center_play_icon,
    control_center_preferences_icon, control_center_previous_icon, control_center_project_icon,
    control_center_screen_clip_icon, control_center_sun_dim_icon, control_center_sun_icon,
    control_center_task_manager_icon, control_center_task_view_icon, control_center_volume_icon,
    control_center_wifi_icon, control_center_wifi_off_icon,
};
use dokka_model::{NetworkKind, NetworkState, SystemToggle};
use dokka_scene::Drawing;
use dokka_theme::Theme;

/// Iconos ya construidos con los colores de un tema. Se reutilizan entre
/// fotogramas: la plataforma solo repinta cuando recibe otro dibujo.
#[derive(Debug, Clone)]
pub struct ControlCenterIcons {
    /// Icono blanco de la barra superior (deslizadores Lucide).
    pub bar: Arc<Drawing>,
    pub(crate) wifi: Arc<Drawing>,
    pub(crate) wifi_active: Arc<Drawing>,
    pub(crate) wifi_off: Arc<Drawing>,
    pub(crate) ethernet: Arc<Drawing>,
    pub(crate) ethernet_active: Arc<Drawing>,
    pub(crate) globe: Arc<Drawing>,
    pub(crate) globe_active: Arc<Drawing>,
    pub(crate) volume: Arc<Drawing>,
    pub(crate) muted: Arc<Drawing>,
    pub(crate) sun_dim: Arc<Drawing>,
    pub(crate) sun: Arc<Drawing>,
    pub(crate) previous: Arc<Drawing>,
    pub(crate) play: Arc<Drawing>,
    pub(crate) pause: Arc<Drawing>,
    pub(crate) next: Arc<Drawing>,
    pub(crate) preferences: Arc<Drawing>,
    pub(crate) desktop: Arc<Drawing>,
    pub(crate) lock: Arc<Drawing>,
    pub(crate) task_view: Arc<Drawing>,
    pub(crate) project: Arc<Drawing>,
    pub(crate) calculator: Arc<Drawing>,
    pub(crate) screen_clip: Arc<Drawing>,
    pub(crate) clock: Arc<Drawing>,
    pub(crate) task_manager: Arc<Drawing>,
    pub(crate) dark_mode: Arc<Drawing>,
    pub(crate) dark_mode_active: Arc<Drawing>,
    pub(crate) dark_mode_dim: Arc<Drawing>,
    pub(crate) bluetooth: Arc<Drawing>,
    pub(crate) bluetooth_active: Arc<Drawing>,
    pub(crate) bluetooth_dim: Arc<Drawing>,
    pub(crate) airplane: Arc<Drawing>,
    pub(crate) airplane_active: Arc<Drawing>,
    pub(crate) airplane_dim: Arc<Drawing>,
    pub(crate) battery_saver: Arc<Drawing>,
    pub(crate) battery_saver_active: Arc<Drawing>,
    pub(crate) battery_saver_dim: Arc<Drawing>,
    pub(crate) do_not_disturb: Arc<Drawing>,
    pub(crate) do_not_disturb_active: Arc<Drawing>,
    pub(crate) do_not_disturb_dim: Arc<Drawing>,
    pub(crate) keep_awake: Arc<Drawing>,
    pub(crate) keep_awake_active: Arc<Drawing>,
    pub(crate) keep_awake_dim: Arc<Drawing>,
}

impl ControlCenterIcons {
    pub fn new(theme: &Theme) -> Self {
        let ink = theme.tray.circle_icon;
        let active = theme.tray.circle_active;
        let active_ink = theme.tray.circle_active_icon;
        let dim = theme.nav_pill.icon_disabled;
        Self {
            bar: Arc::new(control_center_bar_icon(theme.menubar.text)),
            wifi: Arc::new(control_center_wifi_icon(ink)),
            wifi_active: Arc::new(control_center_wifi_icon(active)),
            wifi_off: Arc::new(control_center_wifi_off_icon(ink)),
            ethernet: Arc::new(control_center_ethernet_icon(ink)),
            ethernet_active: Arc::new(control_center_ethernet_icon(active)),
            globe: Arc::new(control_center_globe_icon(ink)),
            globe_active: Arc::new(control_center_globe_icon(active)),
            volume: Arc::new(control_center_volume_icon(ink)),
            muted: Arc::new(control_center_muted_icon(ink)),
            sun_dim: Arc::new(control_center_sun_dim_icon(ink)),
            sun: Arc::new(control_center_sun_icon(ink)),
            previous: Arc::new(control_center_previous_icon(ink)),
            play: Arc::new(control_center_play_icon(ink)),
            pause: Arc::new(control_center_pause_icon(ink)),
            next: Arc::new(control_center_next_icon(ink)),
            preferences: Arc::new(control_center_preferences_icon(ink)),
            desktop: Arc::new(control_center_desktop_icon(ink)),
            lock: Arc::new(control_center_lock_icon(ink)),
            task_view: Arc::new(control_center_task_view_icon(ink)),
            project: Arc::new(control_center_project_icon(ink)),
            calculator: Arc::new(control_center_calculator_icon(ink)),
            screen_clip: Arc::new(control_center_screen_clip_icon(ink)),
            clock: Arc::new(control_center_clock_icon(ink)),
            task_manager: Arc::new(control_center_task_manager_icon(ink)),
            dark_mode: Arc::new(control_center_dark_mode_icon(ink)),
            dark_mode_active: Arc::new(control_center_dark_mode_icon(active_ink)),
            dark_mode_dim: Arc::new(control_center_dark_mode_icon(dim)),
            bluetooth: Arc::new(control_center_bluetooth_icon(ink)),
            bluetooth_active: Arc::new(control_center_bluetooth_icon(active_ink)),
            bluetooth_dim: Arc::new(control_center_bluetooth_icon(dim)),
            airplane: Arc::new(control_center_airplane_icon(ink)),
            airplane_active: Arc::new(control_center_airplane_icon(active_ink)),
            airplane_dim: Arc::new(control_center_airplane_icon(dim)),
            battery_saver: Arc::new(control_center_battery_saver_icon(ink)),
            battery_saver_active: Arc::new(control_center_battery_saver_icon(active_ink)),
            battery_saver_dim: Arc::new(control_center_battery_saver_icon(dim)),
            do_not_disturb: Arc::new(control_center_do_not_disturb_icon(ink)),
            do_not_disturb_active: Arc::new(control_center_do_not_disturb_icon(active_ink)),
            do_not_disturb_dim: Arc::new(control_center_do_not_disturb_icon(dim)),
            keep_awake: Arc::new(control_center_keep_awake_icon(ink)),
            keep_awake_active: Arc::new(control_center_keep_awake_icon(active_ink)),
            keep_awake_dim: Arc::new(control_center_keep_awake_icon(dim)),
        }
    }

    pub(crate) fn network(&self, network: &NetworkState) -> &Arc<Drawing> {
        match network.kind {
            NetworkKind::Offline => &self.wifi_off,
            NetworkKind::Ethernet => &self.ethernet,
            NetworkKind::Wifi => {
                if network.has_internet {
                    &self.wifi
                } else {
                    &self.wifi_off
                }
            }
            NetworkKind::Other => &self.globe,
        }
    }

    /// Glifo de la cápsula de red: azul Tahoe sobre blanco si hay conexión.
    pub(crate) fn network_glyph(&self, network: &NetworkState, active: bool) -> &Arc<Drawing> {
        if active {
            match network.kind {
                NetworkKind::Ethernet => &self.ethernet_active,
                NetworkKind::Other => &self.globe_active,
                NetworkKind::Wifi => &self.wifi_active,
                NetworkKind::Offline => &self.wifi_off,
            }
        } else {
            self.network(network)
        }
    }

    pub(crate) fn volume(&self, is_muted: bool) -> &Arc<Drawing> {
        if is_muted { &self.muted } else { &self.volume }
    }

    pub(crate) fn toggle(&self, is_playing: bool) -> &Arc<Drawing> {
        if is_playing { &self.pause } else { &self.play }
    }

    /// Glifo de un interruptor según su estado: blanco sobre azul si está
    /// encendido, oscuro si apagado y atenuado si no disponible.
    pub(crate) fn toggle_glyph(&self, toggle: SystemToggle, state: Option<bool>) -> &Arc<Drawing> {
        match (toggle, state) {
            (SystemToggle::DarkMode, Some(true)) => &self.dark_mode_active,
            (SystemToggle::DarkMode, Some(false)) => &self.dark_mode,
            (SystemToggle::DarkMode, None) => &self.dark_mode_dim,
            (SystemToggle::Bluetooth, Some(true)) => &self.bluetooth_active,
            (SystemToggle::Bluetooth, Some(false)) => &self.bluetooth,
            (SystemToggle::Bluetooth, None) => &self.bluetooth_dim,
            (SystemToggle::AirplaneMode, Some(true)) => &self.airplane_active,
            (SystemToggle::AirplaneMode, Some(false)) => &self.airplane,
            (SystemToggle::AirplaneMode, None) => &self.airplane_dim,
            (SystemToggle::BatterySaver, Some(true)) => &self.battery_saver_active,
            (SystemToggle::BatterySaver, Some(false)) => &self.battery_saver,
            (SystemToggle::BatterySaver, None) => &self.battery_saver_dim,
            (SystemToggle::DoNotDisturb, Some(true)) => &self.do_not_disturb_active,
            (SystemToggle::DoNotDisturb, Some(false)) => &self.do_not_disturb,
            (SystemToggle::DoNotDisturb, None) => &self.do_not_disturb_dim,
            (SystemToggle::KeepAwake, Some(true)) => &self.keep_awake_active,
            (SystemToggle::KeepAwake, Some(false)) => &self.keep_awake,
            (SystemToggle::KeepAwake, None) => &self.keep_awake_dim,
        }
    }
}
