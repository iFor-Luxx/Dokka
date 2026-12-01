//! Aviso de actualización en la barra superior.
//!
//! Un icono con punto naranja a la izquierda de la fila y, una sola vez por
//! aviso, una tarjeta estilo notificación de macOS bajo ese icono con dos
//! botones: "Más tarde" e "Instalar" ("Probar" con versión de prueba).
//! El icono no es ordenable ni sale en Preferencias: no toca `MenubarItem`
//! ni `is_shown`. La tarjeta se queda hasta elegir: sin cierre solo; el clic
//! fuera o Esc equivalen a "Más tarde". "Más tarde" se resuelve dentro;
//! el icono deja `Open` y el botón de instalar deja `Install`, que el shell
//! recoge una vez con `take_update_request`.

use dokka_components::update_card::{UpdateCardHit, UpdateCardProps, update_card_hit};
use dokka_model::UpdateNotice;
use dokka_scene::Rect;
use dokka_theme::{menubar as bar_measures, update_card as measures};

use super::click::MenubarClick;
use crate::Menubar;

/// Pedido de la tarjeta o del icono: abrir la ventana o instalar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateRequest {
    /// Abrir la ventana blanca con lo ya conocido.
    Open,
    /// Descargar e instalar, abriendo la ventana para ver el avance.
    Install,
}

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
        self.update_button = None;
        self.update_hovered = false;
        self.update_requested = None;
    }

    /// Muestra una sola vez la tarjeta pegada al borde derecho bajo la barra, con el mismo cristal
    /// claro que los demás paneles. Cierra el menú, el calendario y la fila.
    /// Con la tarjeta ya vista para este aviso no hace nada.
    pub fn show_update_card(&mut self, bar_width: f32) {
        if self.update_notice.is_none() || self.update_seen {
            return;
        }
        if self.update_cell(bar_width).is_none() {
            return;
        }
        let size = dokka_components::update_card::update_card_size();
        self.menu = None;
        self.icon_hovered = false;
        self.calendar = None;
        self.nav_hovered = None;
        self.clock_hovered = false;
        self.close_tray();
        let x = (bar_width - size.width - dokka_theme::update_card::SCREEN_MARGIN).max(0.0);
        self.update_panel = Some(Rect {
            x,
            y: dokka_theme::menubar::HEIGHT + dokka_theme::menubar::MENU_GAP,
            width: size.width,
            height: size.height,
        });
        self.update_seen = true;
        self.update_button = None;
    }

    /// Permite mostrar de nuevo la tarjeta con el mismo aviso (tras
    /// "Más tarde", para el aviso de pasadas 24 horas).
    pub fn rearm_update_card(&mut self) {
        if self.update_notice.is_none() {
            return;
        }
        self.update_seen = false;
        self.update_button = None;
    }

    /// Pedido único del icono o de la tarjeta, si lo hay.
    pub fn take_update_request(&mut self) -> Option<UpdateRequest> {
        self.update_requested.take()
    }

    /// Cierra la tarjeta sin tocar el aviso (para el Esc y el clic fuera,
    /// que equivalen a "Más tarde"). El icono sigue hasta actualizar.
    pub fn close_update_card(&mut self) {
        self.update_panel = None;
        self.update_button = None;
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

    /// Clic en el icono o en la tarjeta. El icono deja `Open`; "Instalar" o
    /// "Probar" dejan `Install`; "Más tarde" cierra dentro sin pedido; dentro
    /// de la tarjeta fuera de los botones no hace nada; fuera cierra como
    /// "Más tarde" y sigue el camino normal. Sin aviso no hace nada.
    pub(crate) fn update_click(&mut self, x: f32, y: f32, bar_width: f32) -> Option<MenubarClick> {
        self.update_notice.as_ref()?;
        if self.update_hit(bar_width, x, y) {
            self.request_open();
            self.menu = None;
            self.icon_hovered = false;
            self.calendar = None;
            self.nav_hovered = None;
            self.clock_hovered = false;
            self.close_tray();
            return Some(MenubarClick::Dismissed);
        }
        let panel = self.update_panel?;
        match update_card_hit(panel, x, y) {
            Some(UpdateCardHit::Install) => {
                self.request_install();
                self.menu = None;
                self.icon_hovered = false;
                self.calendar = None;
                self.nav_hovered = None;
                self.clock_hovered = false;
                self.close_tray();
                Some(MenubarClick::Dismissed)
            }
            Some(UpdateCardHit::Later) => {
                self.close_update_card();
                Some(MenubarClick::Dismissed)
            }
            Some(UpdateCardHit::Inside) => Some(MenubarClick::TrayKept),
            None => {
                self.close_update_card();
                None
            }
        }
    }

    /// Recuerda el botón bajo el cursor, si la tarjeta está abierta.
    pub(crate) fn update_button_hover(&mut self, x: f32, y: f32) {
        let Some(panel) = self.update_panel else {
            self.update_button = None;
            return;
        };
        self.update_button = match update_card_hit(panel, x, y) {
            Some(UpdateCardHit::Later) => Some(UpdateCardHit::Later),
            Some(UpdateCardHit::Install) => Some(UpdateCardHit::Install),
            _ => None,
        };
    }

    /// Deja `Open` y cierra la tarjeta; el icono sigue hasta actualizar.
    fn request_open(&mut self) {
        self.update_requested = Some(UpdateRequest::Open);
        self.update_panel = None;
        self.update_button = None;
        self.update_hovered = false;
    }

    /// Deja `Install` y cierra la tarjeta; el icono sigue hasta actualizar.
    fn request_install(&mut self) {
        self.update_requested = Some(UpdateRequest::Install);
        self.update_panel = None;
        self.update_button = None;
        self.update_hovered = false;
    }
}

fn contains(area: Rect, x: f32, y: f32) -> bool {
    x >= area.x && x <= area.x + area.width && y >= area.y && y <= area.y + area.height
}
