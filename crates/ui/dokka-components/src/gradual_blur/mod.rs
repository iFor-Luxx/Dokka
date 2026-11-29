//! Desenfoque progresivo estilo macOS, para cualquier borde con contenido
//! que pasa por debajo (cabeceras, pies, listas).

mod props;
mod view;

pub use props::GradualBlurProps;
pub use view::gradual_blur;
