//! Entrada del menú de salidas: pulsar, mover, soltar y teclado.
//!
//! Copia `input` de `demos/volume_panel/src/menu.rs`: soltar sobre el botón
//! sin arrastrar no elige (`DRAG`), fuera cierra con la gota.

use dokka_components::dropdown_menu::{
    DropdownStyle, dropdown_menu, dropdown_menu_hit, dropdown_menu_next,
};
use dokka_components::volume_panel::volume_output_choice as app_choice;
use dokka_scene::{Overlay, Rect};

use crate::motion::resistance;
use crate::{Menubar, MenubarAction};

use super::volume_menu::{DRAG, SHADOW, contains};

impl Menubar {
    /// Botón abajo con el menú abierto: dentro lo deja pulsado, fuera lo cierra.
    pub(crate) fn volume_menu_press(&mut self, x: f32, y: f32, bar_width: f32) {
        let screen = Rect {
            x: 0.0,
            y: 0.0,
            width: bar_width,
            height: 10_000.0,
        };
        let bounds = self.volume_menu_bounds(screen);
        let rows = self.menu_rows();
        let Some(menu) = self.volume_menu.as_mut() else {
            return;
        };
        let (Some(bounds), Some(rows)) = (bounds, rows) else {
            return;
        };
        if contains(bounds, x, y) {
            menu.highlighted = dropdown_menu_hit(DropdownStyle::Compact, &rows, bounds, x, y);
            menu.pushed_from = Some((x, y));
        } else {
            menu.drop.set(false);
        }
    }

    /// Resalta la fila bajo el cursor; pulsado cede hacia el arrastre.
    pub(crate) fn volume_menu_hover(&mut self, x: f32, y: f32, bar_width: f32) {
        let screen = Rect {
            x: 0.0,
            y: 0.0,
            width: bar_width,
            height: 10_000.0,
        };
        let bounds = self.volume_menu_bounds(screen);
        let rows = self.menu_rows();
        let (Some(bounds), Some(rows)) = (bounds, rows) else {
            return;
        };
        let row = dropdown_menu_hit(DropdownStyle::Compact, &rows, bounds, x, y);
        if let Some(menu) = self.volume_menu.as_mut() {
            if let Some((from_x, from_y)) = menu.pushed_from {
                menu.flex.1 = resistance(x - from_x);
                menu.flex.2 = resistance(y - from_y);
            }
            menu.highlighted = row;
        }
    }

    /// Suelta el botón: elige o cierra. Sobre el botón sin arrastrar no elige.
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
        let menu = self.volume_menu.as_mut()?;
        let click_on_button = menu
            .held_from
            .take()
            .is_some_and(|(from_x, from_y)| (x - from_x).hypot(y - from_y) <= DRAG);
        menu.pushed_from = None;
        if click_on_button {
            return None;
        }
        let row = row?;
        let choice = app_choice(row)?;
        let app = menu.app;
        menu.drop.set(false);
        Some(MenubarAction::VolumeSetAppOutput(app, choice))
    }

    /// El menú como `submenu`: gota al abrir/cerrar, resaltado que se desliza
    /// y flexión al pulsar.
    pub(crate) fn volume_submenu(&self, screen: Rect) -> Option<Overlay> {
        let menu = self.volume_menu.as_ref()?;
        if !menu.drop.is_visible() {
            return None;
        }
        let theme = self.menu_theme();
        let rows = self.menu_rows()?;
        let bounds = self.volume_menu_bounds(screen)?;
        let mut overlay = dropdown_menu(
            &theme,
            DropdownStyle::Compact,
            bounds,
            &rows,
            menu.highlighted,
        );
        overlay.panel_shadow = Some(SHADOW);
        if !menu.drop.is_settled() {
            let trigger = self.menu_button(menu.app)?;
            let frame = menu.drop.frame(trigger, bounds);
            overlay.fused = vec![dokka_scene::FusedGlass {
                members: Vec::new(),
                outlines: vec![frame.outline],
                look: dokka_scene::Panel {
                    bounds,
                    corner_radius: 20.0,
                    border_width: 1.0,
                    tint: theme.menu.background,
                    border: theme.menu.border,
                },
                source: dokka_scene::GlassSource::Desktop,
            }];
            return Some(overlay);
        }
        if let (Some(highlight), Some(top)) = (overlay.highlight.as_mut(), menu.plate) {
            highlight.bounds.y = bounds.y + top;
        }
        let (scale, x, y) = menu.flex;
        if (scale, x, y) != (1.0, 0.0, 0.0) {
            let trigger = self.menu_button(menu.app)?;
            overlay.scale = scale;
            overlay.origin = (
                trigger.x + trigger.width / 2.0 + x,
                trigger.y + trigger.height / 2.0 + y,
            );
        }
        Some(overlay)
    }

    /// `true` si el punto cae en el menú abierto.
    pub(crate) fn volume_menu_contains(&self, x: f32, y: f32, screen: Rect) -> bool {
        let Some(bounds) = self.volume_menu_bounds(screen) else {
            return false;
        };
        self.volume_menu
            .as_ref()
            .is_some_and(|menu| menu.covers(bounds, x, y))
    }

    /// Avanza la gota del menú; `true` mientras cambie.
    pub(crate) fn tick_volume_menu(&mut self, seconds: f32) -> bool {
        let theme = self.menu_theme();
        let outputs = self.audio_outputs.clone();
        let Some(menu) = self.volume_menu.as_mut() else {
            return false;
        };
        let moving = menu.tick(seconds, &outputs, &theme);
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
        let choice = app_choice(row)?;
        let app = menu.app;
        if let Some(open) = self.volume_menu.as_mut() {
            open.drop.set(false);
        }
        Some(MenubarAction::VolumeSetAppOutput(app, choice))
    }

    /// Clic con el menú abierto: es suyo aunque caiga fuera del panel.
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
