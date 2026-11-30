use std::path::Path;

use crate::ContractError;

/// Muestra el recorrido inicial de Dokka a pantalla completa.
pub trait OnboardingWindow {
    /// Abre el recorrido servido desde `pages` y vuelve sin esperar.
    /// La ventana se cierra sola; cerrarla no cierra Dokka.
    fn open(&mut self, pages: &Path) -> Result<(), ContractError>;

    /// Lo elegido en el recorrido, una sola vez: líneas `clave=valor` como
    /// las del archivo de preferencias. `None` si no ha llegado nada nuevo.
    fn take_choices(&mut self) -> Option<String>;
}
