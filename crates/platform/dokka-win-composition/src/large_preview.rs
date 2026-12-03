use std::collections::HashMap;
use std::ffi::c_void;

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Dwm::{
    DWM_THUMBNAIL_PROPERTIES, DWM_TNP_OPACITY, DWM_TNP_RECTDESTINATION, DWM_TNP_VISIBLE,
    DwmQueryThumbnailSourceSize, DwmRegisterThumbnail, DwmUnregisterThumbnail,
    DwmUpdateThumbnailProperties,
};
use windows::Win32::UI::WindowsAndMessaging::GetWindowRect;
use windows::core::Result;

/// Vista grande de la ventana bajo el cursor, en su sitio y tamaño reales.
pub(crate) struct LargePreview {
    destination: HWND,
    registered: HashMap<u64, isize>,
    shown: Option<Shown>,
    tick: u64,
}

/// Cada cuántos `show` se vuelve a preguntar el tamaño de origen.
/// La ventana puede redimensionarse con la previa abierta, así que no se
/// cachea para siempre: con la previa quieta el tamaño se relee como mucho
/// cada N fotogramas y `DwmUpdateThumbnailProperties` no se repite.
const SOURCE_REFRESH_EVERY: u64 = 30;

/// Lo último enviado a DWM: si nada cambia, no se llama.
/// `valid` dice si la previa se ve; con `false` tampoco se repite.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Shown {
    source: u64,
    rect: [i32; 4],
    source_size: [i32; 2],
    queried_at: u64,
    valid: bool,
}

impl LargePreview {
    pub(crate) fn new(destination: HWND) -> Self {
        Self {
            destination,
            registered: HashMap::new(),
            shown: None,
            tick: 0,
        }
    }

    /// Muestra `source` en `area` (píxeles de pantalla). `false` sin imagen válida.
    pub(crate) fn show(&mut self, source: u64, area: [i32; 4]) -> Result<bool> {
        self.tick = self.tick.wrapping_add(1);
        let tick = self.tick;
        self.registered.retain(|window, handle| {
            let wanted = *window == source;
            if !wanted {
                // SAFETY: `handle` se registró aquí y se libera una sola vez.
                let _ = unsafe { DwmUnregisterThumbnail(*handle) };
            }
            wanted
        });
        if self.shown.map(|shown| shown.source) != Some(source) {
            self.shown = None;
        }
        let handle = match self.registered.get(&source) {
            Some(&handle) => handle,
            None => {
                let window = HWND(source as *mut c_void);
                // SAFETY: Windows valida ambos identificadores.
                // El error sube a `show_large`, que lo escribe una vez en consola.
                let handle = unsafe { DwmRegisterThumbnail(self.destination, window) }?;
                self.registered.insert(source, handle);
                handle
            }
        };
        let last = self.shown;
        let due = match last {
            None => true,
            Some(shown) => tick.wrapping_sub(shown.queried_at) >= SOURCE_REFRESH_EVERY,
        };
        let source_size = if due {
            // SAFETY: `handle` es un registro vigente.
            let size = unsafe { DwmQueryThumbnailSourceSize(handle) }?;
            [size.cx, size.cy]
        } else {
            last.map(|shown| shown.source_size).unwrap_or([0, 0])
        };
        let stamped = if due {
            tick
        } else {
            last.map(|shown| shown.queried_at).unwrap_or(tick)
        };
        if source_size[0] <= 0 || source_size[1] <= 0 {
            // Sin imagen válida: se guarda el refresco para no preguntar cada fotograma.
            self.shown = Some(Shown {
                source,
                rect: [0; 4],
                source_size,
                queried_at: stamped,
                valid: false,
            });
            return Ok(false);
        }
        let mut outer = RECT::default();
        // SAFETY: la ventana destino es propia y `outer` es escribible.
        // Se conserva cada fotograma porque la ventana puede moverse;
        // es la única llamada a Windows con la previa quieta.
        unsafe { GetWindowRect(self.destination, &mut outer)? };
        let [left, top, right, bottom] = area;
        if right <= outer.left || bottom <= outer.top {
            self.shown = Some(Shown {
                source,
                rect: [0; 4],
                source_size,
                queried_at: stamped,
                valid: false,
            });
            return Ok(false);
        }
        let rect = [
            left - outer.left,
            top - outer.top,
            right - outer.left,
            bottom - outer.top,
        ];
        if last.map(|shown| (shown.rect, shown.valid)) == Some((rect, true)) {
            // Nada visible cambió: se guarda el refresco sin llamar a DWM.
            self.shown = Some(Shown {
                source,
                rect,
                source_size,
                queried_at: stamped,
                valid: true,
            });
            return Ok(true);
        }
        let properties = DWM_THUMBNAIL_PROPERTIES {
            dwFlags: DWM_TNP_RECTDESTINATION | DWM_TNP_VISIBLE | DWM_TNP_OPACITY,
            rcDestination: RECT {
                left: rect[0],
                top: rect[1],
                right: rect[2],
                bottom: rect[3],
            },
            opacity: u8::MAX,
            fVisible: true.into(),
            ..Default::default()
        };
        // SAFETY: `properties` indica en `dwFlags` los campos que rellena.
        unsafe { DwmUpdateThumbnailProperties(handle, &properties)? };
        // Solo se guarda si tuvo éxito: si falla se reintenta el próximo fotograma.
        self.shown = Some(Shown {
            source,
            rect,
            source_size,
            queried_at: stamped,
            valid: true,
        });
        Ok(true)
    }

    pub(crate) fn hide(&mut self) {
        for &handle in self.registered.values() {
            // SAFETY: cada registro se libera una sola vez.
            let _ = unsafe { DwmUnregisterThumbnail(handle) };
        }
        self.registered.clear();
        self.shown = None;
    }
}

impl Drop for LargePreview {
    fn drop(&mut self) {
        self.hide();
    }
}
