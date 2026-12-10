//! Qué iconos de la fila se ven, según Preferencias.

use dokka_model::MenubarPreferences;

use super::TrayKind;
use crate::Menubar;

impl Menubar {
    /// Qué iconos de la fila derecha se muestran. Los apagados no se dibujan
    /// ni reciben clics; si estaba abierto su panel, se cierra. Si cambia el
    /// orden con un panel abierto, también se cierra para no quedarse colgando
    /// del icono viejo. Si cambian los ocultos del centro con el centro
    /// abierto, su tamaño se recalcula sin cerrarlo.
    pub fn set_shown(&mut self, shown: MenubarPreferences) {
        let order_changed = self.shown.order != shown.order;
        let hidden_changed = self.shown.hidden_controls != shown.hidden_controls;
        let control_cells_changed = self.shown.control_cells != shown.control_cells;
        let bar_changed = self.shown.battery_bar != shown.battery_bar;
        let panel_changed = self.shown.battery_panel != shown.battery_panel;
        let volume_apps_changed = self.shown.volume_apps != shown.volume_apps;
        self.shown = shown;
        if order_changed && self.tray.is_some() {
            self.close_tray();
            return;
        }
        // Con otro ancho de batería la fila se recoloca: como al cambiar el
        // orden, no se deja el panel colgando del icono viejo.
        if bar_changed && self.tray.is_some() && self.tray_kind() != Some(TrayKind::Search) {
            self.close_tray();
            return;
        }
        if self.tray.is_some_and(|open| !self.is_shown(open.kind)) {
            self.close_tray();
            return;
        }
        if hidden_changed && self.tray_kind() == Some(TrayKind::ControlCenter) {
            self.resize_control_center();
            return;
        }
        if control_cells_changed && self.tray_kind() == Some(TrayKind::ControlCenter) {
            self.resize_control_center();
            return;
        }
        if panel_changed && self.tray_kind() == Some(TrayKind::Battery) {
            self.resize_battery();
        }
        if volume_apps_changed && self.tray_kind() == Some(TrayKind::Volume) {
            if !self.shown.volume_apps {
                self.volume_menu = None;
                self.volume_held = None;
            }
            self.resize_volume();
        }
    }

    /// `true` si el icono dado está encendido en Preferencias.
    /// La música pide además que haya canción (`set_now_playing` deja
    /// `track` en `None` sin sesión o con título vacío): sin canción no se
    /// dibuja ni recibe clics y los demás se recolocan sin huecos. La
    /// batería pide además que haya algún aparato (`set_batteries` deja la
    /// lista vacía sin nada que mostrar): sin aparatos no se dibuja.
    /// Añadir un `TrayKind` nuevo es una línea más en este `match`.
    pub(crate) fn is_shown(&self, kind: TrayKind) -> bool {
        match kind {
            TrayKind::Battery => self.shown.battery && !self.batteries.is_empty(),
            TrayKind::Volume => self.shown.volume,
            TrayKind::Network => self.shown.network,
            TrayKind::Music => self.shown.music && self.track.is_some(),
            TrayKind::Background => self.shown.background_apps,
            TrayKind::Language => self.shown.language,
            TrayKind::Search => self.shown.search,
            TrayKind::ControlCenter => self.shown.control_center,
        }
    }
}
