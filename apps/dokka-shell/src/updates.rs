//! Conexión del actualizador: arranque, preferencias y `Tick`.
//!
//! El servicio (`dokka-updater`) busca en su hilo; aquí solo se lee su
//! `status()` y se reparte si cambió: ventana abierta, Preferencias y barra.
//! La tarjeta sale una sola vez por versión (marcador en disco, salvo demo).

use dokka_config::UpdateNoticeMarker;
use dokka_contracts::Updates as _;
use dokka_model::{UpdateNotice, UpdateStatus, Version};
use dokka_win_surface::Surface;

use crate::dock_session::DockSession;

/// Arranca la parte si se conoce la versión instalada.
/// Sin versión o sin fuente, la parte queda apagada y Dokka sigue igual.
pub(crate) fn setup_updates(session: &mut DockSession) {
    let Some(current) = Version::parse(env!("CARGO_PKG_VERSION")) else {
        eprintln!("Dokka no pudo leer su versión: actualizador apagado");
        return;
    };
    session.update_current = Some(current);
    // Solo en depuración existe el argumento demo.
    #[cfg(debug_assertions)]
    let demo = std::env::args().any(|arg| arg == "--update-demo");
    #[cfg(not(debug_assertions))]
    let demo = false;
    session.update_demo = demo;
    if demo {
        session.updater = Some(dokka_updater::Updater::start(
            Box::new(dokka_updater::DemoSource::new()),
            current,
        ));
    } else if let Err(error) = setup_real_source(session, current) {
        eprintln!("Dokka no pudo arrancar el actualizador: {error}");
        session.updater = None;
        return;
    }
    let theme = (*session.theme).clone();
    session.update_window = Some(dokka_updates::UpdateWindow::new(theme, current));
    session.update_last = UpdateStatus::default();
    sync_update_preferences(session);
}

/// Fuente real de Windows; falla sola sin apagar Dokka.
fn setup_real_source(
    session: &mut DockSession,
    current: Version,
) -> Result<(), Box<dyn std::error::Error>> {
    let source = dokka_win_update::WindowsUpdateSource::new();
    session.updater = Some(dokka_updater::Updater::start(Box::new(source), current));
    Ok(())
}

/// Pasa los hábitos al servicio; la primera llamada ya busca.
pub(crate) fn sync_update_preferences(session: &DockSession) {
    let Some(updater) = session.updater.as_ref() else {
        return;
    };
    updater.set_preferences(
        session.preferences.updates.automatic,
        session.preferences.updates.test_versions,
    );
}

/// `Tick` (1 s): reparte el estado si cambió y gestiona tarjeta y pedidos.
pub(crate) fn tick_updates(session: &mut DockSession, surface: &mut Surface) {
    let status = {
        let Some(updater) = session.updater.as_ref() else {
            return;
        };
        updater.status()
    };
    if status != session.update_last {
        session.update_last = status.clone();
        if session.update_open
            && let Some(window) = session.update_window.as_mut()
        {
            window.set_status(&status);
        }
        session.settings.set_update_status(status.clone());
        apply_notice(session, &status);
    }
    maybe_show_card(session, surface, &status);
    if session.menubar.take_update_request() {
        crate::update_window::open_or_focus_updates(session, surface);
    }
}

/// Traduce el estado a aviso de la barra.
/// `Some` con versión (disponible, bajando, instalando o fallo con versión);
/// `None` al día o fallo sin versión; con `Idle`/`Checking` se conserva.
fn apply_notice(session: &mut DockSession, status: &UpdateStatus) {
    match status {
        UpdateStatus::Available(release)
        | UpdateStatus::Installing(release)
        | UpdateStatus::Downloading { release, .. }
        | UpdateStatus::Failed {
            release: Some(release),
            ..
        } => {
            session.menubar.set_update_notice(Some(UpdateNotice {
                version: release.version,
                is_test: release.is_test,
            }));
        }
        UpdateStatus::UpToDate => {
            session.menubar.set_update_notice(None);
        }
        UpdateStatus::Failed { release: None, .. } => {
            session.menubar.set_update_notice(None);
        }
        UpdateStatus::Idle | UpdateStatus::Checking => {}
    }
}

/// Tarjeta única por versión, salvo demo (siempre al arrancar).
/// No se abre con otro panel, el Launchpad o pantalla completa: se deja.
fn maybe_show_card(session: &mut DockSession, surface: &Surface, status: &UpdateStatus) {
    let UpdateStatus::Available(release) = status else {
        return;
    };
    if session.menubar.is_menu_open()
        || session.menubar.is_calendar_open()
        || session.menubar.is_tray_open()
        || session.launchpad.is_open()
        || surface.is_fullscreen()
    {
        return;
    }
    if session.update_demo {
        session.menubar.show_update_card(surface.menubar_width());
        return;
    }
    let notified = match UpdateNoticeMarker::in_user_folder() {
        Ok(marker) => marker.was_notified(release.version),
        Err(error) => {
            eprintln!("No se pudo leer el aviso de versión: {error}");
            true
        }
    };
    if notified {
        return;
    }
    session.menubar.show_update_card(surface.menubar_width());
    if let Ok(marker) = UpdateNoticeMarker::in_user_folder()
        && let Err(error) = marker.remember(release.version)
    {
        eprintln!("No se pudo guardar el aviso de versión: {error}");
    }
}
