//! Arranque del trabajo elegido: instalar, actualizar o desinstalar.

use dokka_win_surface::InstallerWindow;

use crate::run::{Ui, WAKE_MESSAGE, draw};
use crate::worker::{spawn_install, spawn_uninstall};

/// Empieza el trabajo elegido si no hay otro en curso.
pub(crate) fn start_work(window: &mut InstallerWindow, ui: &mut Ui, uninstall: bool) {
    if ui.setup.is_working() {
        return;
    }
    if uninstall {
        ui.setup.start_uninstall();
    } else {
        ui.setup.start_install();
    }
    draw(ui);
    launch_work(window, ui);
}

/// Lanza el hilo del trabajo según la pantalla actual.
pub(crate) fn launch_work(window: &mut InstallerWindow, ui: &mut Ui) {
    if ui.setup.screen() == dokka_setup::Screen::Uninstalling {
        spawn_uninstall(
            ui.setup.remove_settings(),
            ui.sender.clone(),
            window.waker(WAKE_MESSAGE),
        );
    } else {
        spawn_install(
            ui.setup.start_with_windows(),
            ui.setup.desktop_shortcut(),
            ui.sender.clone(),
            window.waker(WAKE_MESSAGE),
        );
    }
}
