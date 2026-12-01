//! Botón "Restablecer Centro de control" bajo la ayuda de la barra.
//!
//! Fila propia como la de desinstalar: tarjeta clara con el texto centrado.
//! De fábrica va atenuado y no responde; con cambios que deshacer se resalta
//! al pasar el cursor. El golpe y el dibujo usan los mismos bordes.

use dokka_scene::{Panel, Rect, Text, TextAlign};
use dokka_theme::{Theme, settings as measures};

use super::super::logic::{RESET_CONTROLS_LABEL, reset_controls_rect};
use super::super::painted::PaintedControl;
use super::super::state::Settings;
use super::content::ContentScene;

/// Piezas del botón; `flats` y `texts` para la escena de la barra.
pub(crate) fn reset_controls_pieces(
    theme: &Theme,
    settings: &Settings,
    width: f32,
) -> ContentScene {
    let available = !settings
        .values()
        .preferences
        .menubar
        .controls
        .is_factory();
    let bounds = reset_controls_rect(width).unwrap_or(Rect {
        x: 0.0,
        y: 0.0,
        width: 0.0,
        height: 0.0,
    });
    let hidden = bounds.width <= 0.0;
    let panel = if hidden {
        Panel {
            bounds,
            corner_radius: measures::CARD_RADIUS,
            border_width: 0.0,
            tint: theme.settings.card,
            border: theme.settings.card_border,
        }
    } else {
        Panel {
            bounds,
            corner_radius: measures::CARD_RADIUS,
            border_width: measures::CARD_BORDER_WIDTH,
            tint: theme.settings.card,
            border: theme.settings.card_border,
        }
    };
    let mut texts = Vec::new();
    if !hidden {
        texts.push(Text {
            x: bounds.x + bounds.width / 2.0,
            center_y: bounds.y + bounds.height / 2.0,
            content: RESET_CONTROLS_LABEL.to_owned(),
            size: measures::CONTENT_LABEL_SIZE,
            is_bold: false,
            color: button_color(theme, available),
            align: TextAlign::Center,
        });
    }
    let flats = vec![panel, reset_hover(theme, settings, width, available)];
    ContentScene {
        flats,
        dividers: Vec::new(),
        icons: Vec::new(),
        texts,
    }
}

/// Texto normal con cambios que deshacer, atenuado de fábrica.
fn button_color(theme: &Theme, available: bool) -> dokka_scene::Color {
    if available {
        theme.settings.row_text
    } else {
        theme.settings.card_text
    }
}

/// Resaltado de la fila bajo el cursor, solo si responde.
fn reset_hover(theme: &Theme, settings: &Settings, width: f32, available: bool) -> Panel {
    let hidden = Panel {
        bounds: Rect {
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 0.0,
        },
        corner_radius: measures::REORDER_HIGHLIGHT_RADIUS,
        border_width: 0.0,
        tint: theme.settings.hover,
        border: theme.settings.hover,
    };
    if !available {
        return hidden;
    }
    if settings.values().control != Some(PaintedControl::ResetControls) {
        return hidden;
    }
    let Some(bounds) = reset_controls_rect(width) else {
        return hidden;
    };
    Panel {
        bounds,
        corner_radius: measures::REORDER_HIGHLIGHT_RADIUS,
        border_width: 0.0,
        tint: theme.settings.hover,
        border: theme.settings.hover,
    }
}
