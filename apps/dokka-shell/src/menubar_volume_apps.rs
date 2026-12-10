//! Volumen por app de la barra: lector de Windows y relecturas.
//!
//! La isla guarda la lista y decide el panel; aquí solo se mantiene
//! `WindowsAudioApps` como `Option` en la sesión. Nace apagado y se enciende
//! con Volumen y "Volumen por app" en Preferencias. Solo se consulta con el
//! panel abierto. Un error no cierra Dokka: el mezclador queda en `None` y el
//! panel se muestra sin "Opciones avanzadas".
//!
//! Los iconos salen de `IconCache` como en la energía: por ejecutable.

use std::error::Error;
use std::path::Path;

use dokka_contracts::AudioApps as _;
use dokka_win_audio_apps::WindowsAudioApps;

use crate::dock_session::DockSession;

/// Crea el lector y aplica lo guardado en Preferencias.
/// Llamar una vez al arrancar, antes de dibujar.
pub(crate) fn setup_volume_apps(session: &mut DockSession) {
    session.volume_apps = Some(WindowsAudioApps::new());
    apply_volume_apps(session);
}

/// Aplica los interruptores de volumen y volumen por app.
/// Apagado no se consulta nada y el mezclador queda en `None`.
pub(crate) fn apply_volume_apps(session: &mut DockSession) {
    if !volume_apps_enabled(session) {
        session.volume_apps_last = Vec::new();
        session.menubar.set_audio_apps(Vec::new(), Vec::new());
    }
}

/// `true` si toca consultar: volumen y volumen por app encendidos.
fn volume_apps_enabled(session: &DockSession) -> bool {
    session.preferences.menubar.volume && session.preferences.menubar.volume_apps
}

/// Pasa la lista a la isla solo con el panel abierto y si cambió desde el
/// último `Tick`. Sin preferencia o con error, el mezclador queda en `None`.
pub(crate) fn refresh_volume_apps(session: &mut DockSession) {
    if session.menubar.tray_kind() != Some(dokka_menubar::TrayKind::Volume) {
        return;
    }
    if !volume_apps_enabled(session) {
        return;
    }
    let Some(reader) = session.volume_apps.as_ref() else {
        return;
    };
    match reader.apps() {
        Ok(apps) => {
            if apps == session.volume_apps_last {
                return;
            }
            let icons = apps
                .iter()
                .map(|app| {
                    if app.executable.is_empty() {
                        None
                    } else {
                        session.icons.icon_for(Path::new(&app.executable))
                    }
                })
                .collect();
            session.menubar.set_audio_apps(apps.clone(), icons);
            session.volume_apps_last = apps;
        }
        Err(error) => {
            eprintln!("Dokka no pudo leer el volumen por app: {error}");
            session.volume_apps_last = Vec::new();
            session.menubar.set_audio_apps(Vec::new(), Vec::new());
        }
    }
}

/// Fija el nivel de una app y relee para pintar lo real.
pub(crate) fn set_app_level(
    session: &mut DockSession,
    id: &str,
    level: f32,
) -> Result<(), Box<dyn Error>> {
    if let Some(reader) = session.volume_apps.as_ref() {
        if let Err(error) = reader.set_app_level(id, level) {
            eprintln!("Dokka no pudo cambiar el volumen de la app: {error}");
        }
    }
    session.volume_apps_last = Vec::new();
    refresh_volume_apps(session);
    Ok(())
}

/// Cambia el silencio de una app según lo que muestra la propia barra.
pub(crate) fn toggle_app_mute(session: &mut DockSession, id: &str) -> Result<(), Box<dyn Error>> {
    let muted = session
        .volume_apps_last
        .iter()
        .find(|app| app.id == id)
        .map(|app| !app.is_muted)
        .unwrap_or(true);
    if let Some(reader) = session.volume_apps.as_ref() {
        if let Err(error) = reader.set_app_muted(id, muted) {
            eprintln!("Dokka no pudo cambiar el silencio de la app: {error}");
        }
    }
    session.volume_apps_last = Vec::new();
    refresh_volume_apps(session);
    Ok(())
}

/// Cambia la salida de una app; `None` vuelve a la predeterminada. El panel
/// se queda abierto.
pub(crate) fn set_app_output(
    session: &mut DockSession,
    id: &str,
    output: Option<String>,
) -> Result<(), Box<dyn Error>> {
    if let Some(reader) = session.volume_apps.as_ref() {
        if let Err(error) = reader.set_app_output(id, output.as_deref()) {
            eprintln!("Dokka no pudo cambiar la salida de la app: {error}");
        }
    }
    session.volume_apps_last = Vec::new();
    refresh_volume_apps(session);
    Ok(())
}
