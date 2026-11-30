use std::path::Path;

use crate::ContractError;

/// Muestra el recorrido inicial de Dokka a pantalla completa.
pub trait OnboardingWindow {
    /// Abre el recorrido servido desde `pages` y vuelve sin esperar.
    /// La ventana se cierra sola; cerrarla no cierra Dokka.
    fn open(&mut self, pages: &Path) -> Result<(), ContractError>;
}
