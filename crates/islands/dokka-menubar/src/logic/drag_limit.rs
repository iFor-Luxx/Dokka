//! Tope del arrastre de piezas del Centro de control.
//!
//! La pieza se dibuja en `cursor - offset`: limitar solo el cursor a la caja
//! dejaba la pieza fuera en los bordes y se recortaba. Aquí se mueve el
//! cursor lo justo para que la pieza entera quede dentro de la caja.

use dokka_scene::Rect;
use dokka_theme::{control_center as measures, menubar as bar};

/// Mueve el cursor lo justo para que la pieza agarrada (esquina en
/// `cursor - offset`, tamaño ya con la escala de levantada) quede entera
/// dentro de la caja, con aire para su sombra levantada. Tope a izquierda,
/// derecha y abajo; arriba no hay problema porque la caja empieza bajo la
/// barra. Sin caja válida mantiene el tope anterior; sin tamaño de pieza
/// limita el cursor como antes; si la caja es más pequeña que la pieza con
/// su aire, deja ese eje como está. Nunca falla.
pub(crate) fn limit_reorder_cursor(
    cursor: (f32, f32),
    offset: Option<(f32, f32)>,
    size: Option<(f32, f32)>,
    area: Option<Rect>,
    bar_width: f32,
    panel_bottom: f32,
) -> (f32, f32) {
    let Some(area) = area else {
        return (
            clamp_or(cursor.0, 0.0, bar_width),
            clamp_or(cursor.1, bar::HEIGHT, panel_bottom),
        );
    };
    let (Some(offset), Some((width, height))) = (offset, size) else {
        return (
            clamp_or(cursor.0, area.x, area.x + area.width),
            clamp_or(cursor.1, area.y, area.y + area.height),
        );
    };
    if !cursor.0.is_finite()
        || !cursor.1.is_finite()
        || !offset.0.is_finite()
        || !offset.1.is_finite()
        || !width.is_finite()
        || !height.is_finite()
        || width <= 0.0
        || height <= 0.0
        || !area.x.is_finite()
        || !area.y.is_finite()
        || !area.width.is_finite()
        || !area.height.is_finite()
    {
        return cursor;
    }
    let side_air = measures::LIFT_SHADOW_BLUR;
    let bottom_air = measures::LIFT_SHADOW_BLUR + measures::LIFT_SHADOW_OFFSET_Y;
    let x = if width + side_air * 2.0 <= area.width {
        clamp_or(
            cursor.0,
            area.x + side_air + offset.0,
            area.x + area.width - side_air - (width - offset.0),
        )
    } else {
        cursor.0
    };
    let y = if height + bottom_air <= area.height {
        let max_y = area.y + area.height - bottom_air - (height - offset.1);
        if max_y.is_finite() {
            cursor.1.min(max_y)
        } else {
            cursor.1
        }
    } else {
        cursor.1
    };
    (x, y)
}

/// Como `clamp`, pero devuelve el valor tal cual si algún tope no vale.
fn clamp_or(value: f32, min: f32, max: f32) -> f32 {
    if !value.is_finite() || !min.is_finite() || !max.is_finite() || min > max {
        return value;
    }
    value.clamp(min, max)
}
