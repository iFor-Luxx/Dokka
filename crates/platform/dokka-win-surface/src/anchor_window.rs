//! Cambio de alto de una ventana con aire de sombra sin mover su borde superior.

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::{GetWindowRect, SWP_NOACTIVATE, SetWindowPos};
use windows::core::Result;

use crate::place_window::base_area;

const BASE_DPI: f32 = 96.0;

/// Pone el alto del contenido (más el aire de la sombra) dejando fijo el borde
/// superior de la ventana. Solo sube la ventana si el contenido se saldría por
/// abajo del área de trabajo. Devuelve cuánto subió, en lógicas: quien dibuja
/// baja su dibujo esa cantidad y lo va devolviendo a cero.
pub(crate) fn resize_keeping_top(window: HWND, content_height: f32, margin: f32) -> Result<f32> {
    let area = base_area(window, false)?;
    // SAFETY: `window` es válida y `rect` es un `RECT` escribible.
    unsafe {
        let scale = GetDpiForWindow(window) as f32 / BASE_DPI;
        let mut rect = RECT::default();
        GetWindowRect(window, &mut rect)?;
        let margin_px = (margin.max(0.0) * scale).round() as i32;
        let mut content_py = (content_height * scale).round() as i32;
        let area_height = area.bottom - area.top;
        if area_height > 0 {
            content_py = content_py.min(area_height);
        }
        let height_px = content_py + margin_px * 2;
        // El contenido (sin el aire) no pasa del borde inferior del área.
        let lowest_top = area.bottom + margin_px - height_px;
        let top = rect.top.min(lowest_top);
        SetWindowPos(
            window,
            None,
            rect.left,
            top,
            rect.right - rect.left,
            height_px,
            SWP_NOACTIVATE,
        )?;
        Ok((rect.top - top) as f32 / scale)
    }
}
