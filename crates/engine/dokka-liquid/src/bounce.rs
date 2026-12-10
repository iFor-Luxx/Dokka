//! Rebote: un valor que persigue a otro, se pasa un poco y se asienta. Para
//! piezas que salen o se asoman.

use crate::spring::Spring;

/// Paso máximo del resorte, para que no se dispare con fotogramas largos.
const STEP: f32 = 1.0 / 120.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bounce {
    /// Con `true` cambia de golpe.
    pub reduced_motion: bool,
    spring: Spring,
}

impl Bounce {
    /// Quieto en `value`.
    pub fn at(value: f32) -> Self {
        Self {
            reduced_motion: false,
            spring: Spring::at(value),
        }
    }

    pub fn set_target(&mut self, target: f32) {
        self.spring.target = target;
    }

    /// Lo aparta de su sitio para que vuelva rebotando.
    pub fn nudge(&mut self, by: f32) {
        self.spring.value += by;
    }

    pub fn value(&self) -> f32 {
        self.spring.value
    }

    /// Avanza `seconds`; `true` mientras siga moviéndose.
    pub fn tick(&mut self, seconds: f32) -> bool {
        let mut left = seconds.clamp(0.0, 0.05);
        while left > 0.0 {
            self.spring.step(left.min(STEP));
            left -= STEP;
        }
        // La escala lleva un valor de 0 a 1 a un recorrido de unos 100 px.
        if self.reduced_motion || !self.spring.is_moving(100.0) {
            self.spring.settle();
            return false;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overshoots_and_comes_to_rest() {
        let mut bounce = Bounce::at(0.0);
        bounce.set_target(1.0);
        let mut highest: f32 = 0.0;
        for _ in 0..240 {
            bounce.tick(1.0 / 60.0);
            highest = highest.max(bounce.value());
        }
        assert!(highest > 1.0);
        assert_eq!(bounce.value(), 1.0);
    }
}
