//! Posiciones de la tarjeta de actualización, compartidas por el
//! dibujo y el golpe.
//!
//! Una fila: insignia a la izquierda, textos en el centro y botón a la
//! derecha, con el aire de la tarjeta alrededor.

use dokka_scene::Rect;
use dokka_theme::update_card as measures;

/// Insignia azul cuadrada a la izquierda de la tarjeta.
pub(crate) fn badge_rect(bounds: Rect) -> Rect {
    Rect {
        x: bounds.x + measures::PADDING,
        y: bounds.y + (bounds.height - measures::BADGE_SIDE) / 2.0,
        width: measures::BADGE_SIDE,
        height: measures::BADGE_SIDE,
    }
}

/// Botón "Ver" a la derecha de la tarjeta.
pub(crate) fn button_rect(bounds: Rect) -> Rect {
    Rect {
        x: bounds.x + bounds.width - measures::PADDING - measures::BUTTON_WIDTH,
        y: bounds.y + (bounds.height - measures::BUTTON_HEIGHT) / 2.0,
        width: measures::BUTTON_WIDTH,
        height: measures::BUTTON_HEIGHT,
    }
}

/// Columna de textos entre la insignia y el botón.
pub(crate) fn texts_rect(bounds: Rect) -> Rect {
    let badge = badge_rect(bounds);
    let button = button_rect(bounds);
    Rect {
        x: badge.x + badge.width + measures::CONTENT_GAP,
        y: bounds.y + measures::PADDING,
        width: (button.x - measures::CONTENT_GAP - (badge.x + badge.width)).max(0.0),
        height: (bounds.height - measures::PADDING * 2.0).max(0.0),
    }
}
