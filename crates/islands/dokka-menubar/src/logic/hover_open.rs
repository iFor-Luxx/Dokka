//! Apertura de paneles al pasar el cursor sobre la fila.
//!
//! Sin clic: la espera del tema sobre un icono abre su panel; al salir del
//! icono y del panel hay un margen para cruzar el hueco antes de cerrar.
//! Un clic sobre un panel abierto por hover lo deja fijo. Lo abierto con
//! clic sigue igual.

use dokka_theme::menubar_tray as measures;

use super::TrayKind;
use crate::Menubar;

/// Estado del hover: icono pendiente, punto de apertura y si lo abierto
/// vino por hover o por clic, más si se está contando el cierre.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct HoverOpen {
    pub(crate) candidate: Option<TrayKind>,
    pub(crate) point: (f32, f32),
    pub(crate) by_hover: bool,
    pub(crate) closing: bool,
}

/// Qué debe hacer el temporizador de la plataforma tras mover el cursor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HoverTimer {
    Keep,
    Start(u32),
    Stop,
}

/// Qué pasó al cumplirse el temporizador de un solo disparo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HoverOutcome {
    Nothing,
    Open { x: f32, y: f32 },
    Close,
}

impl Menubar {
    /// Decide el temporizador al moverse el cursor sobre la barra.
    /// No abre ni cierra nada por sí mismo: solo pide arrancar, mantener
    /// o parar la espera de un solo disparo que atiende el shell.
    pub fn hover_update(&mut self, x: f32, y: f32, bar_width: f32) -> HoverTimer {
        if self.menu.is_some()
            || self.calendar.is_some()
            || self.is_control_editing()
            || self.is_gallery_open()
            || self.dragging_slider
        {
            self.hover.candidate = None;
            self.hover.closing = false;
            return HoverTimer::Stop;
        }
        let kind = self.tray_kind_at(bar_width, x, y);
        if !self.is_tray_open() {
            let Some(found) = kind else {
                self.hover.candidate = None;
                self.hover.closing = false;
                return HoverTimer::Stop;
            };
            if self.hover.candidate != Some(found) {
                self.hover.candidate = Some(found);
                self.hover.point = (x, y);
                return HoverTimer::Start(measures::HOVER_OPEN_MILLISECONDS);
            }
            return HoverTimer::Keep;
        }
        if !self.hover.by_hover {
            return HoverTimer::Stop;
        }
        if kind == self.tray_kind() || self.tray_contains(x, y) || self.search_margin_contains(x, y)
        {
            self.hover.candidate = None;
            self.hover.closing = false;
            return HoverTimer::Stop;
        }
        if let Some(other) = kind {
            let is_new = self.hover.candidate != Some(other);
            self.hover.closing = false;
            self.hover.candidate = Some(other);
            self.hover.point = (x, y);
            if is_new {
                return HoverTimer::Start(measures::HOVER_OPEN_MILLISECONDS);
            }
            return HoverTimer::Keep;
        }
        self.hover.candidate = None;
        if self.hover.closing {
            return HoverTimer::Keep;
        }
        self.hover.closing = true;
        HoverTimer::Start(measures::HOVER_CLOSE_MILLISECONDS)
    }

    /// El cursor salió de la ventana de la barra: cuenta el cierre si hay
    /// un panel abierto por hover, si no apaga la espera.
    pub fn hover_left(&mut self) -> HoverTimer {
        if self.is_tray_open() && self.hover.by_hover && !self.hover.closing {
            self.hover.candidate = None;
            self.hover.closing = true;
            return HoverTimer::Start(measures::HOVER_CLOSE_MILLISECONDS);
        }
        self.hover.candidate = None;
        self.hover.closing = false;
        HoverTimer::Stop
    }

    /// Se cumplió la espera: abrir el icono pendiente o cerrar el panel.
    pub fn hover_elapsed(&mut self) -> HoverOutcome {
        if self.hover.closing {
            self.hover.closing = false;
            self.hover.by_hover = false;
            return HoverOutcome::Close;
        }
        let Some(found) = self.hover.candidate.take() else {
            return HoverOutcome::Nothing;
        };
        let (x, y) = self.hover.point;
        let _ = found;
        HoverOutcome::Open { x, y }
    }

    /// Marca lo abierto como venido por hover, para que se cierre al salir.
    /// Solo vale con un panel abierto.
    pub fn hover_mark_opened(&mut self) {
        if self.is_tray_open() {
            self.hover.by_hover = true;
        }
    }

    /// Cancela cualquier espera pendiente, para cuando se pulsa el botón.
    pub fn hover_cancel(&mut self) -> HoverTimer {
        self.hover.candidate = None;
        self.hover.closing = false;
        HoverTimer::Stop
    }
}
