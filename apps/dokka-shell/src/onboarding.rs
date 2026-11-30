//! Recorrido inicial con `--onboarding`: ventana a pantalla completa.
use std::path::PathBuf;

use dokka_config::apply_preference_lines;
use dokka_contracts::OnboardingWindow;
use dokka_win_surface::Surface;
use dokka_win_webview::OnboardingViewer;

use crate::dock_session::DockSession;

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

/// Si el recorrido ya entregó lo elegido, lo guarda y aplica en el acto.
pub(crate) fn apply_choices(
    viewer: &mut OnboardingViewer,
    session: &mut DockSession,
    surface: &mut Surface,
) {
    let Some(choices) = viewer.take_choices() else {
        return;
    };
    let mut preferences = session.preferences;
    apply_preference_lines(&mut preferences, &choices);
    crate::apply_preferences::apply_preferences(session, surface, preferences);
    // Preferencias guarda su copia: sin esto un cambio allí desharía lo elegido.
    session
        .settings
        .set_values(preferences, session.taskbar_auto());
    crate::menubar::refresh_clock(session);
    if let Err(error) = crate::session_render::render(session, surface) {
        eprintln!("Dokka no pudo redibujar tras el recorrido: {error}");
    }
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
