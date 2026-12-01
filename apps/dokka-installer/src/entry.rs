//! Animación de entrada de la ventana: cuándo bloquea y cuándo se retira.

use dokka_theme::installer as measures;

use crate::run::Ui;

/// Fin de la entrada: lo último entre el fundido de la foto y el contenido.
pub(crate) fn entry_total_seconds() -> f32 {
    let photo_end = measures::ENTRY_MOUNTAINS_SECONDS + measures::ENTRY_PHOTO_FADE_SECONDS;
    let content_end = measures::ENTRY_CONTENT_DELAY_SECONDS + measures::ENTRY_CONTENT_SECONDS;
    photo_end.max(content_end).max(0.0)
}

/// `true` mientras el contenido aún no está visible ni responde a clics.
pub(crate) fn entry_blocked(ui: &Ui) -> bool {
    ui.renderer.entry_running() && ui.entry_start.elapsed().as_secs_f32() < entry_total_seconds()
}

/// Retira fondo y montañas al pasar el tiempo total, sin efectos activos.
pub(crate) fn retire_entry_if_done(ui: &mut Ui) {
    if ui.renderer.entry_running()
        && ui.entry_start.elapsed().as_secs_f32() >= entry_total_seconds()
        && ui.renderer.finish_entry().is_err()
    {
        ui.painted = None;
    }
}
