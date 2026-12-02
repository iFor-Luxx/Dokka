//! Dónde cae cada control visible, única fuente para tamaño, dibujo,
//! golpe y arrastre.
//!
//! Rejilla de cuatro columnas: se recorren los controles visibles en el orden
//! elegido y cada uno va al primer hueco libre (por filas, de izquierda a
//! derecha) donde quepa. El ancho por alto en celdas lo da el arreglo
//! (`arrangement.span`); con valores de fábrica cada pieza cae donde caía.
//! Una fila con deslizador mide su alto (68) aunque la pieza sea pequeña;
//! hueco `GAP` y aire `PADDING` como siempre. Sin DDC no hay tarjeta de
//! Pantalla.

use dokka_model::{ControlArrangement, ControlItem};
use dokka_scene::{Rect, Size};
use dokka_theme::control_center as measures;

pub(crate) use super::piece_geometry::*;

/// Alto en píxeles de una fila con deslizador a todo lo ancho.
/// Sigue siendo por pieza (68), aunque su ancho sea pequeño (2x1).
pub(crate) fn slider_height(item: ControlItem) -> Option<f32> {
    match item {
        ControlItem::Brightness => Some(measures::BRIGHTNESS_HEIGHT),
        ControlItem::Sound => Some(measures::SOUND_HEIGHT),
        _ => None,
    }
}

/// Rectángulo de cada control visible y alto total del panel.
#[derive(Debug, Clone)]
pub(crate) struct ControlLayout {
    rects: [Option<Rect>; ControlItem::COUNT],
    height: f32,
}

impl ControlLayout {
    /// Rectángulo de este control, o nada si está oculto (o sin DDC).
    pub(crate) fn rect(&self, item: ControlItem) -> Option<Rect> {
        self.rects[item as usize]
    }

    /// Alto total con el aire exterior.
    pub(crate) fn height(&self) -> f32 {
        self.height
    }

    /// El mismo reparto sin esta pieza (no se dibuja ni responde).
    pub(crate) fn without(&self, item: ControlItem) -> Self {
        let mut rects = self.rects;
        rects[item as usize] = None;
        Self {
            rects,
            height: self.height,
        }
    }

    /// Rectángulo de cada pieza visible, en el orden de `ControlItem`.
    pub(crate) fn rects(&self) -> [Option<Rect>; ControlItem::COUNT] {
        self.rects
    }

    /// Mismo reparto con las posiciones que lleva el movimiento donde la
    /// pieza esté visible; lo demás (alto, ocultas) no cambia.
    pub(crate) fn with_rects(&self, shown: &[Option<Rect>; ControlItem::COUNT]) -> Self {
        let mut rects = self.rects;
        for (slot, moving) in rects.iter_mut().zip(shown) {
            if slot.is_some() && moving.is_some() {
                *slot = *moving;
            }
        }
        Self {
            rects,
            height: self.height,
        }
    }
}

/// Tamaño en píxeles de esta pieza con su tamaño actual: celdas más huecos;
/// las tarjetas anchas a todo lo ancho miden su alto propio.
pub(crate) fn item_size(item: ControlItem, arrangement: &ControlArrangement) -> Size {
    let (span_w, span_h) = arrangement.span(item);
    Size {
        width: span_w as f32 * measures::CELL + (span_w as f32 - 1.0) * measures::GAP,
        height: slider_height(item)
            .unwrap_or(span_h as f32 * measures::CELL + (span_h as f32 - 1.0) * measures::GAP),
    }
}

/// Reparte los controles visibles sobre la rejilla de cuatro columnas.
pub(crate) fn arrange(
    bounds: Rect,
    arrangement: &ControlArrangement,
    with_brightness: bool,
) -> ControlLayout {
    arrange_with(bounds, arrangement, with_brightness)
}

/// Reparte los visibles de este acomodo en su orden elegido, con sus
/// tamaños actuales. Misma rejilla que `arrange`: con tamaños de fábrica
/// cada pieza cae donde caía.
pub(crate) fn arrange_with(
    bounds: Rect,
    arrangement: &ControlArrangement,
    with_brightness: bool,
) -> ControlLayout {
    let order: Vec<ControlItem> = arrangement.visible().collect();
    arrange_ordered(bounds, &order, arrangement, with_brightness)
}

/// Reparte este orden ya elegido con los tamaños del acomodo: sirve para la
/// rejilla sin la pieza arrastrada y para la rejilla con ella ya movida a su
/// destino. La Pantalla sin DDC no ocupa sitio aunque venga en el orden.
pub(crate) fn arrange_ordered(
    bounds: Rect,
    order: &[ControlItem],
    arrangement: &ControlArrangement,
    with_brightness: bool,
) -> ControlLayout {
    let mut placed: Vec<(ControlItem, usize, usize)> = Vec::with_capacity(order.len());
    let mut grid: Vec<[bool; 4]> = Vec::new();
    let mut row_heights: Vec<f32> = Vec::new();
    for item in order {
        if *item == ControlItem::Brightness && !with_brightness {
            continue;
        }
        let (span_w, span_h) = arrangement.span(*item);
        let mut row = 0;
        let (placed_row, placed_column) = loop {
            while grid.len() < row + span_h {
                grid.push([false; 4]);
                row_heights.push(measures::CELL);
            }
            let mut at = None;
            for column in 0..=(4 - span_w) {
                if fits(&grid, row, column, span_w, span_h) {
                    at = Some((row, column));
                    break;
                }
            }
            if let Some(found) = at {
                break found;
            }
            row += 1;
        };
        let (row, column) = (placed_row, placed_column);
        if let Some(height) = slider_height(*item) {
            row_heights[row] = height;
        }
        for delta_row in 0..span_h {
            for delta_column in 0..span_w {
                grid[row + delta_row][column + delta_column] = true;
            }
        }
        placed.push((*item, row, column));
    }
    finish(bounds, &row_heights, &placed, arrangement)
}

/// Altura de cada fila a rectángulos, con el aire exterior.
fn finish(
    bounds: Rect,
    row_heights: &[f32],
    placed: &[(ControlItem, usize, usize)],
    arrangement: &ControlArrangement,
) -> ControlLayout {
    let mut rows_top = Vec::with_capacity(row_heights.len());
    let mut cursor = bounds.y + measures::PADDING;
    for height in row_heights {
        rows_top.push(cursor);
        cursor += height + measures::GAP;
    }
    let height = if row_heights.is_empty() {
        measures::PADDING * 2.0
    } else {
        cursor - measures::GAP + measures::PADDING - bounds.y
    };
    let mut rects: [Option<Rect>; ControlItem::COUNT] = [None; ControlItem::COUNT];
    for (item, row, column) in placed {
        let size = item_size(*item, arrangement);
        rects[*item as usize] = Some(Rect {
            x: bounds.x + measures::PADDING + *column as f32 * (measures::CELL + measures::GAP),
            y: rows_top[*row],
            width: size.width,
            height: size.height,
        });
    }
    ControlLayout { rects, height }
}

/// `true` si el hueco de este tamaño cabe libre aquí (lo que aún no
/// existe cuenta como libre).
fn fits(grid: &[[bool; 4]], row: usize, column: usize, span_w: usize, span_h: usize) -> bool {
    for delta_row in 0..span_h {
        for delta_column in 0..span_w {
            if let Some(occupied) = grid
                .get(row + delta_row)
                .map(|cells| cells[column + delta_column])
                && occupied
            {
                return false;
            }
        }
    }
    true
}
