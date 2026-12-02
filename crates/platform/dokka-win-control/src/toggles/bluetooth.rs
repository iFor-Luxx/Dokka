//! Bluetooth (`Windows.Devices.Radios`).
//!
//! Encendido si alguna radio Bluetooth está en `On`. Sin radios
//! Bluetooth devuelve `None` (no disponible). Cambiarlo enciende o
//! apaga todas las radios Bluetooth, una por una.

use windows::Devices::Radios::{RadioKind, RadioState};

use super::all_radios;

/// Lee si el Bluetooth está encendido; `None` sin Bluetooth.
pub(crate) fn read() -> Option<bool> {
    let mut found = false;
    let mut any_on = false;
    for radio in all_radios() {
        let Ok(kind) = radio.Kind() else {
            continue;
        };
        if kind != RadioKind::Bluetooth {
            continue;
        }
        found = true;
        if radio.State().is_ok_and(|state| state == RadioState::On) {
            any_on = true;
        }
    }
    found.then_some(any_on)
}

/// Enciende o apaga todas las radios Bluetooth.
pub(crate) fn set(on: bool) -> Result<(), String> {
    let wanted = if on { RadioState::On } else { RadioState::Off };
    let mut found = false;
    for radio in all_radios() {
        let Ok(kind) = radio.Kind() else {
            continue;
        };
        if kind != RadioKind::Bluetooth {
            continue;
        }
        found = true;
        radio
            .SetStateAsync(wanted)
            .and_then(|op| op.join())
            .map_err(|error| format!("no se pudo cambiar el Bluetooth: {error}"))?;
    }
    if found {
        Ok(())
    } else {
        Err("este equipo no tiene Bluetooth".to_owned())
    }
}
