//! Icono de actualización de la barra y su insignia de la tarjeta.
//!
//! El icono de la barra es la flecha de descarga de Lucide en blanco, como
//! el resto de la fila; el punto naranja lo dibuja la isla con el color del
//! tema. La insignia de la tarjeta es la marca de Dokka en blanco sobre el
//! azul del tema que pone el componente.

use dokka_scene::{Color, Drawing, Shape};
use dokka_theme::update_card as measures;

const CENTER: f32 = 50.0;

fn glyph(icon: lucide_icons::Icon, size: f32, color: Color) -> Drawing {
    Drawing {
        shapes: vec![Shape::Glyph {
            glyph: char::from(icon),
            x: CENTER,
            y: CENTER,
            size,
            color,
        }],
    }
}

/// Flecha de descarga blanca para la barra superior.
pub fn update_tray_icon(color: Color) -> Drawing {
    glyph(
        lucide_icons::Icon::Download,
        measures::BAR_GLYPH_SIZE,
        color,
    )
}

/// Marca de Dokka blanca para la insignia azul de la tarjeta.
pub fn update_badge_icon(color: Color) -> Drawing {
    glyph(
        lucide_icons::Icon::Dock,
        measures::BADGE_GLYPH_SIZE,
        color,
    )
}
