//! Hover sobre la fila: abre paneles sin clic tras la espera del tema.
//!
//! La isla decide el temporizador; aquí solo se arma o se apaga en la
//! plataforma. Abrir por hover reutiliza `click_menubar` con el punto
//! guardado, así no se duplica la relectura de datos.

use std::error::Error;

use dokka_menubar::{HoverOutcome, HoverTimer};
use dokka_win_surface::Surface;

use crate::dock_session::DockSession;

/// Aplica en la plataforma lo que pide la isla: mantener, arrancar o parar.
pub(crate) fn apply_hover_timer(surface: &mut Surface, timer: HoverTimer) {
    match timer {
        HoverTimer::Keep => {}
        HoverTimer::Start(milliseconds) => {
            surface.set_menubar_hover_timer(Some(milliseconds));
        }
        HoverTimer::Stop => {
            surface.set_menubar_hover_timer(None);
        }
    }
}

/// Se cumplió la espera de un solo disparo: abre o cierra por hover.
pub(crate) fn hover_elapsed(
    session: &mut DockSession,
    surface: &mut Surface,
) -> Result<(), Box<dyn Error>> {
    match session.menubar.hover_elapsed() {
        HoverOutcome::Open { x, y } => {
            crate::menubar_click::click_menubar(session, surface, x, y)?;
            session.menubar.hover_mark_opened();
        }
        HoverOutcome::Close => {
            crate::menubar_dismiss::dismiss_menubar(session, surface);
        }
        HoverOutcome::Nothing => {}
    }
    Ok(())
}
