use dokka_model::AudioApp;

use crate::ContractError;

/// Volumen, silencio y salida de cada app que suena.
///
/// Se llama desde el hilo de la interfaz: ninguna operación puede esperar
/// a otro programa.
pub trait AudioApps {
    fn apps(&self) -> Result<Vec<AudioApp>, ContractError>;
    /// `level` de 0 a 1; fuera de rango se recorta.
    fn set_app_level(&self, id: &str, level: f32) -> Result<(), ContractError>;
    fn set_app_muted(&self, id: &str, muted: bool) -> Result<(), ContractError>;
    /// `None` vuelve a la predeterminada.
    fn set_app_output(&self, id: &str, output: Option<&str>) -> Result<(), ContractError>;
}
