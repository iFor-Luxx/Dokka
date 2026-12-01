//! Qué pieza del Centro de control hay bajo un punto, con la misma
//! geometría del reparto que dibujo y golpe.

use dokka_model::ControlItem;
use dokka_scene::Rect;

use super::layout::arrange;
use super::props::ControlCenterProps;

/// Pieza visible bajo el punto, si cae en su rectángulo real.
/// Misma rejilla que `control_center_hit`: lo oculto y la Pantalla sin DDC
/// no responden.
pub fn control_item_at(
    bounds: Rect,
    props: &ControlCenterProps,
    x: f32,
    y: f32,
) -> Option<ControlItem> {
    let layout = arrange(bounds, &props.arrangement, props.brightness.is_some());
    props
        .arrangement
        .visible()
        .find(|item| layout.rect(*item).is_some_and(|slot| contains(slot, x, y)))
}

fn contains(area: Rect, x: f32, y: f32) -> bool {
    x >= area.x && x < area.x + area.width && y >= area.y && y < area.y + area.height
}
