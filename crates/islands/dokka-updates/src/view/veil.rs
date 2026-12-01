//! Desenfoque progresivo arriba y abajo de las novedades, con la barrita
//! de desplazamiento por encima, nítida.

use dokka_components::gradual_blur::{GradualBlurProps, gradual_blur};
use dokka_scene::{BlurEdge, HeaderVeil, Rect};
use dokka_theme::{Theme, updates as measures};

use super::super::state::UpdateWindow;

/// Franjas de la tarjeta de novedades; sin desbordar su fuerza es 0.
pub(super) fn notes_veil(theme: &Theme, window: &UpdateWindow) -> HeaderVeil {
    let (top_strength, bottom_strength) = window.veil_strengths();
    let card_bottom = measures::CARD_TOP + measures::card_height(window.layout_height());
    let width = measures::card_width() - 2.0;
    let top = gradual_blur(GradualBlurProps {
        bounds: Rect {
            x: measures::CARD_LEFT + 1.0,
            y: measures::CARD_TOP + 1.0,
            width,
            height: measures::VEIL_HEIGHT,
        },
        edge: BlurEdge::Top,
        tint: theme.updates.card,
        strength: top_strength,
    });
    let bottom = gradual_blur(GradualBlurProps {
        bounds: Rect {
            x: measures::CARD_LEFT + 1.0,
            y: card_bottom - 1.0 - measures::VEIL_HEIGHT,
            width,
            height: measures::VEIL_HEIGHT,
        },
        edge: BlurEdge::Bottom,
        tint: theme.updates.card,
        strength: bottom_strength,
    });
    HeaderVeil {
        blur: top,
        extra_blurs: vec![bottom],
        panels: Vec::new(),
        flats: vec![window.scrollbar_panel(theme)],
        dividers: Vec::new(),
        icons: Vec::new(),
        texts: Vec::new(),
    }
}
