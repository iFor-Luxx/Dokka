//! Datos de la tarjeta de actualización, sin saber de dónde vienen.

use dokka_model::Version;

/// Lo que pinta la tarjeta: la versión avisada y si es de prueba.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UpdateCardProps {
    pub version: Version,
    pub is_test: bool,
}
