use dokka_model::DockPosition;
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromWindow,
};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::{
    HWND_TOPMOST, SPI_GETWORKAREA, SWP_NOACTIVATE, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
    SetWindowPos, SystemParametersInfoW,
};
use windows::core::Result;

use crate::SurfaceOptions;

const BASE_DPI: f32 = 96.0;
/// Zona de toque de la línea al esconderse, en unidades lógicas.
/// Como el tema (`HOME_LINE_TOUCH_THICKNESS`): la ventana deja justo
/// esa tira al borde para que el píxel 0 siga dentro de ella.
/// `platform` no puede usar `ui`, así que va duplicada a mano.
const HIDE_TOUCH: f32 = 24.0;

/// Coloca la ventana en el monitor principal y devuelve la escala usada.
/// Abajo queda centrada como hoy; en laterales centrada en vertical
/// pegada a su borde con el mismo margen, bajo la reserva superior.
/// Con `hide` se desplaza hacia fuera dejando la zona de toque de la línea.
pub(crate) fn place_dock_window(window: HWND, options: SurfaceOptions) -> Result<f32> {
    let base = base_area(window, options.over_taskbar)?;
    // SAFETY: `window` es válida y la escala sale de su DPI real.
    unsafe {
        let scale = GetDpiForWindow(window) as f32 / BASE_DPI;
        let width = (options.width * scale).round() as i32;
        let height = (options.height * scale).round() as i32;
        let margin = (options.bottom_margin * scale).round() as i32;
        let hide = options.hide.clamp(0.0, 1.0);
        let strip = (HIDE_TOUCH * scale).round() as i32;
        let (mut x, mut y) = match options.position {
            DockPosition::Left => (
                base.left + margin,
                base.top + (base.bottom - base.top - height) / 2,
            ),
            DockPosition::Right => (
                base.right - width - margin,
                base.top + (base.bottom - base.top - height) / 2,
            ),
            _ => (
                base.left + (base.right - base.left - width) / 2,
                base.bottom - height - margin,
            ),
        };
        if hide > 0.0 {
            // Hacia fuera hasta el borde: abajo baja, izquierda retrocede,
            // derecha avanza. Incluye el margen para que la zona de toque toque
            // el borde aunque la barra de tareas siga visible.
            let eased = hide * hide * (3.0 - 2.0 * hide);
            match options.position {
                DockPosition::Left => {
                    let distance = (width - strip + margin) as f32 * eased;
                    x -= distance.round() as i32;
                }
                DockPosition::Right => {
                    let distance = (width - strip + margin) as f32 * eased;
                    x += distance.round() as i32;
                }
                _ => {
                    let distance = (height - strip + margin) as f32 * eased;
                    y += distance.round() as i32;
                }
            }
        }

        SetWindowPos(
            window,
            Some(HWND_TOPMOST),
            x,
            y,
            width,
            height,
            SWP_NOACTIVATE,
        )?;
        Ok(scale)
    }
}

/// Cubre el monitor principal con la ventana y devuelve su escala.
pub(crate) fn place_fullscreen(window: HWND) -> Result<f32> {
    let area = base_area(window, true)?;
    // SAFETY: `window` es válida y la escala sale de su DPI real.
    unsafe {
        let scale = GetDpiForWindow(window) as f32 / BASE_DPI;
        SetWindowPos(
            window,
            Some(HWND_TOPMOST),
            area.left,
            area.top,
            area.right - area.left,
            area.bottom - area.top,
            SWP_NOACTIVATE,
        )?;
        Ok(scale)
    }
}

/// Tamaño lógico del monitor principal para la cuadrícula.
pub(crate) fn fullscreen_size(window: HWND, scale: f32) -> [f32; 2] {
    let area = match base_area(window, true) {
        Ok(area) => area,
        Err(_) => return [0.0, 0.0],
    };
    let scale = scale.max(1.0);
    [
        (area.right - area.left) as f32 / scale,
        (area.bottom - area.top) as f32 / scale,
    ]
}

/// Centra el contenido en el área de trabajo y pone la ventana exterior
/// (contenido más el aire de la sombra por cada lado). El límite cuenta el
/// contenido, no el margen: el aire transparente puede asomar fuera.
pub(crate) fn place_outer_centered(
    window: HWND,
    content_width: f32,
    content_height: f32,
    margin: f32,
) -> Result<f32> {
    let area = base_area(window, false)?;
    // SAFETY: `window` es válida y la escala sale de su DPI real.
    unsafe {
        let scale = GetDpiForWindow(window) as f32 / BASE_DPI;
        let mut content_px = (content_width * scale).round() as i32;
        let mut content_py = (content_height * scale).round() as i32;
        let area_width = area.right - area.left;
        let area_height = area.bottom - area.top;
        if area_width > 0 {
            content_px = content_px.min(area_width);
        }
        if area_height > 0 {
            content_py = content_py.min(area_height);
        }
        let margin_px = (margin.max(0.0) * scale).round() as i32;
        let width_px = content_px + margin_px * 2;
        let height_px = content_py + margin_px * 2;
        let content_x = area.left + (area.right - area.left - content_px) / 2;
        let content_y = area.top + (area.bottom - area.top - content_py) / 2;
        SetWindowPos(
            window,
            None,
            content_x - margin_px,
            content_y - margin_px,
            width_px,
            height_px,
            SWP_NOACTIVATE,
        )?;
        Ok(scale)
    }
}

/// Tamaño en píxeles del área donde vive el dock.
/// `[0, 0]` si no se puede saber.
pub(crate) fn work_area_pixels(window: HWND, over_taskbar: bool) -> [i32; 2] {
    let Ok(area) = base_area(window, over_taskbar) else {
        return [0, 0];
    };
    [area.right - area.left, area.bottom - area.top]
}

/// Rectángulo donde anclar el dock: el monitor completo si se tapa la barra,
/// o el área de trabajo si la barra sigue visible.
pub(crate) fn base_area(window: HWND, over_taskbar: bool) -> Result<RECT> {
    if over_taskbar {
        // SAFETY: `window` es válida y `info` es un `MONITORINFO` con su tamaño.
        unsafe {
            let monitor = MonitorFromWindow(window, MONITOR_DEFAULTTOPRIMARY);
            let mut info = MONITORINFO {
                cbSize: size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            if !GetMonitorInfoW(monitor, &mut info).as_bool() {
                return Err(windows::core::Error::from_thread());
            }
            Ok(info.rcMonitor)
        }
    } else {
        // SAFETY: `work_area` es un `RECT` escribible, como pide SPI_GETWORKAREA.
        unsafe {
            let mut work_area = RECT::default();
            SystemParametersInfoW(
                SPI_GETWORKAREA,
                0,
                Some((&raw mut work_area).cast()),
                SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
            )?;
            Ok(work_area)
        }
    }
}
