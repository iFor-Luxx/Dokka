//! Medidas internas de cada pieza (círculo de la cápsula, carátula, botones,
//! iconos y barras) a partir del rectángulo que la rejilla le da.

use dokka_scene::Rect;
use dokka_theme::control_center as measures;

/// Círculo con icono dentro de una cápsula, con margen igual arriba,
/// abajo e izquierda.
pub(crate) fn capsule_circle(capsule: Rect) -> Rect {
    Rect {
        x: capsule.x + measures::CAPSULE_MARGIN,
        y: capsule.y + measures::CAPSULE_MARGIN,
        width: measures::CAPSULE_CIRCLE_SIDE,
        height: measures::CAPSULE_CIRCLE_SIDE,
    }
}

/// La `x` del título y el subtítulo de una cápsula.
pub(crate) fn capsule_text_x(capsule: Rect) -> f32 {
    capsule_circle(capsule).x + measures::CAPSULE_CIRCLE_SIDE + measures::ICON_TEXT_GAP
}

/// Carátula marcadora dentro de la música, arriba a la izquierda.
pub(crate) fn music_art(card: Rect) -> Rect {
    Rect {
        x: card.x + measures::PADDING,
        y: card.y + measures::PADDING,
        width: measures::MUSIC_ART_SIDE,
        height: measures::MUSIC_ART_SIDE,
    }
}

/// Botón de música `index` (0 anterior, 1 pausa, 2 siguiente).
pub(crate) fn music_button(card: Rect, index: usize) -> Rect {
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

/// Caja del silencio: icono pequeño a la derecha, con aire para pulsarlo.
/// Se conserva para el golpe; lo visible va en `sound_mute_icon`.
/// También vale para el icono derecho del brillo: misma geometría.
pub(crate) fn sound_mute_box(card: Rect) -> Rect {
    Rect {
        x: card.x + card.width - measures::PADDING - measures::MUTE_HIT_SIDE,
        y: track_center_y(card) - measures::MUTE_HIT_SIDE / 2.0,
        width: measures::MUTE_HIT_SIDE,
        height: measures::MUTE_HIT_SIDE,
    }
}

/// Icono visible del silencio: termina a la misma distancia del borde que
/// empieza el izquierdo (`SOUND_ICON_MARGIN`), centrado en la pista.
/// También vale para el icono derecho del brillo: misma geometría.
pub(crate) fn sound_mute_icon(card: Rect) -> Rect {
    Rect {
        x: card.x + card.width - measures::SOUND_ICON_MARGIN - measures::END_ICON_SIDE,
        y: track_center_y(card) - measures::END_ICON_SIDE / 2.0,
        width: measures::END_ICON_SIDE,
        height: measures::END_ICON_SIDE,
    }
}

/// Zona del deslizador entre los dos iconos visibles, con el mismo aire a
/// cada lado para que la barra quede centrada y simétrica. Es la zona que
/// recibe el componente `slider` (Sonido y Pantalla comparten geometría).
/// La altura da aire vertical para no exigir puntería fina.
pub(crate) fn slider_area(card: Rect) -> Rect {
    let left = sound_left_icon(card);
    let right = sound_mute_icon(card);
    let x = left.x + left.width + measures::ICON_TEXT_GAP;
    let end = right.x - measures::ICON_TEXT_GAP;
    Rect {
        x,
        y: track_center_y(card) - measures::SLIDER_HIT_HALF,
        width: (end - x).max(0.0),
        height: measures::SLIDER_HIT_HALF * 2.0,
    }
}
