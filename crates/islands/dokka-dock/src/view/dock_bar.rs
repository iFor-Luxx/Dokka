use std::collections::HashMap;
use std::sync::Arc;

use dokka_components::tooltip::{tooltip, tooltip_side};
use dokka_model::{AppId, DockApp, DockPosition};
use dokka_scene::{Bitmap, Divider, Dot, Icon, IconImage, Panel, Rect, Scene};

use super::dock_style as style;
use super::minimized_window::minimized_window;
use crate::Dock;
use crate::logic::{Entry, home_line, hovered_label, is_vertical, place_dock};

impl Dock {
    /// Escena actual. Una app sin imagen muestra un cuadro neutro.
    /// Escondido con línea solo dibuja la cápsula al borde.
    /// Al arrancar, el fondo crece desde una pieza corta y cada icono
    /// crece desde su centro en su posición final; lo que aún queda
    /// fuera del fondo (separador y puntos) no se dibuja.
    pub fn scene(
        &self,
        apps: &[DockApp],
        images: &HashMap<AppId, Arc<Bitmap>>,
        names: &HashMap<AppId, String>,
    ) -> Scene {
        if self.hide.is_hidden() {
            return self.line_scene(apps);
        }
        let placement = place_dock(self, apps);
        let count = placement.slots.len();
        // Fondo actual de la entrada: pieza corta que se extiende.
        let bar = self.entrance_bar(placement.bar);
        let mut icons = Vec::with_capacity(count);
        let mut thumbnails = Vec::new();
        for (index, &(entry, slot)) in placement.slots.iter().enumerate() {
            let scale = self.entrance.icon_scale(index, count);
            let shrunk = shrink_centered(slot, scale);
            let bounds = match entry {
                // La miniatura ocupa el hueco y el icono pasa a ser su insignia.
                // Sin icono crecido aún, la miniatura espera con él.
                Entry::Minimized(_, window) => {
                    let (thumbnail, badge) = minimized_window(window, shrunk);
                    if scale > 0.5 {
                        thumbnails.push(thumbnail);
                    }
                    badge
                }
                _ => shrunk,
            };
            icons.push(self.icon(entry, bounds, images));
        }

        // Sin indicadores la lista se encoge; `SceneLayers` la reutiliza sin problema.
        // En la entrada el punto espera a su icono y a estar dentro del fondo.
        let dots: Vec<Dot> = if self.preferences.show_indicators {
            placement
                .slots
                .iter()
                .enumerate()
                .filter(|(index, (entry, _))| {
                    matches!(
                        entry,
                        Entry::App(app) | Entry::Explorer(app) if app.is_running()
                    ) && self.entrance.icon_scale(*index, count) > 0.5
                })
                .map(|(_, (_, bounds))| {
                    let diameter = style::dot_diameter(self);
                    match self.preferences.position {
                        DockPosition::Left => Dot {
                            x: placement.bar.x + style::dot_from_bottom(self) - diameter,
                            y: bounds.y + (bounds.height - diameter) / 2.0,
                            diameter,
                            color: self.theme.dock.running_dot,
                        },
                        DockPosition::Right => Dot {
                            x: placement.bar.x + placement.bar.width - style::dot_from_bottom(self),
                            y: bounds.y + (bounds.height - diameter) / 2.0,
                            diameter,
                            color: self.theme.dock.running_dot,
                        },
                        _ => Dot {
                            x: bounds.x + (bounds.width - diameter) / 2.0,
                            y: placement.bar.y + placement.bar.height
                                - style::dot_from_bottom(self),
                            diameter,
                            color: self.theme.dock.running_dot,
                        },
                    }
                })
                .filter(|dot| inside(bar, dot.x + dot.diameter / 2.0, dot.y + dot.diameter / 2.0))
                .collect()
        } else {
            Vec::new()
        };

        let labels = hovered_label(self, &placement, names)
            .map(|(text, slot)| match self.preferences.position {
                DockPosition::Left => tooltip_side(
                    &self.theme,
                    &text,
                    slot.y + slot.height / 2.0,
                    slot.x + slot.width,
                    true,
                ),
                DockPosition::Right => tooltip_side(
                    &self.theme,
                    &text,
                    slot.y + slot.height / 2.0,
                    slot.x,
                    false,
                ),
                _ => tooltip(&self.theme, &text, slot.x + slot.width / 2.0, slot.y),
            })
            .into_iter()
            .collect();

        Scene {
            panel: Panel {
                bounds: bar,
                corner_radius: style::corner_radius(self),
                border_width: dokka_theme::dock::BORDER_WIDTH,
                tint: self.theme.dock.background,
                border: self.theme.dock.border,
            },
            panels: Vec::new(),
            flat_panels: Vec::new(),
            lifted: Vec::new(),
            clipped: None,
            icons,
            dots,
            dividers: divider_inside(placement.divider, bar)
                .map(|bounds| Divider {
                    bounds,
                    color: self.theme.dock.divider,
                })
                .into_iter()
                .collect(),
            cursors: Vec::new(),
            thumbnails,
            texts: Vec::new(),
            highlight: None,
            overlay: None,
            submenu: None,
            menu_drop: None,
            panel_shadow: None,
            labels,
            // El dock no usa el zoom del Launchpad: siempre en reposo.
            opacity: 1.0,
            scale: 1.0,
            blur: 0.0,
            header_veil: None,
        }
    }

    fn icon(&self, entry: Entry<'_>, bounds: Rect, images: &HashMap<AppId, Arc<Bitmap>>) -> Icon {
        Icon {
            x: bounds.x,
            y: bounds.y,
            side: bounds.width.max(0.01),
            image: self.image_for(entry, images),
            placeholder: self.theme.dock.placeholder,
            placeholder_radius: style::placeholder_radius(self),
        }
    }

    fn image_for(
        &self,
        entry: Entry<'_>,
        images: &HashMap<AppId, Arc<Bitmap>>,
    ) -> Option<IconImage> {
        let drawing = match entry {
            Entry::Explorer(_) => &self.icons.explorer,
            Entry::Launchpad => &self.icons.launchpad,
            Entry::Calendar => &self.icons.calendar,
            Entry::Clock => &self.icons.clock,
            Entry::Trash => &self.icons.trash,
            Entry::App(app) | Entry::Minimized(app, _) => {
                if crate::logic::is_settings_app(app) {
                    return Some(IconImage::Drawing(Arc::clone(&self.icons.settings)));
                }
                return images.get(&app.info.id).cloned().map(IconImage::Pixels);
            }
        };
        Some(IconImage::Drawing(Arc::clone(drawing)))
    }

    /// Fondo actual de la entrada: antes del inicio no se ve (tamaño cero);
    /// luego una pieza corta centrada que se extiende al largo normal.
    /// Se cambian los límites, sin escalar: la forma redondeada se mantiene.
    fn entrance_bar(&self, full: Rect) -> Rect {
        if !self.entrance.panel_visible() {
            let center_x = full.x + full.width / 2.0;
            let center_y = full.y + full.height / 2.0;
            return Rect {
                x: center_x,
                y: center_y,
                width: 0.0,
                height: 0.0,
            };
        }
        let eased = self.entrance.panel_eased().max(0.0);
        let thick = style::height(self);
        if is_vertical(self) {
            let full_length = full.height;
            let length = thick + (full_length - thick) * eased;
            Rect {
                x: full.x,
                y: full.y + (full_length - length) / 2.0,
                width: full.width,
                height: length.max(0.0),
            }
        } else {
            let full_length = full.width;
            let length = thick + (full_length - thick) * eased;
            Rect {
                x: full.x + (full_length - length) / 2.0,
                y: full.y,
                width: length.max(0.0),
                height: full.height,
            }
        }
    }

    /// Solo la línea al borde, con su cristal y sin iconos: la ventana recorta
    /// el resto con la zona activa, así no tapa clics ni deja rectángulo.
    fn line_scene(&self, apps: &[DockApp]) -> Scene {
        let size = self.surface_size(apps);
        let bounds = home_line(self, size);
        Scene {
            panel: Panel {
                bounds,
                corner_radius: bounds.width.min(bounds.height) / 2.0,
                border_width: 0.0,
                tint: self.theme.dock.home_line,
                border: self.theme.dock.home_line_border,
            },
            panels: Vec::new(),
            flat_panels: Vec::new(),
            lifted: Vec::new(),
            clipped: None,
            icons: Vec::new(),
            dots: Vec::new(),
            dividers: Vec::new(),
            cursors: Vec::new(),
            thumbnails: Vec::new(),
            texts: Vec::new(),
            highlight: None,
            overlay: None,
            submenu: None,
            menu_drop: None,
            panel_shadow: None,
            labels: Vec::new(),
            opacity: 1.0,
            scale: 1.0,
            blur: 0.0,
            header_veil: None,
        }
    }
}

/// Hueco encogido alrededor de su centro según la escala de entrada.
/// Con escala 0 queda un punto mínimo (nunca cero, que rompería la capa).
fn shrink_centered(slot: Rect, scale: f32) -> Rect {
    let side = (slot.width.min(slot.height) * scale.max(0.0)).max(0.01);
    Rect {
        x: slot.x + (slot.width - side) / 2.0,
        y: slot.y + (slot.height - side) / 2.0,
        width: side,
        height: side,
    }
}

/// `true` si el punto cae dentro del fondo actual.
fn inside(bar: Rect, x: f32, y: f32) -> bool {
    x >= bar.x && x <= bar.x + bar.width && y >= bar.y && y <= bar.y + bar.height
}

/// El separador solo se dibuja cuando ya queda dentro del fondo.
fn divider_inside(divider: Rect, bar: Rect) -> Option<Rect> {
    if inside(
        bar,
        divider.x + divider.width / 2.0,
        divider.y + divider.height / 2.0,
    ) {
        Some(divider)
    } else {
        None
    }
}
