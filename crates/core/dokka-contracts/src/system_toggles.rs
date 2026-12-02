//! Interruptores del sistema del Centro de control.
//!
//! La isla solo pide leer o cambiar un interruptor; el shell conecta con
//! quien lo cumple. Lo que Dokka cambia es del usuario y no se deshace al
//! cerrar (salvo `KeepAwake`, que dura mientras Dokka vive). Si algo falla,
//! quien lo cumple lo registra y el estado leído queda como estaba.

use dokka_model::SystemToggle;

use crate::ContractError;

/// Leer y cambiar los interruptores del sistema. Nunca bloquea la interfaz:
/// las consultas lentas se hacen en un hilo propio y `read` devuelve lo último.
pub trait SystemToggles {
    /// Último estado conocido; `None` si el equipo no lo tiene o aún no se leyó.
    fn read(&self, toggle: SystemToggle) -> Option<bool>;
    /// Pide leer de nuevo en segundo plano (sin bloquear).
    fn refresh(&self);
    /// Enciende o apaga. El estado nuevo se ve en el siguiente `read`.
    fn set(&self, toggle: SystemToggle, on: bool) -> Result<(), ContractError>;
}
