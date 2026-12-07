//! Movimiento elástico reutilizable en cualquier forma.

use crate::spring::Spring;
use dokka_scene::Rect;

/// Lo más que se aparta de su sitio al arrastrarlo.
const MAX_PULL: f32 = 11.0;
/// Cuánto hay que tirar para acercarse a ese máximo.
const PULL_RESISTANCE: f32 = 42.0;
/// Tamaño con el cursor encima y mientras se mantiene pulsado.
const HOVER_SCALE: f32 = 1.04;
const HELD_SCALE: f32 = 1.2;
/// Luz con el cursor encima y mientras se mantiene pulsado.
const HOVER_GLOW: f32 = 0.45;
const HELD_GLOW: f32 = 1.0;
/// Cuánto se alarga hacia donde se tira, por cada unidad apartada.
const STRETCH: f32 = 0.55;
/// Para `flex`: lado para el que está pensado el crecimiento (las piezas más
/// anchas crecen en proporción menos) y cuánto más se dejan llevar, para que
/// alcancen a sus vecinas.
const FLEX_SIDE: f32 = 34.0;
const FLEX_PULL: f32 = 1.6;
/// Paso máximo del cálculo, para que el resorte no se descontrole.
const STEP_SECONDS: f32 = 1.0 / 240.0;
/// El avance de tiempo se recorta a este intervalo.
const MAX_TICK_SECONDS: f32 = 0.1;
/// Tamaño de referencia para medir escala y luz en unidades de pantalla.
const REFERENCE_SIZE: f32 = 44.0;

/// Estado del movimiento de una forma. La app guarda uno por forma.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LiquidMotion {
    /// Sin rebote ni arrastre, para quien pide menos movimiento.
    pub reduced_motion: bool,
    x: Spring,
    y: Spring,
    scale: Spring,
    glow: Spring,
    hovered: bool,
    /// Dónde se pulsó, mientras se mantiene.
    grip: Option<(f32, f32)>,
}

impl Default for LiquidMotion {
    fn default() -> Self {
        Self {
            reduced_motion: false,
            x: Spring::at(0.0),
            y: Spring::at(0.0),
            scale: Spring::at(1.0),
            glow: Spring::at(0.0),
            hovered: false,
            grip: None,
        }
    }
}

impl LiquidMotion {
    /// El cursor entra o sale de la forma.
    pub fn hover(&mut self, hovered: bool) {
        self.hovered = hovered;
        self.aim();
    }

    /// Se pulsa en el punto.
    pub fn press(&mut self, x: f32, y: f32) {
        self.grip = Some((x, y));
        self.aim();
    }

    /// El cursor se mueve; solo tira de la forma si está pulsada.
    pub fn drag(&mut self, x: f32, y: f32) {
        let Some((from_x, from_y)) = self.grip else {
            return;
        };
        if self.reduced_motion {
            return;
        }
        let (dx, dy) = (x - from_x, y - from_y);
        let distance = dx.hypot(dy);
        if distance <= f32::EPSILON {
            (self.x.target, self.y.target) = (0.0, 0.0);
            return;
        }
        // Cuanto más se tira, menos avanza.
        let pull = MAX_PULL * (1.0 - (-distance / PULL_RESISTANCE).exp());
        self.x.target = dx / distance * pull;
        self.y.target = dy / distance * pull;
    }

    /// Se suelta en el punto. `true` si cuenta como clic: se soltó sobre la
    /// forma allí donde está dibujada ahora.
    pub fn release(&mut self, rest: Rect, corner_radius: f32, x: f32, y: f32) -> bool {
        if self.grip.take().is_none() {
            return false;
        }
        let drawn = self.bounds(rest);
        let clicked = crate::shape::contains(drawn, self.corner_radius(rest, corner_radius), x, y);
        (self.x.target, self.y.target) = (0.0, 0.0);
        self.aim();
        clicked
    }

    /// Se suelta sin contar como clic (p. ej. se pierde la captura).
    pub fn cancel(&mut self) {
        if self.grip.take().is_none() {
            return;
        }
        (self.x.target, self.y.target) = (0.0, 0.0);
        self.aim();
    }

    /// `true` mientras se mantiene pulsado.
    pub fn is_held(&self) -> bool {
        self.grip.is_some()
    }

    /// `true` si no está en reposo total.
    pub fn is_active(&self) -> bool {
        if self.hovered || self.grip.is_some() {
            return true;
        }
        // Se mueve, o escala/luz distintas de su reposo.
        self.x.is_moving(1.0)
            || self.y.is_moving(1.0)
            || self.scale.is_moving(REFERENCE_SIZE)
            || self.glow.is_moving(REFERENCE_SIZE)
            || (self.scale.value - 1.0).abs() > f32::EPSILON
            || (self.scale.target - 1.0).abs() > f32::EPSILON
            || self.glow.value.abs() > f32::EPSILON
            || self.glow.target.abs() > f32::EPSILON
    }

    /// Cuánta luz tiene, de 0 (reposo) a 1 (pulsado).
    pub fn glow(&self) -> f32 {
        self.glow.value.clamp(0.0, 1.0)
    }

    /// Tamaño actual respecto al reposo.
    pub fn scale(&self) -> f32 {
        self.scale.value
    }

    /// Avanza el tiempo. `true` mientras haga falta otro fotograma.
    pub fn tick(&mut self, seconds: f32) -> bool {
        if self.reduced_motion {
            for spring in [&mut self.x, &mut self.y, &mut self.scale, &mut self.glow] {
                spring.settle();
            }
            return false;
        }
        let mut left = seconds.clamp(0.0, MAX_TICK_SECONDS);
        while left > 0.0 {
            let step = left.min(STEP_SECONDS);
            for spring in [&mut self.x, &mut self.y, &mut self.scale, &mut self.glow] {
                spring.step(step);
            }
            left -= step;
        }
        // El tamaño y la luz van de 0 a 1: se miden en unidades de pantalla.
        let moving = self.x.is_moving(1.0)
            || self.y.is_moving(1.0)
            || self.scale.is_moving(REFERENCE_SIZE)
            || self.glow.is_moving(REFERENCE_SIZE);
        if !moving {
            for spring in [&mut self.x, &mut self.y, &mut self.scale, &mut self.glow] {
                spring.settle();
            }
        }
        moving
    }

    /// Zona que ocupa ahora la forma cuya zona en reposo es `rest`.
    pub fn bounds(&self, rest: Rect) -> Rect {
        let (x, y) = (self.x.value, self.y.value);
        // Se alarga hacia donde se tira y se estrecha en la otra dirección.
        let wide = (x.abs() - y.abs() * 0.5) * STRETCH;
        let tall = (y.abs() - x.abs() * 0.5) * STRETCH;
        let width = rest.width * self.scale.value + wide;
        let height = rest.height * self.scale.value + tall;
        Rect {
            x: rest.x + (rest.width - width) / 2.0 + x,
            y: rest.y + (rest.height - height) / 2.0 + y,
            width,
            height,
        }
    }

    /// Como `bounds`, para piezas juntas en una rejilla: crecen menos cuanto
    /// más anchas y se dejan arrastrar más, hasta tocar a la de al lado.
    pub fn flex(&self, rest: Rect) -> Rect {
        let full = self.bounds(rest);
        let amount = (FLEX_SIDE / rest.width).clamp(0.2, 0.6);
        let width = rest.width + (full.width - rest.width) * amount;
        let height = rest.height + (full.height - rest.height) * amount;
        Rect {
            x: rest.x + (rest.width - width) / 2.0 + self.x.value * FLEX_PULL,
            y: rest.y + (rest.height - height) / 2.0 + self.y.value * FLEX_PULL,
            width,
            height,
        }
    }

    /// Cuánto se ha apartado de su sitio.
    pub fn pulled(&self) -> f32 {
        self.x.value.hypot(self.y.value)
    }

    /// Radio dibujado ahora: el de reposo escalado, sin pasar la mitad del
    /// lado menor actual (un círculo sigue siendo círculo/cápsula).
    pub fn corner_radius(&self, rest: Rect, rest_radius: f32) -> f32 {
        let drawn = self.bounds(rest);
        let max = drawn.width.min(drawn.height).max(0.0) / 2.0;
        (rest_radius * self.scale.value).clamp(0.0, max)
    }

    fn aim(&mut self) {
        let (scale, glow) = if self.grip.is_some() {
            (HELD_SCALE, HELD_GLOW)
        } else if self.hovered {
            (HOVER_SCALE, HOVER_GLOW)
        } else {
            (1.0, 0.0)
        };
        self.scale.target = if self.reduced_motion { 1.0 } else { scale };
        self.glow.target = glow;
    }
}
