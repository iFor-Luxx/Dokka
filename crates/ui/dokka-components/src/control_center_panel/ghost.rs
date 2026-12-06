//! Puntitos del hueco que deja la pieza agarrada.
//!
//! Recorren el contorno redondeado del hueco destino, repartidos por su
//! perímetro (lados rectos más arcos de esquina).

use std::f32::consts::{FRAC_PI_2, PI};

use dokka_scene::{Dot, Rect};
use dokka_theme::{Theme, control_center as measures};

/// Puntos del contorno redondeado `slot` con radio `radius`.
pub(crate) fn ghost_dots(theme: &Theme, slot: Rect, radius: f32) -> Vec<Dot> {
    let diameter = measures::GHOST_DOT_DIAMETER;
    let spacing = measures::GHOST_DOT_SPACING;
    let radius = radius.min(slot.width / 2.0).min(slot.height / 2.0).max(0.0);
    let straight_w = (slot.width - radius * 2.0).max(0.0);
    let straight_h = (slot.height - radius * 2.0).max(0.0);
    let total = straight_w * 2.0 + straight_h * 2.0 + 2.0 * PI * radius;
    if total <= 0.0 {
        return vec![Dot {
            x: slot.x + slot.width / 2.0 - diameter / 2.0,
            y: slot.y + slot.height / 2.0 - diameter / 2.0,
            diameter,
            color: theme.tray.secondary,
        }];
    }
    let count = ((total / spacing).round().max(1.0)) as usize;
    (0..count)
        .map(|i| {
            let (cx, cy) = point_at(
                slot,
                radius,
                straight_w,
                straight_h,
                total,
                i as f32 * total / count as f32,
            );
            Dot {
                x: cx - diameter / 2.0,
                y: cy - diameter / 2.0,
                diameter,
                color: theme.tray.secondary,
            }
        })
        .collect()
}

/// Punto del contorno a distancia `d` del inicio (arriba a la izquierda).
fn point_at(
    slot: Rect,
    radius: f32,
    straight_w: f32,
    straight_h: f32,
    total: f32,
    mut d: f32,
) -> (f32, f32) {
    d = d.rem_euclid(total);
    // Lado de arriba, hacia la derecha.
    if d < straight_w {
        return (slot.x + radius + d, slot.y);
    }
    d -= straight_w;
    let arc = FRAC_PI_2 * radius;
    // Esquina superior derecha.
    if d < arc {
        let angle = -FRAC_PI_2 + d / radius.max(f32::EPSILON);
        return (
            slot.x + slot.width - radius + angle.cos() * radius,
            slot.y + radius + angle.sin() * radius,
        );
    }
    d -= arc;
    // Lado derecho, hacia abajo.
    if d < straight_h {
        return (slot.x + slot.width, slot.y + radius + d);
    }
    d -= straight_h;
    // Esquina inferior derecha.
    if d < arc {
        let angle = d / radius.max(f32::EPSILON);
        return (
            slot.x + slot.width - radius + angle.cos() * radius,
            slot.y + slot.height - radius + angle.sin() * radius,
        );
    }
    d -= arc;
    // Lado de abajo, hacia la izquierda.
    if d < straight_w {
        return (slot.x + slot.width - radius - d, slot.y + slot.height);
    }
    d -= straight_w;
    // Esquina inferior izquierda.
    if d < arc {
        let angle = FRAC_PI_2 + d / radius.max(f32::EPSILON);
        return (
            slot.x + radius + angle.cos() * radius,
            slot.y + slot.height - radius + angle.sin() * radius,
        );
    }
    d -= arc;
    // Lado izquierdo, hacia arriba.
    if d < straight_h {
        return (slot.x, slot.y + slot.height - radius - d);
    }
    d -= straight_h;
    // Esquina superior izquierda.
    let angle = PI + d / radius.max(f32::EPSILON);
    (
        slot.x + radius + angle.cos() * radius,
        slot.y + radius + angle.sin() * radius,
    )
}
