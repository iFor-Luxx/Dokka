//! Aviso de actualización en la barra superior.
//!
//! Un icono con punto naranja a la izquierda de la fila y, una sola vez por
//! aviso, una tarjeta "Dokka X disponible" con botón "Ver" bajo ese icono.
//! El icono no es ordenable ni sale en Preferencias: no toca `MenubarItem`
//! ni `is_shown`. Pulsar el icono o "Ver" no abre nada aquí: deja un pedido
//! que el shell recoge una vez con `take_update_request` y abre la ventana
//! blanca por su camino.

use dokka_components::update_card::{UpdateCardHit, UpdateCardProps, update_card_hit};
use dokka_model::UpdateNotice;
use dokka_scene::Rect;
use dokka_theme::{menubar as bar_measures, update_card as measures};

use super::click::MenubarClick;
use crate::Menubar;

impl Menubar {
    /// Guarda el aviso pendiente (`None` lo quita con su tarjeta y su pedido).
    /// Un aviso nuevo o distinto rearma la tarjeta única.
    pub fn set_update_notice(&mut self, notice: Option<UpdateNotice>) {
        if self.update_notice == notice {
            return;
        }
        self.update_notice = notice;
        self.update_panel = None;
        self.update_seen = false;
        self.update_ticks = 0;
        self.update_hovered = false;
        self.update_requested = false;
    }

    /// Muestra una sola vez la tarjeta bajo el icono, con el mismo cristal
    /// que los demás paneles. Cierra el menú, el calendario y la fila.
    /// Con la tarjeta ya vista para este aviso no hace nada.
    pub fn show_update_card(&mut self, bar_width: f32) {
        if self.update_notice.is_none() || self.update_seen {
            return;
        }
        let Some(anchor) = self.update_cell(bar_width) else {
            return;
        };
        let size = dokka_components::update_card::update_card_size();
        self.menu = None;
        self.icon_hovered = false;
        self.calendar = None;
        self.nav_hovered = None;
        self.clock_hovered = false;
        self.close_tray();
        self.update_panel = Some(super::tray::tray_place(anchor, size, bar_width));
        self.update_seen = true;
        self.update_ticks = 0;
    }

    /// Un `Tick` (1 s) con la tarjeta abierta: la cierra sola a los segundos
    /// del tema. La cuenta no entra en la huella para no repintar cada segundo.
    /// El shell lo llama una vez por segundo, junto a `tick_search_cursor`.
    pub fn tick_update_card(&mut self) {
        if self.update_panel.is_none() {
            return;
        }
        self.update_ticks = self.update_ticks.saturating_add(1);
        if self.update_ticks >= measures::AUTO_CLOSE_SECONDS {
            self.update_panel = None;
        }
    }

    /// `true` una sola vez tras pulsar el icono o "Ver": el shell abre
    /// entonces la ventana blanca por su camino.
    pub fn take_update_request(&mut self) -> bool {
        std::mem::take(&mut self.update_requested)
    }

    /// Cierra la tarjeta sin tocar el aviso (para el Esc y el clic fuera por
    /// el camino normal). El icono sigue hasta actualizar.
    pub fn close_update_card(&mut self) {
        self.update_panel = None;
        self.update_hovered = false;
    }

    /// `true` si la tarjeta está abierta.
    pub fn is_update_open(&self) -> bool {
        self.update_panel.is_some()
    }

    /// Caja pulsable del icono, a la izquierda de la fila. Solo existe con
    /// aviso: sin aviso no se dibuja ni recibe clics.
    pub(crate) fn update_cell(&self, bar_width: f32) -> Option<Rect> {
        self.update_notice.as_ref()?;
        let leftmost = self
            .tray_cells(bar_width)
            .into_iter()
            .map(|(_, area)| area.x)
            .fold(f32::INFINITY, f32::min);
        let right = if leftmost.is_finite() {
            leftmost
        } else {
            bar_width
                - bar_measures::SIDE_PADDING
                - bar_measures::CLOCK_SLOT
                - dokka_theme::menubar_tray::CLOCK_GAP
        };
        Some(Rect {
            x: (right - measures::BAR_CELL).max(0.0),
            y: 0.0,
            width: measures::BAR_CELL,
            height: bar_measures::HEIGHT,
        })
    }

    /// Rectángulo de la tarjeta abierta, si lo hay.
    pub(crate) fn update_bounds(&self) -> Option<Rect> {
        self.update_panel
    }

    /// `true` si el punto cae en la tarjeta abierta.
    pub fn update_contains(&self, x: f32, y: f32) -> bool {
        let Some(panel) = self.update_panel else {
            return false;
        };
        x >= panel.x && x <= panel.x + panel.width && y >= panel.y && y <= panel.y + panel.height
    }

    /// Fondo suave del icono, al pasar o con su tarjeta abierta.
    pub(crate) fn update_hover_bounds(&self, bar_width: f32) -> Rect {
        let Some(area) = self.update_cell(bar_width) else {
            return Rect {
                x: 0.0,
                y: 0.0,
                width: 0.0,
                height: 0.0,
            };
        };
        Rect {
            x: area.x + (area.width - measures::BAR_ICON_SIDE) / 2.0
                - dokka_theme::menubar_tray::HOVER_PADDING,
            y: (bar_measures::HEIGHT - measures::BAR_ICON_SIDE) / 2.0
                - dokka_theme::menubar_tray::HOVER_PADDING,
            width: measures::BAR_ICON_SIDE + dokka_theme::menubar_tray::HOVER_PADDING * 2.0,
            height: measures::BAR_ICON_SIDE + dokka_theme::menubar_tray::HOVER_PADDING * 2.0,
        }
    }

    /// Datos de la tarjeta para dibujarla, si hay aviso.
    pub(crate) fn update_props(&self) -> Option<UpdateCardProps> {
        self.update_notice.as_ref().map(|notice| UpdateCardProps {
            version: notice.version,
            is_test: notice.is_test,
        })
    }

    /// `true` si el punto cae en el icono de actualización.
    pub(crate) fn update_hit(&self, bar_width: f32, x: f32, y: f32) -> bool {
        let Some(area) = self.update_cell(bar_width) else {
            return false;
        };
        contains(area, x, y)
    }

    /// Clic en el icono o en la tarjeta. El icono y "Ver" dejan el pedido;
    /// dentro de la tarjeta se queda abierta; fuera se cierra y sigue el
    /// camino normal (abrir otro panel). Sin aviso no hace nada.
    pub(crate) fn update_click(
        &mut self,
        x: f32,
        y: f32,
        bar_width: f32,
    ) -> Option<MenubarClick> {
        if self.update_notice.is_none() {
            return None;
        }
        if self.update_hit(bar_width, x, y) {
            self.request_update();
            self.menu = None;
            self.icon_hovered = false;
            self.calendar = None;
            self.nav_hovered = None;
            self.clock_hovered = false;
            self.close_tray();
            return Some(MenubarClick::Dismissed);
        }
        let Some(panel) = self.update_panel else {
            return None;
        };
        match update_card_hit(panel, x, y) {
            Some(UpdateCardHit::View) => {
                self.request_update();
                self.menu = None;
                self.icon_hovered = false;
                self.calendar = None;
                self.nav_hovered = None;
                self.clock_hovered = false;
                self.close_tray();
                Some(MenubarClick::Dismissed)
            }
            Some(UpdateCardHit::Inside) => Some(MenubarClick::TrayKept),
            None => {
                self.close_update_card();
                None
            }
        }
    }

    /// Deja el pedido y cierra la tarjeta; el icono sigue hasta actualizar.
    fn request_update(&mut self) {
        self.update_requested = true;
        self.update_panel = None;
        self.update_hovered = false;
    }
}

fn contains(area: Rect, x: f32, y: f32) -> bool {
    x >= area.x && x <= area.x + area.width && y >= area.y && y <= area.y + area.height
}
