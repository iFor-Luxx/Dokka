//! Recorte a la ventana de la cabecera de Preferencias.

use dokka_scene::Panel;
use windows::UI::Composition::CompositionRoundedRectangleGeometry;
use windows::core::Result;
use windows_numerics::Vector2;

/// Recorte a la ventana redondeada, en coordenadas de su contenedor.
pub(crate) fn window_clip_of(
    geometry: &CompositionRoundedRectangleGeometry,
    window: &Panel,
) -> Result<()> {
    geometry.SetSize(Vector2 {
        X: window.bounds.width.max(0.0),
        Y: window.bounds.height.max(0.0),
    })?;
    geometry.SetCornerRadius(Vector2 {
        X: window.corner_radius,
        Y: window.corner_radius,
    })?;
    geometry.SetOffset(Vector2 {
        X: window.bounds.x,
        Y: window.bounds.y,
    })
}
