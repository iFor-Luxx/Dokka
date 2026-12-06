use dokka_scene::{BlurEdge, Color, Rect};

/// Lo que cambia de un uso a otro; el aspecto lo pone el tema.
pub struct GradualBlurProps {
    pub bounds: Rect,
    /// Borde donde es más fuerte.
    pub edge: BlurEdge,
    /// Color del fondo sobre el que se usa.
    pub tint: Color,
    /// De 0 (invisible) a 1 (plena).
    pub strength: f32,
    /// Fuerza del desenfoque; `None` usa la del tema.
    pub radius: Option<f32>,
}
