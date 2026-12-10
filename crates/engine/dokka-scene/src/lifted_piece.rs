use crate::{Panel, Shadow};

/// Pieza levantada sobre el contenido: cristal con su sombra.
/// Solo Preferencias la pide para la gota del interruptor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LiftedPiece {
    pub panel: Panel,
    pub shadow: Shadow,
}
