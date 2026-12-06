//! Zonas de arrastre del modo editar: panel, galería y pasillo.
//!
//! La pieza solo puede estar sobre el panel del Centro, sobre la galería
//! abierta o sobre el pasillo estrecho que los une. Ninguna zona pasa más
//! abajo que el panel más una fila extra. Cada zona lleva el aire
//! de sombra lateral que ya usaba la caja única, con la `y` desde la barra
//! para no recortar la pieza levantada.

use dokka_scene::Rect;

use crate::Menubar;

impl Menubar {
    /// Zonas donde la pieza agarrada puede estar, en orden: panel con una
    /// fila extra abajo para crear fila nueva, galería abierta recortada al
    /// borde inferior común y pasillo entre ambas si solapan en vertical.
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
        let limit_bottom = (panel.y
            + panel.height
            + dokka_theme::control_center::CELL
            + dokka_theme::control_center::GAP)
            .min(screen_height);
        let Some(first) = panel_drag_zone(&panel, bar_width, screen_height, margin) else {
            return Vec::new();
        };
        let mut zones = vec![first];
        let Some(gallery) = self.gallery_rect(bar_width, screen_height) else {
            return zones;
        };
        let Some(second) = gallery_drag_zone(&gallery, bar_width, limit_bottom, margin) else {
            return zones;
        };
        let overlap_top = first.y.max(second.y);
        let overlap_bottom = (first.y + first.height).min(second.y + second.height);
        if overlap_bottom <= overlap_top {
            zones.push(second);
            return zones;
        }
        // El pasillo rellena justo el hueco entre zonas para unirlas.
        let (left_zone, right_zone) = if first.x <= second.x {
            (first, second)
        } else {
            (second, first)
        };
        let gap_left = left_zone.x + left_zone.width;
        let gap_right = right_zone.x;
        zones.push(second);
        if gap_right > gap_left {
            zones.push(Rect {
                x: gap_left,
                y: overlap_top,
                width: gap_right - gap_left,
                height: overlap_bottom - overlap_top,
            });
        }
        zones
    }
}

/// Zona del panel: laterales con aire de sombra y desde la barra hasta el
/// borde inferior más una fila extra, sin pasar de la pantalla.
fn panel_drag_zone(panel: &Rect, bar_width: f32, screen_height: f32, margin: f32) -> Option<Rect> {
    let extra = dokka_theme::control_center::CELL + dokka_theme::control_center::GAP;
    let bottom = (panel.y + panel.height + extra).min(screen_height);
    side_zone(panel.x, panel.width, bottom, bar_width, margin)
}

/// Zona de la galería: laterales con el mismo aire, desde la barra hasta su
/// borde inferior recortado a `limit_bottom`, sin fila extra.
fn gallery_drag_zone(
    gallery: &Rect,
    bar_width: f32,
    limit_bottom: f32,
    margin: f32,
) -> Option<Rect> {
    let bottom = (gallery.y + gallery.height).min(limit_bottom);
    side_zone(gallery.x, gallery.width, bottom, bar_width, margin)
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
