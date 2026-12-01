use crate::{Divider, GradualBlur, Icon, Panel, Text};

/// Cabecera de Preferencias sobre un desenfoque progresivo, estilo Tahoe.
///
/// Trae el desenfoque (zona de contenido, desde el borde superior) y las
/// piezas que van por encima, nítidas: la píldora (cristal y resaltado), su
/// línea, sus iconos y el título. La isla no sabe de Composition; la
/// plataforma lo dibuja entre el contenido y esas piezas.
#[derive(Debug, Clone, PartialEq)]
pub struct HeaderVeil {
    pub blur: GradualBlur,
    /// Otras franjas de desenfoque en la misma ventana (por ejemplo, la de abajo
    /// de las novedades de actualización).
    pub extra_blurs: Vec<GradualBlur>,
    /// Cristal de la píldora, sobre el difuminado.
    pub panels: Vec<Panel>,
    /// Resaltado de la píldora, plano sobre el difuminado.
    pub flats: Vec<Panel>,
    pub dividers: Vec<Divider>,
    pub icons: Vec<Icon>,
    pub texts: Vec<Text>,
}
