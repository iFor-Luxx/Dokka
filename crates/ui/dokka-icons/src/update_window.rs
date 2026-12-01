//! Dibujos de la ventana de actualización.
//!
//! Azulejo azul de la app con un mini dock, marcas de "al día" y de error y
//! semáforos propios. Todo son formas en el lienzo de 100; nunca texto.

use dokka_scene::{Color, Drawing, Shape};
use dokka_theme::updates as measures;

/// Azulejo azul con un mini dock blanco: el icono provisional de la maqueta.
pub fn app_mark(tile: Color, ink: Color) -> Drawing {
    let soft = Color { alpha: 178, ..ink };
    let faint = Color { alpha: 89, ..ink };
    Drawing {
        shapes: vec![
            Shape::RoundedRect {
                x: 2.0,
                y: 2.0,
                width: 96.0,
                height: 96.0,
                radius: 22.0,
                color: tile,
            },
            Shape::RoundedRect {
                x: 10.0,
                y: 17.5,
                width: 80.0,
                height: 10.0,
                radius: 5.0,
                color: soft,
            },
            Shape::RoundedRect {
                x: 10.0,
                y: 62.5,
                width: 80.0,
                height: 25.0,
                radius: 12.5,
                color: faint,
            },
            Shape::RoundedRect {
                x: 20.0,
                y: 67.5,
                width: 15.0,
                height: 15.0,
                radius: 5.0,
                color: ink,
            },
            Shape::RoundedRect {
                x: 42.5,
                y: 67.5,
                width: 15.0,
                height: 15.0,
                radius: 5.0,
                color: ink,
            },
            Shape::RoundedRect {
                x: 65.0,
                y: 67.5,
                width: 15.0,
                height: 15.0,
                radius: 5.0,
                color: ink,
            },
        ],
    }
}

/// Círculo verde con su check: "Dokka está al día".
pub fn status_ok(circle: Color, symbol: Color) -> Drawing {
    Drawing {
        shapes: vec![
            Shape::Circle {
                x: 50.0,
                y: 50.0,
                radius: 50.0,
                color: circle,
            },
            Shape::Line {
                from: (28.0, 54.0),
                to: (44.0, 70.0),
                width: 9.0,
                color: symbol,
            },
            Shape::Line {
                from: (44.0, 70.0),
                to: (74.0, 32.0),
                width: 9.0,
                color: symbol,
            },
        ],
    }
}

/// Círculo rojo con su aviso: no se pudo actualizar.
pub fn status_error(circle: Color, symbol: Color) -> Drawing {
    Drawing {
        shapes: vec![
            Shape::Circle {
                x: 50.0,
                y: 50.0,
                radius: 50.0,
                color: circle,
            },
            Shape::Line {
                from: (50.0, 28.0),
                to: (50.0, 58.0),
                width: 10.0,
                color: symbol,
            },
            Shape::Circle {
                x: 50.0,
                y: 74.0,
                radius: 6.0,
                color: symbol,
            },
        ],
    }
}

/// Semáforo liso: amarillo y verde van apagados, sin símbolo.
pub fn traffic_dot(circle: Color) -> Drawing {
    Drawing {
        shapes: vec![Shape::Circle {
            x: 50.0,
            y: 50.0,
            radius: 50.0,
            color: circle,
        }],
    }
}

/// Semáforo rojo con su X al pasar el cursor.
pub fn traffic_close_dot(circle: Color, symbol: Color) -> Drawing {
    // El trazo va en lógicas (a su diámetro real): se escala al lienzo.
    let width =
        measures::TRAFFIC_GLYPH_WIDTH * dokka_scene::DRAWING_SIDE / measures::TRAFFIC_DIAMETER;
    Drawing {
        shapes: vec![
            Shape::Circle {
                x: 50.0,
                y: 50.0,
                radius: 50.0,
                color: circle,
            },
            Shape::Line {
                from: (34.0, 34.0),
                to: (66.0, 66.0),
                width,
                color: symbol,
            },
            Shape::Line {
                from: (66.0, 34.0),
                to: (34.0, 66.0),
                width,
                color: symbol,
            },
        ],
    }
}
