//! Desenfoque progresivo (componente `gradual_blur`).

/// Desenfoque acumulado en el borde.
pub const BLUR_RADIUS: f32 = 22.0;
/// Capas apiladas.
pub const LAYERS: u8 = 24;
/// Radio máximo permitido al pedirlo desde fuera; por encima se recorta.
pub const MAX_BLUR_RADIUS: f32 = 64.0;
/// Alfa del lavado en el borde (0 a 255).
pub const WASH_ALPHA: u8 = 240;
