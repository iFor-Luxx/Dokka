//! Reconoce la ventana propia de Preferencias entre las del dock.

use dokka_model::WindowId;
use dokka_win_surface::Surface;

use crate::dock_session::DockSession;

impl DockSession {
    /// Recuerda la ventana propia de Preferencias para incluirla minimizada
    /// en el dock. Solo ella va al dock del proceso propio.
    pub(crate) fn remember_settings_window(&mut self, handle: dokka_win_surface::SurfaceHandle) {
        self.settings_raw = Some(handle.raw().0 as u64);
        self.windows.set_settings_window(handle.raw());
    }

    /// `true` si este identificador bruto es la ventana de Preferencias.
    pub(crate) fn is_settings_window_id(&self, window: u64) -> bool {
        self.settings_raw.is_some_and(|known| known == window)
    }

    /// `true` si esta ventana es la propia de Preferencias.
    pub(crate) fn is_settings_window(&self, window: WindowId, surface: &Surface) -> bool {
        window.value() == surface.settings_handle().raw().0 as u64
    }

    /// `true` si esta app es la ventana de Preferencias (no se fija ni se lanza).
    pub(crate) fn is_settings_app(info: &dokka_model::AppInfo) -> bool {
        info.id.as_str() == dokka_win_tracking::SETTINGS_APP_ID
    }
}
