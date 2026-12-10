//! Resorte: un valor que persigue a otro y, con poco freno, rebota.

/// Fuerza y freno.
const STIFFNESS: f32 = 420.0;
const DAMPING: f32 = 17.0;
/// Por debajo de esto se considera quieto.
const REST_DISTANCE: f32 = 0.02;
const REST_SPEED: f32 = 0.2;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Spring {
    pub(crate) value: f32,
    speed: f32,
    pub(crate) target: f32,
}

impl Spring {
    pub(crate) fn at(value: f32) -> Self {
        Self {
            value,
            speed: 0.0,
            target: value,
        }
    }

    pub(crate) fn step(&mut self, seconds: f32) {
        let force = STIFFNESS * (self.target - self.value) - DAMPING * self.speed;
        self.speed += force * seconds;
        self.value += self.speed * seconds;
    }

    pub(crate) fn settle(&mut self) {
        *self = Self::at(self.target);
    }

    /// `scale` convierte el valor a unidades de pantalla.
    pub(crate) fn is_moving(&self, scale: f32) -> bool {
        (self.target - self.value).abs() * scale > REST_DISTANCE
            || self.speed.abs() * scale > REST_SPEED
    }
}
