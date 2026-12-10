//! Datos del panel de batería, sin saber de dónde vienen.

use std::sync::Arc;

use dokka_model::{BatteryPanelStyle, DeviceBattery};
use dokka_scene::Bitmap;

/// Cómo gasta el equipo.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum EnergyMode {
    #[default]
    Automatic,
    LowPower,
    HighPower,
}

impl EnergyMode {
    /// En el orden en que salen en el menú.
    pub const ALL: [EnergyMode; 3] = [Self::Automatic, Self::LowPower, Self::HighPower];
}

/// App que está gastando mucha energía.
#[derive(Debug, Clone)]
pub struct EnergyApp {
    /// Nombre que se muestra.
    pub name: String,
    /// Su icono, si se tiene.
    pub icon: Option<Arc<Bitmap>>,
}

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
    /// Modo de energía elegido.
    pub mode: EnergyMode,
    /// Apps que gastan mucha energía.
    pub apps: &'a [EnergyApp],
    /// Fila señalada con el ratón o el teclado.
    pub highlighted: Option<BatteryHit>,
}
