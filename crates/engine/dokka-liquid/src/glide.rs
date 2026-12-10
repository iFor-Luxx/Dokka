//! Deslizamiento: un valor que va hacia otro rápido al principio y frenando al
//! final, sin pasarse. Para alturas y anchos que cambian.

/// Frecuencia angular: a más valor, más rápido.
const STIFFNESS: f32 = 10.0;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Glide {
    /// Con `true` cambia de golpe.
    pub reduced_motion: bool,
    value: f32,
    speed: f32,
    target: f32,
}

impl Glide {
    /// Quieto en `value`.
    pub fn at(value: f32) -> Self {
        Self {
            value,
            target: value,
            ..Self::default()
        }
    }

    pub fn set_target(&mut self, target: f32) {
        self.target = target;
    }

    pub fn value(&self) -> f32 {
        self.value
    }

    /// Avanza `seconds`; `true` mientras siga moviéndose.
    pub fn tick(&mut self, seconds: f32) -> bool {
        // Solución exacta: no depende de los fotogramas por segundo.
        let seconds = seconds.clamp(0.0, 0.05);
        let offset = self.value - self.target;
        let decay = (-STIFFNESS * seconds).exp();
        let momentum = self.speed + STIFFNESS * offset;
        self.value = self.target + (offset + momentum * seconds) * decay;
        self.speed = (self.speed - STIFFNESS * momentum * seconds) * decay;
        let arrived = (self.value - self.target).abs() < 0.3 && self.speed.abs() < 4.0;
        if arrived || self.reduced_motion {
            self.value = self.target;
            self.speed = 0.0;
        }
        self.value != self.target
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrives_without_overshooting() {
        let mut glide = Glide::at(50.0);
        glide.set_target(240.0);
        for _ in 0..120 {
            glide.tick(1.0 / 60.0);
            assert!(glide.value() <= 240.0);
        }
        assert_eq!(glide.value(), 240.0);
    }
}
