//! Colocación por flujo en orden de lectura del Centro de control.
//!
//! Reúne la lógica que antes vivía duplicada en `ControlCells`: buscar la
//! primera casilla libre y ordenar la inserción de la pieza arrastrada.

use super::control_cells::{ControlCell, ControlCells};
use super::control_item::{ControlItem, HiddenControls};

/// `true` si dos rectángulos de casillas se solapan.
pub(super) fn overlaps(first: (ControlCell, (u8, u8)), second: (ControlCell, (u8, u8))) -> bool {
    let (a_cell, (a_w, a_h)) = first;
    let (b_cell, (b_w, b_h)) = second;
    a_cell.col < b_cell.col.saturating_add(b_w)
        && b_cell.col < a_cell.col.saturating_add(a_w)
        && a_cell.row < b_cell.row.saturating_add(b_h)
        && b_cell.row < a_cell.row.saturating_add(a_h)
}

/// Primera casilla libre por filas de arriba a abajo y de izquierda a
/// derecha donde quepa este tamaño sin solapar con las ya colocadas.
pub(super) fn first_free_cell(span: (u8, u8), placed: &[(ControlCell, (u8, u8))]) -> ControlCell {
    let max_col = 4u8.saturating_sub(span.0);
    for row in 0..=u8::MAX {
        for col in 0..=max_col {
            let candidate = ControlCell { col, row };
            let mut clash = false;
            for other in placed {
                if overlaps((candidate, span), *other) {
                    clash = true;
                    break;
                }
            }
            if !clash {
                return candidate;
            }
        }
    }
    ControlCell {
        col: 0,
        row: u8::MAX,
    }
}

/// Orden de flujo con la arrastrada insertada en su punto de lectura:
/// las visibles sin ella, ordenadas por (fila, columna, índice de
/// fábrica), con ella en el índice de cuántas quedan estrictamente
/// antes que el destino.
pub(super) fn insertion_order(
    base: &ControlCells,
    item: ControlItem,
    dest: ControlCell,
    hidden: HiddenControls,
) -> Vec<ControlItem> {
    let mut ordered: Vec<(ControlItem, u8, u8, usize)> = Vec::with_capacity(13);
    for (factory_index, other) in ControlItem::FACTORY_ORDER.into_iter().enumerate() {
        if other == item || hidden.contains(other) {
            continue;
        }
        let cell = base.cell(other);
        ordered.push((other, cell.row, cell.col, factory_index));
    }
    ordered.sort_by_key(|entry| (entry.1, entry.2, entry.3));
    // Fluye las demás sin la arrastrada para no contar su hueco: cada una
    // a la primera casilla libre en su orden de lectura actual.
    let mut placed: Vec<(ControlCell, (u8, u8))> = Vec::with_capacity(ordered.len());
    let mut fluid: Vec<(u8, u8)> = Vec::with_capacity(ordered.len());
    for entry in &ordered {
        let span = entry.0.span();
        let at_cell = first_free_cell(span, &placed);
        fluid.push((at_cell.row, at_cell.col));
        placed.push((at_cell, span));
    }
    let at = fluid
        .iter()
        .filter(|entry| (entry.0, entry.1) < (dest.row, dest.col))
        .count();
    let mut order: Vec<ControlItem> = ordered.iter().map(|entry| entry.0).collect();
    if at >= order.len() {
        order.push(item);
    } else {
        order.insert(at, item);
    }
    order
}
