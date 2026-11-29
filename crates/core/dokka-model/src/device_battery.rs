//! Batería de un aparato: la del propio equipo o la de un accesorio.

/// Qué clase de aparato es; decide su dibujo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BatteryKind {
    Computer,
    Mouse,
    Keyboard,
    Headset,
    Gamepad,
    Other,
}

/// Último dato conocido de un aparato. Nunca se inventa un porcentaje.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceBattery {
    /// Estable entre lecturas.
    pub id: String,
    pub name: String,
    pub kind: BatteryKind,
    /// De 0 a 100.
    pub percent: u8,
    pub charging: bool,
    /// `None` si el dato es de la última lectura; si el aparato no contestó,
    /// minutos desde que lo hizo.
    pub stale_minutes: Option<u32>,
}
