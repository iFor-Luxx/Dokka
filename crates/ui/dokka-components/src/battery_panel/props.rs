//! Datos del panel de batería, sin saber de dónde vienen.

use dokka_model::{BatteryPanelStyle, DeviceBattery};

/// Lo que pinta el panel: aparatos y estilo elegido.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BatteryPanelProps<'a> {
    pub devices: &'a [DeviceBattery],
    pub style: BatteryPanelStyle,
}
