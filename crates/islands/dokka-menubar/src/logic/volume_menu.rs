//! Menú de salidas de una app: abre, resalta, elige y cierra.
//!
//! Es el `dropdown_menu` compacto tal cual: filas con
//! `volume_output_rows`, posición con `volume_output_menu_bounds` y
//! traducción con `volume_output_choice`. Mientras está abierto se queda con
//! la entrada; soltar sobre el botón que lo abrió no elige.

use dokka_components::dropdown_menu::{
    DropdownDrop, DropdownStyle, dropdown_menu, dropdown_menu_hit, dropdown_menu_next,
};
use dokka_components::volume_panel::{
    volume_output_button, volume_output_choice, volume_output_menu_bounds, volume_output_rows,
};
use dokka_scene::{Overlay, Rect};

use crate::{Menubar, MenubarAction};

/// Menú de salidas de una app del mezclador.
#[derive(Debug)]
pub(crate) struct VolumeOutputMenu {
    /// App de cuyo botón salió.
    pub(crate) app: usize,
    pub(crate) drop: DropdownDrop,
    pub(crate) highlighted: Option<usize>,
    /// Dónde se pulsó el botón, mientras no se suelte.
    pub(crate) held_from: Option<(f32, f32)>,
}

/// Lo que hay que arrastrar desde el botón para elegir al soltar.
const DRAG: f32 = 8.0;

impl Menubar {
    /// Abre el menú de salidas de la app desde su botón.
    pub(crate) fn open_volume_menu(&mut self, index: usize, at: (f32, f32)) {
        if index >= self.audio_apps.len() {
            return;
        }
        let mut drop = DropdownDrop::default();
        drop.set(true);
        self.volume_menu = Some(VolumeOutputMenu {
            app: index,
            drop,
            highlighted: None,
            held_from: Some(at),
        });
        self.volume_hovered = None;
    }

    /// `true` si el menú está abierto y se queda con la entrada.
    pub fn volume_menu_open(&self) -> bool {
        self.volume_menu
            .as_ref()
            .is_some_and(|menu| menu.drop.is_open())
    }

    /// Filas del menú de la app abierta, con la elegida marcada.
    fn menu_rows(&self) -> Option<Vec<dokka_components::dropdown_menu::DropdownRow>> {
        let menu = self.volume_menu.as_ref()?;
        let chosen = self
            .app_volumes()
            .get(menu.app)
            .and_then(|app| app.output);
        Some(volume_output_rows(&self.audio_outputs, &[], chosen))
    }

    fn menu_button(&self, index: usize) -> Option<Rect> {
        let bounds = self.tray_bounds()?;
        let apps = self.app_volumes();
        let mixer = self.volume_mixer_for(&apps)?;
        volume_output_button(bounds, index, &self.audio_outputs, &mixer)
    }

    /// Dónde va el menú abierto en esta pantalla.
    pub(crate) fn volume_menu_bounds(&self, screen: Rect) -> Option<Rect> {
        let menu = self.volume_menu.as_ref()?;
        let button = self.menu_button(menu.app)?;
        let rows = self.menu_rows()?;
        Some(volume_output_menu_bounds(button, &rows, screen))
    }

    /// Resalta la fila bajo el cursor con el menú abierto.
    pub(crate) fn volume_menu_hover(&mut self, x: f32, y: f32, bar_width: f32) {
        let screen = Rect {
            x: 0.0,
            y: 0.0,
            width: bar_width,
            height: 10_000.0,
        };
        let bounds = self.volume_menu_bounds(screen);
        let rows = self.menu_rows();
        let highlighted = match (bounds, rows) {
            (Some(bounds), Some(rows)) => {
                dropdown_menu_hit(DropdownStyle::Compact, &rows, bounds, x, y)
            }
            _ => None,
        };
        if let Some(menu) = self.volume_menu.as_mut() {
            menu.highlighted = highlighted;
        }
    }

    /// Clic con el menú abierto: elige o cierra. Soltar sobre el botón que
    /// lo abrió sin arrastrar lo deja abierto.
    pub(crate) fn volume_menu_click(
        &mut self,
        x: f32,
        y: f32,
        bar_width: f32,
        screen_height: f32,
    ) -> Option<MenubarAction> {
        let screen = Rect {
            x: 0.0,
            y: 0.0,
            width: bar_width,
            height: screen_height,
        };
        let bounds = self.volume_menu_bounds(screen)?;
        let rows = self.menu_rows()?;
        let row = dropdown_menu_hit(DropdownStyle::Compact, &rows, bounds, x, y);
        let Some(menu) = self.volume_menu.as_mut() else {
            return None;
        };
        // Desde el botón, solo cuenta si se arrastró hasta la opción.
        let click_on_button = menu
            .held_from
            .take()
            .is_some_and(|(from_x, from_y)| (x - from_x).hypot(y - from_y) <= DRAG);
        if click_on_button {
            return None;
        }
        let Some(row) = row else {
            // Fuera del menú: se cierra sin elegir.
            self.volume_menu = None;
            return None;
        };
        let choice = volume_output_choice(row);
        let Some(choice) = choice else {
            return None;
        };
        let app = menu.app;
        self.volume_menu = None;
        let app_id = self.audio_app_id(app)?;
        let output_id = match choice {
            None => None,
            Some(index) => self.audio_output_id(index),
        };
        Some(MenubarAction::VolumeSetAppOutput(app_id, output_id))
    }

    /// El menú como `submenu` sobre el panel, con su resaltado.
    pub(crate) fn volume_submenu(&self, screen: Rect) -> Option<Overlay> {
        let menu = self.volume_menu.as_ref()?;
        if !menu.drop.is_open() {
            return None;
        }
        let rows = self.menu_rows()?;
        let bounds = self.volume_menu_bounds(screen)?;
        Some(dropdown_menu(
            &self.theme,
            DropdownStyle::Compact,
            bounds,
            &rows,
            menu.highlighted,
        ))
    }

    /// `true` si el punto cae en el menú abierto.
    pub(crate) fn volume_menu_contains(&self, x: f32, y: f32, screen: Rect) -> bool {
        let Some(bounds) = self.volume_menu_bounds(screen) else {
            return false;
        };
        self.volume_menu_open()
            && x >= bounds.x
            && x <= bounds.x + bounds.width
            && y >= bounds.y
            && y <= bounds.y + bounds.height
    }

    /// Avanza la gota del menú; `true` mientras cambie.
    pub(crate) fn tick_volume_menu(&mut self, seconds: f32) -> bool {
        let Some(menu) = self.volume_menu.as_mut() else {
            return false;
        };
        let moving = menu.drop.tick(seconds);
        if !menu.drop.is_visible() {
            self.volume_menu = None;
        }
        moving
    }

    /// Flechas del teclado: la siguiente opción del menú, dando la vuelta.
    pub fn step_volume_menu(&mut self, down: bool) {
        let rows = self.menu_rows();
        let Some(menu) = self.volume_menu.as_mut() else {
            return;
        };
        let Some(rows) = rows else {
            return;
        };
        menu.highlighted = dropdown_menu_next(&rows, menu.highlighted, down);
    }

    /// Enter con el menú abierto: elige la opción resaltada.
    pub fn confirm_volume_menu(&mut self) -> Option<MenubarAction> {
        let menu = self.volume_menu.as_ref()?;
        let row = menu.highlighted?;
        let rows = self.menu_rows()?;
        let choice = volume_output_choice(row)??;
        let app = menu.app;
        self.volume_menu = None;
        let app_id = self.audio_app_id(app)?;
        let output_id = match choice {
            None => None,
            Some(index) => self.audio_output_id(index),
        };
        Some(MenubarAction::VolumeSetAppOutput(app_id, output_id))
    }

    /// Clic con el menú de salidas abierto: es suyo aunque caiga fuera del
    /// panel (elige o cierra sin tocar la fila). `None` si no le toca.
    pub(crate) fn click_volume_menu(
        &mut self,
        x: f32,
        y: f32,
        bar_width: f32,
        screen_height: f32,
    ) -> Option<super::click::MenubarClick> {
        if self.tray_kind() != Some(super::TrayKind::Volume) || !self.volume_menu_open() {
            return None;
        }
        let screen = Rect {
            x: 0.0,
            y: 0.0,
            width: bar_width,
            height: screen_height,
        };
        if !self.tray_contains(x, y) && !self.volume_menu_contains(x, y, screen) {
            return None;
        }
        if let Some(action) = self.volume_click(x, y, bar_width, screen_height) {
            return Some(super::click::MenubarClick::Chosen(action));
        }
        Some(super::click::MenubarClick::TrayKept)
    }
}
