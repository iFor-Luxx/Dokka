//! Recorrido inicial con `--onboarding`, antes de que Dokka dibuje nada.
use std::path::PathBuf;

use dokka_config::{PreferencesFile, apply_preference_lines};
use dokka_contracts::{ContractError, OnboardingWindow, PreferencesStore};
use dokka_win_control::set_taskbar_visible;
use dokka_win_webview::OnboardingViewer;

/// Carpeta con las páginas: `onboarding` junto al ejecutable.
fn pages_dir() -> Option<PathBuf> {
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

/// Muestra el recorrido y espera hasta la bienvenida; lo elegido queda guardado
/// para que el arranque normal lo lea mientras ella sigue en pantalla. Un fallo se avisa y Dokka sigue.
pub(crate) fn run_onboarding() {
    let Some(pages) = pages_dir() else {
        eprintln!("Dokka no pudo mostrar el recorrido: no se encontró la carpeta onboarding");
        return;
    };
    // La barra de Windows se aparta mientras dura el recorrido y vuelve siempre;
    // después el arranque normal aplica el modo guardado.
    set_taskbar_visible(false);
    let shown = OnboardingViewer::new().run(&pages);
    set_taskbar_visible(true);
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
