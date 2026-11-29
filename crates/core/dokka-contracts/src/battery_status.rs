use dokka_model::DeviceBattery;

/// Baterías del equipo y de sus accesorios.
///
/// Ningún método bloquea: la lectura ocurre en segundo plano.
pub trait BatteryStatus {
    /// Lo último leído; vacío si no hay nada que mostrar.
    fn batteries(&self) -> Vec<DeviceBattery>;
    /// Pide leer ya, sin esperar al siguiente turno.
    fn request_refresh(&self);
    /// Apagado no se consulta nada y la lista queda vacía.
    fn set_enabled(&self, enabled: bool);
    /// Consultas a accesorios por receptor USB.
    fn set_receiver_reading(&self, enabled: bool);
}
