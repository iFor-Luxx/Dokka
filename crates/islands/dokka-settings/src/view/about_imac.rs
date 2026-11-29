//! iMac de la ficha: marco claro, pantalla, mentón gris y pie con cuello.
//!
//! Proporciones adaptadas de github.com/picturepan2/devices.css (`iMac 24"`).
//! Escala: el original mide 640x540; aquí el ancho ocupa 96 del lienzo
//! (x = 2 + 0,15 * px) y la altura queda centrada (y = 9,5 + 0,15 * px).
//! El degradado del cuello se aproxima con cuatro bandas planas; la cámara
//! es el punto de 6 px del original.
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

/// iMac visto de frente: marco claro con cámara, pantalla oscura, mentón
/// gris y pie con cuello en bandas y base de tres marcas. Todo queda dentro
/// del lienzo de 100, casi todo el ancho y centrado en vertical.
pub(crate) fn imac_drawing(theme: &Theme) -> Drawing {
    let frame = theme.icons.imac_frame;
    let screen = theme.icons.imac_screen;
    let chin = theme.icons.imac_chin;
    let top = theme.icons.imac_neck_top;
    let mid = theme.icons.imac_neck_mid;
    let light = theme.icons.imac_neck_light;
    let edge = theme.icons.imac_neck_edge;
    Drawing {
        shapes: vec![
            // Marco: 640x440 con radio 18.
            dokka_scene::Shape::RoundedRect {
                x: 2.0,
                y: 9.5,
                width: 96.0,
                height: 66.0,
                radius: 2.7,
                color: frame,
            },
            // Pantalla: 608x342 con aire de 16.
            dokka_scene::Shape::RoundedRect {
                x: 4.4,
                y: 11.9,
                width: 91.2,
                height: 51.3,
                radius: 0.5,
                color: screen,
            },
            // Cámara: punto de 6 px arriba, en el marco.
            dokka_scene::Shape::Circle {
                x: 50.0,
                y: 10.8,
                radius: 0.5,
                color: screen,
            },
            // Mentón: franja de 638x63 abajo; en dos piezas del mismo
            // color para no redondear su borde superior interior.
            dokka_scene::Shape::RoundedRect {
                x: 2.15,
                y: 65.9,
                width: 95.7,
                height: 3.0,
                radius: 0.5,
                color: chin,
            },
            dokka_scene::Shape::RoundedRect {
                x: 2.15,
                y: 68.4,
                width: 95.7,
                height: 7.0,
                radius: 2.5,
                color: chin,
            },
            // Cuello: columna de 152 de ancho; bandas del degradado.
            dokka_scene::Shape::RoundedRect {
                x: 38.6,
                y: 75.4,
                width: 22.8,
                height: 5.5,
                radius: 0.3,
                color: top,
            },
            dokka_scene::Shape::RoundedRect {
                x: 38.6,
                y: 80.9,
                width: 22.8,
                height: 6.2,
                radius: 0.3,
                color: mid,
            },
            // Filete claro del degradado.
            dokka_scene::Shape::RoundedRect {
                x: 38.6,
                y: 87.1,
                width: 22.8,
                height: 0.9,
                radius: 0.3,
                color: light,
            },
            // Borde inferior oscuro del cuello.
            dokka_scene::Shape::RoundedRect {
                x: 38.6,
                y: 88.0,
                width: 22.8,
                height: 1.4,
                radius: 0.5,
                color: edge,
            },
            // Placa del pie: 152x6 bajo el cuello.
            dokka_scene::Shape::RoundedRect {
                x: 38.6,
                y: 89.4,
                width: 22.8,
                height: 0.9,
                radius: 0.4,
                color: top,
            },
            // Base: tres marcas de 30 px (centro y ±61), como el original.
            dokka_scene::Shape::RoundedRect {
                x: 38.6,
                y: 90.3,
                width: 4.5,
                height: 0.7,
                radius: 0.3,
                color: chin,
            },
            dokka_scene::Shape::RoundedRect {
                x: 47.75,
                y: 90.3,
                width: 4.5,
                height: 0.7,
                radius: 0.3,
                color: chin,
            },
            dokka_scene::Shape::RoundedRect {
                x: 56.9,
                y: 90.3,
                width: 4.5,
                height: 0.7,
                radius: 0.3,
                color: chin,
            },
        ],
    }
}
