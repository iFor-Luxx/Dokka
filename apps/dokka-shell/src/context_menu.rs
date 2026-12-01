//! Menús del clic derecho: sobre una app o sobre la línea separadora.

use std::error::Error;

use dokka_contracts::AppLauncher;
use dokka_dock::MenuAction;
use dokka_win_apps::system_place;
use dokka_win_control::show_desktop;
use dokka_win_surface::Surface;

use crate::dock_session::DockSession;
use crate::pinned_apps::toggle_pin;
use crate::settings::open_or_focus_settings;
use crate::taskbar_mode::{
    hide_taskbar_now, persist_taskbar_mode, show_taskbar_now, show_taskbar_window,
};

/// Abre el menú de ese punto. Otro clic derecho lo mueve al nuevo sitio.
pub(crate) fn open_context_menu(
    session: &mut DockSession,
    surface: &mut Surface,
    x: f32,
    y: f32,
) -> Result<(), Box<dyn Error>> {
    // Al revés que la barra: un menú cierra el otro.
    crate::menubar_dismiss::dismiss_menubar(session, surface);
    if session.dock.is_menu_open() {
        session.dock.close_menu();
    }
    if session.dock.open_menu(
        x,
        y,
        session.state.apps(),
        session.taskbar_hidden(),
        session.taskbar_auto(),
    ) {
        session.previews.close();
        session.dock.pointer_left();
        surface.menu_opened()?;
    } else {
        surface.menu_closed();
    }
    Ok(())
}

/// Ejecuta la opción elegida y cierra el menú.
pub(crate) fn run_menu_action(
    session: &mut DockSession,
    surface: &mut Surface,
    action: MenuAction,
) -> Result<(), Box<dyn Error>> {
    // Se cierra el menú. Si la opción va a mostrar algo, no se devuelve el foco:
    // se hace mientras Dokka aún es la ventana activa, si no Windows puede dejarlo
    // detrás. El resto devuelve el foco como antes.
    if matches!(
        action,
        MenuAction::OpenSettings
            | MenuAction::ActivateWindow(_)
            | MenuAction::OpenApp(_)
            | MenuAction::RunAsAdministrator(_)
            | MenuAction::ShowInFolder(_)
            | MenuAction::OpenDownloads
            | MenuAction::OpenDocuments
            | MenuAction::OpenDesktop
            | MenuAction::OpenPictures
            | MenuAction::OpenTrash
            | MenuAction::EmptyTrash
    ) {
        surface.menu_dismissed();
    } else {
        surface.menu_closed();
    }
    match action {
        MenuAction::AddApp => session.picker.open(),
        MenuAction::ShowTaskbar => {
            show_taskbar_now(session, surface)?;
        }
        MenuAction::HideTaskbar => {
            hide_taskbar_now(session, surface)?;
        }
        MenuAction::TaskbarManual => {
            persist_taskbar_mode(false)?;
            session.set_taskbar_auto(false);
        }
        MenuAction::TaskbarAuto => {
            persist_taskbar_mode(true)?;
            session.set_taskbar_auto(true);
            hide_taskbar_now(session, surface)?;
        }
        MenuAction::ShowDesktop => show_desktop(),
        MenuAction::TaskManager => session
            .launcher
            .launch(&system_place("Administrador de tareas", "taskmgr.exe"))?,
        MenuAction::TaskbarSettings => session
            .launcher
            .launch(&system_place("Barra de tareas", "ms-settings:taskbar"))?,
        MenuAction::Restart => restart(surface)?,
        MenuAction::Quit => quit(surface),
        MenuAction::OpenSettings => open_or_focus_settings(session, surface)?,
        MenuAction::Pin(info) => {
            // Preferencias no se puede fijar al dock.
            if DockSession::is_settings_app(&info) {
                return Ok(());
            }
            toggle_pin(session, info, false)?;
            session.resize(surface)?;
        }
        MenuAction::Unpin(info) => {
            if DockSession::is_settings_app(&info) {
                return Ok(());
            }
            toggle_pin(session, info, true)?;
            session.resize(surface)?;
        }
        other => {
            crate::app_menu_actions::run_app_menu_action(session, surface, other)?;
        }
    }
    Ok(())
}

/// Recoge sin esperar la app elegida en el diálogo y la fija en el dock.
/// Cancelar no hace nada; elegir una ya fijada tampoco.
pub(crate) fn poll_app_picker(
    session: &mut DockSession,
    surface: &mut Surface,
) -> Result<(), Box<dyn Error>> {
    let Some(info) = session.picker.chosen() else {
        return Ok(());
    };
    let already = session
        .state
        .apps()
        .iter()
        .any(|app| app.is_pinned && app.info.id == info.id);
    if !already {
        toggle_pin(session, info, false)?;
        session.resize(surface)?;
    }
    Ok(())
}

/// Lanza de nuevo el ejecutable actual y cierra este.
/// Si no se puede lanzar, no cierra y devuelve el error.
fn restart(surface: &Surface) -> Result<(), Box<dyn Error>> {
    let current = std::env::current_exe()?;
    std::process::Command::new(current).spawn()?;
    quit(surface);
    Ok(())
}

/// Cierra Dokka devolviendo antes la barra de tareas (con su sitio).
fn quit(surface: &Surface) {
    show_taskbar_window();
    surface.close();
}
