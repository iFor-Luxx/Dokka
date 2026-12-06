//! Tope del arrastre de piezas del Centro de control.
//!
//! La pieza se dibuja en `cursor - offset`: limitar solo el cursor a una caja
//! dejaba la pieza fuera en los bordes y se recortaba. Aquí se mueve el
//! cursor lo justo para que la pieza entera quede dentro de las zonas.

use dokka_scene::Rect;
use dokka_theme::{control_center as measures, menubar as bar};

/// Mueve el cursor lo justo para que la pieza agarrada (esquina en
/// `cursor - offset`, tamaño ya con la escala de levantada) quede entera
/// dentro de alguna zona, con aire para su sombra levantada. Prueba cada
/// zona con la misma cuenta de antes y devuelve la candidata más cercana al
/// cursor deseado. Zonas más pequeñas que la pieza con su aire se saltan;
/// sin candidata válida deja el cursor como está. Sin valores finitos
/// devuelve el cursor tal cual. Nunca falla.
pub(crate) fn limit_reorder_cursor(
    cursor: (f32, f32),
    offset: Option<(f32, f32)>,
    size: Option<(f32, f32)>,
    areas: &[Rect],
    bar_width: f32,
    panel_bottom: f32,
) -> (f32, f32) {
    if areas.is_empty() {
        return (
            clamp_or(cursor.0, 0.0, bar_width),
            clamp_or(cursor.1, bar::HEIGHT, panel_bottom),
        );
    }
    if !cursor.0.is_finite() || !cursor.1.is_finite() {
        return cursor;
    }
    let (Some(offset), Some((width, height))) = (offset, size) else {
        return nearest_clamped(cursor, areas).unwrap_or(cursor);
    };
    if !offset.0.is_finite()
        || !offset.1.is_finite()
        || !width.is_finite()
        || !height.is_finite()
        || width <= 0.0
        || height <= 0.0
    {
        return cursor;
    }
    let side_air = measures::LIFT_SHADOW_BLUR;
    let bottom_air = measures::LIFT_SHADOW_BLUR + measures::LIFT_SHADOW_OFFSET_Y;
    let mut best: Option<((f32, f32), f32)> = None;
    for area in areas {
        if !area.x.is_finite()
            || !area.y.is_finite()
            || !area.width.is_finite()
            || !area.height.is_finite()
        {
            continue;
        }
        if width + side_air * 2.0 > area.width || height + bottom_air > area.height {
            continue;
        }
        let x = clamp_or(
            cursor.0,
            area.x + side_air + offset.0,
            area.x + area.width - side_air - (width - offset.0),
        );
        // Arriba no hay tope: la zona empieza bajo la barra.
        let max_y = area.y + area.height - bottom_air - (height - offset.1);
        if !max_y.is_finite() {
            continue;
        }
        let candidate = (x, cursor.1.min(max_y));
        if !candidate.0.is_finite() || !candidate.1.is_finite() {
            continue;
        }
        let dx = candidate.0 - cursor.0;
        let dy = candidate.1 - cursor.1;
        let distance = dx * dx + dy * dy;
        if !distance.is_finite() {
            continue;
        }
        let replace = match best {
            None => true,
            Some((_, known)) => distance < known,
        };
        if replace {
            best = Some((candidate, distance));
        }
    }
    best.map_or(cursor, |(candidate, _)| candidate)
}

/// Punto de la unión más cercano al cursor, sujetando a cada zona.
/// `None` si ninguna zona vale.
fn nearest_clamped(cursor: (f32, f32), areas: &[Rect]) -> Option<(f32, f32)> {
    let mut best: Option<((f32, f32), f32)> = None;
    for area in areas {
        if !area.x.is_finite()
            || !area.y.is_finite()
            || !area.width.is_finite()
            || !area.height.is_finite()
        {
            continue;
        }
        let candidate = (
            clamp_or(cursor.0, area.x, area.x + area.width),
            clamp_or(cursor.1, area.y, area.y + area.height),
        );
        let dx = candidate.0 - cursor.0;
        let dy = candidate.1 - cursor.1;
        let distance = dx * dx + dy * dy;
        if !distance.is_finite() {
            continue;
        }
        let replace = match best {
            None => true,
            Some((_, known)) => distance < known,
        };
        if replace {
            best = Some((candidate, distance));
        }
    }
    best.map(|(candidate, _)| candidate)
}

/// Como `clamp`, pero devuelve el valor tal cual si algún tope no vale.
fn clamp_or(value: f32, min: f32, max: f32) -> f32 {
    if !value.is_finite() || !min.is_finite() || !max.is_finite() || min > max {
        return value;
    }
    value.clamp(min, max)
}
