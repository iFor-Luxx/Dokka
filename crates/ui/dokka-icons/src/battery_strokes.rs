//! Trazos compartidos de los iconos de batería, en un solo sitio.
//!
//! `dokka-scene` no ofrece arco ni contorno: se aproximan con `Line`.
//! La plataforma pinta cada `Line` con extremos rectos, así que cada
//! vértice libre lleva su punto para redondear uniones y puntas.
//! `Shape::Circle` va centrado en (`x`, `y`) —como el punto del reloj—,
//! así que el punto mide lo mismo que el trazo y no sobresale.
//! Con colores translúcidos no se ponen puntos en uniones intermedias:
//! el doble pintado se vería a manchas.

use dokka_scene::{Color, Shape};

/// Grosor único de los seis aparatos, estilo SF Symbols.
pub(crate) const DEVICE_STROKE: f32 = 7.0;

pub(crate) fn seg(from: (f32, f32), to: (f32, f32), width: f32, color: Color) -> Shape {
    Shape::Line {
        from,
        to,
        width,
        color,
    }
}

/// Punto redondo centrado en (`x`, `y`), del mismo diámetro que el trazo.
pub(crate) fn dot(x: f32, y: f32, diameter: f32, color: Color) -> Shape {
    Shape::Circle {
        x,
        y,
        radius: diameter / 2.0,
        color,
    }
}

/// Tramo de círculo de `start` grados durante `sweep` (0 = este, crece horario).
pub(crate) fn arc_into(
    out: &mut Vec<Shape>,
    (cx, cy): (f32, f32),
    radius: f32,
    (width, color): (f32, Color),
    (start_deg, sweep_deg): (f32, f32),
    segments: usize,
) {
    let steps = segments.max(1);
    let mut prev: Option<(f32, f32)> = None;
    for i in 0..=steps {
        let a = (start_deg + sweep_deg * i as f32 / steps as f32).to_radians();
        let p = (cx + radius * a.cos(), cy + radius * a.sin());
        if let Some(q) = prev {
            out.push(seg(q, p, width, color));
        }
        prev = Some(p);
    }
    let a0 = start_deg.to_radians();
    let a1 = (start_deg + sweep_deg).to_radians();
    out.push(dot(
        cx + radius * a0.cos(),
        cy + radius * a0.sin(),
        width,
        color,
    ));
    out.push(dot(
        cx + radius * a1.cos(),
        cy + radius * a1.sin(),
        width,
        color,
    ));
}

/// Contorno redondeado hueco: cuatro rectas y cuatro esquinas en arco.
pub(crate) fn rounded_outline(
    out: &mut Vec<Shape>,
    (x, y, w, h): (f32, f32, f32, f32),
    r: f32,
    (width, color): (f32, Color),
) {
    out.push(seg((x + r, y), (x + w - r, y), width, color));
    out.push(seg((x + r, y + h), (x + w - r, y + h), width, color));
    out.push(seg((x, y + r), (x, y + h - r), width, color));
    out.push(seg((x + w, y + r), (x + w, y + h - r), width, color));
    arc_into(out, (x + w - r, y + r), r, (width, color), (270.0, 90.0), 6);
    arc_into(out, (x + r, y + r), r, (width, color), (180.0, 90.0), 6);
    arc_into(out, (x + r, y + h - r), r, (width, color), (90.0, 90.0), 6);
    arc_into(
        out,
        (x + w - r, y + h - r),
        r,
        (width, color),
        (0.0, 90.0),
        6,
    );
}

/// Tramo de círculo sin puntos: para colores translúcidos (pista, contorno),
/// donde el doble pintado de un punto se vería a manchas.
pub(crate) fn arc_smooth(
    out: &mut Vec<Shape>,
    (cx, cy): (f32, f32),
    radius: f32,
    (width, color): (f32, Color),
    (start_deg, sweep_deg): (f32, f32),
    segments: usize,
) {
    let steps = segments.max(1);
    let mut prev: Option<(f32, f32)> = None;
    for i in 0..=steps {
        let a = (start_deg + sweep_deg * i as f32 / steps as f32).to_radians();
        let p = (cx + radius * a.cos(), cy + radius * a.sin());
        if let Some(q) = prev {
            out.push(seg(q, p, width, color));
        }
        prev = Some(p);
    }
}

/// Contorno redondeado hueco sin puntos: rectas tangentes a esquinas con
/// bastantes tramos; las juntas no se notan y no hay manchas.
pub(crate) fn rounded_outline_smooth(
    out: &mut Vec<Shape>,
    (x, y, w, h): (f32, f32, f32, f32),
    r: f32,
    (width, color): (f32, Color),
) {
    out.push(seg((x + r, y), (x + w - r, y), width, color));
    out.push(seg((x + r, y + h), (x + w - r, y + h), width, color));
    out.push(seg((x, y + r), (x, y + h - r), width, color));
    out.push(seg((x + w, y + r), (x + w, y + h - r), width, color));
    arc_smooth(
        out,
        (x + w - r, y + r),
        r,
        (width, color),
        (270.0, 90.0),
        12,
    );
    arc_smooth(out, (x + r, y + r), r, (width, color), (180.0, 90.0), 12);
    arc_smooth(out, (x + r, y + h - r), r, (width, color), (90.0, 90.0), 12);
    arc_smooth(
        out,
        (x + w - r, y + h - r),
        r,
        (width, color),
        (0.0, 90.0),
        12,
    );
}
