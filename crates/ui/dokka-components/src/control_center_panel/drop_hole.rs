//! Hueco punteado en el destino del arrastre: relleno suave más puntos
//! claros por el borde, del tamaño de la pieza en el destino y con el radio
//! de su zona.

use dokka_model::ControlItem;
use dokka_scene::{Color, Dot, Rect};
use dokka_theme::{Theme, control_center as measures, tray_glass as glass};

use super::paint::{Pieces, clip, flat};

/// Hueco del tamaño de la pieza en el destino: relleno suave más puntos
/// claros por el borde, con el radio de su zona.
pub(crate) fn add_drop_hole(
    pieces: &mut Pieces,
    theme: &Theme,
    item: ControlItem,
    hole: Rect,
) {
    let radius = hole_radius(item, hole);
    pieces
        .flats
        .push(flat(hole, radius, theme.tray.drop_fill));
    pieces
        .dots
        .extend(hole_dots(hole, radius, theme.tray.drop_border));
}

/// La zona dibuja la pieza igual que en su sitio; el hueco imita su radio.
fn hole_radius(item: ControlItem, hole: Rect) -> f32 {
    let radius = match item {
        ControlItem::Network | ControlItem::Settings => hole.height / 2.0,
        ControlItem::Music | ControlItem::Brightness | ControlItem::Sound => glass::TILE_RADIUS,
        _ => hole.width / 2.0,
    };
    clip(radius, hole)
}

/// Puntos claros repartidos por el borde redondeado, a paso fijo.
fn hole_dots(hole: Rect, radius: f32, color: Color) -> Vec<Dot> {
    use std::f32::consts::PI;

    let radius = radius.min(hole.width / 2.0).min(hole.height / 2.0).max(0.0);
    let across = (hole.width - 2.0 * radius).max(0.0);
    let down = (hole.height - 2.0 * radius).max(0.0);
    let bend = PI * radius / 2.0;
    let perimeter = 2.0 * across + 2.0 * down + 4.0 * bend;
    let count = (perimeter / measures::DROP_DOT_STEP).floor() as usize;
    if count == 0 {
        return Vec::new();
    }
    let diameter = measures::DROP_DOT_DIAMETER;
    let mut dots = Vec::with_capacity(count);
    for index in 0..count {
        let step = perimeter * index as f32 / count as f32;
        let (x, y) = point_at(hole, radius, across, down, bend, step);
        dots.push(Dot {
            x: x - diameter / 2.0,
            y: y - diameter / 2.0,
            diameter,
            color,
        });
    }
    dots
}

/// Punto del borde a esta distancia del inicio (arriba a la izquierda,
/// en el sentido del reloj): rectas y esquinas por arcos.
fn point_at(
    hole: Rect,
    radius: f32,
    across: f32,
    down: f32,
    bend: f32,
    mut distance: f32,
) -> (f32, f32) {
    use std::f32::consts::PI;

    let left = hole.x;
    let right = hole.x + hole.width;
    let top = hole.y;
    let bottom = hole.y + hole.height;
    if distance < across {
        return (left + radius + distance, top);
    }
    distance -= across;
    if distance < bend {
        return arc(
            right - radius,
            top + radius,
            radius,
            -PI / 2.0 + distance / radius.max(1.0),
        );
    }
    distance -= bend;
    if distance < down {
        return (right, top + radius + distance);
    }
    distance -= down;
    if distance < bend {
        return arc(
            right - radius,
            bottom - radius,
            radius,
            distance / radius.max(1.0),
        );
    }
    distance -= bend;
    if distance < across {
        return (right - radius - distance, bottom);
    }
    distance -= across;
    if distance < bend {
        return arc(
            left + radius,
            bottom - radius,
            radius,
            PI / 2.0 + distance / radius.max(1.0),
        );
    }
    distance -= bend;
    if distance < down {
        return (left, bottom - radius - distance);
    }
    distance -= down;
    arc(
        left + radius,
        top + radius,
        radius,
        PI + distance / radius.max(1.0),
    )
}

/// Punto del arco de esquina en este ángulo, desde el eje horizontal.
fn arc(center_x: f32, center_y: f32, radius: f32, angle: f32) -> (f32, f32) {
    (
        center_x + radius * angle.cos(),
        center_y + radius * angle.sin(),
    )
}
