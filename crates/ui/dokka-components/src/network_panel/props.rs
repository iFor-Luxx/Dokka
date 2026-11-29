//! Datos del panel de red, sin saber de dónde vienen.

/// Tipo de conexión (como `NetworkKind` del modelo).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetworkType {
    Offline,
    Ethernet,
    Wifi,
    Other,
}

/// Fila elegible del panel de red.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetworkHit {
    Settings,
}

/// Datos que pinta el panel: red real más VPN opcional y resaltado.
/// Agrupa los argumentos de `network_panel` para no superar el límite
/// de `clippy::too_many_arguments`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NetworkPanelData<'a> {
    pub name: &'a str,
    pub kind: NetworkType,
    pub has_internet: bool,
    /// Nombre de la VPN; `None` o vacío es sin VPN.
    pub vpn: Option<&'a str>,
    pub highlighted: Option<NetworkHit>,
}

impl<'a> NetworkPanelData<'a> {
    /// `true` si hay línea de VPN que dibujar (nombre no vacío).
    pub fn has_vpn(&self) -> bool {
        self.vpn.is_some_and(|name| !name.trim().is_empty())
    }

    /// Nombre de la VPN recortado, si hay línea que dibujar.
    pub fn vpn_name(&self) -> Option<&'a str> {
        self.vpn.filter(|name| !name.trim().is_empty())
    }
}
