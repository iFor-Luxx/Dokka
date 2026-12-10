//! Medidas del panel de batería que cuelga de la barra.
//!
//! Medidas sobre la captura del menú de batería de macOS Tahoe que publica
//! Apple (support.apple.com/101613, a doble resolución).

/// Ancho y esquinas del cristal.
pub const PANEL_WIDTH: f32 = 286.0;
pub const PANEL_RADIUS: f32 = 18.0;
pub const PANEL_BORDER_WIDTH: f32 = 1.0;
/// Del borde del cristal al texto, y del borde al resaltado.
pub const SIDE: f32 = 13.0;
pub const HIGHLIGHT_MARGIN: f32 = 8.0;

/// Centro del título y de la fuente de energía desde arriba.
pub const TITLE_CENTER: f32 = 19.5;
pub const SOURCE_CENTER: f32 = 42.0;
/// De una línea de la cabecera a la siguiente.
pub const HEADER_LINE: f32 = 20.0;
/// Del centro de la última línea a la raya.
pub const HEADER_END: f32 = 14.5;
/// De la raya al centro del título de apartado o de una línea suelta.
pub const AFTER_LINE: f32 = 15.0;
/// Del centro del título de apartado a su primera fila.
pub const AFTER_TITLE: f32 = 9.0;
/// Alto de cada fila: deja alrededor del círculo, dentro del resaltado, el
/// mismo aire arriba, abajo y a la izquierda (`SIDE - HIGHLIGHT_MARGIN`).
pub const ROW_HEIGHT: f32 = 34.0;
/// Aire entre la última fila y la raya.
pub const SECTION_END: f32 = 4.0;
/// Resaltado de "Ajustes…" (una línea sin círculo).
pub const SETTINGS_HEIGHT: f32 = 26.0;

/// Círculo de la fila, su dibujo y el aire hasta el nombre.
pub const CIRCLE: f32 = 24.0;
pub const CIRCLE_ICON: f32 = 17.0;
pub const CIRCLE_GAP: f32 = 8.0;
/// Cuadro de la batería con el número dentro.
pub const PILL_SIDE: f32 = 32.0;

/// Texto del menú, texto pequeño y número de la batería.
pub const TEXT_SIZE: f32 = 13.0;
pub const DETAIL_SIZE: f32 = 11.0;
pub const PILL_SIZE: f32 = 10.0;

/// Anillos por fila, su diámetro, el dibujo de dentro y el alto de la celda.
pub const RING_COLUMNS: usize = 4;
pub const RING_SIDE: f32 = 54.0;
pub const RING_DEVICE_SIDE: f32 = 22.0;
/// Del borde de arriba de la celda al porcentaje y al nombre (sus centros).
pub const RING_PERCENT_CENTER: f32 = 66.0;
pub const RING_NAME_CENTER: f32 = 82.0;
pub const RING_CELL_HEIGHT: f32 = 90.0;
/// Aire sobre la rejilla.
pub const RING_PADDING: f32 = 14.0;
/// Letras que caben bajo un anillo y en una fila.
pub const MAX_RING_CHARACTERS: usize = 11;
pub const MAX_NAME_CHARACTERS: usize = 22;

pub const TITLE: &str = "Batería";
pub const SOURCE_BATTERY: &str = "Fuente de energía: batería";
pub const SOURCE_ADAPTER: &str = "Fuente de energía: adaptador";
pub const MODE_TITLE: &str = "Modo de energía";
pub const MODE_AUTOMATIC: &str = "Automático";
pub const MODE_LOW: &str = "Bajo consumo";
pub const MODE_HIGH: &str = "Alto rendimiento";
pub const DEVICES_TITLE: &str = "Dispositivos";
pub const APPS_TITLE: &str = "Consumen mucha energía";
pub const NO_APPS: &str = "Ninguna app consume mucha energía";
pub const SETTINGS: &str = "Ajustes de Batería…";
