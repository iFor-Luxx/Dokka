//! Colores de la ventana de actualización.

use dokka_scene::Color;

/// Colores de la ventana blanca de actualización.
#[derive(Debug, Clone, Copy)]
pub struct UpdateColors {
    /// Fondo de la ventana: blanco.
    pub window: Color,
    pub window_border: Color,
    pub text: Color,
    pub secondary: Color,
    pub accent: Color,
    pub accent_hover: Color,
    pub accent_pressed: Color,
    /// Botón secundario gris ("Más tarde", "Cancelar", "Cerrar").
    pub muted: Color,
    pub muted_hover: Color,
    pub muted_pressed: Color,
    /// Tarjeta blanca de las novedades.
    pub card: Color,
    pub card_border: Color,
    /// Pista de la barra de descarga.
    pub bar_track: Color,
    /// Azulejo azul de la app y su dibujo blanco.
    pub app: Color,
    pub app_ink: Color,
    /// Etiqueta "Versión de prueba".
    pub test_bg: Color,
    pub test_fg: Color,
    /// Círculo de "al día".
    pub ok: Color,
    /// Círculo de error.
    pub danger: Color,
    /// Semáforo rojo que cierra.
    pub traffic_close: Color,
    /// Semáforos amarillo y verde, apagados.
    pub traffic_idle: Color,
    /// X oscura sobre el rojo al pasar el cursor.
    pub traffic_symbol: Color,
}
