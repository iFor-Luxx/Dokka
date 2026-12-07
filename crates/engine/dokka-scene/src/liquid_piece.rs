//! Pieza de cristal marcada como gota "Liquid Glass".
//!
//! La escena solo marca qué pieza (`tiles`) se comporta como gota y de
//! dónde toma su fondo; la plataforma decide cómo dibujarla.

/// De dónde toma su fondo una gota.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlassSource {
    /// Cristal sobre el escritorio (`HostBackdropBrush`).
    Desktop,
    /// Desenfoque de lo que hay dentro de la propia ventana.
    Window,
}

/// Pieza marcada como gota: índice en `Overlay::tiles` y su fondo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LiquidPiece {
    pub tile: usize,
    pub source: GlassSource,
}
