use std::path::Path;

use crate::ContractError;

/// Muestra el recorrido inicial de Dokka sobre la pantalla del usuario.
pub trait OnboardingWindow {
    /// Retira las ventanas abiertas, muestra el recorrido servido desde
    /// `pages` y espera hasta que llega a la bienvenida (que sigue abierta por
    /// su cuenta) o se cierra. Devuelve lo elegido como líneas `clave=valor`
    /// del archivo de preferencias; `None` si no se llegó a elegir.
    fn run(&mut self, pages: &Path) -> Result<Option<String>, ContractError>;
}
