//! Pieza arrastrada "levantada": se dibuja como en su sitio pero centrada en
//! el cursor, algo mayor y encima de todo, sin botón "−".
//!
//! La escena no admite rotación (el `Overlay` solo escala el panel entero),
//! así que lo levantado se nota por la escala (`DRAG_LIFT_SCALE`) y la
//! sombra marcada del `Overlay`.

use dokka_model::{ControlArrangement, ControlItem};
use dokka_scene::Rect;
use dokka_theme::{Theme, control_center as measures};

use super::ControlCenterProps;
use super::brightness::add_brightness;
use super::capsules::add_capsules;
use super::circles::add_circles;
use super::drag::ControlDrag;
use super::icons::ControlCenterIcons;
use super::layout::{arrange_ordered, item_size};
use super::music::add_music;
use super::paint::Pieces;
use super::slider::add_slider;
use super::toggles::add_toggles;

/// Suma la pieza en vuelo al final de todo: misma zona que en su sitio, con
/// su tamaño actual, crecida sobre el cursor.
pub(crate) fn add_lifted_piece(
    pieces: &mut Pieces,
    theme: &Theme,
    bounds: Rect,
    icons: &ControlCenterIcons,
    props: &ControlCenterProps,
    arrangement: &ControlArrangement,
    drag: &ControlDrag,
) {
    let with_brightness = props.brightness.is_some();
    let size = item_size(drag.item, arrangement);
    if size.width <= 0.0 || size.height <= 0.0 {
        return;
    }
    // La ventana del centro termina en el panel: si la pieza se saliera, saldría
    // cortada. Su centro se queda donde cabe entera (el destino del soltar sale
    // del cursor real, no de este dibujo).
    let half_w = size.width * measures::DRAG_LIFT_SCALE / 2.0;
    let half_h = size.height * measures::DRAG_LIFT_SCALE / 2.0;
    let drag = &ControlDrag {
        item: drag.item,
        x: drag.x.clamp(
            bounds.x + half_w,
            (bounds.x + bounds.width - half_w).max(bounds.x + half_w),
        ),
        y: drag.y.clamp(
            bounds.y + half_h,
            (bounds.y + bounds.height - half_h).max(bounds.y + half_h),
        ),
    };
    let dummy = Rect {
        x: drag.x - size.width / 2.0 - measures::PADDING,
        y: drag.y - size.height / 2.0 - measures::PADDING,
        width: 0.0,
        height: 0.0,
    };
    let single = arrange_ordered(dummy, &[drag.item], arrangement, with_brightness);
    if single.rect(drag.item).is_none() {
        return;
    }
    let mut lifted = Pieces::new();
    match drag.item {
        ControlItem::Network | ControlItem::Settings => {
            add_capsules(&mut lifted, theme, &single, props, icons);
        }
        ControlItem::Music => add_music(&mut lifted, theme, &single, props, icons),
        ControlItem::Brightness => {
            add_brightness(&mut lifted, theme, &single, props, icons);
        }
        ControlItem::Sound => add_slider(&mut lifted, theme, &single, props, icons),
        _ if drag.item.is_extra() => {
            add_toggles(&mut lifted, theme, &single, props, icons);
        }
        _ => add_circles(&mut lifted, theme, &single, props, icons),
    }
    lift_about(&mut lifted, drag.x, drag.y, measures::DRAG_LIFT_SCALE);
    pieces.tiles.append(&mut lifted.tiles);
    pieces.flats.append(&mut lifted.flats);
    pieces.texts.append(&mut lifted.texts);
    pieces.icons.append(&mut lifted.icons);
}

/// Crece el dibujo sobre el cursor: rectángulos, radios, textos e iconos.
fn lift_about(lifted: &mut Pieces, center_x: f32, center_y: f32, scale: f32) {
    let place = |x: f32, y: f32| {
        (
            center_x + (x - center_x) * scale,
            center_y + (y - center_y) * scale,
        )
    };
    for tile in &mut lifted.tiles {
        let (x, y) = place(tile.bounds.x, tile.bounds.y);
        tile.bounds.x = x;
        tile.bounds.y = y;
        tile.bounds.width *= scale;
        tile.bounds.height *= scale;
        tile.corner_radius *= scale;
    }
    for flat in &mut lifted.flats {
        let (x, y) = place(flat.bounds.x, flat.bounds.y);
        flat.bounds.x = x;
        flat.bounds.y = y;
        flat.bounds.width *= scale;
        flat.bounds.height *= scale;
        flat.corner_radius *= scale;
    }
    for text in &mut lifted.texts {
        let (x, center) = place(text.x, text.center_y);
        text.x = x;
        text.center_y = center;
        text.size *= scale;
    }
    for icon in &mut lifted.icons {
        let (x, y) = place(icon.x, icon.y);
        icon.x = x;
        icon.y = y;
        icon.side *= scale;
    }
}
