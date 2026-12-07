//! Dice si una app ajena ocupa el monitor principal: maximizada, a
//! pantalla completa o tocando arriba con media pantalla de ancho (ajuste
//! lateral). El escritorio y las ventanas de Dokka no cuentan.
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

/// Margen sobre el borde superior: los bordes extendidos de DWM pueden
/// sobresalir ~2 px del monitor aunque la ventana lo ocupe.
const TOP_TOLERANCE: i32 = 2;

/// `true` si la ventana al frente es de otra app y ocupa la pantalla: cubre
/// todo el monitor o toca el borde superior con al menos media pantalla de
/// ancho (ajuste lateral o cualquier ventana que invada la franja de la
/// barra). Solo mira el marco actual: no depende de la reserva, así que no
/// oscila al soltarla o recuperarla.
pub(crate) fn is_fullscreen_covering(menubar: HWND, monitor: &RECT, bar_px: i32) -> bool {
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
        if frame.left <= monitor.left
            && frame.top <= monitor.top
            && frame.right >= monitor.right
            && frame.bottom >= monitor.bottom
        {
            return true;
        }
        // Ajuste lateral o ventana ancha que toca arriba: ocupa la pantalla
        // aunque no cubra todo el monitor.
        frame.top <= monitor.top + TOP_TOLERANCE
            && frame.bottom > monitor.top + bar_px
            && (frame.right - frame.left) >= (monitor.right - monitor.left) / 2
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
