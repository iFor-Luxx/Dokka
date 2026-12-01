//! Conexión del actualizador: arranque, preferencias y `Tick`.
//!
//! El servicio (`dokka-updater`) busca en su hilo; aquí solo se lee su
//! `status()` y se reparte si cambió: ventana abierta, Preferencias y barra.
//! La tarjeta se queda hasta elegir y vuelve a las 24 h tras "Más tarde"
//! (marcador en disco con hora, salvo demo que sale una vez por arranque).

use dokka_config::{UPDATE_SNOOZE_SECS, UpdateNoticeMarker};
use dokka_contracts::Updates as _;
use dokka_menubar::UpdateRequest;
use dokka_model::{UpdateNotice, UpdateStatus, Version};
use dokka_win_surface::Surface;

use crate::dock_session::DockSession;

/// Espera tras "Más tarde" antes de volver a avisar.
const SNOOZE_SECS: u64 = UPDATE_SNOOZE_SECS;
/// Espera antes de volver a mirar el marcador si aún no toca avisar.
const RETRY_SECS: u64 = 60;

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
    match session.menubar.take_update_request() {
        Some(UpdateRequest::Open) => {
            crate::update_window::open_or_focus_updates(session, surface);
        }
        Some(UpdateRequest::Install) => {
            if let Some(updater) = session.updater.as_ref() {
                updater.install();
            }
            crate::update_window::open_or_focus_updates(session, surface);
        }
        None => {}
    }
}

/// Hora actual en segundos Unix; el reloj lo da el shell.
fn now_unix_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|ago| ago.as_secs())
        .unwrap_or(0)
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
            let notice = UpdateNotice {
                version: release.version,
                is_test: release.is_test,
            };
            if session.update_card_version != Some(release.version) {
                session.update_card_version = Some(release.version);
                session.update_next_check = 0;
            }
            session.menubar.set_update_notice(Some(notice));
        }
        UpdateStatus::UpToDate => {
            session.menubar.set_update_notice(None);
            session.update_card_version = None;
            session.update_next_check = 0;
        }
        UpdateStatus::Failed { release: None, .. } => {
            session.menubar.set_update_notice(None);
            session.update_card_version = None;
            session.update_next_check = 0;
        }
        UpdateStatus::Idle | UpdateStatus::Checking => {}
    }
}

/// Tarjeta que se queda hasta elegir; tras mostrarla recuerda la hora y
/// vuelve a las 24 h. Con demo sale una vez por arranque, sin marcador.
/// No se abre con otro panel, el Launchpad o pantalla completa: se deja.
fn maybe_show_card(session: &mut DockSession, surface: &Surface, status: &UpdateStatus) {
    let UpdateStatus::Available(release) = status else {
        return;
    };
    if session.menubar.is_menu_open()
        || session.menubar.is_calendar_open()
        || session.menubar.is_tray_open()
        || session.menubar.is_update_open()
        || session.launchpad.is_open()
        || surface.is_fullscreen()
    {
        return;
    }
    if session.update_demo {
        session.menubar.show_update_card(surface.menubar_width());
        return;
    }
    let now = now_unix_secs();
    if session.update_next_check != 0 && now < session.update_next_check {
        return;
    }
    let Ok(marker) = UpdateNoticeMarker::in_user_folder() else {
        session.menubar.rearm_update_card();
        session.menubar.show_update_card(surface.menubar_width());
        session.update_next_check = now.saturating_add(SNOOZE_SECS);
        return;
    };
    if !marker.is_due(release.version, now) {
        session.update_next_check = now.saturating_add(RETRY_SECS);
        return;
    }
    session.menubar.rearm_update_card();
    session.menubar.show_update_card(surface.menubar_width());
    if session.menubar.is_update_open() {
        session.update_next_check = now.saturating_add(SNOOZE_SECS);
        if let Err(error) = marker.remember(release.version, now) {
            eprintln!("No se pudo guardar el aviso de versión: {error}");
        }
    }
}
