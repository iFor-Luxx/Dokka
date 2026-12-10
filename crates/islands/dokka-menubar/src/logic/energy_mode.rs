//! Conversión del modo de energía entre el modelo y el panel.
//!
//! El panel trae sus propios `EnergyMode` y `EnergyApp`; la isla guarda el
//! modelo de Dokka y los convierte al pintar y al pulsar.

use dokka_components::battery_panel::EnergyMode as PanelEnergyMode;
use dokka_model::EnergyMode as ModelEnergyMode;

/// Modo del panel para pintar: `None` (sin control) sale como `Automatic`.
pub(crate) fn panel_mode(mode: Option<ModelEnergyMode>) -> PanelEnergyMode {
    match mode {
        None => PanelEnergyMode::Automatic,
        Some(ModelEnergyMode::Automatic) => PanelEnergyMode::Automatic,
        Some(ModelEnergyMode::LowPower) => PanelEnergyMode::LowPower,
        Some(ModelEnergyMode::HighPower) => PanelEnergyMode::HighPower,
    }
}

/// Modo del modelo para guardar y avisar al pulsar una fila del panel.
pub(crate) fn model_mode(mode: PanelEnergyMode) -> ModelEnergyMode {
    match mode {
        PanelEnergyMode::Automatic => ModelEnergyMode::Automatic,
        PanelEnergyMode::LowPower => ModelEnergyMode::LowPower,
        PanelEnergyMode::HighPower => ModelEnergyMode::HighPower,
    }
}
