//! Enchufe y tiempo de carga con las APIs de energía de Windows.

use windows::Win32::System::Power::{
    CallNtPowerInformation, GetSystemPowerStatus, SYSTEM_BATTERY_STATE, SYSTEM_POWER_STATUS,
    SystemBatteryState,
};

/// `BatteryFlag` con este bit: el equipo no tiene batería.
const NO_BATTERY: u8 = 128;
/// `BatteryFlag` desconocido: Windows no sabe.
const UNKNOWN_FLAG: u8 = 255;
/// Más de un día cargando no es una estimación útil.
const MAX_SENSIBLE_MINUTES: u32 = 1440;

/// Lo que el worker necesita de la batería en cada pasada.
pub(crate) struct PlugInfo {
    pub(crate) plugged: bool,
    pub(crate) has_battery: bool,
    pub(crate) minutes_to_full: Option<u16>,
}

/// Enchufe, presencia de batería y tiempo de carga; sin fallos visibles.
pub(crate) fn read() -> PlugInfo {
    let status = system_status();
    let plugged = status.as_ref().is_some_and(|s| s.ACLineStatus == 1);
    let has_battery = status
        .as_ref()
        .is_some_and(|s| s.BatteryFlag != UNKNOWN_FLAG && s.BatteryFlag & NO_BATTERY == 0);
    let minutes_to_full = battery_minutes();
    PlugInfo {
        plugged,
        has_battery,
        minutes_to_full,
    }
}

/// Estado que da Windows; `None` sin avisar dos veces si la llamada falla.
fn system_status() -> Option<SYSTEM_POWER_STATUS> {
    use std::sync::Once;
    static WARN: Once = Once::new();
    let mut status = SYSTEM_POWER_STATUS::default();
    // SAFETY: `status` es válido y la API solo lo escribe.
    let result = unsafe { GetSystemPowerStatus(&mut status) };
    if result.is_err() {
        WARN.call_once(|| eprintln!("Dokka no pudo leer la alimentación del equipo"));
        return None;
    }
    Some(status)
}

/// Minutos para cargarse; `None` si no está cargando o Windows no lo sabe.
fn battery_minutes() -> Option<u16> {
    let state = battery_state()?;
    // `Charging` dice si carga ahora; `Rate` es la velocidad en mW.
    if !state.Charging {
        return None;
    }
    let rate = state.Rate as i32;
    if rate <= 0 {
        return None;
    }
    let missing = state.MaxCapacity.saturating_sub(state.RemainingCapacity);
    let minutes = missing.saturating_mul(60).saturating_div(rate as u32);
    if minutes == 0 || minutes > MAX_SENSIBLE_MINUTES {
        return None;
    }
    u16::try_from(minutes).ok()
}

/// Batería extendida que da Windows; `None` si la llamada falla.
fn battery_state() -> Option<SYSTEM_BATTERY_STATE> {
    let mut state = SYSTEM_BATTERY_STATE::default();
    // SAFETY: el buffer existe y su tamaño es el del tipo que pide el nivel.
    let status = unsafe {
        CallNtPowerInformation(
            SystemBatteryState,
            None,
            0,
            Some(&mut state as *mut _ as *mut core::ffi::c_void),
            core::mem::size_of::<SYSTEM_BATTERY_STATE>() as u32,
        )
    };
    if status.is_err() {
        return None;
    }
    Some(state)
}
