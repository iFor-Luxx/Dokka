//! Campo de distancias de las piezas y su mezcla suave.

use dokka_scene::{Panel, Rect};

/// Distancia al borde de un rectángulo redondeado: negativa dentro.
pub(crate) fn distance(shape: &Panel, x: f32, y: f32) -> f32 {
    let Rect {
        x: left,
        y: top,
        width,
        height,
    } = shape.bounds;
    let radius = shape.corner_radius.min(width / 2.0).min(height / 2.0);
    let qx = (x - left - width / 2.0).abs() - width / 2.0 + radius;
    let qy = (y - top - height / 2.0).abs() - height / 2.0 + radius;
    qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - radius
}

/// Mínimo que redondea la unión de dos campos.
pub(crate) fn smooth_min(a: f32, b: f32, blend: f32) -> f32 {
    if blend <= 0.0 {
        return a.min(b);
    }
    let near = (blend - (a - b).abs()).max(0.0) / blend;
    a.min(b) - near * near * blend / 4.0
}

/// Mezcla de los campos de las piezas en el punto.
pub(crate) fn field(shapes: &[&Panel], blend: f32, x: f32, y: f32) -> f32 {
    shapes.iter().fold(f32::MAX, |total, shape| {
        smooth_min(total, distance(shape, x, y), blend)
    })
}
