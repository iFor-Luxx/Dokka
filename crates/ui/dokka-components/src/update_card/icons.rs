//! Insignia de la tarjeta ya construida con los colores del tema.
//!
//! La marca de Dokka en blanco se crea una vez; el fondo azul lo pone el
//! dibujo con el color activo del tema.

use std::sync::Arc;

use dokka_icons::dokka_mark;
use dokka_scene::Drawing;
use dokka_theme::Theme;

/// Insignia blanca de la tarjeta con el tema aplicado.
#[derive(Debug, Clone)]
pub struct UpdateCardIcons {
    badge: Arc<Drawing>,
}

impl UpdateCardIcons {
    pub fn new(theme: &Theme) -> Self {
        Self {
            badge: Arc::new(dokka_mark(
                theme.tray.circle_active_icon,
                theme.tray.circle_active,
            )),
        }
    }

    /// Marca blanca centrada en la insignia azul.
    pub fn badge(&self) -> &Arc<Drawing> {
        &self.badge
    }
}
