//! Fotograma de animación: avanza el dock y los paneles.

use std::error::Error;

use dokka_win_surface::Surface;

use crate::dock_session::DockSession;

/// Avanza un fotograma.
pub(crate) fn handle_frame(
    session: &mut DockSession,
    surface: &mut Surface,
    seconds: f32,
) -> Result<(), Box<dyn Error>> {
    session.dock.advance(seconds);
    // El movimiento de piezas del centro avanza aquí; pide fotogramas
    // mientras algo se desliza o aterriza (ver `is_animating`).
    session.menubar.advance_control_motion(seconds);
    // El volumen nuevo (tiradores, silencio, despliegue y menú) también
    // avanza por fotogramas mientras algo se mueve.
    session.menubar.tick_volume(seconds);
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
    // El interruptor de Preferencias se hincha en gota y cruza solo mientras
    // alguna lente se mueve; en reposo no pide fotogramas.
    if session.settings.is_open() && session.settings.switches_animating() {
        session.settings.tick_switches(seconds);
    }
    Ok(())
}
