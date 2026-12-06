//! Casillas del Centro de control en `preferences.txt`.
//!
//! Clave `menubar.control_cells`: piezas como `nombre:col:fila` separadas
//! por comas, una por cada una de las 13 piezas. Lo desconocido se ignora
//! y vacío es el flujo de fábrica; lo que falte queda de fábrica.

use dokka_model::{ControlCells, ControlItem};

/// Casillas leídas de `menubar.control_cells`: se parte del flujo de
/// fábrica y cada trozo válido (`nombre:col:fila` con nombre conocido,
/// `col + ancho <= 4` y `fila <= 60`) sobrescribe esa pieza.
pub(crate) fn parse_control_cells(value: &str) -> ControlCells {
    let mut cells = ControlCells::default();
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return cells;
    }
    for part in trimmed.split(',') {
        let piece = part.trim();
        if piece.is_empty() {
            continue;
        }
        let mut chunks = piece.split(':');
        let (Some(name), Some(col_text), Some(row_text)) =
            (chunks.next(), chunks.next(), chunks.next())
        else {
            continue;
        };
        if chunks.next().is_some() {
            continue;
        }
        let Some(item) = ControlItem::from_name(name.trim()) else {
            continue;
        };
        let (Some(col), Some(row)) = (
            col_text.trim().parse::<u8>().ok(),
            row_text.trim().parse::<u8>().ok(),
        ) else {
            continue;
        };
        let (span_w, _) = item.span();
        if col.saturating_add(span_w) > 4 || row > 60 {
            continue;
        }
        cells.set(item, dokka_model::ControlCell { col, row });
    }
    cells
}

/// Casillas para escribir: trece piezas `nombre:col:fila` en orden de fábrica.
pub(crate) fn format_control_cells(cells: ControlCells) -> String {
    ControlItem::FACTORY_ORDER
        .into_iter()
        .map(|item| {
            let cell = cells.cell(item);
            format!("{}:{}:{}", item.name(), cell.col, cell.row)
        })
        .collect::<Vec<_>>()
        .join(",")
}
