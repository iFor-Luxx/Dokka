//! Qué hay bajo el ratón.

use dokka_scene::Rect;

use crate::battery_panel::layout::layout;
use crate::battery_panel::{BatteryHit, BatteryPanelProps};

/// Fila pulsable en ese punto.
pub fn battery_hit(bounds: Rect, x: f32, y: f32, props: &BatteryPanelProps) -> Option<BatteryHit> {
    layout(bounds, props)
        .rows
        .into_iter()
        .find(|(_, r)| x >= r.x && x < r.x + r.width && y >= r.y && y < r.y + r.height)
        .map(|(hit, _)| hit)
}
