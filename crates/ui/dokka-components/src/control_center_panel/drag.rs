//! De dónde a dónde cae una pieza arrastrada: geometría pura, sin eventos.
//!
//! La isla une el gesto con este criterio y el dibujo; aquí solo se calcula
//! el destino sobre la rejilla del acomodo.

use dokka_model::{ControlArrangement, ControlItem};
use dokka_scene::Rect;

use super::layout::arrange_ordered;

/// Pieza en vuelo, con el cursor relativo al panel en lógicas.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ControlDrag {
    pub item: ControlItem,
    pub x: f32,
    pub y: f32,
}

/// Orden visible sin la pieza arrastrada: su hueco actual no cuenta para el
/// destino. La Pantalla sin DDC la filtra el reparto.
pub(crate) fn order_without(
    arrangement: &ControlArrangement,
    drag_item: ControlItem,
) -> Vec<ControlItem> {
    arrangement
        .visible()
        .filter(|item| *item != drag_item)
        .collect()
}

/// Orden con la pieza movida a su destino (`None` = al final).
pub(crate) fn moved_order(
    arrangement: &ControlArrangement,
    drag_item: ControlItem,
    target: Option<ControlItem>,
) -> Vec<ControlItem> {
    let mut order = order_without(arrangement, drag_item);
    match target {
        Some(before) => {
            let at = order
                .iter()
                .position(|item| *item == before)
                .unwrap_or(order.len());
            order.insert(at, drag_item);
        }
        None => order.push(drag_item),
    }
    order
}

/// Ante qué pieza visible caería la arrastrada (`Some(pieza)` es insertar
/// antes de ella; `None` es al final).
///
/// Criterio, sobre la rejilla sin la pieza arrastrada y con los tamaños
/// actuales del acomodo:
/// - si el cursor está sobre una pieza, mitad izquierda/superior es antes de
///   ella y mitad derecha/inferior es antes de la siguiente en el orden (el
///   eje es el lado largo: corte vertical si es más ancha que alta y
///   horizontal si no);
/// - si no está sobre ninguna, la más cercana por distancia al rectángulo
///   (en empate, la primera en el orden) con la misma regla de mitades desde
///   su centro;
/// - "antes de la siguiente" de la última pieza es el final (`None`).
/// Sin piezas donde caer (rejilla vacía) devuelve `None`.
/// Vale también para entrar desde la galería: lo quitado no está en la
/// rejilla y el destino se calcula igual.
pub fn drop_target(
    bounds: Rect,
    arrangement: &ControlArrangement,
    with_brightness: bool,
    drag_item: ControlItem,
    x: f32,
    y: f32,
) -> Option<ControlItem> {
    let order = order_without(arrangement, drag_item);
    let layout = arrange_ordered(bounds, &order, arrangement, with_brightness);
    for item in &order {
        let Some(slot) = layout.rect(*item) else {
            continue;
        };
        if contains(slot, x, y) {
            return Some(insert_before(&order, *item, slot, x, y));
        }
    }
    let mut best: Option<(ControlItem, Rect, f32)> = None;
    for item in &order {
        let Some(slot) = layout.rect(*item) else {
            continue;
        };
        let distance = distance_to_rect(slot, x, y);
        let closer = match best {
            Some((_, _, current)) => distance < current,
            None => true,
        };
        if closer {
            best = Some((*item, slot, distance));
        }
    }
    let (item, slot, _) = best?;
    Some(insert_before(&order, item, slot, x, y))
}

/// `Some(pieza)` si el punto cae en su mitad de antes, o antes de la
/// siguiente en el orden (`None` si es la última, es decir, al final).
fn insert_before(
    order: &[ControlItem],
    item: ControlItem,
    slot: Rect,
    x: f32,
    y: f32,
) -> Option<ControlItem> {
    let past_half = if slot.width >= slot.height {
        x >= slot.x + slot.width / 2.0
    } else {
        y >= slot.y + slot.height / 2.0
    };
    if !past_half {
        return Some(item);
    }
    let at = order.iter().position(|entry| *entry == item)?;
    order.get(at + 1).copied()
}

fn contains(area: Rect, x: f32, y: f32) -> bool {
    x >= area.x && x < area.x + area.width && y >= area.y && y < area.y + area.height
}

/// Distancia del punto al rectángulo (cero si cae dentro).
fn distance_to_rect(area: Rect, x: f32, y: f32) -> f32 {
    let side = |point: f32, start: f32, size: f32| {
        if point < start {
            start - point
        } else if point > start + size {
            point - (start + size)
        } else {
            0.0
        }
    };
    let horizontal = side(x, area.x, area.width);
    let vertical = side(y, area.y, area.height);
    (horizontal * horizontal + vertical * vertical).sqrt()
}
