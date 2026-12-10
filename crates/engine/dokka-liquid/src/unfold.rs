//! Despliegue: un botón suelta su sitio y su cristal crece hasta ser una
//! tarjeta flotante, redondo todo el camino, un poco más allá y se asienta.
//! Al cerrar, se pliega de vuelta en el botón.

use dokka_scene::Rect;

/// Fuerza y freno: se pasa muy poco antes de parar.
const STIFFNESS: f32 = 240.0;
const DAMPING: f32 = 23.0;
const STEP_SECONDS: f32 = 1.0 / 240.0;
/// El contenido aparece a partir de este punto del recorrido.
const CONTENT_FROM: f32 = 0.8;

/// Estado del despliegue. La app guarda uno por tarjeta.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Unfold {
    /// Con `true` se abre y se cierra de golpe.
    pub reduced_motion: bool,
    value: f32,
    speed: f32,
    open: bool,
}

impl Unfold {
    pub fn set(&mut self, open: bool) {
        self.open = open;
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    /// `true` si hay algo que dibujar: abierta o todavía plegándose.
    pub fn is_visible(&self) -> bool {
        self.open || self.value > 0.0
    }

    /// Por dónde va el recorrido: 0 en el botón, 1 abierta; al abrir se pasa un
    /// poco.
    pub fn progress(&self) -> f32 {
        self.value
    }

    /// Cuánto se ve el contenido, de 0 a 1.
    pub fn content(&self) -> f32 {
        ((self.value - CONTENT_FROM) / (1.0 - CONTENT_FROM)).clamp(0.0, 1.0)
    }

    /// Zona y radio de la tarjeta ahora, entre el botón y su forma final.
    pub fn frame(&self, from: Rect, to: Rect, to_radius: f32) -> (Rect, f32) {
        let mix = |a: f32, b: f32| a + (b - a) * self.value;
        let bounds = Rect {
            x: mix(from.x, to.x),
            y: mix(from.y, to.y),
            width: mix(from.width, to.width),
            height: mix(from.height, to.height),
        };
        let round = bounds.width.min(bounds.height) / 2.0;
        let settled = self.value.clamp(0.0, 1.0).powi(3);
        (bounds, round + (to_radius.min(round) - round) * settled)
    }

    /// Avanza el tiempo. `true` mientras haga falta otro fotograma.
    pub fn tick(&mut self, seconds: f32) -> bool {
        let target = if self.open { 1.0 } else { 0.0 };
        if self.value == target && self.speed == 0.0 {
            return false;
        }
        let mut left = seconds.clamp(0.0, 0.05);
        while left > 0.0 {
            let step = left.min(STEP_SECONDS);
            let force = STIFFNESS * (target - self.value) - DAMPING * self.speed;
            self.speed += force * step;
            self.value += self.speed * step;
            left -= step;
        }
        let arrived = (self.value - target).abs() < 0.002 && self.speed.abs() < 0.05;
        // Al plegarse no rebota: llega al botón y termina.
        if arrived || self.reduced_motion || (!self.open && self.value <= 0.0) {
            (self.value, self.speed) = (target, 0.0);
            return false;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_past_a_little_and_folds_back() {
        let mut unfold = Unfold::default();
        unfold.set(true);
        let mut highest: f32 = 0.0;
        for _ in 0..180 {
            unfold.tick(1.0 / 60.0);
            highest = highest.max(unfold.value);
        }
        assert!(highest > 1.0 && highest < 1.1);
        assert_eq!(unfold.content(), 1.0);
        unfold.set(false);
        for _ in 0..180 {
            unfold.tick(1.0 / 60.0);
        }
        assert!(!unfold.is_visible());
    }
}
