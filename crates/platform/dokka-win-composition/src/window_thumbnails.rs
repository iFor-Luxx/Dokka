use std::collections::{HashMap, HashSet};
use std::ffi::c_void;

use dokka_scene::{Rect, Thumbnail};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Dwm::{
    DWM_THUMBNAIL_PROPERTIES, DWM_TNP_OPACITY, DWM_TNP_RECTDESTINATION, DWM_TNP_VISIBLE,
    DwmQueryThumbnailSourceSize, DwmRegisterThumbnail, DwmUnregisterThumbnail,
    DwmUpdateThumbnailProperties,
};
use windows::core::Result;

use crate::fit_thumbnail::fit_thumbnail;

/// Proporción usada si la ventana no informa su tamaño.
const FALLBACK_ASPECT: f32 = 1.6;

/// Ventana de origen y cuántas veces apareció antes en la misma escena.
type Key = (u64, usize);

/// Cada cuántos `show` se vuelve a preguntar el tamaño de origen.
/// La ventana puede redimensionarse con la previa abierta, así que no se
/// cachea para siempre: con la previa quieta el tamaño se relee como mucho
/// cada N fotogramas y `DwmUpdateThumbnailProperties` no se repite.
const SOURCE_REFRESH_EVERY: u64 = 30;

/// Lo último enviado a DWM por miniatura: si nada cambia, no se llama.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Placed {
    rect: [i32; 4],
    opacity: u8,
    source: [i32; 2],
    queried_at: u64,
}

/// Miniaturas en vivo que Windows compone sobre la ventana de Dokka.
pub(crate) struct WindowThumbnails {
    destination: HWND,
    /// Píxeles por unidad lógica.
    scale: f32,
    registered: HashMap<Key, isize>,
    placed: HashMap<Key, Placed>,
    tick: u64,
}

impl WindowThumbnails {
    pub(crate) fn new(destination: HWND, scale: f32) -> Self {
        Self {
            destination,
            scale,
            registered: HashMap::new(),
            placed: HashMap::new(),
            tick: 0,
        }
    }

    /// Deja visibles exactamente las miniaturas indicadas, en su sitio.
    /// Las del panel comparten la opacidad del panel; las del dock van opacas.
    /// Las del panel se escalan sobre el icono con la misma transformación
    /// que el contenedor del panel; las del dock no se tocan.
    pub(crate) fn show(
        &mut self,
        dock: &[Thumbnail],
        floating: &[Thumbnail],
        floating_opacity: f32,
        floating_scale: f32,
        floating_origin: (f32, f32),
    ) -> Result<()> {
        let opacity = (floating_opacity.clamp(0.0, 1.0) * 255.0).round() as u8;
        let scaled: Vec<Thumbnail> = floating
            .iter()
            .map(|item| scaled_thumbnail(item, floating_scale, floating_origin))
            .collect();
        let all: Vec<(&Thumbnail, u8)> = dock
            .iter()
            .map(|item| (item, u8::MAX))
            .chain(scaled.iter().map(|item| (item, opacity)))
            .collect();
        // Una misma ventana puede verse en el dock y en un panel a la vez.
        let mut seen: HashMap<u64, usize> = HashMap::new();
        let mut keys: Vec<Key> = Vec::with_capacity(all.len());
        for (item, _) in &all {
            let count = seen.entry(item.window).or_insert(0);
            keys.push((item.window, *count));
            *count += 1;
        }
        self.tick = self.tick.wrapping_add(1);
        let wanted: HashSet<Key> = keys.iter().copied().collect();
        let placed = &mut self.placed;
        self.registered.retain(|key, handle| {
            let keep = wanted.contains(key);
            if !keep {
                // SAFETY: `handle` se registró aquí y se libera una sola vez.
                let _ = unsafe { DwmUnregisterThumbnail(*handle) };
                placed.remove(key);
            }
            keep
        });

        for (key, (thumbnail, opacity)) in keys.into_iter().zip(all) {
            let handle = match self.registered.get(&key) {
                Some(&handle) => handle,
                None => {
                    let source = HWND(thumbnail.window as *mut c_void);
                    // SAFETY: Windows valida ambos identificadores.
                    // Una ventana que ya se cerró simplemente no se muestra.
                    let Ok(handle) = (unsafe { DwmRegisterThumbnail(self.destination, source) })
                    else {
                        continue;
                    };
                    self.registered.insert(key, handle);
                    handle
                }
            };
            self.place(key, handle, thumbnail, opacity)?;
        }
        Ok(())
    }

    fn place(&mut self, key: Key, handle: isize, thumbnail: &Thumbnail, opacity: u8) -> Result<()> {
        let last = self.placed.get(&key).copied();
        let tick = self.tick;
        let due = match last {
            None => true,
            Some(sent) => tick.wrapping_sub(sent.queried_at) >= SOURCE_REFRESH_EVERY,
        };
        let source = if due {
            // SAFETY: `handle` es un registro vigente.
            let size = unsafe { DwmQueryThumbnailSourceSize(handle) }?;
            [size.cx, size.cy]
        } else {
            last.map(|sent| sent.source).unwrap_or([0, 0])
        };
        let aspect = if source[0] > 0 && source[1] > 0 {
            source[0] as f32 / source[1] as f32
        } else {
            FALLBACK_ASPECT
        };
        let area = fit_thumbnail(thumbnail, aspect);
        let pixels = |value: f32| (value * self.scale).round() as i32;
        let rect = [
            pixels(area.x),
            pixels(area.y),
            pixels(area.x + area.width),
            pixels(area.y + area.height),
        ];
        let stamped = if due {
            tick
        } else {
            last.map(|sent| sent.queried_at).unwrap_or(tick)
        };
        if last.map(|sent| (sent.rect, sent.opacity)) == Some((rect, opacity)) {
            // Nada visible cambió: se guarda el refresco sin llamar a DWM.
            self.placed.insert(
                key,
                Placed {
                    rect,
                    opacity,
                    source,
                    queried_at: stamped,
                },
            );
            return Ok(());
        }
        let properties = DWM_THUMBNAIL_PROPERTIES {
            dwFlags: DWM_TNP_RECTDESTINATION | DWM_TNP_VISIBLE | DWM_TNP_OPACITY,
            rcDestination: RECT {
                left: rect[0],
                top: rect[1],
                right: rect[2],
                bottom: rect[3],
            },
            opacity,
            fVisible: true.into(),
            ..Default::default()
        };
        // SAFETY: `properties` indica en `dwFlags` los campos que rellena.
        unsafe { DwmUpdateThumbnailProperties(handle, &properties)? };
        // Solo se guarda si tuvo éxito: si falla se reintenta el próximo fotograma.
        self.placed.insert(
            key,
            Placed {
                rect,
                opacity,
                source,
                queried_at: stamped,
            },
        );
        Ok(())
    }
}

/// Misma transformación que el contenedor del panel: escala sobre el icono.
fn scaled_thumbnail(item: &Thumbnail, scale: f32, origin: (f32, f32)) -> Thumbnail {
    Thumbnail {
        window: item.window,
        bounds: Rect {
            x: origin.0 + (item.bounds.x - origin.0) * scale,
            y: origin.1 + (item.bounds.y - origin.1) * scale,
            width: item.bounds.width * scale,
            height: item.bounds.height * scale,
        },
        reserved_corner: item.reserved_corner * scale,
    }
}

impl Drop for WindowThumbnails {
    fn drop(&mut self) {
        for &handle in self.registered.values() {
            // SAFETY: cada registro se libera una sola vez.
            let _ = unsafe { DwmUnregisterThumbnail(handle) };
        }
    }
}
