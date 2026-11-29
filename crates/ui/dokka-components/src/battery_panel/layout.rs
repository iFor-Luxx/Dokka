//! Posiciones del panel de batería, compartidas por el dibujo.
//!
//! Una columna: título y rejilla de 3 anillos o una fila por aparato.

use dokka_scene::Rect;
use dokka_theme::{battery_panel as measures, tray_glass as glass};

/// Fila del título en negrita arriba a la izquierda.
pub(crate) fn title_row(bounds: Rect) -> Rect {
    Rect {
        x: bounds.x,
        y: bounds.y + measures::PADDING,
        width: bounds.width,
        height: measures::TITLE_HEIGHT,
    }
}

/// Origen de la rejilla: el mismo aire que el texto del título y que los
/// círculos de la lista, para que columnas y filas queden alineadas.
fn grid_left(bounds: Rect) -> f32 {
    bounds.x + glass::ROW_MARGIN + glass::ROW_INSET
}

/// Ancho útil de la rejilla bajo el título.
fn content_width(bounds: Rect) -> f32 {
    bounds.width - (glass::ROW_MARGIN + glass::ROW_INSET) * 2.0
}

/// Celda de la rejilla para este índice (3 por fila, centrada).
pub(crate) fn ring_cell(bounds: Rect, index: usize) -> Rect {
    let col = (index % measures::RING_COLUMNS) as f32;
    let row = (index / measures::RING_COLUMNS) as f32;
    let content = content_width(bounds);
    let cell_w = (content - measures::RING_COLUMN_GAP * (measures::RING_COLUMNS as f32 - 1.0))
        / measures::RING_COLUMNS as f32;
    let title = title_row(bounds);
    let top = title.y + title.height + measures::TITLE_GAP;
    Rect {
        x: grid_left(bounds) + col * (cell_w + measures::RING_COLUMN_GAP),
        y: top + row * (measures::RING_CELL_HEIGHT + measures::RING_ROW_GAP),
        width: cell_w,
        height: measures::RING_CELL_HEIGHT,
    }
}

/// Anillo de 64 arriba y centrado en su celda.
pub(crate) fn ring_in(cell: Rect) -> Rect {
    Rect {
        x: cell.x + (cell.width - measures::RING_SIDE) / 2.0,
        y: cell.y,
        width: measures::RING_SIDE,
        height: measures::RING_SIDE,
    }
}

/// Fila de lista para este índice.
pub(crate) fn list_row(bounds: Rect, index: usize) -> Rect {
    let title = title_row(bounds);
    Rect {
        x: bounds.x + glass::ROW_MARGIN,
        y: title.y
            + title.height
            + measures::TITLE_GAP
            + index as f32 * (measures::LIST_ROW_HEIGHT + measures::LIST_ROW_GAP),
        width: bounds.width - glass::ROW_MARGIN * 2.0,
        height: measures::LIST_ROW_HEIGHT,
    }
}

/// Círculo de 34 con el dibujo del aparato, a la izquierda de la fila.
pub(crate) fn circle_in(row: Rect) -> Rect {
    Rect {
        x: row.x + glass::ROW_INSET,
        y: row.y + (row.height - measures::LIST_CIRCLE) / 2.0,
        width: measures::LIST_CIRCLE,
        height: measures::LIST_CIRCLE,
    }
}

/// Cuadro del icono de batería, a la derecha de la fila.
pub(crate) fn battery_in(row: Rect) -> Rect {
    Rect {
        x: row.x + row.width - glass::ROW_INSET - measures::LIST_BATTERY_SIDE,
        y: row.y + (row.height - measures::LIST_BATTERY_SIDE) / 2.0,
        width: measures::LIST_BATTERY_SIDE,
        height: measures::LIST_BATTERY_SIDE,
    }
}
