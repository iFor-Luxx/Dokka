//! Casilla propia de cada pieza del Centro de control en la rejilla.
//!
//! Cada pieza visible tiene su esquina superior izquierda `(col, row)`;
//! `col` va de 0 a 4 menos el ancho de la pieza. Los huecos horizontales
//! se permiten: una fila sin piezas visibles se colapsa al dibujar.

use super::control_item::{ControlItem, HiddenControls};

/// Esquina superior izquierda de una pieza en la rejilla de 4 columnas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ControlCell {
    pub col: u8,
    pub row: u8,
}

/// Casilla de cada una de las 13 piezas (índice = pieza como número).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ControlCells([ControlCell; 13]);

impl Default for ControlCells {
    fn default() -> Self {
        // Flujo de fábrica: cada pieza en la primera casilla libre donde
        // quepa, por filas de arriba a abajo y de izquierda a derecha.
        let mut cells = Self([ControlCell { col: 0, row: 0 }; 13]);
        let mut placed: Vec<(ControlCell, (u8, u8))> = Vec::with_capacity(13);
        for item in ControlItem::FACTORY_ORDER {
            let span = item.span();
            let max_col = 4u8.saturating_sub(span.0);
            let at = (0..=64u8)
                .flat_map(|row| (0..=max_col).map(move |col| ControlCell { col, row }))
                .find(|candidate| {
                    !placed
                        .iter()
                        .any(|other| overlaps((*candidate, span), *other))
                })
                .unwrap_or_default();
            cells.0[item as usize] = at;
            placed.push((at, span));
        }
        cells
    }
}

impl ControlCells {
    /// Casilla guardada de esta pieza.
    pub fn cell(self, item: ControlItem) -> ControlCell {
        self.0[item as usize]
    }

    /// Fija la casilla guardada de esta pieza.
    pub fn set(&mut self, item: ControlItem, cell: ControlCell) {
        self.0[item as usize] = cell;
    }

    /// Copia con las visibles en casillas sin solape: se ordenan por
    /// (fila, columna, índice de fábrica) y cada una baja filas hasta no
    /// solapar con las ya colocadas; `first` va la primera si se pide.
    /// Las ocultas quedan como estaban.
    pub fn resolved(self, hidden: HiddenControls, first: Option<ControlItem>) -> Self {
        let mut ordered: Vec<(ControlItem, u8, u8, usize)> = Vec::with_capacity(13);
        for (factory_index, item) in ControlItem::FACTORY_ORDER.into_iter().enumerate() {
            if hidden.contains(item) {
                continue;
            }
            let cell = self.0[item as usize];
            ordered.push((item, cell.row, cell.col, factory_index));
        }
        ordered.sort_by_key(|entry| (entry.1, entry.2, entry.3));
        if let Some(leading) = first
            && let Some(at) = ordered.iter().position(|entry| entry.0 == leading)
        {
            let entry = ordered.remove(at);
            ordered.insert(0, entry);
        }
        let mut out = self;
        let mut placed: Vec<(ControlCell, (u8, u8))> = Vec::with_capacity(ordered.len());
        for (item, _, _, _) in ordered {
            let (span_w, _) = item.span();
            let max_col = 4u8.saturating_sub(span_w);
            let mut cell = self.0[item as usize];
            if cell.col > max_col {
                cell.col = max_col;
            }
            loop {
                let mut clash = false;
                for placed_entry in &placed {
                    if overlaps((cell, item.span()), *placed_entry) {
                        clash = true;
                        break;
                    }
                }
                if !clash {
                    break;
                }
                let Some(next) = cell.row.checked_add(1) else {
                    break;
                };
                cell.row = next;
            }
            out.0[item as usize] = cell;
            placed.push((cell, item.span()));
        }
        out.compact(hidden);
        out
    }

    /// `true` si cada pieza visible ya está en la primera casilla donde
    /// cabe: `compact` no movería nada. Misma comprobación que el bucle,
    /// pero sobre una rejilla de ocupación (una cuenta de bits por
    /// candidato) en vez de comparar cada candidato con cada pieza.
    fn is_compact(&self, order: &[(ControlItem, usize)]) -> bool {
        let mut sorted = order.to_vec();
        sorted.sort_by_key(|(item, index)| {
            let cell = self.0[*item as usize];
            (cell.row, cell.col, *index)
        });
        // Casillas ocupadas por las posiciones actuales, 4 columnas.
        let mut taken: Vec<u8> = Vec::new();
        for (item, _) in &sorted {
            paint_cells(&mut taken, self.0[*item as usize], item.span());
        }
        for (item, _) in &sorted {
            let current = self.0[*item as usize];
            let span = item.span();
            // Sus casillas no bloquean: se miran solo las de las demás.
            clear_cells(&mut taken, current, span);
            let max_col = 4u8.saturating_sub(span.0);
            let earlier = (0..=current.row)
                .flat_map(|row| (0..=max_col).map(move |col| ControlCell { col, row }))
                .take_while(|candidate| (candidate.row, candidate.col) < (current.row, current.col))
                .any(|candidate| cells_free(&taken, candidate, span));
            paint_cells(&mut taken, current, span);
            if earlier {
                return false;
            }
        }
        true
    }

    /// Rellena los huecos: cada pieza visible, en orden de lectura, salta a
    /// la primera casilla (de arriba a abajo y de izquierda a derecha) donde
    /// quepa, aunque esté lejos de donde estaba. Se repite hasta que nada se
    /// mueve; cada salto es a una casilla anterior, así que termina.
    /// Si ya está compacto, vuelve sin reordenar ni escanear de nuevo.
    fn compact(&mut self, hidden: HiddenControls) {
        let mut order: Vec<(ControlItem, usize)> = Vec::with_capacity(13);
        for (index, item) in ControlItem::FACTORY_ORDER.into_iter().enumerate() {
            if !hidden.contains(item) {
                order.push((item, index));
            }
        }
        if self.is_compact(&order) {
            return;
        }
        loop {
            order.sort_by_key(|(item, index)| {
                let cell = self.0[*item as usize];
                (cell.row, cell.col, *index)
            });
            let mut moved = false;
            for (item, _) in &order {
                let span = item.span();
                let current = self.0[*item as usize];
                let max_col = 4u8.saturating_sub(span.0);
                let earlier = (0..=current.row)
                    .flat_map(|row| (0..=max_col).map(move |col| ControlCell { col, row }))
                    .take_while(|candidate| {
                        (candidate.row, candidate.col) < (current.row, current.col)
                    })
                    .find(|candidate| {
                        !order.iter().any(|(other, _)| {
                            other != item
                                && overlaps(
                                    (*candidate, span),
                                    (self.0[*other as usize], other.span()),
                                )
                        })
                    });
                if let Some(next) = earlier {
                    self.0[*item as usize] = next;
                    moved = true;
                }
            }
            if !moved {
                break;
            }
        }
    }

    /// Mueve esta pieza a `(col, row)` y aparta las solapadas hacia abajo
    /// (una fila cada vez); la arrastrada nunca se mueve al resolver.
    pub fn place(&mut self, item: ControlItem, col: u8, row: u8, hidden: HiddenControls) {
        let (span_w, _) = item.span();
        let max_col = 4u8.saturating_sub(span_w);
        let clipped = col.min(max_col);
        self.0[item as usize] = ControlCell { col: clipped, row };
        *self = self.resolved(hidden, Some(item));
    }

    /// Coloca esta pieza en la primera casilla libre donde quepa (por
    /// filas, de izquierda a derecha), sin mover las demás.
    pub fn auto_place(&mut self, item: ControlItem, hidden: HiddenControls) {
        let (span_w, _) = item.span();
        let max_col = 4u8.saturating_sub(span_w);
        let base = self.resolved(hidden, None);
        let mut others: Vec<(ControlCell, (u8, u8))> = Vec::with_capacity(12);
        for other in ControlItem::FACTORY_ORDER {
            if other == item || hidden.contains(other) {
                continue;
            }
            others.push((base.0[other as usize], other.span()));
        }
        for row in 0..=u8::MAX {
            for col in 0..=max_col {
                let candidate = ControlCell { col, row };
                let mut clash = false;
                for placed_entry in &others {
                    if overlaps((candidate, item.span()), *placed_entry) {
                        clash = true;
                        break;
                    }
                }
                if !clash {
                    self.0[item as usize] = candidate;
                    return;
                }
            }
        }
    }
}

/// `true` si dos rectángulos de casillas se solapan.
fn overlaps(first: (ControlCell, (u8, u8)), second: (ControlCell, (u8, u8))) -> bool {
    let (a_cell, (a_w, a_h)) = first;
    let (b_cell, (b_w, b_h)) = second;
    a_cell.col < b_cell.col.saturating_add(b_w)
        && b_cell.col < a_cell.col.saturating_add(a_w)
        && a_cell.row < b_cell.row.saturating_add(b_h)
        && b_cell.row < a_cell.row.saturating_add(a_h)
}

/// Marca las casillas de esta pieza en la rejilla de ocupación.
/// Las columnas fuera de la rejilla (sin recortar) se ignoran: entonces
/// la comprobación sale por el camino lento, sin cambiar el resultado.
fn paint_cells(taken: &mut Vec<u8>, cell: ControlCell, span: (u8, u8)) {
    let need = cell.row.saturating_add(span.1) as usize;
    if taken.len() < need {
        taken.resize(need, 0);
    }
    for delta in 0..span.1 {
        let row = cell.row.saturating_add(delta) as usize;
        for dcol in 0..span.0 {
            let bit = cell.col.saturating_add(dcol);
            if bit < 8 {
                taken[row] |= 1 << bit;
            }
        }
    }
}

/// Libera las casillas de esta pieza en la rejilla de ocupación.
fn clear_cells(taken: &mut [u8], cell: ControlCell, span: (u8, u8)) {
    for delta in 0..span.1 {
        let row = cell.row.saturating_add(delta) as usize;
        let Some(slot) = taken.get_mut(row) else {
            continue;
        };
        for dcol in 0..span.0 {
            let bit = cell.col.saturating_add(dcol);
            if bit < 8 {
                *slot &= !(1 << bit);
            }
        }
    }
}

/// `true` si ninguna casilla de este hueco está ocupada.
fn cells_free(taken: &[u8], cell: ControlCell, span: (u8, u8)) -> bool {
    for delta in 0..span.1 {
        let row = cell.row.saturating_add(delta) as usize;
        let occupied = taken.get(row).copied().unwrap_or(0);
        for dcol in 0..span.0 {
            let bit = cell.col.saturating_add(dcol);
            if bit >= 8 || (occupied & (1 << bit)) != 0 {
                return false;
            }
        }
    }
    true
}
