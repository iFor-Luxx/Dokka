//! Destinos de la rejilla en coordenadas locales y vecina bajo el cursor.
//!
//! La isla decide a dónde va cada pieza con `arrange` sobre un panel en el
//! origen; el componente solo traduce esa rejilla a rectángulos locales y
//! dice sobre qué vecina cae el centro de la pieza agarrada.

use dokka_model::{ControlItem, ControlOrder, HiddenControls};
use dokka_scene::Rect;
use dokka_theme::control_center as measures;

use super::layout::arrange;
use super::props::ControlMotionRects;

/// Destino local de cada pieza visible (origen en la esquina del panel).
pub fn control_center_targets(
    order: ControlOrder,
    hidden: HiddenControls,
    with_brightness: bool,
) -> ControlMotionRects {
    let dummy = Rect {
        x: 0.0,
        y: 0.0,
        width: measures::WIDTH,
        height: 0.0,
    };
    let layout = arrange(dummy, order, hidden, with_brightness);
    let mut rects: [Option<Rect>; 13] = [None; 13];
    for item in ControlItem::FACTORY_ORDER {
        rects[item as usize] = layout.rect(item);
    }
    ControlMotionRects::new(rects)
}

/// Vecina visible distinta de la arrastrada cuya caja de destino, encogida
/// `SWAP_INNER_FRACTION` a cada lado, contiene `center` (en locales).
/// `None` si el centro no cae en la mitad central de ninguna vecina.
pub fn control_center_swap_target(
    order: ControlOrder,
    hidden: HiddenControls,
    with_brightness: bool,
    dragged: ControlItem,
    center: (f32, f32),
) -> Option<ControlItem> {
    let targets = control_center_targets(order, hidden, with_brightness);
    for item in order.items() {
        if item == dragged {
            continue;
        }
        let Some(slot) = targets.get(item) else {
            continue;
        };
        let margin_x = slot.width * measures::SWAP_INNER_FRACTION;
        let margin_y = slot.height * measures::SWAP_INNER_FRACTION;
        let (cx, cy) = center;
        if cx >= slot.x + margin_x
            && cx < slot.x + slot.width - margin_x
            && cy >= slot.y + margin_y
            && cy < slot.y + slot.height - margin_y
        {
            return Some(item);
        }
    }
    None
}
