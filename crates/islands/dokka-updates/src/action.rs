//! Lo que la isla pide hacer al shell.

/// Acción del shell tras pulsar en la ventana.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateAction {
    /// Cerrar la ventana (semáforo rojo, "Más tarde", "Omitir", "Cerrar", "Listo").
    Close,
    /// Descargar, comprobar e instalar la versión disponible.
    Install,
    /// Cancelar una descarga en curso.
    Cancel,
    /// Reintentar lo que falló.
    Retry,
    /// Minimizar la ventana (semáforo amarillo).
    Minimize,
    /// Estirar o devolver la ventana (semáforo verde); el shell la reajusta.
    Zoom,
}
