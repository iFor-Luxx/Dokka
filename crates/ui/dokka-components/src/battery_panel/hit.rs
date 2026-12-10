//! Qué hay bajo el ratón y cómo se recorre con el teclado.

use dokka_scene::Rect;

use super::layout::layout;
use super::{BatteryHit, BatteryPanelProps};

/// Fila pulsable en ese punto.
pub fn battery_hit(bounds: Rect, x: f32, y: f32, props: &BatteryPanelProps) -> Option<BatteryHit> {
    layout(bounds, props)
        .rows
        .into_iter()
        .find(|(_, r)| x >= r.x && x < r.x + r.width && y >= r.y && y < r.y + r.height)
        .map(|(hit, _)| hit)
}

/// Fila siguiente (`step` 1) o anterior (-1) a la señalada, dando la vuelta.
pub fn battery_next(
    bounds: Rect,
    props: &BatteryPanelProps,
    current: Option<BatteryHit>,
    step: isize,
) -> Option<BatteryHit> {
    let rows = layout(bounds, props).rows;
    let count = rows.len() as isize;
    if count == 0 {
        return None;
    }
    let at = current.and_then(|hit| rows.iter().position(|(other, _)| *other == hit));
    let next = match at {
        Some(at) => (at as isize + step).rem_euclid(count),
        None if step < 0 => count - 1,
        None => 0,
    };
    rows.get(next as usize).map(|(hit, _)| *hit)
}
