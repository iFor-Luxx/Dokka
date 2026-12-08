use crate::{GlassSource, Panel};

/// Varias piezas de `Overlay::tiles` que se pintan como un solo cristal.
#[derive(Debug, Clone, PartialEq)]
pub struct FusedGlass {
    /// Índices en `tiles` que NO se pintan sueltos mientras dure la fusión.
    pub members: Vec<usize>,
    /// Contornos cerrados en las mismas coordenadas que `tiles`.
    pub outlines: Vec<Vec<(f32, f32)>>,
    /// Aspecto común (tinte, filo y grosor); sus `bounds` no se usan.
    pub look: Panel,
    pub source: GlassSource,
}
