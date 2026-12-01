//! Actualizaciones: de dónde salen y cómo las pide el shell.

use dokka_model::{UpdateFailure, UpdateRelease, UpdateStatus};

/// Lo que solo puede hacer la plataforma. Todo bloquea: se llama desde el
/// hilo del servicio, nunca desde el de la interfaz.
pub trait UpdateSource: Send {
    /// Publicaciones con instalador y firma; `notes` llega vacío.
    fn releases(&self) -> Result<Vec<UpdateRelease>, UpdateFailure>;

    /// Descarga el instalador y comprueba su firma. `progress` recibe los
    /// bytes bajados y devuelve `false` para cancelar; entonces `Ok(false)`.
    fn download(
        &self,
        release: &UpdateRelease,
        progress: &mut dyn FnMut(u64) -> bool,
    ) -> Result<bool, UpdateFailure>;

    /// Abre el instalador ya comprobado en modo actualización.
    fn launch_installer(&self) -> Result<(), UpdateFailure>;
}

/// Actualizaciones sin bloquear: cada orden vuelve enseguida y el resultado
/// se lee en `status`.
pub trait Updates {
    fn status(&self) -> UpdateStatus;
    /// Busca ahora.
    fn check(&self);
    /// La primera llamada con `automatic` ya busca.
    fn set_preferences(&self, automatic: bool, test_versions: bool);
    /// Descarga, comprueba y abre el instalador de la versión disponible.
    fn install(&self);
    /// Cancela una descarga en curso.
    fn cancel(&self);
}
