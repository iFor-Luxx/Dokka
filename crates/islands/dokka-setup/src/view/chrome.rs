//! Piezas comunes: botón redondo, píldora, enlace, logo y textos.

use std::sync::Arc;

use dokka_scene::{Drawing, Icon, IconImage, Panel, Rect, Shape, Text, TextAlign};
use dokka_theme::{Theme, installer as measures};

use super::super::{Control, Setup};

/// Dibujo de la X de cerrar, centrada en el lienzo de 100.
pub(super) fn close_drawing(color: dokka_scene::Color) -> Arc<Drawing> {
    Arc::new(Drawing {
        shapes: vec![
            Shape::Line {
                from: (30.0, 30.0),
                to: (70.0, 70.0),
                width: 8.0,
                color,
            },
            Shape::Line {
                from: (70.0, 30.0),
                to: (30.0, 70.0),
                width: 8.0,
                color,
            },
        ],
    })
}

/// Dibujo del chevrón de volver (<), centrado en el lienzo.
pub(super) fn back_drawing(color: dokka_scene::Color) -> Arc<Drawing> {
    Arc::new(Drawing {
        shapes: vec![
            Shape::Line {
                from: (62.0, 26.0),
                to: (38.0, 50.0),
                width: 8.0,
                color,
            },
            Shape::Line {
                from: (38.0, 50.0),
                to: (62.0, 74.0),
                width: 8.0,
                color,
            },
        ],
    })
}

/// Botón redondo translúcido de cerrar (X) o volver (chevrón).
pub(super) fn round_button(theme: &Theme, setup: &Setup, back: bool) -> (Panel, Icon) {
    let (x, y, w, h) = measures::round_rect();
    let bounds = Rect {
        x,
        y,
        width: w,
        height: h,
    };
    let hovered = setup.hovered() == Some(Control::Round);
    let pressed = setup.pressed() == Some(Control::Round);
    let tint = if pressed {
        theme.installer.card_border
    } else if hovered {
        theme.installer.card
    } else {
        theme.installer.close
    };
    let panel = Panel {
        bounds,
        corner_radius: measures::ROUND_RADIUS,
        border_width: 1.0,
        tint,
        border: theme.installer.close_border,
    };
    let side = measures::ROUND_GLYPH_SIDE;
    let drawing = if back {
        back_drawing(theme.installer.text)
    } else {
        close_drawing(theme.installer.text)
    };
    let icon = Icon {
        x: x + (w - side) / 2.0,
        y: y + (h - side) / 2.0,
        side,
        image: Some(IconImage::Drawing(drawing)),
        placeholder: theme.tray.clear,
        placeholder_radius: 0.0,
    };
    (panel, icon)
}

/// Píldora principal (`accent` o `danger`), con respuesta al pasar y pulsar.
pub(super) fn primary_button(
    theme: &Theme,
    setup: &Setup,
    label: &str,
    danger: bool,
) -> (Panel, Text) {
    let (x, y, w, h) = measures::button_rect();
    let hovered = setup.hovered() == Some(Control::Primary);
    let pressed = setup.pressed() == Some(Control::Primary);
    let tint = if danger {
        if pressed {
            theme.installer.danger_pressed
        } else if hovered {
            theme.installer.danger_hover
        } else {
            theme.installer.danger
        }
    } else if pressed {
        theme.installer.accent_pressed
    } else if hovered {
        theme.installer.accent_hover
    } else {
        theme.installer.accent
    };
    let panel = Panel {
        bounds: Rect {
            x,
            y,
            width: w,
            height: h,
        },
        corner_radius: measures::BUTTON_RADIUS,
        border_width: 0.0,
        tint,
        border: tint,
    };
    let text = Text {
        x: measures::center_x(),
        center_y: y + h / 2.0,
        content: label.to_owned(),
        size: measures::BUTTON_TEXT_SIZE,
        is_bold: true,
        color: theme.menu.highlighted_text,
        align: TextAlign::Center,
    };
    (panel, text)
}

/// Enlace discreto bajo el botón (`Close` o `ShowOptions`).
pub(super) fn link_text(theme: &Theme, label: &str) -> Text {
    let (_, top, _, height) = measures::button_rect();
    Text {
        x: measures::center_x(),
        center_y: top + height + measures::LINK_GAP + measures::LINK_TEXT_SIZE / 2.0,
        content: label.to_owned(),
        size: measures::LINK_TEXT_SIZE,
        is_bold: false,
        color: theme.installer.secondary,
        align: TextAlign::Center,
    }
}

/// Hueco del logo con el texto "Tu logo".
pub(super) fn logo_placeholder(theme: &Theme, top: f32, side: f32) -> (Panel, Text) {
    let x = measures::center_x() - side / 2.0;
    let panel = Panel {
        bounds: Rect {
            x,
            y: top,
            width: side,
            height: side,
        },
        corner_radius: measures::LOGO_RADIUS.min(side / 2.0),
        border_width: 1.0,
        tint: theme.installer.card,
        border: theme.installer.card_border,
    };
    let text = Text {
        x: measures::center_x(),
        center_y: top + side / 2.0,
        content: "Tu logo".to_owned(),
        size: measures::LOGO_TEXT_SIZE,
        is_bold: false,
        color: theme.installer.secondary,
        align: TextAlign::Center,
    };
    (panel, text)
}

/// Título grande centrado y subtítulo secundario.
pub(super) fn title_texts(theme: &Theme, title: &str, subtitle: &str, top: f32) -> [Text; 2] {
    [
        Text {
            x: measures::center_x(),
            center_y: top + measures::TITLE_SIZE / 2.0,
            content: title.to_owned(),
            size: measures::TITLE_SIZE,
            is_bold: true,
            color: theme.installer.text,
            align: TextAlign::Center,
        },
        Text {
            x: measures::center_x(),
            center_y: top
                + measures::TITLE_SIZE
                + measures::TITLE_GAP
                + measures::SUBTITLE_SIZE / 2.0,
            content: subtitle.to_owned(),
            size: measures::SUBTITLE_SIZE,
            is_bold: false,
            color: theme.installer.secondary,
            align: TextAlign::Center,
        },
    ]
}

/// Insignia en un único icono: fondo primero y glifo encogido después.
/// Un solo `Icon` porque los puntos se pintan encima y tapaban el dibujo.
pub(super) fn badge(theme: &Theme, color: dokka_scene::Color, glyph: Arc<Drawing>) -> Icon {
    let scale = measures::BADGE_GLYPH_SIDE / measures::BADGE_SIDE;
    let mut shapes = Vec::with_capacity(glyph.shapes.len() + 1);
    shapes.push(Shape::Circle {
        x: 50.0,
        y: 50.0,
        radius: 50.0,
        color,
    });
    shapes.extend(glyph.shapes.iter().map(|shape| scaled_shape(shape, scale)));
    let drawing = Arc::new(Drawing { shapes });
    Icon {
        x: measures::center_x() - measures::BADGE_SIDE / 2.0,
        y: measures::BADGE_TOP,
        side: measures::BADGE_SIDE,
        image: Some(IconImage::Drawing(drawing)),
        placeholder: theme.tray.clear,
        placeholder_radius: 0.0,
    }
}

/// Encoge el glifo (`BADGE_GLYPH_SIDE`) a la insignia (`BADGE_SIDE`).
fn scaled_shape(shape: &Shape, scale: f32) -> Shape {
    let at = |p: (f32, f32)| (50.0 + (p.0 - 50.0) * scale, 50.0 + (p.1 - 50.0) * scale);
    match shape {
        Shape::Line {
            from,
            to,
            width,
            color,
        } => Shape::Line {
            from: at(*from),
            to: at(*to),
            width: width * scale,
            color: *color,
        },
        Shape::Circle {
            x,
            y,
            radius,
            color,
        } => Shape::Circle {
            x: 50.0 + (x - 50.0) * scale,
            y: 50.0 + (y - 50.0) * scale,
            radius: radius * scale,
            color: *color,
        },
        other => other.clone(),
    }
}

/// Dibujo del "!" de aviso (raya y punto, nunca texto), en el lienzo de 100.
pub(super) fn warn_drawing(color: dokka_scene::Color) -> Arc<Drawing> {
    Arc::new(Drawing {
        shapes: vec![
            Shape::Line {
                from: (50.0, 28.0),
                to: (50.0, 58.0),
                width: 10.0,
                color,
            },
            Shape::Circle {
                x: 50.0,
                y: 74.0,
                radius: 6.0,
                color,
            },
        ],
    })
}

/// Dibujo del check, en el lienzo de 100.
pub(super) fn check_drawing(color: dokka_scene::Color) -> Arc<Drawing> {
    Arc::new(Drawing {
        shapes: vec![
            Shape::Line {
                from: (28.0, 54.0),
                to: (44.0, 70.0),
                width: 9.0,
                color,
            },
            Shape::Line {
                from: (44.0, 70.0),
                to: (74.0, 32.0),
                width: 9.0,
                color,
            },
        ],
    })
}
