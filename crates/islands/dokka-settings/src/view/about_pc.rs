//! Dibujo del equipo de la ficha: MacBook en portátil, iMac si no.
//!
//! Elige según el resumen del equipo; la imagen de macOS y el icono oculto
//! siguen aquí para no reconstruir capas.

use std::sync::{Arc, OnceLock};

use dokka_scene::{Bitmap, Drawing, Icon};
use dokka_theme::Theme;

use super::about_imac::imac_drawing;
use super::about_macbook::macbook_drawing;

/// Dibujo propio del equipo: MacBook si es portátil, iMac si no.
/// Se crea una vez por dibujado, como hoy, y solo el elegido.
pub(crate) fn pc_drawing(theme: &Theme, is_portable: bool) -> Drawing {
    if is_portable {
        macbook_drawing(theme)
    } else {
        imac_drawing(theme)
    }
}

/// Icono propio del sistema, creado por el autor de Dokka: 64x64 BGRA
/// premultiplicado, tal cual la deja `Bitmap`. Se construye una sola vez y
/// se comparte con `Arc`: cada dibujo solo clona el `Arc`, no los píxeles.
pub(crate) fn macos_image() -> Arc<Bitmap> {
    static BYTES: &[u8] = include_bytes!("../../../../../assets/settings/dokka26-64.bgra");
    static CACHED: OnceLock<Arc<Bitmap>> = OnceLock::new();
    CACHED
        .get_or_init(|| {
            Arc::new(Bitmap {
                width: 64,
                height: 64,
                pixels: BYTES.to_vec(),
            })
        })
        .clone()
}

/// Icono oculto fuera de la vista, para no reconstruir capas.
pub(crate) fn hidden_icon(theme: &Theme) -> Icon {
    Icon {
        x: -1000.0,
        y: -1000.0,
        side: 16.0,
        image: None,
        placeholder: theme.tray.clear,
        placeholder_radius: 0.0,
    }
}
