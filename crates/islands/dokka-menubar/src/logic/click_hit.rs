//! Punto bajo el cursor: icono, hora y áreas.

pub(crate) fn in_icon(x: f32, y: f32, bounds: &dokka_scene::Rect) -> bool {
    contains(*bounds, x, y)
}

pub(crate) fn in_clock(x: f32, y: f32, bounds: &dokka_scene::Rect) -> bool {
    contains(*bounds, x, y)
}

pub(crate) fn contains(area: dokka_scene::Rect, x: f32, y: f32) -> bool {
    x >= area.x && x <= area.x + area.width && y >= area.y && y <= area.y + area.height
}
