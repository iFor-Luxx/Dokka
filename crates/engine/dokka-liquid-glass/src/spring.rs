//! Resorte que persigue un objetivo con rebote.

// Fuerza hacia el objetivo; alta para que rebote.
pub(crate) const STIFFNESS: f32 = 420.0;
// Freno del resorte; bajo para que rebote.
pub(crate) const DAMPING: f32 = 17.0;
// Por debajo de esto se considera quieto.
pub(crate) const REST_DISTANCE: f32 = 0.02;
pub(crate) const REST_SPEED: f32 = 0.2;

/// Un valor que persigue a otro como un resorte.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Spring {
    pub(crate) value: f32,
    pub(crate) speed: f32,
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

    pub(crate) fn is_moving(&self, scale: f32) -> bool {
        (self.target - self.value).abs() * scale > REST_DISTANCE
            || self.speed.abs() * scale > REST_SPEED
    }
}
