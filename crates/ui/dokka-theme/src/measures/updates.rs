//! Medidas de la ventana de actualización.
//!
//! Contenido de 560 × 480 lógicas con esquinas de 26, todo blanco. La ventana
//! exterior añade el aire de la sombra por cada lado: la API de la isla
//! (`pointer_moved`, `press`, `release`, `drag_zone`) recibe coordenadas de
//! esa ventana exterior y les quita el margen antes de mirar los controles.

/// Ancho lógico del contenido.
pub const WIDTH: f32 = 560.0;
/// Alto lógico del contenido.
pub const HEIGHT: f32 = 480.0;
/// Esquinas de la ventana, como en las maquetas.
pub const CORNER_RADIUS: f32 = 26.0;
pub const BORDER_WIDTH: f32 = 1.0;

/// Margen transparente alrededor donde cabe la sombra del compositor.
pub const SHADOW_MARGIN: f32 = 40.0;
/// Desenfoque de la sombra, como en Preferencias.
pub const SHADOW_BLUR: f32 = 30.0;
/// La sombra cae unos 8 hacia abajo, como en Preferencias.
pub const SHADOW_OFFSET_Y: f32 = 8.0;

/// Diámetro de cada semáforo (solo el rojo responde: cierra).
pub const TRAFFIC_DIAMETER: f32 = 12.0;
/// Distancia entre bordes izquierdos de semáforos seguidos.
pub const TRAFFIC_PITCH: f32 = 20.0;
/// Borde izquierdo del semáforo rojo.
pub const TRAFFIC_LEFT: f32 = 20.0;
/// Borde superior de los semáforos.
pub const TRAFFIC_TOP: f32 = 20.0;
/// Aire para pulsar el semáforo rojo alrededor de su círculo.
pub const TRAFFIC_HIT_PADDING: f32 = 6.0;
/// Grosor de la X que aparece sobre el rojo al pasar el cursor.
pub const TRAFFIC_GLYPH_WIDTH: f32 = 2.5;

/// Cabecera con el icono a la izquierda y los textos a la derecha.
pub const HEADER_TOP: f32 = 56.0;
pub const HEADER_LEFT: f32 = 28.0;
pub const HEADER_GAP: f32 = 18.0;
/// Azulejo de la app en la cabecera.
pub const ICON_SIDE: f32 = 68.0;
pub const ICON_RADIUS: f32 = 16.0;
/// Título ("Dokka X está disponible").
pub const TITLE_SIZE: f32 = 21.0;
/// Del borde superior de la cabecera al centro del título.
pub const TITLE_CENTER_OFFSET: f32 = 14.0;
/// Subtítulo ("Tienes la Y · 8,8 MB").
pub const SUBTITLE_SIZE: f32 = 13.0;
pub const TITLE_GAP: f32 = 4.0;
/// Etiqueta "Versión de prueba" bajo el subtítulo.
pub const TEST_TEXT_SIZE: f32 = 12.0;
pub const TEST_RADIUS: f32 = 10.0;
pub const TEST_PAD_X: f32 = 10.0;
pub const TEST_PAD_Y: f32 = 3.0;
pub const TEST_GAP: f32 = 6.0;
/// Ancho fijo de la etiqueta: cabe "Versión de prueba" en 12 con aire.
pub const TEST_WIDTH: f32 = 150.0;

/// Tarjeta blanca de las novedades, entre la cabecera y el pie.
pub const CARD_LEFT: f32 = 16.0;
pub const CARD_TOP: f32 = 148.0;
pub const CARD_RADIUS: f32 = 10.0;
pub const CARD_BORDER_WIDTH: f32 = 1.0;
pub const CARD_PAD_X: f32 = 18.0;
pub const CARD_PAD_Y: f32 = 16.0;
/// Cada novedad ocupa una línea: la isla no mide fuentes y las recorta.
pub const NOTES_LINE: f32 = 20.0;
pub const NOTES_SECTION_GAP: f32 = 14.0;
pub const NOTES_TITLE_GAP: f32 = 6.0;
pub const NOTES_HEADING_SIZE: f32 = 13.0;
pub const NOTES_BODY_SIZE: f32 = 13.0;
/// Sangría del texto de cada punto de la lista.
pub const NOTES_BULLET_INDENT: f32 = 18.0;
/// Letras por línea antes de recortar con "…", a ojo para 13 en la tarjeta.
pub const NOTES_HEADING_MAX: usize = 60;
pub const NOTES_BODY_MAX: usize = 66;
pub const NOTES_ITEM_MAX: usize = 62;
/// Lo que baja la rueda de una vez en las novedades.
pub const SCROLL_STEP: f32 = 48.0;

/// Pie con el aviso a la izquierda y los botones a la derecha.
pub const FOOTER_HEIGHT: f32 = 74.0;
pub const FOOTER_MARGIN: f32 = 16.0;
pub const FOOTER_GAP: f32 = 14.0;
/// Botón píldora del pie.
pub const BUTTON_HEIGHT: f32 = 44.0;
pub const BUTTON_RADIUS: f32 = BUTTON_HEIGHT / 2.0;
pub const BUTTON_TEXT_SIZE: f32 = 14.0;
pub const BUTTON_GAP: f32 = 10.0;
/// Ancho fijo del botón principal ("Actualizar ahora", "Reintentar").
pub const PRIMARY_WIDTH: f32 = 176.0;
/// Ancho fijo del botón secundario ("Más tarde", "Cerrar", "Cancelar").
pub const SECONDARY_WIDTH: f32 = 140.0;
/// Aviso pequeño a la izquierda del pie.
pub const HINT_SIZE: f32 = 12.0;

/// Centro de los estados sin novedades (descarga, instalación, al día…).
pub const BADGE_TOP: f32 = 128.0;
/// Azulejo grande de la app al descargar o instalar.
pub const BADGE_SIDE: f32 = 96.0;
pub const BADGE_RADIUS: f32 = 23.0;
/// Círculo de "al día" o de error.
pub const STATUS_SIDE: f32 = 88.0;
pub const CENTER_TITLE_SIZE: f32 = 21.0;
pub const CENTER_TITLE_GAP: f32 = 8.0;
pub const CENTER_DETAIL_SIZE: f32 = 13.0;
/// Barra de avance de la descarga.
pub const BAR_WIDTH: f32 = 320.0;
pub const BAR_HEIGHT: f32 = 6.0;
pub const BAR_RADIUS: f32 = BAR_HEIGHT / 2.0;
pub const BAR_GAP: f32 = 10.0;

/// Alto de la zona superior que arrastra la ventana (sin controles).
pub const DRAG_HEIGHT: f32 = 64.0;

/// Borde superior del pie.
pub fn footer_top() -> f32 {
    HEIGHT - FOOTER_HEIGHT
}

/// Ancho de la tarjeta de novedades.
pub fn card_width() -> f32 {
    WIDTH - CARD_LEFT * 2.0
}

/// Alto de la tarjeta: de la cabecera al pie.
pub fn card_height() -> f32 {
    footer_top() - CARD_TOP
}

/// Alto visible del texto dentro de la tarjeta, sin su aire.
pub fn notes_visible_height() -> f32 {
    card_height() - CARD_PAD_Y * 2.0
}

/// Rectángulo del botón principal, pegado a la derecha del pie.
pub fn primary_rect() -> (f32, f32, f32, f32) {
    let y = footer_top() + FOOTER_GAP;
    (
        WIDTH - FOOTER_MARGIN - PRIMARY_WIDTH,
        y,
        PRIMARY_WIDTH,
        BUTTON_HEIGHT,
    )
}

/// Rectángulo del botón secundario, a la izquierda del principal.
pub fn secondary_rect() -> (f32, f32, f32, f32) {
    let (px, y, _, h) = primary_rect();
    (px - BUTTON_GAP - SECONDARY_WIDTH, y, SECONDARY_WIDTH, h)
}

/// Borde superior del contenido dentro de la ventana exterior.
pub fn content_origin() -> (f32, f32) {
    (SHADOW_MARGIN, SHADOW_MARGIN)
}
