//! Golpe sobre un rectángulo redondeado.

use dokka_scene::Rect;

/// `true` si el punto está sobre la forma dibujada.
pub(crate) fn contains(bounds: Rect, radius: f32, x: f32, y: f32) -> bool {
    if x < bounds.x || x > bounds.x + bounds.width || y < bounds.y || y > bounds.y + bounds.height {
        return false;
    }
    // Radio recortado a la mitad del lado menor, como al dibujar.
    let limited = radius.clamp(0.0, bounds.width.min(bounds.height).max(0.0) / 2.0);
    if limited <= 0.0 {
        return true;
    }
    // Franjas centrales: dentro sin mirar las esquinas.
    if x >= bounds.x + limited && x <= bounds.x + bounds.width - limited {
        return true;
    }
    if y >= bounds.y + limited && y <= bounds.y + bounds.height - limited {
        return true;
    }
    // Círculos de las esquinas.
    let center_x = if x < bounds.x + limited {
        bounds.x + limited
    } else {
        bounds.x + bounds.width - limited
    };
    let center_y = if y < bounds.y + limited {
        bounds.y + limited
    } else {
        bounds.y + bounds.height - limited
    };
    let (dx, dy) = (x - center_x, y - center_y);
    dx * dx + dy * dy <= limited * limited
}
