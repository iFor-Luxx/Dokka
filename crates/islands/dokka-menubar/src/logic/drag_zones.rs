//! Zonas de arrastre del modo editar: solo el panel del Centro con una fila extra abajo.
//!
//! La pieza solo puede estar sobre el panel del Centro. La zona lleva el aire
//! de sombra lateral que ya usaba la caja única, con la `y` desde la barra
//! para no recortar la pieza levantada, y llega hasta el panel más una fila
//! extra para crear fila nueva.

use dokka_scene::Rect;

use crate::Menubar;

impl Menubar {
    /// Zona donde la pieza agarrada puede estar: solo el panel del Centro con una
    /// fila extra abajo para crear fila nueva.
    pub(crate) fn control_drag_zones(&self, bar_width: f32, screen_height: f32) -> Vec<Rect> {
        if self.tray_kind() != Some(super::TrayKind::ControlCenter) {
            return Vec::new();
        }
        if screen_height.is_nan()
            || screen_height <= dokka_theme::menubar::HEIGHT
            || !bar_width.is_finite()
            || bar_width <= 0.0
        {
            return Vec::new();
        }
        let Some(panel) = self.tray_bounds() else {
            return Vec::new();
        };
        let margin = dokka_theme::control_gallery::SHADOW_MARGIN;
        let Some(zone) = panel_drag_zone(&panel, bar_width, screen_height, margin) else {
            return Vec::new();
        };
        vec![zone]
    }
}

/// Zona del panel: laterales con aire de sombra y desde la barra hasta el
/// borde inferior más una fila extra, sin pasar de la pantalla.
fn panel_drag_zone(panel: &Rect, bar_width: f32, screen_height: f32, margin: f32) -> Option<Rect> {
    let extra = dokka_theme::control_center::CELL + dokka_theme::control_center::GAP;
    let bottom = (panel.y + panel.height + extra).min(screen_height);
    side_zone(panel.x, panel.width, bottom, bar_width, margin)
}

/// Caja desde la barra hasta `bottom` con el aire lateral, o `None` si no
/// cabe en pantalla.
fn side_zone(x: f32, width: f32, bottom: f32, bar_width: f32, margin: f32) -> Option<Rect> {
    if !x.is_finite() || !width.is_finite() || !bottom.is_finite() || !margin.is_finite() {
        return None;
    }
    let left = (x - margin).max(0.0);
    let right = (x + width + margin).min(bar_width);
    if right <= left || bottom <= dokka_theme::menubar::HEIGHT {
        return None;
    }
    Some(Rect {
        x: left,
        y: dokka_theme::menubar::HEIGHT,
        width: right - left,
        height: bottom - dokka_theme::menubar::HEIGHT,
    })
}
