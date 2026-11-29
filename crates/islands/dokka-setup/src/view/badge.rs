//! Insignia de estado: círculo verde con check o naranja con aviso.

use dokka_scene::Scene;
use dokka_theme::Theme;

use super::chrome::{badge, check_drawing, warn_drawing};

/// Círculo verde con check dibujado en el propio icono.
pub(super) fn badge_scene(theme: &Theme, scene: &mut Scene) {
    let glyph = check_drawing(theme.menu.highlighted_text);
    scene
        .icons
        .push(badge(theme, theme.installer.switch_on, glyph));
}

/// Círculo naranja con "!" dibujado (raya y punto, nunca texto).
pub(super) fn warn_scene(theme: &Theme, scene: &mut Scene) {
    let glyph = warn_drawing(theme.menu.highlighted_text);
    // Naranja de la insignia de ajustes, mismo tono cálido.
    scene
        .icons
        .push(badge(theme, theme.settings.badge[6], glyph));
}
