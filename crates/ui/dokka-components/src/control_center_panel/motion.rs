//! Adónde debe llegar cada pieza y cómo se dibuja mientras se mueve.
//!
//! La isla guarda dónde está dibujada cada pieza y la acerca poco a poco a
//! su sitio final (`control_target_rects`); el panel dibuja con esas
//! posiciones (`ControlCenterProps.motion`). El golpe usa siempre el reparto
//! final: lo que se ve va un instante detrás.

use dokka_model::{ControlArrangement, ControlItem};
use dokka_scene::Rect;

use super::ControlCenterProps;
use super::drag::ControlDrag;
use super::drag_view::plan_drag;
use super::layout::{ControlLayout, arrange};

/// Rectángulo de cada pieza, en el orden de `ControlItem`.
pub type ControlRects = [Option<Rect>; ControlItem::COUNT];

/// Sitio final de cada pieza con lo que hay ahora: con una pieza en vuelo,
/// el reparto con ella ya en su destino (ahí queda el hueco).
pub fn control_target_rects(
    bounds: Rect,
    arrangement: &ControlArrangement,
    with_brightness: bool,
    drag: Option<&ControlDrag>,
) -> ControlRects {
    match drag {
        Some(drag) => {
            // Todas se reacomodan alrededor del hueco: el reparto con la pieza
            // ya en su destino.
            plan_drag(bounds, arrangement, with_brightness, drag)
                .moved
                .rects()
        }
        None => arrange(bounds, arrangement, with_brightness).rects(),
    }
}

/// El reparto con las posiciones del movimiento, si las hay.
pub(crate) fn with_motion(layout: ControlLayout, props: &ControlCenterProps) -> ControlLayout {
    match &props.motion {
        Some(shown) => layout.with_rects(shown),
        None => layout,
    }
}
