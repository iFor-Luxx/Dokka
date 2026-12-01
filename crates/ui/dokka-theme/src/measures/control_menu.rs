//! Menú de pieza del Centro de control (clic derecho), estilo Tahoe.
//!
//! Reutiliza el cristal, los colores y las filas del menú (`menu`): aquí solo
//! la colocación junto al cursor, sin salirse de la pantalla.

use dokka_scene::{Rect, Size};

/// Desplazamiento del menú respecto al cursor, para no tapar la pieza.
pub const CURSOR_OFFSET_X: f32 = 4.0;
/// Desplazamiento vertical respecto al cursor.
pub const CURSOR_OFFSET_Y: f32 = 4.0;
/// Aire mínimo al borde de la pantalla.
pub const EDGE_MARGIN: f32 = 8.0;

/// Menú junto al cursor, sin salirse del ancho ni del alto.
pub fn control_menu_place(
    x: f32,
    y: f32,
    size: Size,
    bar_width: f32,
    screen_height: f32,
) -> Rect {
    let x = (x + CURSOR_OFFSET_X).clamp(
        EDGE_MARGIN,
        (bar_width - size.width - EDGE_MARGIN).max(EDGE_MARGIN),
    );
    let y = (y + CURSOR_OFFSET_Y).clamp(
        EDGE_MARGIN,
        (screen_height - size.height - EDGE_MARGIN).max(EDGE_MARGIN),
    );
    Rect {
        x,
        y,
        width: size.width,
        height: size.height,
    }
}
