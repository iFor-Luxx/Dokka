//! Marca de Dokka para la ventana de actualizacion.
//!
//! Gatito simplificado en el lienzo de 100 desde assets/logo/dokka.svg:
//! orejas y cuerpo en el color del azulejo, ojos y boca en el de la tinta.
//! Nunca texto ni colores propios.

use dokka_scene::{Color, Drawing, Shape};

/// Gatito de la marca con los numeros de la ficha aprobada.
pub fn dokka_mark(tile: Color, ink: Color) -> Drawing {
    // TODO: el cuerpo (tile) deberia ser el rojo de marca (#FF1E26), aun no existe en dokka-theme.
    Drawing {
        shapes: vec![
            Shape::Triangle {
                points: [(30.0, 30.0), (44.0, 30.0), (35.0, 10.0)],
                color: tile,
            },
            Shape::Triangle {
                points: [(56.0, 30.0), (70.0, 30.0), (66.0, 12.0)],
                color: tile,
            },
            Shape::RoundedRect {
                x: 14.0,
                y: 28.0,
                width: 72.0,
                height: 60.0,
                radius: 30.0,
                color: tile,
            },
            Shape::Circle {
                x: 38.0,
                y: 58.0,
                radius: 6.0,
                color: ink,
            },
            Shape::Circle {
                x: 62.0,
                y: 58.0,
                radius: 6.0,
                color: ink,
            },
            Shape::Triangle {
                points: [(44.0, 66.0), (56.0, 66.0), (50.0, 78.0)],
                color: ink,
            },
        ],
    }
}
