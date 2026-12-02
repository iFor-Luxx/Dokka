use crate::SpringParams;

/// Estilos listos para usar: cada uno es una duración con su rebote.
#[derive(Debug, Clone, Copy)]
pub enum SpringStyle {
    Smooth,
    Snappy,
    Bouncy,
    Interactive,
}

impl SpringStyle {
    pub fn params(self) -> SpringParams {
        match self {
            Self::Smooth => SpringParams::new(0.5, 0.0),
            Self::Snappy => SpringParams::new(0.5, 0.15),
            Self::Bouncy => SpringParams::new(0.5, 0.3),
            Self::Interactive => SpringParams::new(0.15, 0.14),
        }
    }
}
