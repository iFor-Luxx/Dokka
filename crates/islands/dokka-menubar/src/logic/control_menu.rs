//! Menú de clic derecho sobre una pieza del Centro de control.
//!
//! Clic derecho sobre una pieza visible (dentro y fuera del modo editar)
//! abre un menú pequeño junto al cursor con el cristal de `menu_panel`:
//! las filas "Pequeño", "Mediano" y "Grande" solo si la pieza admite más de
//! un tamaño (`ControlItem::sizes`, con la marca en el actual), un separador,
//! "Añadir a la barra superior" solo si la pieza tiene icono de barra
//! (`ControlItem::bar_item`) aún apagado y "Quitar".
//!
//! Elegir tamaño o quitar cambia el arreglo y avisa `ControlsChanged` (el
//! shell lo guarda por el mismo camino que Preferencias); añadir avisa
//! `ShowInMenubar`. El menú se cierra al elegir, al hacer clic fuera o con
//! Esc, y mientras está abierto el resto del panel no responde (modal ligero)
//! ni el cierre solo por inactividad actúa.

use dokka_components::control_center_panel::control_item_at;
use dokka_components::menu_panel::{MenuRow, menu_overlay, menu_row_at, menu_size};
use dokka_model::{ControlArrangement, ControlItem, ControlSize, MenubarItem, MenubarPreferences};
use dokka_scene::{Overlay, Rect};
use dokka_theme::control_menu as measures;

use super::click::MenubarClick;
use super::pointer::hit;
use super::tray::TrayKind;
use crate::{Menubar, MenubarAction};

/// Menú de pieza abierto: pieza, filas con su acción por fila, panel junto
/// al cursor, sitio de la punta y fila resaltada.
#[derive(Debug, Clone)]
pub(crate) struct OpenControlMenu {
    pub(crate) item: ControlItem,
    pub(crate) rows: Vec<MenuRow>,
    pub(crate) actions: Vec<Option<ControlMenuAction>>,
    pub(crate) panel: Rect,
    pub(crate) tip: f32,
    pub(crate) highlighted: Option<usize>,
}

/// Lo que hace cada fila elegible del menú de pieza.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ControlMenuAction {
    SetSize(ControlSize),
    ShowInMenubar(MenubarItem),
    Hide,
}

/// Filas del menú de esta pieza con su acción por fila (los separadores
/// llevan `None`, como en el menú del icono). Los tamaños solo si admite
/// más de uno; "Añadir a la barra superior" solo con icono de barra aún
/// apagado (si ya está encendido no sale la fila: el menú no tiene filas
/// atenuadas); "Quitar" siempre.
pub(crate) fn control_menu_rows(
    item: ControlItem,
    arrangement: &ControlArrangement,
    shown: &MenubarPreferences,
) -> (Vec<MenuRow>, Vec<Option<ControlMenuAction>>) {
    let mut rows = Vec::new();
    let mut actions = Vec::new();
    let sizes = item.sizes();
    if sizes.len() > 1 {
        let current = arrangement.size(item);
        for size in sizes {
            rows.push(MenuRow::checked(size_label(*size), *size == current));
            actions.push(Some(ControlMenuAction::SetSize(*size)));
        }
        rows.push(MenuRow::Separator);
        actions.push(None);
    }
    if let Some(bar) = item.bar_item()
        && !bar_enabled(shown, bar)
    {
        rows.push(MenuRow::item("Añadir a la barra superior"));
        actions.push(Some(ControlMenuAction::ShowInMenubar(bar)));
    }
    rows.push(MenuRow::item("Quitar"));
    actions.push(Some(ControlMenuAction::Hide));
    (rows, actions)
}

/// Nombre de cada tamaño en el menú.
fn size_label(size: ControlSize) -> &'static str {
    match size {
        ControlSize::Small => "Pequeño",
        ControlSize::Medium => "Mediano",
        ControlSize::Large => "Grande",
    }
}

/// `true` si este icono de la barra ya está encendido en Preferencias.
/// Como en `apply_show_in_menubar`: solo el ajuste manda, sin mirar si hay
/// canción o aparatos (lo más simple: si ya está encendido, la fila no sale).
fn bar_enabled(shown: &MenubarPreferences, item: MenubarItem) -> bool {
    match item {
        MenubarItem::Battery => shown.battery,
        MenubarItem::Volume => shown.volume,
        MenubarItem::Network => shown.network,
        MenubarItem::Music => shown.music,
        MenubarItem::Language => shown.language,
        MenubarItem::Search => shown.search,
        MenubarItem::ControlCenter => shown.control_center,
        MenubarItem::BackgroundApps => shown.background_apps,
    }
}

impl Menubar {
    /// `true` si el menú de pieza está abierto.
    pub fn is_control_menu_open(&self) -> bool {
        self.control_menu.is_some()
    }

    /// Cierra el menú de pieza sin tocar el panel. Devuelve si estaba abierto
    /// (el shell lo usa para cerrar primero el menú con Esc o al perder foco).
    pub fn close_control_menu(&mut self) -> bool {
        if self.control_menu.is_some() {
            self.control_menu = None;
            true
        } else {
            false
        }
    }

    /// Panel del menú de pieza, para las zonas activas de la ventana.
    pub(crate) fn control_menu_panel(&self) -> Option<Rect> {
        self.control_menu.as_ref().map(|menu| menu.panel)
    }

    /// Abre el menú sobre la pieza bajo el punto, junto al cursor. Sin centro
    /// abierto, cerrándose o fuera de sus piezas no hace nada. Otro clic
    /// derecho lo mueve al nuevo sitio.
    pub(crate) fn open_control_menu(
        &mut self,
        x: f32,
        y: f32,
        bar_width: f32,
        screen_height: f32,
    ) -> bool {
        if self.tray_kind() != Some(TrayKind::ControlCenter) || self.is_control_closing() {
            return false;
        }
        let Some(bounds) = self.tray_bounds() else {
            return false;
        };
        let Some(item) = control_item_at(bounds, &self.control_props(), x, y) else {
            return false;
        };
        let (rows, actions) = control_menu_rows(item, &self.shown.controls, &self.shown);
        let size = menu_size(&rows);
        let panel = measures::control_menu_place(x, y, size, bar_width, screen_height);
        self.control_menu = Some(OpenControlMenu {
            item,
            rows,
            actions,
            panel,
            tip: x,
            highlighted: None,
        });
        // Abrir es uso: no arrastra nada, reinicia la cuenta de inactividad
        // y el cursor cuenta como dentro para que no cierre solo.
        self.dragging_slider = false;
        self.dragging_brightness = false;
        self.control_idle_ticks = 0;
        self.control_cursor_inside = true;
        true
    }

    /// Clic derecho sobre la barra con el centro abierto: en una pieza abre
    /// su menú; en el botón del centro con todo cerrado abre el panel como
    /// el clic izquierdo (igual que el segundo plano). Lo demás no hace nada.
    pub fn control_right_clicked(
        &mut self,
        x: f32,
        y: f32,
        bar_width: f32,
        screen_height: f32,
    ) -> bool {
        if self.tray_kind() == Some(TrayKind::ControlCenter) && self.tray_contains(x, y) {
            return self.open_control_menu(x, y, bar_width, screen_height);
        }
        if self.tray_kind().is_none()
            && self.tray_kind_at(bar_width, x, y) == Some(TrayKind::ControlCenter)
        {
            self.open_control_center(bar_width);
        }
        false
    }

    /// Clic izquierdo con el menú abierto (modal ligero): en una fila aplica
    /// su acción y cierra; fuera cierra y el panel sigue sin hacer nada más.
    pub(crate) fn click_over_control_menu(&mut self, x: f32, y: f32) -> MenubarClick {
        let chosen = self
            .control_menu
            .as_ref()
            .and_then(|menu| menu_row_at(&menu.rows, menu.panel, x, y));
        if let Some(index) = chosen {
            let item = self.control_menu.as_ref().map(|menu| menu.item);
            let action = self
                .control_menu
                .as_ref()
                .and_then(|menu| menu.actions.get(index).copied())
                .flatten();
            self.control_menu = None;
            let Some(item) = item else {
                return MenubarClick::TrayKept;
            };
            match action {
                Some(ControlMenuAction::SetSize(size)) => {
                    let mut arrangement = self.shown.controls;
                    if arrangement.set_size(item, size) {
                        self.shown.controls = arrangement;
                        self.resize_control_center();
                        return MenubarClick::Chosen(MenubarAction::ControlsChanged(arrangement));
                    }
                    // El tamaño actual: solo se cierra, sin avisar.
                    return MenubarClick::TrayKept;
                }
                Some(ControlMenuAction::ShowInMenubar(bar)) => {
                    return MenubarClick::Chosen(MenubarAction::ShowInMenubar(bar));
                }
                Some(ControlMenuAction::Hide) => {
                    let arrangement = self.hide_control(item);
                    return MenubarClick::Chosen(MenubarAction::ControlsChanged(arrangement));
                }
                None => return MenubarClick::TrayKept,
            }
        }
        self.control_menu = None;
        MenubarClick::TrayKept
    }

    /// Movimiento con el menú abierto: solo se mueve el resaltado del menú.
    pub(crate) fn move_over_control_menu(&mut self, x: f32, y: f32, bar_width: f32) {
        let Some(menu) = self.control_menu.as_mut() else {
            return;
        };
        if let Some(index) = menu_row_at(&menu.rows, menu.panel, x, y) {
            menu.highlighted = Some(index);
            return;
        }
        menu.highlighted = None;
        self.icon_hovered = hit(x, y, &self.icon_hit());
        self.clock_hovered = hit(x, y, &self.clock_hit(bar_width));
        self.tray_hovered = self.tray_kind_at(bar_width, x, y);
        self.update_hovered = self.update_hit(bar_width, x, y);
        self.update_button = None;
    }

    /// Dibuja el menú encima del centro: funde su cristal, resaltado, textos
    /// e iconos en el mismo `Overlay` (la escena solo tiene hueco para el
    /// centro más la galería). Sin menú no toca nada.
    pub(crate) fn control_menu_overlay_into(&self, base: &mut Overlay) {
        let Some(menu) = &self.control_menu else {
            return;
        };
        let overlay = menu_overlay(
            &self.theme,
            &self.chevrons,
            &self.checks,
            menu.panel,
            menu.tip,
            &menu.rows,
            menu.highlighted,
        );
        base.flat_panels.push(overlay.panel);
        base.highlight = overlay.highlight;
        base.pointer = overlay.pointer;
        base.dividers.extend(overlay.dividers);
        base.texts.extend(overlay.texts);
        base.icons.extend(overlay.icons);
    }
}
