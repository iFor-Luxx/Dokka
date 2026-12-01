//! Medidas del icono y la tarjeta de actualización de la barra.
//!
//! El icono vive a la izquierda de la fila, fuera de su orden: no es
//! ordenable ni sale en Preferencias. La tarjeta es un panel bajo ese icono
//! con el mismo cristal que los demás paneles.

use dokka_scene::DRAWING_SIDE;

/// Ancho del hueco pulsable del icono, como el resto de la fila.
pub const BAR_CELL: f32 = 34.0;
/// Lado del glifo del icono, igual que el resto de la fila.
pub const BAR_ICON_SIDE: f32 = 16.0;
/// Tamaño del glifo Lucide: llena el lienzo de 100, fuente efectiva 20.
pub const BAR_GLYPH_SIZE: f32 = DRAWING_SIDE;
/// Diámetro del punto naranja sobre el icono.
pub const DOT_DIAMETER: f32 = 7.0;
/// Cuánto sobresale el punto del icono a la derecha y por arriba.
pub const DOT_OVERHANG_X: f32 = 3.0;
pub const DOT_OVERHANG_Y: f32 = 2.0;

/// Ancho fijo de la tarjeta, como en la maqueta.
pub const PANEL_WIDTH: f32 = 340.0;
/// Alto fijo: aire más la insignia.
pub const PANEL_HEIGHT: f32 = 68.0;
/// Aire dentro de la tarjeta.
pub const PADDING: f32 = 12.0;
/// Esquinas de la tarjeta.
pub const PANEL_RADIUS: f32 = 26.0;
pub const PANEL_BORDER_WIDTH: f32 = 1.0;
/// Lado y esquinas de la insignia azul de la izquierda.
pub const BADGE_SIDE: f32 = 44.0;
pub const BADGE_RADIUS: f32 = 11.0;
/// Lado del glifo blanco dentro de la insignia.
pub const BADGE_ICON_SIDE: f32 = 28.0;
/// Tamaño del glifo Lucide de la insignia: llena el lienzo de 100.
pub const BADGE_GLYPH_SIZE: f32 = DRAWING_SIDE;
/// Separación entre la insignia, los textos y el botón.
pub const CONTENT_GAP: f32 = 12.0;
/// Tamaños del título, el subtítulo y el botón.
pub const TITLE_SIZE: f32 = 13.0;
pub const SUBTITLE_SIZE: f32 = 12.0;
pub const BUTTON_TEXT_SIZE: f32 = 14.0;
/// Alto del botón "Ver" y radio de sus esquinas (la mitad del alto).
pub const BUTTON_HEIGHT: f32 = 44.0;
pub const BUTTON_RADIUS: f32 = BUTTON_HEIGHT / 2.0;
/// Ancho fijo del botón, para la palabra corta "Ver".
pub const BUTTON_WIDTH: f32 = 74.0;
/// Segundos con la tarjeta abierta antes de cerrarse sola.
pub const AUTO_CLOSE_SECONDS: u32 = 12;
/// Texto del botón de la tarjeta.
pub const VIEW_LABEL: &str = "Ver";
/// Subtítulo con versión estable y con versión de prueba.
pub const STABLE_SUBTITLE: &str = "Hay una versión nueva lista.";
pub const TEST_SUBTITLE: &str = "Hay una versión de prueba lista.";
