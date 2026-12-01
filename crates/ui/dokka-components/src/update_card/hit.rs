//! Golpe de la tarjeta: solo el botón "Ver" hace algo; el resto la
//! mantiene abierta.

use dokka_scene::Rect;

use super::layout::button_rect;

/// Lo tocado de la tarjeta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateCardHit {
    /// El botón "Ver".
    View,
    /// Dentro de la tarjeta pero fuera del botón: no cierra.
    Inside,
}

/// Botón o interior que hay en el punto, si cae en la tarjeta.
pub fn update_card_hit(bounds: Rect, x: f32, y: f32) -> Option<UpdateCardHit> {
    let button = button_rect(bounds);
    if contains(button, x, y) {
        return Some(UpdateCardHit::View);
    }
    if contains(bounds, x, y) {
        return Some(UpdateCardHit::Inside);
    }
    None
}

fn contains(area: Rect, x: f32, y: f32) -> bool {
    x >= area.x && x <= area.x + area.width && y >= area.y && y <= area.y + area.height
}
