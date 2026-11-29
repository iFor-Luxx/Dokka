//! Lo que entrega cada fuente en una pasada.

use dokka_model::BatteryKind;

/// Un aparato presente en esta pasada.
pub(crate) struct Reading {
    /// Estable entre pasadas y distinto de las demás fuentes.
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) kind: BatteryKind,
    /// `None`: está conectado pero no contestó.
    pub(crate) level: Option<Level>,
}

#[derive(Clone, Copy)]
pub(crate) struct Level {
    /// De 0 a 100.
    pub(crate) percent: u8,
    pub(crate) charging: bool,
}
