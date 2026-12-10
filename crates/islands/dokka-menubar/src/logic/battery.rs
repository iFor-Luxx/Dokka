//! Panel de batería: energía, aparatos, apertura y dibujo.
//!
//! La isla guarda la lista que le pasa el shell y la energía del equipo; el
//! icono solo se ve con algún aparato. El modo y las apps solo salen con
//! equipo; sin él hay aparatos y ajustes, sin rayas dobles.

use dokka_components::battery_panel::{
    BatteryHit, BatteryPanelProps, EnergyApp as PanelEnergyApp, battery_hit, battery_panel,
    battery_panel_size,
};
use dokka_model::{BatteryKind, DeviceBattery, EnergyState};
use dokka_scene::Overlay;
use dokka_theme::menubar as bar_measures;

use super::tray::tray_place;
use super::{model_mode, panel_mode};
use crate::{Menubar, MenubarAction};

impl Menubar {
    /// Aparatos que muestra la barra; la shell los compara antes de copiar.
    pub fn batteries(&self) -> &[DeviceBattery] {
        &self.batteries
    }

    /// Energía del equipo que muestra el panel (la shell la lee cada `Tick`).
    pub fn energy(&self) -> &EnergyState {
        &self.energy
    }

    /// Guarda la energía y sus iconos; con el panel abierto, recalcula su tamaño.
    pub fn set_energy(
        &mut self,
        energy: EnergyState,
        app_icons: Vec<Option<std::sync::Arc<dokka_scene::Bitmap>>>,
    ) {
        self.energy = energy;
        self.energy_apps = self
            .energy
            .apps
            .iter()
            .enumerate()
            .map(|(index, app)| PanelEnergyApp {
                name: app.name.clone(),
                icon: app_icons.get(index).cloned().flatten(),
            })
            .collect();
        if let Some(hovered) = self.battery_highlighted {
            let still = match hovered {
                BatteryHit::App(index) => index < self.energy_apps.len(),
                _ => true,
            };
            if !still {
                self.battery_highlighted = None;
            }
        }
        if self.tray_kind() == Some(super::TrayKind::Battery) {
            self.resize_battery();
        }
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

    /// Props para medir, dibujar, pulsar y señalar: una sola función.
    pub(crate) fn battery_props(&self) -> BatteryPanelProps<'_> {
        BatteryPanelProps {
            devices: &self.batteries,
            style: self.shown.battery_panel,
            plugged: self.energy.plugged,
            minutes_to_full: self.energy.minutes_to_full,
            mode: panel_mode(self.energy.mode),
            apps: &self.energy_apps,
            highlighted: self.battery_highlighted,
        }
    }

    /// Recoloca el alto del panel abierto con su tamaño real.
    pub(crate) fn resize_battery(&mut self) {
        let size = battery_panel_size(&self.battery_props());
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
        let size = battery_panel_size(&self.battery_props());
        self.show_tray(
            super::TrayKind::Battery,
            tray_place(anchor, size, bar_width),
        );
        self.battery_highlighted = None;
    }

    pub(crate) fn battery_overlay(&self) -> Overlay {
        let props = self.battery_props();
        let bounds = self.tray_bounds().unwrap_or(dokka_scene::Rect {
            x: 0.0,
            y: bar_measures::HEIGHT,
            width: battery_panel_size(&props).width,
            height: battery_panel_size(&props).height,
        });
        battery_panel(&self.theme, &self.battery_icons, bounds, &props)
    }

    pub(crate) fn battery_click(&mut self, x: f32, y: f32) -> Option<MenubarAction> {
        let bounds = self.tray_bounds()?;
        let props = self.battery_props();
        match battery_hit(bounds, x, y, &props)? {
            BatteryHit::Mode(mode) => {
                let model = model_mode(mode);
                self.energy.mode = Some(model);
                self.battery_highlighted = Some(BatteryHit::Mode(mode));
                Some(MenubarAction::SetEnergyMode(model))
            }
            BatteryHit::App(_) => Some(MenubarAction::TaskManager),
            BatteryHit::Settings => Some(MenubarAction::OpenBatterySettings),
        }
    }

    pub(crate) fn battery_hover(&mut self, x: f32, y: f32) {
        let props = self.battery_props();
        self.battery_highlighted = self
            .tray_bounds()
            .and_then(|bounds| battery_hit(bounds, x, y, &props));
    }
}
