//! Dónde cae cada control visible, única fuente para tamaño, dibujo,
//! golpe y arrastre.
//!
//! Rejilla de cuatro columnas con casilla propia por pieza: cada una trae
//! su esquina superior izquierda y los huecos horizontales se permiten. Una
//! fila sin piezas visibles se colapsa; en modo editar hay una fila vacía
//! de más al final. Anchos por alto en celdas: Red y Preferencias 2x1,
//! Música 2x2, Pantalla y Sonido 4x1, el resto 1x1. Una fila con deslizador
//! mide su alto; las demás, `CELL`. Hueco `GAP` y aire `PADDING` como
//! siempre. Con nada oculto cada pieza cae donde caía.

use dokka_model::{ControlCells, ControlItem, HiddenControls};
use dokka_scene::Rect;
use dokka_theme::control_center as measures;

use super::props::ControlMotionRects;

pub(crate) use super::piece_rects::{
    capsule_circle, capsule_text_x, music_art, music_button, slider_area, sound_left_icon,
    sound_mute_box, sound_mute_icon,
};

/// Ancho por alto en celdas de cada control.
pub(crate) fn cell_span(item: ControlItem) -> (usize, usize) {
    let (span_w, span_h) = item.span();
    (span_w as usize, span_h as usize)
}

/// Alto en píxeles de una fila con deslizador a todo lo ancho.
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
    rects: [Option<Rect>; 13],
    height: f32,
    used_rows: Vec<u8>,
    rows_top: Vec<f32>,
    row_heights: Vec<f32>,
}

impl ControlLayout {
    /// Rectángulo de este control, o nada si está oculto (o sin DDC).
    pub(crate) fn rect(&self, item: ControlItem) -> Option<Rect> {
        self.rects[item as usize]
    }

    /// Copia sin esta pieza: para dibujarla aparte, encima de las demás.
    pub(crate) fn without(&self, item: ControlItem) -> ControlLayout {
        let mut rects = self.rects;
        rects[item as usize] = None;
        let (used_rows, rows_top, row_heights) = (
            self.used_rows.clone(),
            self.rows_top.clone(),
            self.row_heights.clone(),
        );
        ControlLayout {
            rects,
            height: self.height,
            used_rows,
            rows_top,
            row_heights,
        }
    }

    /// Copia solo con esta pieza: para dibujar la levantada al final.
    pub(crate) fn only(&self, item: ControlItem) -> ControlLayout {
        let mut rects: [Option<Rect>; 13] = [None; 13];
        rects[item as usize] = self.rects[item as usize];
        let (used_rows, rows_top, row_heights) = (
            self.used_rows.clone(),
            self.rows_top.clone(),
            self.row_heights.clone(),
        );
        ControlLayout {
            rects,
            height: self.height,
            used_rows,
            rows_top,
            row_heights,
        }
    }

    /// Alto total con el aire exterior.
    pub(crate) fn height(&self) -> f32 {
        self.height
    }

    /// Filas de casillas ocupadas por alguna pieza visible, ordenadas.
    pub(crate) fn used_rows(&self) -> &[u8] {
        &self.used_rows
    }

    /// Banda (arriba, alto) de cada fila mostrada, incluida la vacía extra.
    pub(crate) fn row_bands(&self) -> Vec<(f32, f32)> {
        self.rows_top
            .iter()
            .copied()
            .zip(self.row_heights.iter().copied())
            .collect()
    }
}

/// Reparte los controles visibles sobre la rejilla de cuatro columnas con
/// sus casillas propias: las filas sin piezas visibles se colapsan y en
/// modo editar hay una fila vacía de más al final.
pub(crate) fn arrange(
    bounds: Rect,
    cells: ControlCells,
    hidden: HiddenControls,
    with_brightness: bool,
    editing: bool,
) -> ControlLayout {
    // Todas las decisiones usan el conjunto ya efectivo (sin Pantalla si
    // no hay brillo); así no se repite la condición en cada paso.
    let effective = hidden.with_brightness_unavailable(with_brightness);
    let cells = cells.resolved(effective, None);
    let mut visible = Vec::with_capacity(13);
    for item in ControlItem::FACTORY_ORDER {
        if !effective.contains(item) {
            visible.push(item);
        }
    }
    // Filas de casillas cubiertas por alguna pieza visible, sin repetir.
    let mut used_rows: Vec<u8> = Vec::new();
    for item in &visible {
        let cell = cells.cell(*item);
        let (_, span_h) = cell_span(*item);
        for delta in 0..span_h {
            let row = cell.row.saturating_add(delta as u8);
            if !used_rows.contains(&row) {
                used_rows.push(row);
            }
        }
    }
    used_rows.sort_unstable();
    let mut row_heights: Vec<f32> = vec![measures::CELL; used_rows.len()];
    for item in &visible {
        if let Some(height) = slider_height(*item) {
            let row = cells.cell(*item).row;
            if let Some(display) = used_rows.iter().position(|used| *used == row)
                && let Some(slot) = row_heights.get_mut(display)
            {
                *slot = height;
            }
        }
    }
    if editing {
        row_heights.push(measures::CELL);
    }
    let mut rows_top = Vec::with_capacity(row_heights.len());
    let mut cursor = bounds.y + measures::PADDING;
    for height in &row_heights {
        rows_top.push(cursor);
        cursor += *height + measures::GAP;
    }
    let height = if row_heights.is_empty() {
        measures::PADDING * 2.0
    } else {
        cursor - measures::GAP + measures::PADDING - bounds.y
    };
    let mut rects: [Option<Rect>; 13] = [None; 13];
    for item in visible {
        let cell = cells.cell(item);
        let Some(display) = used_rows.iter().position(|used| *used == cell.row) else {
            continue;
        };
        let Some(top) = rows_top.get(display).copied() else {
            continue;
        };
        let (span_w, span_h) = cell_span(item);
        let width = span_w as f32 * measures::CELL + (span_w as f32 - 1.0) * measures::GAP;
        let item_height = slider_height(item)
            .unwrap_or(span_h as f32 * measures::CELL + (span_h as f32 - 1.0) * measures::GAP);
        rects[item as usize] = Some(Rect {
            x: bounds.x + measures::PADDING + cell.col as f32 * (measures::CELL + measures::GAP),
            y: top,
            width,
            height: item_height,
        });
    }
    ControlLayout {
        rects,
        height,
        used_rows,
        rows_top,
        row_heights,
    }
}

/// Reparte los controles visibles sobre la rejilla con sus casillas.
pub(crate) fn arrange_moving(
    bounds: Rect,
    cells: ControlCells,
    hidden: HiddenControls,
    with_brightness: bool,
    editing: bool,
    motion: ControlMotionRects,
) -> ControlLayout {
    let base = arrange(bounds, cells, hidden, with_brightness, editing);
    let mut rects: [Option<Rect>; 13] = [None; 13];
    for item in ControlItem::FACTORY_ORDER {
        if let Some(local) = motion.get(item) {
            rects[item as usize] = Some(Rect {
                x: local.x + bounds.x,
                y: local.y + bounds.y,
                width: local.width,
                height: local.height,
            });
        } else {
            rects[item as usize] = base.rect(item);
        }
    }
    ControlLayout {
        rects,
        height: base.height(),
        used_rows: base.used_rows.clone(),
        rows_top: base.rows_top.clone(),
        row_heights: base.row_heights.clone(),
    }
}
