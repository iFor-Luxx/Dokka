//! Modo avión (`Windows.Devices.Radios`).
//!
//! Encendido cuando ninguna radio está en `On`. Sin radios devuelve
//! `None`. Al encenderlo se apagan todas y se recuerda cuáles estaban
//! encendidas; al apagarlo se vuelven a encender esas y, si no hay
//! memoria, Wi-Fi y Bluetooth.

use windows::Devices::Radios::{RadioKind, RadioState};

use super::all_radios;

/// Radios que estaban encendidas antes del modo avión.
pub(crate) type LastRadios = Vec<RadioKind>;

/// Lee si el modo avión está activo; `None` sin radios.
pub(crate) fn read() -> Option<bool> {
    let radios = all_radios();
    if radios.is_empty() {
        return None;
    }
    let any_on = radios
        .iter()
        .any(|radio| radio.State().is_ok_and(|state| state == RadioState::On));
    Some(!any_on)
}

/// Enciende o apaga el modo avión recordando las radios previas.
pub(crate) fn set(on: bool, memory: &mut LastRadios) -> Result<(), String> {
    let radios = all_radios();
    if radios.is_empty() {
        return Err("este equipo no tiene radios".to_owned());
    }
    if on {
        memory.clear();
        for radio in &radios {
            if radio.State().is_ok_and(|state| state == RadioState::On)
                && let Ok(kind) = radio.Kind()
            {
                memory.push(kind);
            }
        }
        set_all(&radios, RadioState::Off)
    } else {
        let wanted = if memory.is_empty() {
            vec![RadioKind::WiFi, RadioKind::Bluetooth]
        } else {
            memory.clone()
        };
        memory.clear();
        set_kinds(&radios, &wanted, RadioState::On)?;
        // Las que no se pidieron se dejan como estén (normalmente apagadas).
        Ok(())
    }
}

/// Apaga o enciende todas las radios dadas.
fn set_all(radios: &[windows::Devices::Radios::Radio], state: RadioState) -> Result<(), String> {
    for radio in radios {
        radio
            .SetStateAsync(state)
            .and_then(|op| op.join())
            .map_err(|error| format!("no se pudo cambiar el modo avión: {error}"))?;
    }
    Ok(())
}

/// Enciende solo las radios de los tipos pedidos.
fn set_kinds(
    radios: &[windows::Devices::Radios::Radio],
    kinds: &[RadioKind],
    state: RadioState,
) -> Result<(), String> {
    for radio in radios {
        let Ok(kind) = radio.Kind() else {
            continue;
        };
        if !kinds.contains(&kind) {
            continue;
        }
        radio
            .SetStateAsync(state)
            .and_then(|op| op.join())
            .map_err(|error| format!("no se pudo salir del modo avión: {error}"))?;
    }
    Ok(())
}
