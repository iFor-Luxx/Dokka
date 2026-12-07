//! Dice si una app ajena ocupa el monitor principal: maximizada o a
//! pantalla completa. El escritorio y las ventanas de Dokka no cuentan.
//! Criterio igual al del dock (`dokka-win-tracking`): la maximizada
//! (`IsZoomed`) cuenta como ocupada y el marco real se lee con
//! `DWMWA_EXTENDED_FRAME_BOUNDS` con caída a `GetWindowRect`. No se
//! reutiliza esa función para no añadir una dependencia entre crates: se
//! copia solo la lógica mínima. Si no se puede saber, `false` y la barra
//! queda como hoy (visible).

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Dwm::{DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::WindowsAndMessaging::{
    GetClassNameW, GetForegroundWindow, GetWindowRect, GetWindowThreadProcessId, IsZoomed,
};

/// `true` si la ventana al frente es de otra app y cubre todo el monitor.
pub(crate) fn is_fullscreen_covering(menubar: HWND, monitor: &RECT) -> bool {
    // SAFETY: consultas de solo lectura; los búferes y punteros viven durante cada llamada.
    unsafe {
        let foreground = GetForegroundWindow();
        if foreground.is_invalid() || foreground == menubar {
            return false;
        }
        let mut owner = 0;
        GetWindowThreadProcessId(foreground, Some(&mut owner));
        if owner == GetCurrentProcessId() {
            return false;
        }
        if is_desktop(foreground) {
            return false;
        }
        // Una maximizada ocupa el monitor aunque su rectángulo clásico no lo
        // cubra (la reserva AppBar la encoge): cuenta como pantalla completa.
        if IsZoomed(foreground).as_bool() {
            return true;
        }
        let Some(frame) = window_frame(foreground) else {
            return false;
        };
        frame.left <= monitor.left
            && frame.top <= monitor.top
            && frame.right >= monitor.right
            && frame.bottom >= monitor.bottom
    }
}

/// Marco real de la ventana: bordes extendidos de DWM si se puede, si no el
/// rectángulo clásico. `None` si no se puede saber (falla sola: visible).
fn window_frame(window: HWND) -> Option<RECT> {
    let mut frame = RECT::default();
    // SAFETY: `frame` es escribible y se declara su tamaño exacto.
    let extended = unsafe {
        DwmGetWindowAttribute(
            window,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            (&raw mut frame).cast(),
            size_of::<RECT>() as u32,
        )
    };
    if extended.is_ok() {
        return Some(frame);
    }
    // SAFETY: `frame` es escribible durante la llamada.
    if unsafe { GetWindowRect(window, &mut frame) }.is_err() {
        return None;
    }
    Some(frame)
}

/// `true` si la ventana es el fondo del escritorio (nunca cuenta).
fn is_desktop(window: HWND) -> bool {
    let mut name = [0_u16; 64];
    // SAFETY: Windows no escribe más allá del tamaño del búfer entregado.
    let length = unsafe { GetClassNameW(window, &mut name) };
    let class = String::from_utf16_lossy(&name[..length.max(0) as usize]);
    class == "Progman" || class == "WorkerW"
}
