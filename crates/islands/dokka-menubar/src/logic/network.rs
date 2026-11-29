//! Panel de red: datos reales, apertura, dibujo y clic.

use dokka_components::network_panel::{
    NetworkHit, NetworkPanelData, NetworkType, network_hit, network_panel, network_size,
};
use dokka_model::{NetworkKind, NetworkState};
use dokka_scene::Overlay;

use super::tray::tray_place;
use crate::{Menubar, MenubarAction};

/// Tipo del componente según el tipo del modelo.
pub(crate) fn network_type(kind: NetworkKind) -> NetworkType {
    match kind {
        NetworkKind::Offline => NetworkType::Offline,
        NetworkKind::Ethernet => NetworkType::Ethernet,
        NetworkKind::Wifi => NetworkType::Wifi,
        NetworkKind::Other => NetworkType::Other,
    }
}

impl Menubar {
    /// Conexión en uso (el shell la lee cada pocos `Tick` y al abrir).
    /// Si el panel está abierto, recoloca su alto para que quepa la
    /// línea de VPN.
    pub fn set_network(&mut self, network: NetworkState) {
        self.network = network;
        if self.tray_kind() == Some(super::TrayKind::Network) {
            let size = network_size(self.has_vpn());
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
    }

    /// `true` si hay línea de VPN que dibujar (nombre no vacío).
    pub(crate) fn has_vpn(&self) -> bool {
        self.network
            .vpn
            .as_ref()
            .is_some_and(|name| !name.trim().is_empty())
    }

    /// Mide con su tamaño real y lo coloca bajo su icono.
    pub fn open_network(&mut self, bar_width: f32) {
        let Some(anchor) = self.tray_anchor(super::TrayKind::Network, bar_width) else {
            return;
        };
        self.show_tray(
            super::TrayKind::Network,
            tray_place(anchor, network_size(self.has_vpn()), bar_width),
        );
        self.network_hovered = None;
    }

    pub(crate) fn network_overlay(&self) -> Overlay {
        let has_vpn = self.has_vpn();
        let bounds = self.tray_bounds().unwrap_or(dokka_scene::Rect {
            x: 0.0,
            y: dokka_theme::menubar::HEIGHT,
            width: network_size(has_vpn).width,
            height: network_size(has_vpn).height,
        });
        let data = NetworkPanelData {
            name: &self.network.name,
            kind: network_type(self.network.kind),
            has_internet: self.network.has_internet,
            vpn: self.network.vpn.as_deref(),
            highlighted: self.network_hovered,
        };
        network_panel(&self.theme, &self.network_icons, bounds, &data)
    }

    pub(crate) fn network_click(&mut self, x: f32, y: f32) -> Option<MenubarAction> {
        let bounds = self.tray_bounds()?;
        let has_vpn = self.has_vpn();
        network_hit(bounds, x, y, has_vpn)
            .map(|NetworkHit::Settings| MenubarAction::OpenNetworkSettings)
    }

    pub(crate) fn network_hover(&mut self, x: f32, y: f32) {
        let has_vpn = self.has_vpn();
        self.network_hovered = self
            .tray_bounds()
            .and_then(|bounds| network_hit(bounds, x, y, has_vpn));
    }
}
