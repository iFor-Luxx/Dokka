//! Escena de la franja con el menú, el calendario o la fila colgando.

use dokka_components::calendar_panel::{calendar_month, calendar_panel, calendar_pill_props};
use dokka_components::menu_panel::submenu_overlay;
use dokka_scene::{Panel, Rect, Scene};
use dokka_theme::menubar as measures;

use crate::Menubar;

impl Menubar {
    /// Franja de lado a lado con icono, app, fila derecha y hora; el menú,
    /// el calendario o el panel provisional va en `overlay` (nunca dos), el
    /// menú de salidas quieto del volumen o la galería del modo editar en
    /// `submenu` encima del centro, su gota en `menu_drop` mientras se mueve
    /// y las gotas en `lifted` con el mezclador en `clipped`.
    pub fn scene(&self, bar_width: f32, screen_height: f32) -> Scene {
        let bar = Rect {
            x: 0.0,
            y: 0.0,
            width: bar_width,
            height: measures::HEIGHT,
        };
        // Planos (sin cristal) y siempre presentes: así no se oscurecen ni se
        // reconstruyen las capas al pasar el cursor (2 fijos + 6 de la fila).
        let mut flat_panels = vec![
            self.highlight_panel(),
            self.clock_highlight_panel(bar_width),
        ];
        flat_panels.extend(self.tray_hover_panels(bar_width));
        // El recuadro del idioma va sobre su hover.
        flat_panels.push(self.tray_language_box(bar_width));
        flat_panels.push(self.update_hover_panel(bar_width));
        let mut icons = vec![self.mark_icon()];
        icons.extend(self.tray_bar_icons(bar_width));
        if let Some(icon) = self.update_bar_icon(bar_width) {
            icons.push(icon);
        }
        Scene {
            panel: Panel {
                bounds: bar,
                corner_radius: 0.0,
                border_width: measures::BORDER_WIDTH,
                tint: self.theme.menubar.background,
                border: self.theme.menubar.border,
            },
            panels: Vec::new(),
            flat_panels,
            lifted: {
                let mut lifted = self.volume_lifted();
                lifted.extend(self.control_lifted());
                lifted
            },
            clipped: self.volume_clipped(),
            icons,
            dots: self.update_dot(bar_width).into_iter().collect(),
            dividers: Vec::new(),
            cursors: Vec::new(),
            thumbnails: Vec::new(),
            labels: Vec::new(),
            texts: self.bar_texts(bar_width),
            highlight: None,
            overlay: self
                .menu_overlay()
                .or_else(|| self.calendar_overlay(bar_width))
                .or_else(|| self.tray_overlay())
                .or_else(|| self.update_overlay()),
            submenu: self
                .gallery_overlay(bar_width, screen_height)
                .or_else(|| self.volume_menu_overlay(bar_width, screen_height)),
            menu_drop: self.volume_menu_drop(Rect {
                x: 0.0,
                y: 0.0,
                width: bar_width,
                height: screen_height,
            }),
            panel_shadow: None,
            opacity: 1.0,
            scale: 1.0,
            blur: 0.0,
            header_veil: None,
        }
    }

    /// Franja y, abierto, el menú, el calendario o la fila con su hueco.
    /// El buscador deja pasar los clics en todo lo vacío: solo la franja,
    /// la casilla y la tarjeta de resultados reciben el ratón. Con la
    /// galería, sus zonas son la galería y el centro.
    pub fn active_areas(&self, bar_width: f32, screen_height: f32) -> Vec<Rect> {
        let mut areas = vec![Rect {
            x: 0.0,
            y: 0.0,
            width: bar_width,
            height: measures::HEIGHT,
        }];
        if let Some(menu) = &self.menu {
            areas.push(Rect {
                x: menu.panel.x,
                y: measures::HEIGHT,
                width: menu.panel.width,
                height: menu.panel.y - measures::HEIGHT + menu.panel.height,
            });
        } else if let Some(bounds) = self.calendar_bounds(bar_width) {
            areas.push(Rect {
                x: bounds.x,
                y: measures::HEIGHT,
                width: bounds.width,
                height: bounds.y - measures::HEIGHT + bounds.height,
            });
        } else if let Some(bounds) = self.tray_bounds() {
            // Con el fundido en curso la fila sigue abierta: su zona se
            // mantiene hasta el cierre real para que no se recorte.
            if self.tray_kind() == Some(crate::TrayKind::Search) {
                // La región incluye el aire de la sombra para no recortarla.
                let margin = dokka_theme::search::SHADOW_MARGIN;
                areas.push(expand(dokka_theme::search::search_box(bounds), margin));
                areas.push(expand(dokka_theme::search::results_box(bounds), margin));
            } else if self.is_control_editing() {
                // Al editar, la burbuja ya va en el tamaño; los "−"
                // sobresalen de cada pieza y se incluyen con su aire, más
                // el aire de la sombra para no recortarla.
                let margin = (dokka_theme::control_center::REMOVE_DIAMETER / 2.0)
                    .max(measures::PANEL_SHADOW_ROOM);
                areas.push(expand_below_bar(
                    Rect {
                        x: bounds.x,
                        y: measures::HEIGHT,
                        width: bounds.width,
                        height: bounds.y - measures::HEIGHT + bounds.height,
                    },
                    margin,
                ));
            } else {
                // La región incluye el aire de la sombra para no recortarla.
                areas.push(expand_below_bar(
                    Rect {
                        x: bounds.x,
                        y: measures::HEIGHT,
                        width: bounds.width,
                        height: bounds.y - measures::HEIGHT + bounds.height,
                    },
                    measures::PANEL_SHADOW_ROOM,
                ));
            }
            if let Some(gallery) = self.gallery_rect(bar_width, screen_height) {
                // La ventana cubre la sombra de la galería para no recortarla.
                let margin = dokka_theme::control_gallery::SHADOW_MARGIN;
                areas.push(expand(
                    Rect {
                        x: gallery.x,
                        y: measures::HEIGHT,
                        width: gallery.width,
                        height: gallery.y - measures::HEIGHT + gallery.height,
                    },
                    margin,
                ));
            }
            // El menú de salidas cuelga fuera del panel: también recibe ratón.
            if let Some(menu) = self.volume_menu_bounds(Rect {
                x: 0.0,
                y: 0.0,
                width: bar_width,
                height: screen_height,
            }) {
                areas.push(expand(menu, measures::PANEL_SHADOW_ROOM));
            }
        } else if let Some(bounds) = self.update_bounds() {
            areas.push(Rect {
                x: bounds.x,
                y: measures::HEIGHT,
                width: bounds.width,
                height: bounds.y - measures::HEIGHT + bounds.height,
            });
        }
        // Arrastrando una pieza: sus zonas (panel, galería y pasillo)
        // para que no se recorte.
        if self.control_motion.grabbed().is_some() {
            areas.extend(self.control_drag_zones(bar_width, screen_height));
        }
        areas
    }

    fn menu_overlay(&self) -> Option<dokka_scene::Overlay> {
        let menu = self.menu.as_ref()?;
        Some(submenu_overlay(
            &self.theme,
            &self.chevrons,
            &self.checks,
            menu.panel,
            &menu.rows,
            menu.highlighted,
        ))
    }

    fn calendar_overlay(&self, bar_width: f32) -> Option<dokka_scene::Overlay> {
        let bounds = self.calendar_bounds(bar_width)?;
        let open = self.calendar?;
        let month = calendar_month(self.today, open.month_offset, self.week_monday);
        let pill = calendar_pill_props(bounds, self.nav_hovered);
        Some(calendar_panel(
            &self.theme,
            &self.nav_pill,
            bounds,
            &month,
            &pill,
        ))
    }
}

/// Región con el aire de la sombra alrededor para no recortarla.
fn expand(area: Rect, margin: f32) -> Rect {
    Rect {
        x: area.x - margin,
        y: area.y - margin,
        width: area.width + margin * 2.0,
        height: area.height + margin * 2.0,
    }
}

/// Como `expand` pero sin subir por encima de la franja: solo crecen lados y abajo.
fn expand_below_bar(area: Rect, margin: f32) -> Rect {
    let expanded = expand(area, margin);
    let top_cut = (measures::HEIGHT - expanded.y).max(0.0);
    Rect {
        x: expanded.x,
        y: expanded.y + top_cut,
        width: expanded.width,
        height: expanded.height - top_cut,
    }
}
