//! Recorrido inicial (la primera vez, o con `--onboarding`), antes de que
//! Dokka dibuje nada.
use std::path::PathBuf;

use dokka_config::{OnboardingMarker, PreferencesFile, apply_preference_lines};
use dokka_contracts::{ContractError, OnboardingWindow, PreferencesStore};
use dokka_win_webview::OnboardingViewer;

use crate::taskbar_mode::{hide_taskbar_window, show_taskbar_window};

/// Carpeta con las páginas: las que lleva el ejecutable o `onboarding` a su lado.
fn pages_dir() -> Option<PathBuf> {
    if let Some(folder) = crate::onboarding_pages::extract_pages() {
        return Some(folder);
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        let next_to_exe = dir.join("onboarding");
        if next_to_exe.join("index.html").is_file() {
            return Some(next_to_exe);
        }
    }
    debug_pages_dir()
}

/// En depuración, la web compilada del repositorio como alternativa.
#[cfg(debug_assertions)]
fn debug_pages_dir() -> Option<PathBuf> {
    let fallback =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../web-effects/onboarding/dist");
    fallback.join("index.html").is_file().then_some(fallback)
}

/// Fuera de depuración no hay rutas locales: solo vale junto al ejecutable.
#[cfg(not(debug_assertions))]
fn debug_pages_dir() -> Option<PathBuf> {
    None
}

/// Muestra el recorrido si es la primera vez o se pide con `--onboarding`.
pub(crate) fn run_onboarding_if_needed() {
    let marker = OnboardingMarker::in_user_folder().ok();
    let asked = std::env::args().any(|arg| arg == "--onboarding");
    if asked || marker.as_ref().is_some_and(OnboardingMarker::is_first_run) {
        run_onboarding(marker.as_ref());
    }
}

/// Muestra el recorrido y espera hasta la bienvenida; lo elegido queda guardado
/// para que el arranque normal lo lea mientras ella sigue en pantalla. Un fallo se avisa y Dokka sigue.
fn run_onboarding(marker: Option<&OnboardingMarker>) {
    let Some(pages) = pages_dir() else {
        eprintln!("Dokka no pudo mostrar el recorrido: no se encontró la carpeta onboarding");
        return;
    };
    // La barra de Windows se aparta mientras dura el recorrido y vuelve siempre;
    // después el arranque normal aplica el modo guardado.
    hide_taskbar_window();
    let shown = OnboardingViewer::new().run(&pages);
    show_taskbar_window();
    // Si no se pudo mostrar, queda pendiente para el próximo arranque.
    if shown.is_ok()
        && let Some(marker) = marker
        && let Err(error) = marker.mark_shown()
    {
        eprintln!("Dokka no pudo recordar que ya mostró el recorrido: {error}");
    }
    match shown {
        Ok(Some(choices)) => {
            if let Err(error) = save(&choices) {
                eprintln!("Dokka no pudo guardar lo elegido: {error}");
            }
        }
        Ok(None) => {}
        Err(error) => eprintln!("Dokka no pudo mostrar el recorrido: {error}"),
    }
}

/// Cambia solo lo elegido sobre lo que ya estaba guardado.
fn save(choices: &str) -> Result<(), ContractError> {
    let file = PreferencesFile::in_user_folder()?;
    let mut preferences = file.load()?;
    apply_preference_lines(&mut preferences, choices);
    file.save(&preferences)
}
