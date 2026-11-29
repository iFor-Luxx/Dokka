//! Panel de batería: aparatos, apertura y dibujo.
//!
//! La isla guarda la lista que le pasa el shell; el icono solo se ve con
//! algún aparato y el panel no hace nada al hacer clic dentro.

use dokka_components::battery_panel::{BatteryPanelProps, battery_panel, battery_panel_size};
use dokka_model::{BatteryKind, DeviceBattery};
use dokka_scene::Overlay;
use dokka_theme::menubar as bar_measures;

use super::tray::tray_place;
use crate::Menubar;

impl Menubar {
    /// Aparatos que muestra la barra; la shell los compara antes de copiar.
    pub fn batteries(&self) -> &[DeviceBattery] {
        &self.batteries
    }

    /// Aparatos para el panel; si estaba abierto, ajusta su tamaño.
    /// Sin aparatos el icono desaparece y la fila se recoloca: si había un
    /// panel abierto se cierra, como al cambiar el orden en `set_shown`.
    pub fn set_batteries(&mut self, batteries: Vec<DeviceBattery>) {
        let had_empty = self.batteries.is_empty();
        let has_empty = batteries.is_empty();
        self.batteries = batteries;
        if had_empty != has_empty {
            if !matches!(self.tray_kind(), None | Some(super::TrayKind::Search)) {
                self.close_tray();
            }
            return;
        }
        if self.tray_kind() == Some(super::TrayKind::Battery) && !has_empty {
            self.resize_battery();
        }
    }

    /// Aparato del icono de la barra: el equipo si está, si no el de menos
    /// batería.
    pub(crate) fn bar_battery(&self) -> Option<&DeviceBattery> {
        self.batteries
            .iter()
            .find(|battery| battery.kind == BatteryKind::Computer)
            .or_else(|| self.batteries.iter().min_by_key(|battery| battery.percent))
    }

    /// Recoloca el alto del panel abierto con su tamaño real.
    pub(crate) fn resize_battery(&mut self) {
        let size = battery_panel_size(self.shown.battery_panel, self.batteries.len());
        self.tray = self.tray.map(|open| super::OpenTray {
            panel: dokka_scene::Rect {
                x: open.panel.x,
                y: open.panel.y,
                width: size.width,
                height: size.height,
            },
            ..open
        });
    }

    /// Mide con su tamaño real y lo coloca bajo su icono.
    pub fn open_battery(&mut self, bar_width: f32) {
        let Some(anchor) = self.tray_anchor(super::TrayKind::Battery, bar_width) else {
            return;
        };
        let size = battery_panel_size(self.shown.battery_panel, self.batteries.len());
        self.show_tray(
            super::TrayKind::Battery,
            tray_place(anchor, size, bar_width),
        );
    }

    pub(crate) fn battery_overlay(&self) -> Overlay {
        let style = self.shown.battery_panel;
        let count = self.batteries.len();
        let bounds = self.tray_bounds().unwrap_or(dokka_scene::Rect {
            x: 0.0,
            y: bar_measures::HEIGHT,
            width: battery_panel_size(style, count).width,
            height: battery_panel_size(style, count).height,
        });
        battery_panel(
            &self.theme,
            &self.battery_icons,
            bounds,
            &BatteryPanelProps {
                devices: &self.batteries,
                style,
            },
        )
    }
}
