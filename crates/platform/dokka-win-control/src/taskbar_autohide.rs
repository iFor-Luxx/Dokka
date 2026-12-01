//! Si la barra está en ocultar automáticamente y cambiarlo.
//!
//! Esconder la ventana no libera su sitio en el área útil: hay que poner la
//! barra en ocultar automáticamente (`SHAppBarMessage` con `ABM_SETSTATE` y
//! `ABS_AUTOHIDE`, `hWnd` = `Shell_TrayWnd`). Al quitarlo vuelve el sitio.

use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::UI::Shell::{
    ABM_GETSTATE, ABM_SETSTATE, ABS_AUTOHIDE, APPBARDATA, SHAppBarMessage,
};
use windows::Win32::UI::WindowsAndMessaging::FindWindowW;
use windows::core::w;

/// Ventana principal de la barra, si existe.
fn tray_window() -> Option<HWND> {
    // SAFETY: solo busca por una clase fija terminada en cero; no usa punteros propios.
    unsafe { FindWindowW(w!("Shell_TrayWnd"), None) }
        .ok()
        .filter(|window| !window.is_invalid())
}

/// `Some(true)` si la barra está en ocultar automáticamente, `Some(false)` si
/// no, `None` si no se pudo saber (falla sola: quien llama no toca nada).
pub fn taskbar_autohide_enabled() -> Option<bool> {
    let tray = tray_window()?;
    let mut data = APPBARDATA {
        cbSize: size_of::<APPBARDATA>() as u32,
        hWnd: tray,
        ..Default::default()
    };
    // SAFETY: `data` describe la barra con su tamaño; solo lee el estado.
    let state = unsafe { SHAppBarMessage(ABM_GETSTATE, &mut data) } as u32;
    Some(state & ABS_AUTOHIDE != 0)
}

/// Pone o quita el ocultar automáticamente conservando los demás bits del
/// estado (`ABS_ALWAYSONTOP` y los que haya). `true` si Windows lo aceptó.
pub fn set_taskbar_autohide(enabled: bool) -> bool {
    let Some(tray) = tray_window() else {
        return false;
    };
    let mut query = APPBARDATA {
        cbSize: size_of::<APPBARDATA>() as u32,
        hWnd: tray,
        ..Default::default()
    };
    // SAFETY: `query` describe la barra con su tamaño; solo lee el estado.
    let current = unsafe { SHAppBarMessage(ABM_GETSTATE, &mut query) } as u32;
    let next = if enabled {
        current | ABS_AUTOHIDE
    } else {
        current & !ABS_AUTOHIDE
    };
    let mut data = APPBARDATA {
        cbSize: size_of::<APPBARDATA>() as u32,
        hWnd: tray,
        lParam: LPARAM(next as isize),
        ..Default::default()
    };
    // SAFETY: `data` lleva la barra y el estado ya combinado con lo que había.
    unsafe { SHAppBarMessage(ABM_SETSTATE, &mut data) != 0 }
}
