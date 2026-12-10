//! Copiado de Dokka Component, `demos/volume_panel/src/menu.rs`.

use dokka_scene::{Color, Drawing, Shape};

fn glyph(icon: lucide_icons::Icon, color: Color) -> Drawing {
    Drawing {
        shapes: vec![Shape::Glyph {
            glyph: char::from(icon),
            x: 50.0,
            y: 50.0,
            size: 100.0,
            color,
        }],
    }
}

pub fn speakers(color: Color) -> Drawing {
    glyph(lucide_icons::Icon::Speaker, color)
}
pub fn headphones(color: Color) -> Drawing {
    glyph(lucide_icons::Icon::Headphones, color)
}
pub fn monitor(color: Color) -> Drawing {
    glyph(lucide_icons::Icon::Monitor, color)
}

