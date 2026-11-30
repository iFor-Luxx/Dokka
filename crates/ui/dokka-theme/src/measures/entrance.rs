//! Tiempos de la entrada al arrancar, en segundos.
//!
//! La barra baja desde el borde superior; el dock aparece en su sitio como
//! una pieza corta que se extiende a lo largo; cada icono crece desde su
//! centro en su posición final, uno tras otro.

/// La barra empieza al arrancar y tarda en bajar.
pub const MENUBAR_DELAY_SECONDS: f32 = 0.0;
pub const MENUBAR_DURATION_SECONDS: f32 = 0.8;

/// El dock aparece como pieza corta y se extiende a su largo normal.
pub const DOCK_DELAY_SECONDS: f32 = 0.3;
pub const DOCK_DURATION_SECONDS: f32 = 0.8;

/// El primer icono empieza cuando el dock ya está casi extendido.
pub const ICON_FIRST_DELAY_SECONDS: f32 = 0.8;
/// Cada icono tarda en crecer a su tamaño.
pub const ICON_DURATION_SECONDS: f32 = 0.5;
/// Separación entre iconos: lo menor entre el tope y repartir el margen.
pub const ICON_MAX_STAGGER_SECONDS: f32 = 0.1;
pub const ICON_STAGGER_BUDGET_SECONDS: f32 = 0.4;
