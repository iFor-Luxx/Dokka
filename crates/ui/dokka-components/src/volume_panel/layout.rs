//! Posiciones del panel de volumen, compartidas por el dibujo, el golpe y
//! el arrastre.
//!
//! Una columna: título con porcentaje, fila del deslizador (altavoz bajo,
//! barra fina con tirador en cápsula y altavoz con ondas), sección de salidas
//! si hay, dos líneas finas y dos filas compactas (silenciar y ajustes). El
//! deslizador es el componente `slider`: la zona queda entre los dos iconos
//! con el mismo aire a cada lado para que la barra quede centrada y simétrica.

use dokka_model::AudioOutput;
use dokka_scene::Rect;
use dokka_theme::{settings, tray_glass as glass, volume as measures};

use super::VolumeMixer;
use super::mixer::shown_height;

/// Fila del título con el porcentaje, arriba a la izquierda y a la derecha.
pub(crate) fn title_row(bounds: Rect) -> Rect {
    Rect {
        x: bounds.x,
        y: bounds.y + measures::PADDING,
        width: bounds.width,
        height: measures::TITLE_HEIGHT,
    }
}

/// Fila del deslizador, más alta que la barra para pulsar con comodidad.
pub(crate) fn slider_touch(bounds: Rect) -> Rect {
    let title = title_row(bounds);
    Rect {
        x: bounds.x + glass::ROW_MARGIN + glass::ROW_INSET,
        y: title.y + title.height + measures::TITLE_GAP,
        width: bounds.width - (glass::ROW_MARGIN + glass::ROW_INSET) * 2.0,
        height: measures::SLIDER_ROW_HEIGHT,
    }
}

/// Altavoz bajo a la izquierda de la barra, centrado en la fila.
pub(crate) fn slider_left_icon(touch: Rect) -> Rect {
    Rect {
        x: touch.x,
        y: touch.y + (touch.height - measures::SLIDER_ICON_SIDE) / 2.0,
        width: measures::SLIDER_ICON_SIDE,
        height: measures::SLIDER_ICON_SIDE,
    }
}

/// Altavoz con ondas a la derecha de la barra, centrado en la fila.
pub(crate) fn slider_right_icon(touch: Rect) -> Rect {
    Rect {
        x: touch.x + touch.width - measures::SLIDER_ICON_SIDE,
        y: touch.y + (touch.height - measures::SLIDER_ICON_SIDE) / 2.0,
        width: measures::SLIDER_ICON_SIDE,
        height: measures::SLIDER_ICON_SIDE,
    }
}

/// Zona del deslizador entre los dos altavoces, con el mismo aire a cada
/// lado para que la barra quede centrada y simétrica. Es la zona que recibe
/// el componente `slider`: la pista, el golpe y el arrastre salen de ella.
pub(crate) fn slider_area(touch: Rect) -> Rect {
    let left = slider_left_icon(touch);
    let right = slider_right_icon(touch);
    let x = left.x + left.width + measures::SLIDER_ICON_GAP;
    let end = right.x - measures::SLIDER_ICON_GAP;
    Rect {
        x,
        y: touch.y,
        width: (end - x).max(0.0),
        height: touch.height,
    }
}

/// Recorta el nivel a 0-1: el silencio (`NaN`) queda en 0.
pub(crate) fn level01(value: f32) -> f32 {
    if value.is_nan() || value < 0.0 {
        0.0
    } else if value > 1.0 {
        1.0
    } else {
        value
    }
}

/// Salidas visibles de la lista (como máximo seis).
pub(crate) fn visible_count(outputs: &[AudioOutput]) -> usize {
    measures::visible_outputs(outputs.len())
}

/// Título pequeño de la sección de salidas, bajo el deslizador.
pub(crate) fn output_title_row(bounds: Rect) -> Rect {
    let touch = slider_touch(bounds);
    Rect {
        x: bounds.x,
        y: touch.y + touch.height + measures::TITLE_GAP,
        width: bounds.width,
        height: measures::TITLE_HEIGHT,
    }
}

/// Fila compacta de la salida con este índice visible.
pub(crate) fn output_row(bounds: Rect, index: usize) -> Rect {
    let title = output_title_row(bounds);
    Rect {
        x: bounds.x + glass::ROW_MARGIN,
        y: title.y + title.height + index as f32 * measures::ROW_HEIGHT,
        width: bounds.width - glass::ROW_MARGIN * 2.0,
        height: measures::ROW_HEIGHT,
    }
}

/// Alto que ocupa la sección de salidas (cero sin salidas).
fn outputs_block(outputs: &[AudioOutput]) -> f32 {
    let visible = visible_count(outputs) as f32;
    if visible <= 0.0 {
        0.0
    } else {
        measures::TITLE_GAP + measures::TITLE_HEIGHT + visible * measures::ROW_HEIGHT
    }
}

/// Fin de las salidas: de aquí cuelga lo demás.
fn outputs_end(bounds: Rect, outputs: &[AudioOutput]) -> f32 {
    let touch = slider_touch(bounds);
    touch.y + touch.height + outputs_block(outputs) + measures::SECTION_GAP
}

/// La fila "Opciones avanzadas", bajo su línea.
pub(crate) fn advanced_row(bounds: Rect, outputs: &[AudioOutput]) -> Rect {
    Rect {
        x: bounds.x + glass::ROW_MARGIN,
        y: outputs_end(bounds, outputs) + glass::SEPARATOR_HEIGHT,
        width: bounds.width - glass::ROW_MARGIN * 2.0,
        height: measures::ROW_HEIGHT,
    }
}

/// Lo que añade el mezclador: su línea, su fila y las apps a la vista.
pub(crate) fn mixer_block(mixer: Option<&VolumeMixer>) -> f32 {
    mixer.map_or(0.0, |mixer| {
        glass::SEPARATOR_HEIGHT + measures::ROW_HEIGHT + shown_height(mixer)
    })
}

/// Fila compacta que silencia, bajo su línea.
pub(crate) fn mute_row(bounds: Rect, outputs: &[AudioOutput], mixer: Option<&VolumeMixer>) -> Rect {
    Rect {
        x: bounds.x + glass::ROW_MARGIN,
        y: outputs_end(bounds, outputs) + mixer_block(mixer) + glass::SEPARATOR_HEIGHT,
        width: bounds.width - glass::ROW_MARGIN * 2.0,
        height: measures::ROW_HEIGHT,
    }
}

/// Interruptor a la derecha de la fila de silencio, a la altura del chevrón.
pub(crate) fn mute_switch(row: Rect) -> Rect {
    Rect {
        x: row.x + row.width - glass::ROW_INSET - settings::SWITCH_WIDTH,
        y: row.y + (row.height - settings::SWITCH_HEIGHT) / 2.0,
        width: settings::SWITCH_WIDTH,
        height: settings::SWITCH_HEIGHT,
    }
}

/// Fila compacta de ajustes, bajo la segunda línea.
pub(crate) fn settings_row(
    bounds: Rect,
    outputs: &[AudioOutput],
    mixer: Option<&VolumeMixer>,
) -> Rect {
    let mute = mute_row(bounds, outputs, mixer);
    Rect {
        x: bounds.x + glass::ROW_MARGIN,
        y: mute.y + mute.height + dokka_theme::tray_glass::SEPARATOR_HEIGHT,
        width: bounds.width - glass::ROW_MARGIN * 2.0,
        height: measures::ROW_HEIGHT,
    }
}

/// Una línea entre secciones, a `y` del panel.
pub(crate) fn separator_rect(bounds: Rect, y: f32) -> Rect {
    Rect {
        x: bounds.x + glass::ROW_MARGIN + glass::ROW_INSET,
        y,
        width: bounds.width - (glass::ROW_MARGIN + glass::ROW_INSET) * 2.0,
        height: glass::SEPARATOR_HEIGHT,
    }
}

/// Dónde van las líneas: sobre el mezclador, sobre silenciar y bajo él.
pub(crate) fn separators(
    bounds: Rect,
    outputs: &[AudioOutput],
    mixer: Option<&VolumeMixer>,
) -> Vec<Rect> {
    let mute = mute_row(bounds, outputs, mixer);
    let mut lines = Vec::with_capacity(3);
    if mixer.is_some() {
        lines.push(separator_rect(bounds, outputs_end(bounds, outputs)));
    }
    lines.push(separator_rect(bounds, mute.y - glass::SEPARATOR_HEIGHT));
    lines.push(separator_rect(bounds, mute.y + mute.height));
    lines
}

/// Recorta los nombres largos con "…".
pub(crate) fn short(name: &str) -> String {
    if name.chars().count() <= measures::MAX_NAME_CHARACTERS {
        return name.to_owned();
    }
    let kept: String = name
        .chars()
        .take(measures::MAX_NAME_CHARACTERS - 1)
        .collect();
    format!("{}…", kept.trim_end())
}
