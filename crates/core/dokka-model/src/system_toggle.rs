//! Interruptores del sistema que el Centro de control puede encender o apagar
//! (modo oscuro, Bluetooth, modo avión, ahorro de energía, no molestar y
//! mantener despierto) y su último estado conocido.

use super::control_item::ControlItem;

/// Un interruptor del sistema.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SystemToggle {
    DarkMode,
    Bluetooth,
    AirplaneMode,
    BatterySaver,
    DoNotDisturb,
    KeepAwake,
}

impl SystemToggle {
    /// Todos, en el orden de `ControlItem::EXTRAS`.
    pub const ALL: [Self; 6] = [
        Self::DarkMode,
        Self::Bluetooth,
        Self::AirplaneMode,
        Self::BatterySaver,
        Self::DoNotDisturb,
        Self::KeepAwake,
    ];

    /// Pieza del Centro de control que lo muestra.
    pub fn control(self) -> ControlItem {
        match self {
            Self::DarkMode => ControlItem::DarkMode,
            Self::Bluetooth => ControlItem::Bluetooth,
            Self::AirplaneMode => ControlItem::AirplaneMode,
            Self::BatterySaver => ControlItem::BatterySaver,
            Self::DoNotDisturb => ControlItem::DoNotDisturb,
            Self::KeepAwake => ControlItem::KeepAwake,
        }
    }

    /// Posición en `ALL` (índice de `SystemToggleStates`).
    pub fn index(self) -> usize {
        self as usize
    }
}

impl ControlItem {
    /// Interruptor del sistema que esta pieza maneja, si es de ese tipo.
    pub fn toggle(self) -> Option<SystemToggle> {
        match self {
            Self::DarkMode => Some(SystemToggle::DarkMode),
            Self::Bluetooth => Some(SystemToggle::Bluetooth),
            Self::AirplaneMode => Some(SystemToggle::AirplaneMode),
            Self::BatterySaver => Some(SystemToggle::BatterySaver),
            Self::DoNotDisturb => Some(SystemToggle::DoNotDisturb),
            Self::KeepAwake => Some(SystemToggle::KeepAwake),
            _ => None,
        }
    }
}

/// Estado de cada interruptor: `Some(encendido)` o `None` si Windows no lo
/// da (no disponible en este equipo). Pequeño y `Copy`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SystemToggleStates([Option<bool>; 6]);

impl SystemToggleStates {
    /// Estado de este interruptor.
    pub fn get(&self, toggle: SystemToggle) -> Option<bool> {
        self.0[toggle.index()]
    }

    /// Anota el estado de este interruptor.
    pub fn set(&mut self, toggle: SystemToggle, state: Option<bool>) {
        self.0[toggle.index()] = state;
    }
}
