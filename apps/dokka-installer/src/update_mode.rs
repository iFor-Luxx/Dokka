//! Final de la actualización: cierre solo o reapertura si falló.

use crate::run::Ui;

/// Cuánto se muestra "Dokka se actualizó" antes de cerrar sola la ventana.
const UPDATE_DONE_SECONDS: f32 = 1.5;

/// `true` si la actualización terminó y ya pasó el momento de despedida.
pub(crate) fn update_finished(ui: &Ui) -> bool {
    if ui.setup.screen() != dokka_setup::Screen::UpdateDone {
        return false;
    }
    match ui.update_done_at {
        Some(done_at) => done_at.elapsed().as_secs_f32() >= UPDATE_DONE_SECONDS,
        None => false,
    }
}

/// Reabre Dokka tras una actualización fallida, sin hacer ruido si no puede.
pub(crate) fn relaunch_after_failed_update() {
    use dokka_contracts::Installer;
    let installer = dokka_win_install::WindowsInstaller::new(crate::PAYLOAD);
    let _ = installer.launch_dokka();
}
