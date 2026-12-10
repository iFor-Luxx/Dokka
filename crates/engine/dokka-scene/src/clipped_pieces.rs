use crate::{Icon, Panel, Rect, Text};

/// Piezas que solo se ven dentro de `area`, como una lista que se despliega.
/// Se pintan encima del overlay y debajo de las levantadas.
#[derive(Debug, Clone, PartialEq)]
pub struct ClippedPieces {
    pub area: Rect,
    pub flats: Vec<Panel>,
    pub texts: Vec<Text>,
    pub icons: Vec<Icon>,
}
