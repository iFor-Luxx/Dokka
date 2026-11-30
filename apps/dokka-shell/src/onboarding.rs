//! Recorrido inicial con `--onboarding`: ventana a pantalla completa.
use std::path::PathBuf;

use dokka_contracts::OnboardingWindow;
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

/// Abre el recorrido si están las páginas; `None` si no (ya avisado).
pub(crate) fn open_onboarding() -> Option<OnboardingViewer> {
    let Some(pages) = pages_dir() else {
        eprintln!("Dokka no pudo mostrar el recorrido: no se encontró la carpeta onboarding");
        return None;
    };
    let mut viewer = OnboardingViewer::new();
    if let Err(error) = viewer.open(&pages) {
        eprintln!("Dokka no pudo mostrar el recorrido: {error}");
        return None;
    }
    Some(viewer)
}
