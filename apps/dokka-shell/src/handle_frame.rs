//! Fotograma de animación: avanza el dock y los paneles.

use std::error::Error;

use dokka_win_surface::Surface;

use crate::dock_session::DockSession;
use crate::frame_stats::{
    TAG_CONTROL, TAG_DOCK, TAG_HIDE, TAG_LAUNCHPAD, TAG_PREVIEWS, TAG_UPDATE,
};

/// Avanza un fotograma.
pub(crate) fn handle_frame(
    session: &mut DockSession,
    surface: &mut Surface,
    seconds: f32,
) -> Result<(), Box<dyn Error>> {
    // La medición sale con un `if` si el diagnóstico está apagado.
    session.frame_stats.begin_frame();
    session.dock.advance(seconds);
    crate::update_window::advance_update(session, seconds);
    // La salida del centro solo cuenta el tiempo hasta su cierre real:
    // la animan las capas de Composition sin repintar por fotograma.
    crate::menubar_dismiss::advance_menubar(session, surface, seconds);
    // El auto-ocultado mueve la ventana: solo mientras anima.
    if session.dock.is_hide_animating() {
        if let Err(error) = session.apply_hide(surface) {
            eprintln!("Dokka no pudo deslizar el dock: {error}");
        }
        // Al volver, el cursor ya está sobre la franja: actualiza la lupa.
        if let Some((x, y)) = surface.cursor_over_dock()
            && !session.dock.is_menu_open()
            && !session.previews.has_panel()
        {
            session.dock.pointer_moved(x, y, session.state.apps());
        }
    }
    if session.launchpad.is_open() {
        session.launchpad.advance(seconds);
        if session.launchpad.close_finished() {
            crate::launchpad::finish_close_launchpad(session, surface);
        }
    }
    if !session.launchpad.is_open() {
        // Si el aviso de salida se perdió, el cursor real manda.
        crate::preview_safety::check_preview_cursor(session, surface);
        session.previews.advance(seconds);
    }
    if session.frame_stats.is_enabled() {
        // Etiquetas deducidas de lo mismo que ya se consulta aquí. Solo se
        // marca el fin de la lógica: el fotograma se cierra tras dibujar.
        let mut tags = 0u8;
        if session.dock.is_hide_animating() {
            tags |= TAG_HIDE;
        } else if session.dock.is_animating() {
            // Lupa, saltos y entrada: todo lo del dock salvo el auto-ocultado.
            tags |= TAG_DOCK;
        }
        if session.launchpad.is_open() {
            tags |= TAG_LAUNCHPAD;
        }
        if session.previews.has_panel() || session.previews.is_waiting() {
            tags |= TAG_PREVIEWS;
        }
        if session.menubar.is_control_closing() || session.menubar.is_control_animating() {
            tags |= TAG_CONTROL;
        }
        if session.update_open
            && session
                .update_window
                .as_ref()
                .is_some_and(|window| window.is_animating())
        {
            tags |= TAG_UPDATE;
        }
        session.frame_stats.end_logic(tags);
    }
    Ok(())
}
