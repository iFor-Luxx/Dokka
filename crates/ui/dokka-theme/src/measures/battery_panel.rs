//! Medidas del panel de batería que cuelga de la barra.
//!
//! Estilo Tahoe como el resto de menús: un solo cristal oscuro de 320 con
//! título y dos estilos. Anillos: rejilla de 3 columnas con anillo de 64,
//! porcentaje y línea pequeña. Lista: filas con círculo de 34, nombre y
//! detalle a la izquierda y porcentaje con icono a la derecha.

use super::tray_glass;

/// Ancho fijo del panel (el de los menús Tahoe).
pub const PANEL_WIDTH: f32 = tray_glass::WIDTH;
/// Aire dentro del cristal único.
pub const PADDING: f32 = tray_glass::PADDING;
/// Esquinas y borde del cristal único.
pub const PANEL_RADIUS: f32 = tray_glass::PANEL_RADIUS;
pub const PANEL_BORDER_WIDTH: f32 = tray_glass::PANEL_BORDER_WIDTH;
/// Alto de la fila del título.
pub const TITLE_HEIGHT: f32 = tray_glass::TITLE_HEIGHT;
/// Separación entre el título y el contenido.
pub const TITLE_GAP: f32 = 6.0;
/// Título del panel.
pub const TITLE: &str = "Batería";

/// Tamaño del título y de las líneas pequeñas.
pub const TITLE_SIZE: f32 = tray_glass::TITLE_SIZE;
pub const PERCENT_SIZE: f32 = tray_glass::TITLE_SIZE;
/// Línea de detalle bajo el porcentaje (tipo, "Cargando", "Hace N min").
pub const DETAIL_SIZE: f32 = 11.0;

/// Columnas de la rejilla de anillos.
pub const RING_COLUMNS: usize = 3;
/// Diámetro del anillo y grosor de su trazo.
pub const RING_SIDE: f32 = 64.0;
pub const RING_WIDTH: f32 = 6.0;
/// Lado del dibujo del aparato dentro del anillo.
pub const RING_DEVICE_SIDE: f32 = 24.0;
/// Hueco entre columnas y entre filas de la rejilla.
pub const RING_COLUMN_GAP: f32 = 8.0;
pub const RING_ROW_GAP: f32 = 12.0;
/// Aire entre el anillo y el porcentaje, y entre este y el detalle.
pub const RING_PERCENT_GAP: f32 = 4.0;
pub const RING_DETAIL_GAP: f32 = 2.0;
/// Alto de cada línea bajo el anillo.
pub const RING_PERCENT_HEIGHT: f32 = 16.0;
pub const RING_DETAIL_HEIGHT: f32 = 14.0;

/// Alto de una celda de la rejilla: anillo más dos líneas con sus aires.
pub const RING_CELL_HEIGHT: f32 =
    RING_SIDE + RING_PERCENT_GAP + RING_PERCENT_HEIGHT + RING_DETAIL_GAP + RING_DETAIL_HEIGHT;

/// Alto de cada fila de la lista y separación entre filas.
pub const LIST_ROW_HEIGHT: f32 = 52.0;
pub const LIST_ROW_GAP: f32 = 4.0;
/// Círculo con el dibujo del aparato y lado del dibujo dentro.
pub const LIST_CIRCLE: f32 = 34.0;
pub const LIST_CIRCLE_ICON: f32 = 20.0;
/// Lado cuadrado que contiene el icono de batería de la fila.
pub const LIST_BATTERY_SIDE: f32 = 28.0;
/// Aire entre el círculo y los textos, y entre textos y porcentaje.
pub const LIST_TEXT_GAP: f32 = 10.0;
/// Ancho reservado al porcentaje a la derecha: cabe "100%".
pub const LIST_PERCENT_WIDTH: f32 = 44.0;
/// Nombres largos recortados con "…".
pub const MAX_NAME_CHARACTERS: usize = 20;

/// Etiqueta de cada clase de aparato.
pub const KIND_COMPUTER: &str = "Equipo";
pub const KIND_MOUSE: &str = "Mouse";
pub const KIND_KEYBOARD: &str = "Teclado";
pub const KIND_HEADSET: &str = "Audífonos";
pub const KIND_GAMEPAD: &str = "Mando";
pub const KIND_OTHER: &str = "Accesorio";
/// Línea cuando el aparato está cargando.
pub const CHARGING_LABEL: &str = "Cargando";

/// Filas de la rejilla para estos aparatos (3 por fila).
pub fn ring_rows(count: usize) -> usize {
    count.div_ceil(RING_COLUMNS)
}

/// Alto del panel con anillos: título más rejilla (solo título si vacío).
pub fn rings_height(count: usize) -> f32 {
    if count == 0 {
        return PADDING + TITLE_HEIGHT + PADDING;
    }
    let rows = ring_rows(count) as f32;
    PADDING
        + TITLE_HEIGHT
        + TITLE_GAP
        + rows * RING_CELL_HEIGHT
        + (rows - 1.0) * RING_ROW_GAP
        + PADDING
}

/// Alto del panel en lista: título más una fila por aparato.
pub fn list_height(count: usize) -> f32 {
    if count == 0 {
        return PADDING + TITLE_HEIGHT + PADDING;
    }
    let rows = count as f32;
    PADDING
        + TITLE_HEIGHT
        + TITLE_GAP
        + rows * LIST_ROW_HEIGHT
        + (rows - 1.0) * LIST_ROW_GAP
        + PADDING
}
