//! Medidas de la tarjeta de actualización estilo notificación de macOS.
//!
//! Rectángulo de cristal claro bajo el icono, con el icono grande a la
//! izquierda y dos botones abajo del mismo ancho. El radio de los botones
//! es concéntrico con la tarjeta: exterior menos la separación.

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

/// Ancho de la tarjeta, como las notificaciones de referencia.
pub const PANEL_WIDTH: f32 = 360.0;
/// Alto: aire más textos más botones con su aire.
pub const PANEL_HEIGHT: f32 = 136.0;
/// Aire dentro de la tarjeta; también separa la tarjeta de los botones.
pub const PADDING: f32 = 16.0;
/// Esquinas muy redondeadas de la tarjeta.
pub const PANEL_RADIUS: f32 = 26.0;
pub const PANEL_BORDER_WIDTH: f32 = 1.0;
/// Lado y esquinas de la insignia azul de la izquierda.
pub const BADGE_SIDE: f32 = 52.0;
pub const BADGE_RADIUS: f32 = 12.0;
/// Lado del glifo blanco dentro de la insignia.
pub const BADGE_ICON_SIDE: f32 = 32.0;
/// Tamaño del glifo Lucide de la insignia: llena el lienzo de 100.
pub const BADGE_GLYPH_SIZE: f32 = DRAWING_SIDE;
/// Separación entre la insignia y los textos.
/// Aire entre la tarjeta y el borde derecho de la pantalla, como una
/// notificación de macOS.
pub const SCREEN_MARGIN: f32 = 12.0;
pub const CONTENT_GAP: f32 = 12.0;
/// Separación entre los textos y los botones.
pub const TEXT_BUTTON_GAP: f32 = 14.0;
/// Separación entre los dos botones.
pub const BUTTON_GAP: f32 = 8.0;
/// Tamaños del título, el texto y los botones: legibles a 13.
pub const TITLE_SIZE: f32 = 13.0;
pub const BODY_SIZE: f32 = 13.0;
pub const BUTTON_TEXT_SIZE: f32 = 13.0;
/// Alto de los botones grises de abajo.
pub const BUTTON_HEIGHT: f32 = 32.0;
/// Radio concéntrico con la tarjeta: exterior menos la separación.
pub const BUTTON_RADIUS: f32 = PANEL_RADIUS - PADDING;
/// Del centro del título a los centros de cada línea.
pub const TITLE_TO_BODY_FIRST: f32 = 20.0;
pub const BODY_LINE_STEP: f32 = 18.0;
/// Del borde superior al centro del título.
pub const TITLE_TOP_OFFSET: f32 = 9.0;
/// Mitad de una línea de texto para centrar la insignia con el bloque.
pub const HALF_LINE: f32 = 9.0;
/// Título con versión estable y con versión de prueba.
pub const STABLE_TITLE_PREFIX: &str = "Actualizar a Dokka ";
pub const TEST_TITLE_PREFIX: &str = "Probar Dokka ";
/// Descripción en dos líneas con versión estable.
pub const STABLE_BODY_FIRST: &str = "Descubre las novedades y mejoras";
pub const STABLE_BODY_SECOND: &str = "de esta nueva versión.";
/// Descripción en dos líneas con versión de prueba.
pub const TEST_BODY_FIRST: &str = "Versión de prueba: llega antes";
pub const TEST_BODY_SECOND: &str = "y puede tener fallos.";
/// Botones de abajo: "Más tarde" siempre y la acción según el aviso.
pub const LATER_LABEL: &str = "Más tarde";
pub const INSTALL_LABEL: &str = "Instalar";
pub const TRY_LABEL: &str = "Probar";
