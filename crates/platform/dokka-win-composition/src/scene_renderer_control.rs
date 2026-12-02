//! Salida y entrada del centro de control sobre las capas de la barra.
//!
//! Parte de `SceneRenderer` aparte para mantener cada archivo corto. Las
//! animaciones las crea y lanza Composition una sola vez; si fallan, el shell
//! cierra o abre el centro sin animación.

use crate::CompositionError;
use crate::scene_renderer::SceneRenderer;

impl SceneRenderer {
    /// Lanza la salida del centro por piezas sobre sus capas actuales.
    /// Falla si no hay panel: el shell cierra sin animación.
    pub fn start_control_dismiss(
        &mut self,
        dismiss: &dokka_scene::ControlDismiss,
    ) -> std::result::Result<(), CompositionError> {
        let Some(layers) = self.menubar_layers.as_ref() else {
            return Err(windows::core::Error::from_thread().into());
        };
        Ok(layers.start_control_dismiss(&self.compositor, dismiss)?)
    }

    /// Lanza la entrada del centro desde su icono sobre las capas recién
    /// dibujadas. Si falla, el centro aparece de golpe.
    pub fn start_control_enter(
        &mut self,
        order: &dokka_scene::ControlDismiss,
    ) -> std::result::Result<(), CompositionError> {
        let Some(layers) = self.menubar_layers.as_ref() else {
            return Err(windows::core::Error::from_thread().into());
        };
        Ok(layers.start_control_enter(&self.compositor, order)?)
    }

    /// Descarta las capas de la barra para que la próxima vez se reconstruya
    /// limpio: ninguna reutilizada queda encogida o invisible tras cancelar.
    pub fn cancel_control_dismiss(&mut self) {
        self.menubar_layers = None;
    }
}
