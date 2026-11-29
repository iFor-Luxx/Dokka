//! MacBook Pro de la ficha: pantalla negra con filo claro y base ancha.
//!
//! Proporciones adaptadas de github.com/picturepan2/devices.css (`MacBook Pro`).
//! Escala: el original mide 740x434; aquí el ancho ocupa 96 del lienzo
//! (x = 2 + 0,13 * px) y la altura queda centrada (y = 21,9 + 0,13 * px).
//! El filo claro engorda a 0,5 para verse a 100 px (el original trae 2 px).
//! El labio bajo la pantalla aproxima su degradado con dos bandas; la
//! muesca no se dibuja: es del mismo color que la pantalla y no se
//! distingue a este tamaño.
//!
//! MIT License
//!
//! Copyright (c) 2017 Yan Zhu
//!
//! Permission is hereby granted, free of charge, to any person obtaining a copy
//! of this software and associated documentation files (the "Software"), to deal
//! in the Software without restriction, including without limitation the rights
//! to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
//! copies of the Software, and to permit persons to whom the Software is
//! furnished to do so, subject to the following conditions:
//!
//! The above copyright notice and this permission notice shall be included in all
//! copies or substantial portions of the Software.
//!
//! THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
//! IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
//! FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
//! AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
//! LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
//! OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
//! SOFTWARE.

use dokka_scene::Drawing;
use dokka_theme::Theme;

/// MacBook Pro visto de frente: pantalla negra con filo claro y labio bajo,
/// base ancha con hueco central y tres marcas de apoyo. Todo queda dentro
/// del lienzo de 100, casi todo el ancho y centrado en vertical.
pub(crate) fn macbook_drawing(theme: &Theme) -> Drawing {
    let frame = theme.icons.macbook_frame;
    let screen = theme.icons.macbook_screen;
    let body = theme.icons.macbook_body;
    let lip = theme.icons.macbook_lip;
    Drawing {
        shapes: vec![
            // Filo claro alrededor de la pantalla (618x418, radio 20).
            dokka_scene::Shape::RoundedRect {
                x: 9.5,
                y: 21.5,
                width: 81.0,
                height: 55.0,
                radius: 2.8,
                color: frame,
            },
            // Pantalla negra con su mentón bajo mayor.
            dokka_scene::Shape::RoundedRect {
                x: 10.0,
                y: 22.0,
                width: 80.0,
                height: 54.0,
                radius: 2.5,
                color: screen,
            },
            // Labio: franja de 614x24 abajo, en dos bandas.
            dokka_scene::Shape::RoundedRect {
                x: 10.2,
                y: 72.7,
                width: 79.6,
                height: 1.5,
                radius: 0.5,
                color: lip,
            },
            dokka_scene::Shape::RoundedRect {
                x: 10.2,
                y: 74.2,
                width: 79.6,
                height: 1.7,
                radius: 1.0,
                color: screen,
            },
            // Base: 740x24 solapada 10 px con la pantalla.
            dokka_scene::Shape::RoundedRect {
                x: 2.0,
                y: 74.8,
                width: 96.0,
                height: 3.4,
                radius: 1.5,
                color: body,
            },
            // Hueco central de la base: 120x10.
            dokka_scene::Shape::RoundedRect {
                x: 42.0,
                y: 74.8,
                width: 16.0,
                height: 1.4,
                radius: 0.7,
                color: frame,
            },
            // Apoyos: marca central de 40 px y dos a ±300, sobre el borde.
            dokka_scene::Shape::Line {
                from: (8.5, 78.1),
                to: (13.7, 78.1),
                width: 0.7,
                color: lip,
            },
            dokka_scene::Shape::Line {
                from: (47.4, 78.1),
                to: (52.6, 78.1),
                width: 0.7,
                color: lip,
            },
            dokka_scene::Shape::Line {
                from: (86.3, 78.1),
                to: (91.5, 78.1),
                width: 0.7,
                color: lip,
            },
        ],
    }
}
