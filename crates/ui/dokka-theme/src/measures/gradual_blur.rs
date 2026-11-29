//! Desenfoque progresivo (componente `gradual_blur`).

/// Desenfoque acumulado en el borde.
pub const BLUR_RADIUS: f32 = 22.0;
/// Capas apiladas.
pub const LAYERS: u8 = 24;
/// Alfa del lavado en el borde (0 a 255).
pub const WASH_ALPHA: u8 = 240;
