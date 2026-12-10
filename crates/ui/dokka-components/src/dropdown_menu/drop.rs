//! La apertura del menú compacto: el botón se encoge en una gota, se estira como
//! un huevo, se inclina, cae un poco y se asienta convertida en menú.
//!
//! Las curvas, los muelles y la geometría están trasladados de `Menu` de Glisse
//! (https://github.com/0kzh/glisse), con licencia MIT:
//!
//! Copyright (c) 2026 Kelvin Zhang
//!
//! Permission is hereby granted, free of charge, to any person obtaining a copy
//! of this software and associated documentation files (the "Software"), to deal
//! in the Software without restriction, including without limitation the rights
//! to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
//! copies of the Software, and to permit persons to whom the Software is
//! furnished to do so, subject to the following conditions:
//!
//! The above copyright notice and this permission notice shall be included in
//! all copies or substantial portions of the Software.
//!
//! THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
//! IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
//! FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
//! AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
//! LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
//! OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
//! SOFTWARE.

use std::f32::consts::{FRAC_PI_2, PI};

use dokka_scene::Rect;

use crate::dropdown_menu::DropdownStyle;
use crate::dropdown_menu::layout::metrics;

/// Muelle al abrir y al cerrar: rigidez y amortiguación.
const OPENING: (f32, f32) = (600.0, 46.0);
const CLOSING: (f32, f32) = (121.0, 15.4);
/// Paso máximo con el que se integra el muelle, en segundos.
const STEP: f32 = 0.001;

/// Cuánto ha caído, cuánto se mete hacia dentro y cuántos grados se inclina a lo
/// largo del recorrido.
const FALL: [f32; 21] = [
    0.0, 0.02, 0.07, 0.13, 0.21, 0.3, 0.38, 0.47, 0.56, 0.65, 0.73, 0.82, 0.89, 0.95, 0.99, 1.0,
    0.98, 0.92, 0.78, 0.5, 0.0,
];
const INSET: [f32; 21] = [
    0.0, 0.07, 0.24, 0.46, 0.69, 0.88, 1.0, 0.98, 0.89, 0.8, 0.72, 0.64, 0.57, 0.52, 0.42, 0.31,
    0.21, 0.1, 0.0, 0.0, 0.0,
];
const TILT: [f32; 21] = [
    0.0, 0.4, 0.8, 4.5, 9.5, 11.1, 10.1, 8.4, 6.8, 4.9, 2.9, 1.9, 1.1, 0.2, 0.0, 0.0, 0.0, 0.0,
    0.0, 0.0, 0.0,
];
const LEAN: f32 = 11.1;
/// Puntos con los que se dibuja cada esquina.
const ARC: usize = 16;

fn clamp(value: f32) -> f32 {
    value.clamp(0.0, 1.0)
}

fn curve(points: &[f32; 21], at: f32) -> f32 {
    let position = clamp(at) * 20.0;
    let index = (position.floor() as usize).min(19);
    let from = points.get(index).copied().unwrap_or_default();
    let to = points.get(index + 1).copied().unwrap_or(from);
    from + (to - from) * (position - index as f32)
}

/// Cómo se ve el menú compacto en un momento de la apertura o del cierre.
#[derive(Debug, Clone)]
pub struct DropFrame {
    /// Contorno cerrado de la gota de cristal.
    pub outline: Vec<(f32, f32)>,
    /// Centro de la gota.
    pub center: (f32, f32),
    /// Inclinación, en radianes.
    pub lean: f32,
    /// Opacidad de la gota; el botón se ve con el resto.
    pub glass_opacity: f32,
    /// Opacidad, escala y desenfoque de lo que lleva el botón, que viaja con el
    /// centro de la gota.
    pub face_opacity: f32,
    /// Escala de lo que lleva el botón.
    pub face_scale: f32,
    /// Desenfoque de lo que lleva el botón.
    pub face_blur: f32,
    /// Opacidad de las acciones.
    pub content_opacity: f32,
    /// Escala de las acciones.
    pub content_scale: f32,
    /// Desenfoque de las acciones.
    pub content_blur: f32,
    /// Dónde cae la esquina superior izquierda de las acciones, antes de
    /// inclinarlas alrededor de `center`.
    pub content_origin: (f32, f32),
}

/// El estado de la apertura: llámalo con `set`, avánzalo con `tick` y dibuja lo
/// que diga `frame`.
#[derive(Debug, Clone, Copy, Default)]
pub struct DropdownDrop {
    value: f32,
    velocity: f32,
    open: bool,
}

impl DropdownDrop {
    /// Abre o cierra.
    pub fn set(&mut self, open: bool) {
        self.open = open;
    }

    /// `true` si está abierto o abriéndose.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// `true` mientras haya algo que dibujar en vez del botón.
    pub fn is_visible(&self) -> bool {
        self.open || self.value > 0.0
    }

    /// `true` cuando ya es el menú quieto.
    pub fn is_settled(&self) -> bool {
        self.open && self.value == 1.0
    }

    /// Avanza el muelle. Devuelve `true` si hay que volver a dibujar.
    pub fn tick(&mut self, seconds: f32) -> bool {
        let target = if self.open { 1.0 } else { 0.0 };
        if self.value == target && self.velocity == 0.0 {
            return false;
        }
        let (stiffness, damping) = if self.open { OPENING } else { CLOSING };
        let mut left = seconds;
        while left > 0.0 {
            let step = left.min(STEP);
            let pull = stiffness * (target - self.value) - damping * self.velocity;
            self.velocity += pull * step;
            self.value += self.velocity * step;
            left -= step;
        }
        let rests = (self.value - target).abs() < 1e-3 && self.velocity.abs() < 0.02;
        if rests || (!self.open && self.value <= 0.0) {
            (self.value, self.velocity) = (target, 0.0);
        }
        true
    }

    /// La gota entre el botón `trigger` y el menú `menu`. Si el menú comparte con
    /// él la esquina derecha crece hacia la izquierda; si comparte la izquierda,
    /// hacia la derecha, en espejo.
    pub fn frame(&self, trigger: Rect, menu: Rect) -> DropFrame {
        let t = clamp(self.value);
        let up = menu.y < trigger.y - 0.5;
        let rightward = menu.x + menu.width / 2.0 > trigger.x + trigger.width / 2.0;
        let radius = metrics(DropdownStyle::Compact).radius;
        let extra = (menu.height - trigger.height).max(0.0);
        let drop = (1.85 * trigger.height).min(0.3 * extra);
        let dip = if t < 0.4 {
            (PI * t / 0.4).sin().powi(2)
        } else {
            0.0
        };
        let grown = clamp((t - 0.27) / 0.73).powf(1.45);
        let width = trigger.width * (1.0 - 0.32 * dip) + (menu.width - trigger.width) * grown;
        let fall = drop * curve(&FALL, t);
        let stretch = 1.0 + 0.45 * clamp(t / 0.18) * clamp((0.9 - t) / 0.4);
        let tall = (width * stretch).min(menu.height - fall);
        let height =
            (trigger.height * (1.0 - 0.2 * dip) + (menu.height - trigger.height) * grown).max(tall);
        let inset = 0.41 * trigger.width * curve(&INSET, t);
        // Hacia la derecha, si el borde de la pantalla corrió el menú, la gota
        // sale igualmente del botón.
        let left = if rightward {
            inset + (trigger.x - menu.x) * (1.0 - grown)
        } else {
            menu.width - width - inset
        };
        let top = if up {
            menu.height - fall - height
        } else {
            fall
        };
        let side = if up != rightward { -1.0 } else { 1.0 };
        let lean = (side * curve(&TILT, t)).to_radians();

        let round = width.min(height) / 2.0;
        let landed = clamp((t - 0.9) / 0.09).powi(2);
        let corner = round + (radius - round) * landed;
        let egg = curve(&TILT, t) / LEAN;
        let (high, low) = if up { (0.38, 0.62) } else { (0.62, 0.38) };
        let head = corner + (high * height - corner) * egg;
        let foot = corner + (low * height - corner) * egg;

        let center = (menu.x + left + width / 2.0, menu.y + top + height / 2.0);
        let scale = (1.3 * width / menu.width).min(1.0);
        let across = menu.x + left + (width - menu.width * scale) / 2.0;
        let start = if up {
            menu.y + top + height - menu.height * scale
        } else {
            menu.y + top
        };
        let content_opacity = if self.open {
            clamp((t - 0.3) / 0.4)
        } else {
            clamp((t - 0.55) / 0.45)
        };
        DropFrame {
            outline: outline((width, height), (corner, head, foot), center, lean),
            center,
            lean,
            glass_opacity: clamp(t / 0.08),
            face_opacity: 1.0 - clamp((t - 0.06) / 0.16),
            face_scale: width / trigger.width,
            face_blur: 5.0 * clamp(t / 0.2),
            content_opacity,
            content_scale: scale,
            content_blur: if t < 0.3 { 0.0 } else { 6.0 * (1.0 - grown) },
            content_origin: (across, start),
        }
    }
}

/// Rectángulo de esquinas elípticas (radio `corner` a lo ancho; `head` arriba y
/// `foot` abajo a lo alto), girado `lean` alrededor de su centro.
fn outline(
    (width, height): (f32, f32),
    (corner, head, foot): (f32, f32, f32),
    center: (f32, f32),
    lean: f32,
) -> Vec<(f32, f32)> {
    // Como en CSS: si los radios no caben, se reducen todos a la vez.
    let fit = (width / (2.0 * corner).max(f32::EPSILON))
        .min(height / (head + foot).max(f32::EPSILON))
        .min(1.0);
    let (rx, top, bottom) = (corner * fit, head * fit, foot * fit);
    let (x, y) = (width / 2.0, height / 2.0);
    // Centro y radio vertical de cada esquina, en el sentido de las agujas.
    let corners = [
        (x - rx, -y + top, top),
        (x - rx, y - bottom, bottom),
        (-x + rx, y - bottom, bottom),
        (-x + rx, -y + top, top),
    ];
    let (sin, cos) = lean.sin_cos();
    let mut points = Vec::with_capacity(corners.len() * (ARC + 1));
    for (quarter, (cx, cy, ry)) in corners.into_iter().enumerate() {
        let from = (quarter as f32 - 1.0) * FRAC_PI_2;
        for step in 0..=ARC {
            let angle = from + FRAC_PI_2 * step as f32 / ARC as f32;
            let (px, py) = (cx + rx * angle.cos(), cy + ry * angle.sin());
            points.push((
                center.0 + px * cos - py * sin,
                center.1 + px * sin + py * cos,
            ));
        }
    }
    points
}
