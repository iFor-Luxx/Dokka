//! Qué se muestra según el tamaño real del rectángulo recibido.
//!
//! El panel reparte otro rectángulo por pieza según su tamaño; cada zona
//! pregunta aquí si su rectángulo da para textos, botones o icono derecho.
//! Con el tamaño de fábrica cada respuesta es la de hoy, así la galería
//! (que previsualiza en Medium) queda idéntica.

use dokka_scene::Rect;
use dokka_theme::control_center as measures;

/// `true` si el rectángulo da para textos junto al círculo (cápsulas de 2x1
/// sí, círculos de 1x1 no).
pub(crate) fn capsule_shows_text(capsule: Rect) -> bool {
    capsule.width >= measures::CAPSULE_TEXT_MIN_WIDTH
}

/// `true` si el reloj da para etiqueta a su lado (2x1 sí, 1x1 no).
pub(crate) fn clock_shows_label(slot: Rect) -> bool {
    capsule_shows_text(slot)
}

/// Círculo interior del reloj ancho, igual que el de una cápsula.
pub(crate) fn clock_circle(slot: Rect) -> Rect {
    Rect {
        x: slot.x + measures::CAPSULE_MARGIN,
        y: slot.y + (slot.height - measures::CAPSULE_CIRCLE_SIDE) / 2.0,
        width: measures::CAPSULE_CIRCLE_SIDE,
        height: measures::CAPSULE_CIRCLE_SIDE,
    }
}

/// La `x` de la etiqueta del reloj ancho.
pub(crate) fn clock_text_x(slot: Rect) -> f32 {
    clock_circle(slot).x + measures::CAPSULE_CIRCLE_SIDE + measures::ICON_TEXT_GAP
}

/// `true` si la música cabe en una fila (Small 2x1): sin botones.
pub(crate) fn music_is_small(card: Rect) -> bool {
    card.height < measures::CELL + measures::GAP
}

/// `true` si la música ocupa todo el ancho (Large 4x2): botones a la derecha.
pub(crate) fn music_is_large(card: Rect) -> bool {
    card.width > measures::CELL * 3.0
}
/// `true` si la música muestra anterior, pausa y siguiente (Medium y Large).
pub(crate) fn music_has_buttons(card: Rect) -> bool {
    !music_is_small(card)
}

/// Origen del título de música pequeña o grande: a la derecha de la
/// carátula, centrado vertical; en Medium se sigue usando el de siempre.
pub(crate) fn music_title_pos(card: Rect, art: Rect) -> (f32, f32) {
    if music_is_small(card) || music_is_large(card) {
        (
            art.x + art.width + measures::ICON_TEXT_GAP,
            card.y + card.height / 2.0 - measures::CAPSULE_TEXT_HALF,
        )
    } else {
        (
            card.x + measures::PADDING,
            card.y + measures::MUSIC_TITLE_TOP,
        )
    }
}

/// Origen del artista de música pequeña o grande, igual que el título.
pub(crate) fn music_subtitle_pos(card: Rect, art: Rect) -> (f32, f32) {
    if music_is_small(card) || music_is_large(card) {
        (
            art.x + art.width + measures::ICON_TEXT_GAP,
            card.y + card.height / 2.0 + measures::CAPSULE_TEXT_HALF,
        )
    } else {
        (
            card.x + measures::PADDING,
            card.y + measures::MUSIC_SUBTITLE_TOP,
        )
    }
}

/// `true` si cabe el icono derecho del deslizador con una pista útil;
/// si no, la barra llega hasta el borde y el golpe del silencio desaparece.
pub(crate) fn slider_shows_end_icon(card: Rect) -> bool {
    let left_end = card.x + measures::PADDING + measures::END_ICON_SIDE;
    let right_start =
        card.x + card.width - measures::SOUND_ICON_MARGIN - measures::END_ICON_SIDE;
    let track = (right_start - measures::ICON_TEXT_GAP)
        - (left_end + measures::ICON_TEXT_GAP);
    track >= measures::SLIDER_MIN_TRACK_WIDTH
}
