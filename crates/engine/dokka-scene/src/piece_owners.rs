//! Dueños explícitos de las partes del panel flotante, por pieza.
//!
//! Cada valor es el índice en `Overlay::tiles` de la pieza dueña, y el índice
//! del vector coincide con el de `flat_panels`/`texts`/`icons`. Vectores
//! vacíos o más cortos significan sin dueño explícito: se usa la posición
//! como hoy. Solo el Centro de control los rellena; el resto usa el valor
//! por defecto.

/// Dueño explícito de cada plano, texto e icono del panel flotante.
///
/// `None` (o vector más corto) deja la asignación por posición de siempre.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PieceOwners {
    /// Dueño de cada panel plano (`flat_panels`), por índice.
    pub flats: Vec<Option<usize>>,
    /// Dueño de cada texto (`texts`), por índice.
    pub texts: Vec<Option<usize>>,
    /// Dueño de cada icono (`icons`), por índice.
    pub icons: Vec<Option<usize>>,
}
