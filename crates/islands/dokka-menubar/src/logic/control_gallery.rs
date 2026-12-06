//! Galería del modo editar: categorías, búsqueda y vuelta al centro.
//!
//! La isla guarda la categoría, lo escrito y los dos desplazamientos; el
//! componente `control_gallery` solo recibe y dibuja. Un clic en un control
//! quitado lo añade al momento con el mismo `ControlsChanged` (se
//! guarda por el mismo camino); lo que ya está en el centro sale atenuado
//! y no responde. "Aceptar" cierra la galería y el modo editar.

use dokka_components::control_gallery::{
    CATEGORY_COUNT, ControlGalleryProps, GalleryHit, clamp_grid_scroll, clamp_list_scroll,
    gallery_contains, gallery_hit, gallery_panel, grid_view, list_view,
};
use dokka_scene::{Overlay, Rect};
use dokka_theme::control_gallery as measures;

use super::click::MenubarClick;
use crate::{Menubar, MenubarAction};

impl Menubar {
    /// `true` con la galería abierta: en modo editar con el centro abierto.
    pub fn is_gallery_open(&self) -> bool {
        self.is_control_editing()
    }

    /// Ventana de la galería para este monitor, sin tapar el centro.
    pub(crate) fn gallery_rect(&self, bar_width: f32, screen_height: f32) -> Option<Rect> {
        if !self.is_gallery_open() {
            return None;
        }
        Some(measures::gallery_rect(
            bar_width,
            screen_height,
            self.tray_bounds(),
        ))
    }

    /// Caja de arrastre en modo editar: contiene el panel del centro y la
    /// galería si está abierta, ensanchada con su aire de sombra.
    /// Verticalmente va desde la barra hasta una fila de casillas por
    /// debajo del más bajo entre el panel y la galería, sin pasar de la
    /// pantalla, para que la pieza agarrada nunca se recorte.
    pub(crate) fn control_drag_area(&self, bar_width: f32, screen_height: f32) -> Option<Rect> {
        if self.tray_kind() != Some(super::TrayKind::ControlCenter) {
            return None;
        }
        let panel = self.tray_bounds()?;
        if screen_height.is_nan() || screen_height <= dokka_theme::menubar::HEIGHT {
            return None;
        }
        let mut left = panel.x;
        let mut right = panel.x + panel.width;
        let mut lowest = panel.y + panel.height;
        if let Some(gallery) = self.gallery_rect(bar_width, screen_height) {
            left = left.min(gallery.x);
            right = right.max(gallery.x + gallery.width);
            lowest = lowest.max(gallery.y + gallery.height);
        }
        let margin = measures::SHADOW_MARGIN;
        let left = (left - margin).max(0.0);
        let right = (right + margin).min(bar_width);
        if right <= left {
            return None;
        }
        // Una fila extra de casillas para poder crear una fila nueva abajo.
        let bottom =
            (lowest + dokka_theme::control_center::CELL + dokka_theme::control_center::GAP)
                .min(screen_height);
        if bottom <= dokka_theme::menubar::HEIGHT {
            return None;
        }
        Some(Rect {
            x: left,
            y: dokka_theme::menubar::HEIGHT,
            width: right - left,
            height: bottom - dokka_theme::menubar::HEIGHT,
        })
    }

    /// Alto de ventana necesario con la galería: todo el alto de la
    /// pantalla, como el buscador, para que quepa centrada.
    pub fn gallery_window_height(&self, screen_height: f32) -> f32 {
        if screen_height.is_nan() || screen_height <= 0.0 {
            return dokka_theme::menubar::WINDOW_HEIGHT;
        }
        screen_height
    }

    /// Alto extra de ventana si el centro de control, con sus piezas
    /// colocadas libremente, llega más abajo que la ventana normal. `None`
    /// si cabe; nunca pasa del alto de la pantalla. Con la galería abierta
    /// manda su propio alto.
    pub fn control_window_height(&self, bar_width: f32, screen_height: f32) -> Option<f32> {
        // Con una pieza agarrada la ventana llega hasta el borde inferior
        // de la caja de arrastre más su aire de sombra; al soltar vuelve
        // al camino normal.
        if self.control_motion.grabbed().is_some()
            && self.tray_kind() == Some(super::TrayKind::ControlCenter)
            && !screen_height.is_nan()
            && screen_height > 0.0
        {
            if let Some(area) = self.control_drag_area(bar_width, screen_height) {
                return Some(
                    (area.y + area.height + dokka_theme::menubar::PANEL_SHADOW_ROOM)
                        .min(screen_height),
                );
            }
            return Some(screen_height);
        }
        if self.is_gallery_open() || self.tray_kind() != Some(super::TrayKind::ControlCenter) {
            return None;
        }
        let panel = self.tray_bounds()?;
        let needed = panel.y + panel.height + dokka_theme::menubar::PANEL_SHADOW_ROOM;
        if needed <= dokka_theme::menubar::WINDOW_HEIGHT {
            return None;
        }
        if screen_height.is_nan() || screen_height <= 0.0 {
            return Some(needed);
        }
        Some(needed.min(screen_height))
    }

    fn gallery_props(&self) -> ControlGalleryProps {
        ControlGalleryProps {
            center: self.control_props(),
            selected: self.gallery_category.min(CATEGORY_COUNT - 1),
            query: self.gallery_query.clone(),
            list_scroll: self.gallery_list_scroll,
            grid_scroll: self.gallery_grid_scroll,
            cursor_visible: self.gallery_cursor,
        }
    }

    pub(crate) fn gallery_overlay(&self, bar_width: f32, screen_height: f32) -> Option<Overlay> {
        let gallery = self.gallery_rect(bar_width, screen_height)?;
        Some(gallery_panel(
            &self.theme,
            &self.control_icons,
            self.search_icons.field(),
            &self.gallery_badges,
            gallery,
            &self.gallery_props(),
        ))
    }

    /// `true` si el punto cae en la galería abierta.
    pub(crate) fn gallery_at(&self, x: f32, y: f32, bar_width: f32, screen_height: f32) -> bool {
        let Some(gallery) = self.gallery_rect(bar_width, screen_height) else {
            return false;
        };
        gallery_contains(gallery, x, y)
    }

    /// Letra escrita: filtra la galería y parpadea su cursor.
    pub fn gallery_typed(&mut self, character: char, bar_width: f32, screen_height: f32) {
        if !self.is_gallery_open() {
            return;
        }
        self.gallery_query.push(character);
        self.gallery_cursor = true;
        self.clamp_gallery_scroll(bar_width, screen_height);
    }

    /// Retroceso: borra la última letra de la galería.
    pub fn gallery_erased(&mut self, bar_width: f32, screen_height: f32) {
        if !self.is_gallery_open() {
            return;
        }
        self.gallery_query.pop();
        self.gallery_cursor = true;
        self.clamp_gallery_scroll(bar_width, screen_height);
    }

    /// Parpadeo del cursor de la galería, una vez por `Tick`.
    pub fn tick_gallery_cursor(&mut self) {
        if self.is_gallery_open() {
            self.gallery_cursor = !self.gallery_cursor;
        }
    }

    /// Rueda sobre la galería: desplaza su columna o sus secciones con la
    /// posición del cursor, sin que nada se salga del panel.
    pub fn gallery_scroll(
        &mut self,
        x: f32,
        y: f32,
        delta: i16,
        bar_width: f32,
        screen_height: f32,
    ) {
        if !self.is_gallery_open() {
            return;
        }
        let Some(gallery) = self.gallery_rect(bar_width, screen_height) else {
            return;
        };
        let step = -(delta as f32) / 120.0 * measures::SCROLL_STEP;
        if contains(list_view(gallery), x, y) {
            self.gallery_list_scroll = clamp_list_scroll(gallery, self.gallery_list_scroll + step);
        } else if contains(grid_view(gallery), x, y) {
            let props = self.gallery_props();
            self.gallery_grid_scroll = clamp_grid_scroll(
                gallery,
                props.selected,
                &props.query,
                self.brightness.is_some(),
                self.gallery_grid_scroll + step,
            );
        }
    }

    fn clamp_gallery_scroll(&mut self, bar_width: f32, screen_height: f32) {
        let Some(gallery) = self.gallery_rect(bar_width, screen_height) else {
            return;
        };
        let props = self.gallery_props();
        self.gallery_list_scroll = clamp_list_scroll(gallery, self.gallery_list_scroll);
        self.gallery_grid_scroll = clamp_grid_scroll(
            gallery,
            props.selected,
            &props.query,
            self.brightness.is_some(),
            self.gallery_grid_scroll,
        );
    }

    /// Clic en la galería: elige categoría, añade el control quitado al
    /// momento o acepta y cierra. Lo demás (casilla y atenuados) no hace
    /// nada y no cierra.
    pub(crate) fn gallery_click(
        &mut self,
        x: f32,
        y: f32,
        bar_width: f32,
        screen_height: f32,
    ) -> Option<MenubarAction> {
        let gallery = self.gallery_rect(bar_width, screen_height)?;
        let props = self.gallery_props();
        match gallery_hit(gallery, &props, x, y)? {
            GalleryHit::Category(index) => {
                self.gallery_category = index.min(CATEGORY_COUNT - 1);
                self.gallery_grid_scroll = 0.0;
                None
            }
            GalleryHit::Control(item) => {
                if !self.shown.hidden_controls.contains(item) {
                    return None;
                }
                let mut hidden = self.shown.hidden_controls;
                hidden.remove(item);
                self.shown.hidden_controls = hidden;
                // Al volver a mostrar, la pieza va a la primera casilla
                // libre donde quepa, sin mover las demás.
                let effective = hidden.with_brightness_unavailable(self.brightness.is_some());
                self.shown.control_cells.auto_place(item, effective);
                self.resize_control_center();
                self.clamp_gallery_scroll(bar_width, screen_height);
                Some(MenubarAction::ControlsChanged {
                    hidden,
                    cells: self.shown.control_cells,
                })
            }
            GalleryHit::Search => None,
            GalleryHit::Accept => {
                self.close_tray();
                None
            }
        }
    }
}

fn contains(area: Rect, x: f32, y: f32) -> bool {
    x >= area.x && x < area.x + area.width && y >= area.y && y < area.y + area.height
}

impl crate::Menubar {
    /// La galería va encima: primero ella (categoría, control o aceptar);
    /// un clic en sus huecos no hace nada y no cierra. `None` si el clic no
    /// es suyo.
    pub(crate) fn gallery_press(
        &mut self,
        x: f32,
        y: f32,
        bar_width: f32,
        screen_height: f32,
    ) -> Option<MenubarClick> {
        if !self.is_gallery_open() || !self.gallery_at(x, y, bar_width, screen_height) {
            return None;
        }
        if let Some(action) = self.gallery_click(x, y, bar_width, screen_height) {
            return Some(MenubarClick::Chosen(action));
        }
        if self.tray_kind() != Some(super::TrayKind::ControlCenter) {
            return Some(MenubarClick::Dismissed);
        }
        Some(MenubarClick::TrayKept)
    }
}
