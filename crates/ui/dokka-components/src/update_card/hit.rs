//! Golpe de la tarjeta: cada botón hace lo suyo; el resto no hace nada.

use dokka_scene::Rect;

use super::layout::{install_rect, later_rect};

/// Lo tocado de la tarjeta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateCardHit {
    /// El botón gris de la izquierda.
    Later,
    /// El botón gris de la derecha ("Instalar" o "Probar").
    Install,
    /// Dentro de la tarjeta pero fuera de los botones: nada.
    Inside,
}

/// Botón o interior que hay en el punto, si cae en la tarjeta.
pub fn update_card_hit(bounds: Rect, x: f32, y: f32) -> Option<UpdateCardHit> {
    if contains(later_rect(bounds), x, y) {
        return Some(UpdateCardHit::Later);
    }
    if contains(install_rect(bounds), x, y) {
        return Some(UpdateCardHit::Install);
    }
    if contains(bounds, x, y) {
        return Some(UpdateCardHit::Inside);
    }
    None
}

fn contains(area: Rect, x: f32, y: f32) -> bool {
    x >= area.x && x <= area.x + area.width && y >= area.y && y <= area.y + area.height
}
