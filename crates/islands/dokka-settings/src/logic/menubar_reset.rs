//! Botón "Restablecer Centro de control" de la barra superior.
//!
//! Fila propia bajo el texto de ayuda: devuelve orden, tamaños y ocultos a
//! fábrica (`ControlArrangement::factory`). El golpe y el dibujo usan los
//! mismos bordes; de fábrica va atenuado y no responde.

use dokka_scene::Rect;
use dokka_theme::settings as measures;

use super::menubar_order::{battery_bottom, battery_top, menubar_top};
use super::sections::SECTION_MENUBAR;

/// Texto del botón.
pub(crate) const RESET_CONTROLS_LABEL: &str = "Restablecer Centro de control";

/// Borde superior del botón, bajo el texto de ayuda; `None` sin contenido.
fn reset_controls_top() -> Option<f32> {
    let _ = menubar_top()?;
    let battery = battery_top()?;
    let bottom = battery_bottom(battery);
    // Debajo de la ayuda: su borde más el aire antes del botón.
    Some(
        bottom
            + measures::REORDER_HINT_GAP
            + measures::REORDER_HINT_SIZE
            + measures::GROUP_GAP,
    )
}

/// Rectángulo del botón con este ancho de contenido.
pub(crate) fn reset_controls_rect(width: f32) -> Option<Rect> {
    let top = reset_controls_top()?;
    Some(Rect {
        x: measures::CONTENT_LEFT,
        y: top,
        width,
        height: measures::CONTENT_ROW_HEIGHT,
    })
}

/// Botón bajo el punto, si cae en él en la sección de la barra.
pub(crate) fn reset_controls_button_at(section: usize, width: f32, x: f32, y: f32) -> Option<()> {
    if section != SECTION_MENUBAR {
        return None;
    }
    let bounds = reset_controls_rect(width)?;
    in_touch(&bounds, x, y).then_some(())
}

/// `true` si el punto cae en el botón (para no arrastrar la ventana desde ahí).
pub(crate) fn reset_controls_control_at(section: usize, width: f32, x: f32, y: f32) -> bool {
    reset_controls_button_at(section, width, x, y).is_some()
}

fn in_touch(touch: &Rect, x: f32, y: f32) -> bool {
    (touch.x..touch.x + touch.width).contains(&x) && (touch.y..touch.y + touch.height).contains(&y)
}
