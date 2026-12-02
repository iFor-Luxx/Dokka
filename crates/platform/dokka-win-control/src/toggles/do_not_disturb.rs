//! No molestar (registro PushNotifications).
//!
//! `ToastEnabled == 0` significa sin avisos emergentes (No molestar
//! encendido). Ausente o `1` es apagado. Escribir `0` o `1` lo cambia.
//! Si el registro falla, `None` o `Err` sin tocar otros interruptores.

use windows::core::w;

use super::{registry_read_dword, registry_write_dword};

/// Lee si No molestar está activo.
pub(crate) fn read() -> Option<bool> {
    match registry_read_dword(
        w!("Software\\Microsoft\\Windows\\CurrentVersion\\PushNotifications"),
        w!("ToastEnabled"),
    ) {
        // Ausente equivale a avisos permitidos (apagado).
        None => Some(false),
        Some(value) => Some(value == 0),
    }
}

/// Enciende (`0`) o apaga (`1`) los avisos emergentes.
pub(crate) fn set(on: bool) -> Result<(), String> {
    let value: u32 = if on { 0 } else { 1 };
    registry_write_dword(
        w!("Software\\Microsoft\\Windows\\CurrentVersion\\PushNotifications"),
        w!("ToastEnabled"),
        value,
    )
}
