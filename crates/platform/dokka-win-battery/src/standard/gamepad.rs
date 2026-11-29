//! Mandos XInput (hasta 4) con `XInputGetBatteryInformation`.

use dokka_model::BatteryKind;
use windows::Win32::UI::Input::XboxController::{
    BATTERY_DEVTYPE_GAMEPAD, BATTERY_LEVEL_EMPTY, BATTERY_LEVEL_FULL, BATTERY_LEVEL_LOW,
    BATTERY_LEVEL_MEDIUM, BATTERY_TYPE_DISCONNECTED, BATTERY_TYPE_UNKNOWN, BATTERY_TYPE_WIRED,
    XINPUT_BATTERY_INFORMATION, XInputGetBatteryInformation,
};

use crate::reading::{Level, Reading};

/// XInput solo da 4 peldaños: valores aproximados, no medidas.
const PERCENT_EMPTY: u8 = 5;
const PERCENT_LOW: u8 = 25;
const PERCENT_MEDIUM: u8 = 60;
const PERCENT_FULL: u8 = 100;

/// Mandos conectados por XInput. Sin mandos devuelve vacío, sin avisar.
pub(crate) fn read() -> Vec<Reading> {
    let mut readings = Vec::new();
    for index in 0..4 {
        if let Some(reading) = gamepad(index) {
            readings.push(reading);
        }
    }
    readings
}

/// Mando en `index`; `None` si no hay, va por cable o no dice su tipo.
fn gamepad(index: u32) -> Option<Reading> {
    let info = battery_info(index)?;
    if info.BatteryType == BATTERY_TYPE_DISCONNECTED
        || info.BatteryType == BATTERY_TYPE_WIRED
        || info.BatteryType == BATTERY_TYPE_UNKNOWN
    {
        return None;
    }
    let level = info.BatteryLevel;
    let percent = if level == BATTERY_LEVEL_EMPTY {
        PERCENT_EMPTY
    } else if level == BATTERY_LEVEL_LOW {
        PERCENT_LOW
    } else if level == BATTERY_LEVEL_MEDIUM {
        PERCENT_MEDIUM
    } else if level == BATTERY_LEVEL_FULL {
        PERCENT_FULL
    } else {
        return None;
    };
    Some(Reading {
        id: format!("xinput:{index}"),
        name: format!("Mando {}", index + 1),
        kind: BatteryKind::Gamepad,
        level: Some(Level {
            percent,
            charging: false,
        }),
    })
}

/// Batería del mando; `None` si XInput no lo ve (lo normal sin mandos).
fn battery_info(index: u32) -> Option<XINPUT_BATTERY_INFORMATION> {
    let mut info = XINPUT_BATTERY_INFORMATION::default();
    // SAFETY: `info` es válido y XInput solo lo escribe.
    let code = unsafe { XInputGetBatteryInformation(index, BATTERY_DEVTYPE_GAMEPAD, &mut info) };
    (code == 0).then_some(info)
}
