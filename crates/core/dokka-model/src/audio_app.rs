/// Una app que está sonando.
#[derive(Debug, Clone, PartialEq)]
pub struct AudioApp {
    /// Identificador estable mientras suena; es lo que se pasa para cambiarla.
    pub id: String,
    /// Nombre visible.
    pub name: String,
    /// Ruta del ejecutable, para pedir su icono. Vacía si no se conoce.
    pub executable: String,
    /// De 0 (silencio) a 1 (máximo).
    pub level: f32,
    pub is_muted: bool,
    /// Id de la salida elegida (`AudioOutput::id`); `None` sigue a la predeterminada.
    pub output: Option<String>,
}
