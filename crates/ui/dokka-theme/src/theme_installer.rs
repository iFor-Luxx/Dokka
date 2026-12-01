//! Colores de la ventana del instalador.

use dokka_scene::Color;

/// Colores de la ventana del instalador propio, estilo iPhone.
#[derive(Debug, Clone, Copy)]
pub struct InstallerColors {
    pub text: Color,
    pub secondary: Color,
    pub accent: Color,
    pub accent_hover: Color,
    pub accent_pressed: Color,
    pub danger: Color,
    pub danger_hover: Color,
    pub danger_pressed: Color,
    pub switch_on: Color,
    pub switch_off: Color,
    pub switch_knob: Color,
    pub card: Color,
    pub card_border: Color,
    /// Crema de respaldo si la foto no se puede decodificar.
    pub fallback: Color,
    pub close: Color,
    pub close_border: Color,
}
