//! Geometría interna de cada pieza (cápsulas, música y deslizadores), por el
//! rectángulo real que recibe: dibujo y golpe salen de aquí.

use dokka_scene::Rect;
use dokka_theme::control_center as measures;

use super::sizes;

/// Círculo con icono dentro de una cápsula, con margen igual arriba,
/// abajo e izquierda. En 1x1 el margen lo deja centrado solo.
pub(crate) fn capsule_circle(capsule: Rect) -> Rect {
    Rect {
        x: capsule.x + measures::CAPSULE_MARGIN,
        y: capsule.y + (capsule.height - measures::CAPSULE_CIRCLE_SIDE) / 2.0,
        width: measures::CAPSULE_CIRCLE_SIDE,
        height: measures::CAPSULE_CIRCLE_SIDE,
    }
}

/// La `x` del título y el subtítulo de una cápsula.
pub(crate) fn capsule_text_x(capsule: Rect) -> f32 {
    capsule_circle(capsule).x + measures::CAPSULE_CIRCLE_SIDE + measures::ICON_TEXT_GAP
}

/// Carátula marcadora dentro de la música, arriba a la izquierda.
/// En Large es mayor y centrada vertical; en Small y Medium igual que hoy.
pub(crate) fn music_art(card: Rect) -> Rect {
    if sizes::music_is_large(card) {
        let side = measures::MUSIC_ART_LARGE_SIDE;
        return Rect {
            x: card.x + measures::PADDING,
            y: card.y + (card.height - side) / 2.0,
            width: side,
            height: side,
        };
    }
    Rect {
        x: card.x + measures::PADDING,
        y: card.y + measures::PADDING,
        width: measures::MUSIC_ART_SIDE,
        height: measures::MUSIC_ART_SIDE,
    }
}

/// Botón de música `index` (0 anterior, 1 pausa, 2 siguiente). En Small no
/// hay botones: rectángulo vacío para que el golpe tampoco responda. En
/// Large van en fila a la derecha, centrados vertical; en Medium como hoy.
pub(crate) fn music_button(card: Rect, index: usize) -> Rect {
    if sizes::music_is_small(card) {
        return Rect {
            x: card.x,
            y: card.y,
            width: 0.0,
            height: 0.0,
        };
    }
    if sizes::music_is_large(card) {
        let total = measures::MUSIC_BUTTON_SIDE * 3.0 + measures::MUSIC_BUTTON_GAP * 2.0;
        return Rect {
            x: card.x + card.width - measures::PADDING - total
                + (measures::MUSIC_BUTTON_SIDE + measures::MUSIC_BUTTON_GAP) * index as f32,
            y: card.y + (card.height - measures::MUSIC_BUTTON_SIDE) / 2.0,
            width: measures::MUSIC_BUTTON_SIDE,
            height: measures::MUSIC_BUTTON_SIDE,
        };
    }
    let total = measures::MUSIC_BUTTON_SIDE * 3.0 + measures::MUSIC_BUTTON_GAP * 2.0;
    Rect {
        x: card.x
            + (card.width - total) / 2.0
            + (measures::MUSIC_BUTTON_SIDE + measures::MUSIC_BUTTON_GAP) * index as f32,
        y: card.y + card.height - measures::PADDING - measures::MUSIC_BUTTON_SIDE,
        width: measures::MUSIC_BUTTON_SIDE,
        height: measures::MUSIC_BUTTON_SIDE,
    }
}

/// Centro vertical de la pista del deslizador, en la parte baja.
fn track_center_y(card: Rect) -> f32 {
    card.y + card.height - measures::SLIDER_TRACK_BOTTOM
}

/// Icono pequeño del extremo izquierdo del deslizador.
pub(crate) fn sound_left_icon(card: Rect) -> Rect {
    Rect {
        x: card.x + measures::PADDING,
        y: track_center_y(card) - measures::END_ICON_SIDE / 2.0,
        width: measures::END_ICON_SIDE,
        height: measures::END_ICON_SIDE,
    }
}

/// Caja del silencio para el golpe; lo visible va en `sound_mute_icon`.
/// También vale para el brillo. Si no cabe el icono, vacía y no responde.
pub(crate) fn sound_mute_box(card: Rect) -> Rect {
    if !sizes::slider_shows_end_icon(card) {
        return Rect {
            x: card.x,
            y: card.y,
            width: 0.0,
            height: 0.0,
        };
    }
    Rect {
        x: card.x + card.width - measures::PADDING - measures::MUTE_HIT_SIDE,
        y: track_center_y(card) - measures::MUTE_HIT_SIDE / 2.0,
        width: measures::MUTE_HIT_SIDE,
        height: measures::MUTE_HIT_SIDE,
    }
}

/// Icono visible del silencio, centrado en la pista. También vale para el
/// brillo. Si no cabe, vacío y no se dibuja.
pub(crate) fn sound_mute_icon(card: Rect) -> Rect {
    if !sizes::slider_shows_end_icon(card) {
        return Rect {
            x: card.x,
            y: card.y,
            width: 0.0,
            height: 0.0,
        };
    }
    Rect {
        x: card.x + card.width - measures::SOUND_ICON_MARGIN - measures::END_ICON_SIDE,
        y: track_center_y(card) - measures::END_ICON_SIDE / 2.0,
        width: measures::END_ICON_SIDE,
        height: measures::END_ICON_SIDE,
    }
}

/// Zona del deslizador que recibe el componente `slider` (misma para Sonido
/// y Pantalla). Entre ambos iconos si caben; si no, hasta el aire del borde.
/// Con el tamaño de fábrica es la de hoy.
pub(crate) fn slider_area(card: Rect) -> Rect {
    let left = sound_left_icon(card);
    let end = if sizes::slider_shows_end_icon(card) {
        let right = sound_mute_icon(card);
        right.x - measures::ICON_TEXT_GAP
    } else {
        card.x + card.width - measures::PADDING
    };
    let x = left.x + left.width + measures::ICON_TEXT_GAP;
    Rect {
        x,
        y: track_center_y(card) - measures::SLIDER_HIT_HALF,
        width: (end - x).max(0.0),
        height: measures::SLIDER_HIT_HALF * 2.0,
    }
}
