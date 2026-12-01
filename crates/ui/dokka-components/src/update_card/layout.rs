//! Posiciones de la tarjeta de actualización, compartidas por el
//! dibujo y el golpe.
//!
//! Arriba: insignia grande a la izquierda, centrada con el bloque de
//! textos. Abajo: dos botones del mismo ancho, uno al lado del otro.

use dokka_scene::Rect;
use dokka_theme::update_card as measures;

/// Insignia azul cuadrada a la izquierda, centrada con los textos.
pub(crate) fn badge_rect(bounds: Rect) -> Rect {
    let texts_top = bounds.y + measures::PADDING;
    let block_height =
        measures::TITLE_TOP_OFFSET + measures::TITLE_TO_BODY_FIRST + measures::BODY_LINE_STEP * 2.0;
    Rect {
        x: bounds.x + measures::PADDING,
        y: texts_top + (block_height - measures::BADGE_SIDE) / 2.0,
        width: measures::BADGE_SIDE,
        height: measures::BADGE_SIDE,
    }
}

/// Botón "Más tarde" a la izquierda de abajo.
pub(crate) fn later_rect(bounds: Rect) -> Rect {
    let width = button_width(bounds);
    Rect {
        x: bounds.x + measures::PADDING,
        y: bounds.y + bounds.height - measures::PADDING - measures::BUTTON_HEIGHT,
        width,
        height: measures::BUTTON_HEIGHT,
    }
}

/// Botón "Instalar"/"Probar" a la derecha de abajo.
pub(crate) fn install_rect(bounds: Rect) -> Rect {
    let later = later_rect(bounds);
    Rect {
        x: later.x + later.width + measures::BUTTON_GAP,
        y: later.y,
        width: later.width,
        height: later.height,
    }
}

/// Columna de textos a la derecha de la insignia.
pub(crate) fn texts_origin(bounds: Rect) -> (f32, f32) {
    let badge = badge_rect(bounds);
    (
        badge.x + badge.width + measures::CONTENT_GAP,
        bounds.y + measures::PADDING,
    )
}

/// Centro vertical del título.
pub(crate) fn title_center_y(bounds: Rect) -> f32 {
    bounds.y + measures::PADDING + measures::TITLE_TOP_OFFSET
}

/// Ancho de cada botón: la mitad del hueco libre.
fn button_width(bounds: Rect) -> f32 {
    ((bounds.width - measures::PADDING * 2.0 - measures::BUTTON_GAP) / 2.0).max(0.0)
}
