//! Datos del panel de batería, sin saber de dónde vienen.

use std::sync::Arc;

use dokka_model::{BatteryPanelStyle, DeviceBattery, EnergyApp, EnergyMode};
use dokka_scene::Bitmap;

/// Qué se señala o se pulsa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BatteryHit {
    /// Un modo de energía.
    Mode(EnergyMode),
    /// Una app de las que gastan, por su posición.
    App(usize),
    /// "Ajustes de Batería…".
    Settings,
}

/// Lo que pinta el panel.
#[derive(Debug, Clone, Copy)]
pub struct BatteryPanelProps<'a> {
    /// Aparatos; el de clase `Computer` es el equipo y va en la cabecera.
    pub devices: &'a [DeviceBattery],
    /// Menú en lista o rejilla de anillos.
    pub style: BatteryPanelStyle,
    /// Si el equipo está enchufado.
    pub plugged: bool,
    /// Minutos que faltan para cargarse del todo, si se saben.
    pub minutes_to_full: Option<u16>,
    /// Modo de energía elegido; `None` si Windows no deja cambiarlo.
    pub mode: Option<EnergyMode>,
    /// Apps que gastan mucha energía.
    pub apps: &'a [EnergyApp],
    /// Iconos de las apps, en el mismo orden que `apps`.
    pub app_icons: &'a [Option<Arc<Bitmap>>],
    /// Fila señalada con el ratón o el teclado.
    pub highlighted: Option<BatteryHit>,
}
