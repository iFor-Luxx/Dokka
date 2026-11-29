//! Cómo quiere ver el usuario la batería.

/// El icono de la barra.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum BatteryBarStyle {
    #[default]
    Icon,
    IconAndPercent,
}

/// El contenido del panel.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum BatteryPanelStyle {
    #[default]
    List,
    Rings,
}
