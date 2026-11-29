//! Batería del equipo con `GetSystemPowerStatus`.

use dokka_model::BatteryKind;
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};

use crate::reading::{Level, Reading};

/// `BatteryFlag` con este bit: el equipo no tiene batería.
const NO_BATTERY: u8 = 128;
/// `BatteryFlag` desconocido: Windows no sabe.
const UNKNOWN_FLAG: u8 = 255;
/// Porcentaje desconocido: Windows no sabe.
const UNKNOWN_PERCENT: u8 = 255;
/// `BatteryFlag` con este bit: cargando.
const CHARGING: u8 = 8;

/// Batería del equipo; `None` si no tiene o Windows no sabe.
pub(crate) fn read() -> Option<Reading> {
    let status = system_status()?;
    if status.BatteryFlag == UNKNOWN_FLAG || status.BatteryLifePercent == UNKNOWN_PERCENT {
        return None;
    }
    if status.BatteryFlag & NO_BATTERY != 0 {
        return None;
    }
    Some(Reading {
        id: "system".to_owned(),
        name: "Equipo".to_owned(),
        kind: BatteryKind::Computer,
        level: Some(Level {
            percent: status.BatteryLifePercent.min(100),
            charging: status.BatteryFlag & CHARGING != 0,
        }),
    })
}

/// Estado que da Windows; `None` con aviso solo si la llamada falla.
fn system_status() -> Option<SYSTEM_POWER_STATUS> {
    let mut status = SYSTEM_POWER_STATUS::default();
    // SAFETY: `status` es válido y la API solo lo escribe.
    let result = unsafe { GetSystemPowerStatus(&mut status) };
    if result.is_err() {
        eprintln!("Dokka no pudo leer la batería del equipo");
        return None;
    }
    Some(status)
}
