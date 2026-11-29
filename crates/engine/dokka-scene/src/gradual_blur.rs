use crate::{Color, Rect};

/// Borde donde el desenfoque es más fuerte; hacia el lado contrario se apaga.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlurEdge {
    Top,
    Bottom,
}

/// Zona de desenfoque progresivo, como en macOS: lo que pasa por debajo se
/// desenfoca y se lava con el color del fondo cada vez más hacia un borde,
/// sin corte visible. Reutilizable en cualquier superficie.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GradualBlur {
    pub bounds: Rect,
    pub edge: BlurEdge,
    /// Color del lavado; su alfa es el que alcanza en el borde.
    pub tint: Color,
    /// Desenfoque que se acumula en el borde.
    pub blur_radius: f32,
    /// Capas apiladas: más capas, transición más suave.
    pub layers: u8,
    /// De 0 (invisible) a 1 (plena).
    pub strength: f32,
}
