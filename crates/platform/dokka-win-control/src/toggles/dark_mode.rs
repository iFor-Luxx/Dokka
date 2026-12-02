//! Modo oscuro de Windows (registro Personalize).
//!
//! Lee `AppsUseLightTheme` (`0` es oscuro) y al cambiar escribe
//! `AppsUseLightTheme` y `SystemUsesLightTheme` y avisa con
//! `WM_SETTINGCHANGE` ("ImmersiveColorSet"). Si el registro falla,
//! devuelve `None` o `Err` sin afectar a otros interruptores.

use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    HWND_BROADCAST, SMTO_ABORTIFHUNG, SendMessageTimeoutW, WM_SETTINGCHANGE,
};
use windows::core::w;

use super::{registry_read_dword, registry_write_dword};

/// Lee si el modo oscuro está activo (`AppsUseLightTheme == 0`).
pub(crate) fn read() -> Option<bool> {
    let light = registry_read_dword(
        w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
        w!("AppsUseLightTheme"),
    )?;
    Some(light == 0)
}

/// Activa o desactiva el modo oscuro escribiendo ambos valores.
pub(crate) fn set(dark: bool) -> Result<(), String> {
    let light: u32 = if dark { 0 } else { 1 };
    registry_write_dword(
        w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
        w!("AppsUseLightTheme"),
        light,
    )?;
    registry_write_dword(
        w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
        w!("SystemUsesLightTheme"),
        light,
    )?;
    notify_system();
    Ok(())
}

/// Avisa a las apps del cambio de tema; si falla, no es error.
fn notify_system() {
    // SAFETY: avisa con `HWND_BROADCAST` y una cadena estática válida;
    // con `SMTO_ABORTIFHUNG` no se bloquea si una app no responde.
    unsafe {
        let _ = SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SETTINGCHANGE,
            WPARAM(0),
            LPARAM(w!("ImmersiveColorSet").as_ptr() as isize),
            SMTO_ABORTIFHUNG,
            1000,
            None,
        );
    }
}
