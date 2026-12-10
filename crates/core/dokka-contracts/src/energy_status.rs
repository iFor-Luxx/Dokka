use dokka_model::{EnergyMode, EnergyState};

/// Energía del equipo: alimentación, modo y apps que más gastan.
///
/// Ningún método bloquea: la lectura ocurre en segundo plano.
pub trait EnergyStatus {
    /// Lo último leído, sin bloquear.
    fn energy(&self) -> EnergyState;
    /// Pide leer ya (alimentación, modo y apps).
    fn request_refresh(&self);
    /// Apagado no se consulta nada y el estado queda en `default()`.
    fn set_enabled(&self, enabled: bool);
    /// Cambia el modo de energía de Windows, sin bloquear.
    fn set_mode(&self, mode: EnergyMode);
}
