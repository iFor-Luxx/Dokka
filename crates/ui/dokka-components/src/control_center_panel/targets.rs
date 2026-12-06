//! Destinos de la rejilla en coordenadas locales y casilla bajo el cursor.
//!
//! La isla decide a dónde va cada pieza con `arrange` sobre un panel en el
//! origen; el componente solo traduce esa rejilla a rectángulos locales y
//! dice sobre qué casilla cae la esquina de la pieza agarrada.

use dokka_model::{ControlCells, ControlItem, HiddenControls};
use dokka_scene::Rect;
use dokka_theme::control_center as measures;

use super::layout::arrange;
use super::props::ControlMotionRects;

/// Destino local de cada pieza visible (origen en la esquina del panel).
pub fn control_center_targets(
    cells: ControlCells,
    hidden: HiddenControls,
    with_brightness: bool,
) -> ControlMotionRects {
    let dummy = Rect {
        x: 0.0,
        y: 0.0,
        width: measures::WIDTH,
        height: 0.0,
    };
    let layout = arrange(dummy, cells, hidden, with_brightness, false);
    let mut rects: [Option<Rect>; 13] = [None; 13];
    for item in ControlItem::FACTORY_ORDER {
        rects[item as usize] = layout.rect(item);
    }
    ControlMotionRects::new(rects)
}

/// Bandas verticales (arriba, alto) de cada fila mostrada y sus filas de
/// casillas, en el mismo orden. La isla las guarda mientras `cells`,
/// `hidden` y el brillo no cambien y así cada movimiento solo calcula la
/// columna y busca su fila, sin rehacer `arrange`.
pub fn control_center_row_bands(
    cells: ControlCells,
    hidden: HiddenControls,
    with_brightness: bool,
) -> (Vec<(f32, f32)>, Vec<u8>) {
    let dummy = Rect {
        x: 0.0,
        y: 0.0,
        width: measures::WIDTH,
        height: 0.0,
    };
    let layout = arrange(dummy, cells, hidden, with_brightness, true);
    (layout.row_bands(), layout.used_rows().to_vec())
}

/// Casilla `(col, row)` bajo la esquina superior izquierda de la pieza
/// arrastrada, en coordenadas locales del panel. La columna sale de la
/// `x` redondeada a la casilla más cercana; la fila sale de la banda
/// vertical que contiene el punto medio de una celda bajo esa esquina.
/// Siempre hay destino: fuera por arriba es la primera fila y por debajo
/// la última (la vacía extra al editar).
pub fn control_center_cell_at(
    cells: ControlCells,
    hidden: HiddenControls,
    with_brightness: bool,
    dragged: ControlItem,
    left_top: (f32, f32),
) -> Option<(u8, u8)> {
    let (span_w, _) = dragged.span();
    let max_col = 4u8.saturating_sub(span_w);
    let raw = ((left_top.0 - measures::PADDING) / (measures::CELL + measures::GAP)).round();
    let col = raw.clamp(0.0, max_col as f32) as u8;
    let dummy = Rect {
        x: 0.0,
        y: 0.0,
        width: measures::WIDTH,
        height: 0.0,
    };
    let layout = arrange(dummy, cells, hidden, with_brightness, true);
    let bands = layout.row_bands();
    let used = layout.used_rows();
    if bands.is_empty() {
        return Some((col, 0));
    }
    let probe_y = left_top.1 + measures::CELL * 0.5;
    let mut display_row = None;
    for (index, (top, height)) in bands.iter().copied().enumerate() {
        let low = top - measures::GAP / 2.0;
        let high = top + height + measures::GAP / 2.0;
        if probe_y >= low && probe_y < high {
            display_row = Some(index);
            break;
        }
    }
    let display = match display_row {
        Some(found) => found,
        None => {
            let (first_top, _) = bands[0];
            if probe_y < first_top - measures::GAP / 2.0 {
                0
            } else {
                bands.len().saturating_sub(1)
            }
        }
    };
    let row = match used.get(display) {
        Some(kept) => *kept,
        None => match used.last() {
            Some(last) => last.saturating_add(1),
            None => 0,
        },
    };
    Some((col, row))
}
