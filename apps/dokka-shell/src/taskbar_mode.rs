//! Preferencia de la barra: si se oculta sola y si está oculta ahora.
//!
//! Único sitio que oculta o muestra la barra de Windows: esconder la ventana
//! no basta, hay que liberar su sitio con el ocultar automáticamente y
//! recordar con un marcador si lo puso Dokka para quitarlo al mostrar.
//! Los menús, Preferencias, el arranque y el recorrido usan estas ayudas.

use std::error::Error;

use dokka_config::{TaskbarAutohideMarker, TaskbarMode, TaskbarModeFile};
use dokka_win_control::{set_taskbar_autohide, set_taskbar_visible, taskbar_autohide_enabled};
use dokka_win_surface::Surface;

use crate::dock_session::DockSession;

/// Carga si la barra se oculta sola; devuelve si hay que ocultarla ya.
pub(crate) fn load_taskbar_mode(session: &mut DockSession) -> bool {
    let mode = match TaskbarModeFile::in_user_folder().and_then(|file| file.load()) {
        Ok(mode) => mode,
        Err(error) => {
            eprintln!("No se pudo leer el modo de la barra: {error}");
            TaskbarMode::Manual
        }
    };
    let auto = mode == TaskbarMode::Automatic;
    session.set_taskbar_auto(auto);
    if auto {
        session.set_taskbar_hidden(true);
        return true;
    }
    false
}

/// Guarda la preferencia en disco.
pub(crate) fn persist_taskbar_mode(auto: bool) -> Result<(), Box<dyn Error>> {
    let mode = if auto {
        TaskbarMode::Automatic
    } else {
        TaskbarMode::Manual
    };
    TaskbarModeFile::in_user_folder()?.save(mode)?;
    Ok(())
}

/// Oculta la ventana de la barra liberando su sitio en el área útil.
/// Si el usuario ya tenía el ocultar automático, no se toca ni se marca.
/// Si no, se escribe el marcador primero y luego se activa (sin marcador
/// escrito no se activa). Un fallo se avisa y se sigue con la ventana.
pub(crate) fn hide_taskbar_window() {
    match taskbar_autohide_enabled() {
        Some(true) => {}
        Some(false) => match TaskbarAutohideMarker::in_user_folder() {
            Err(error) => {
                eprintln!("No se pudo recordar el ocultar automático: {error}");
            }
            Ok(marker) => {
                if marker.is_marked() {
                    // Ya es de Dokka (p. ej. tras reiniciarse el Explorador).
                    if !set_taskbar_autohide(true) {
                        eprintln!("Dokka no pudo liberar el sitio de la barra");
                    }
                } else if let Err(error) = marker.mark() {
                    eprintln!("No se pudo recordar el ocultar automático: {error}");
                } else if !set_taskbar_autohide(true) {
                    eprintln!("Dokka no pudo liberar el sitio de la barra");
                }
            }
        },
        None => {
            eprintln!("Dokka no pudo leer el ocultar automático de la barra");
        }
    }
    set_taskbar_visible(false);
}

/// Muestra la ventana de la barra y devuelve el sitio si lo liberó Dokka.
/// Sin marcador no se toca el ajuste del usuario. Un fallo se avisa y se
/// sigue; si no se pudo quitar el ajuste se conserva la marca para reintentar.
pub(crate) fn show_taskbar_window() {
    match TaskbarAutohideMarker::in_user_folder() {
        Err(error) => {
            eprintln!("No se pudo leer la marca del ocultar automático: {error}");
        }
        Ok(marker) => {
            if marker.is_marked() {
                if !set_taskbar_autohide(false) {
                    eprintln!("Dokka no pudo devolver el sitio de la barra");
                } else if let Err(error) = marker.unmark() {
                    eprintln!("No se pudo olvidar el ocultar automático: {error}");
                }
            }
        }
    }
    set_taskbar_visible(true);
}

/// Oculta la barra de Windows ya y recoloca el dock.
pub(crate) fn hide_taskbar_now(
    session: &mut DockSession,
    surface: &mut Surface,
) -> Result<(), Box<dyn Error>> {
    hide_taskbar_window();
    session.set_taskbar_hidden(true);
    session.resize(surface)?;
    Ok(())
}

/// Muestra la barra de Windows ya y recoloca el dock.
pub(crate) fn show_taskbar_now(
    session: &mut DockSession,
    surface: &mut Surface,
) -> Result<(), Box<dyn Error>> {
    show_taskbar_window();
    session.set_taskbar_hidden(false);
    session.resize(surface)?;
    Ok(())
}

/// Vuelve a ocultar la barra si Windows la sacó sola (al registrarse iconos o
/// barras, o al reiniciarse el Explorador). Ocultar una ya oculta no hace nada.
/// No escribe en disco ni cambia el ajuste en cada llamada: solo reactiva el
/// ocultar automático si se perdió y la marca dice que lo puso Dokka.
pub(crate) fn keep_taskbar_hidden(session: &DockSession) {
    if !session.taskbar_hidden() {
        return;
    }
    set_taskbar_visible(false);
    if taskbar_autohide_enabled() != Some(false) {
        return;
    }
    let owned = TaskbarAutohideMarker::in_user_folder()
        .map(|marker| marker.is_marked())
        .unwrap_or(false);
    if owned && !set_taskbar_autohide(true) {
        eprintln!("Dokka no pudo liberar el sitio de la barra");
    }
}
