/// Parámetros perceptuales de un resorte: cuánto tarda y cuánto rebota.
/// `duration` son segundos; `bounce` es 0 sin rebote y más alto con más rebote.
#[derive(Debug, Clone, Copy)]
pub struct SpringParams {
    duration: f32,
    bounce: f32,
}

impl SpringParams {
    /// Crea los parámetros saneando entradas raras para no romper la animación.
    pub fn new(duration: f32, bounce: f32) -> Self {
        let duration = if duration.is_finite() {
            duration.max(0.01)
        } else {
            0.01
        };
        let bounce = if bounce.is_finite() {
            bounce.clamp(-0.8, 0.9)
        } else {
            0.0
        };
        Self { duration, bounce }
    }

    pub fn duration(&self) -> f32 {
        self.duration
    }

    pub fn bounce(&self) -> f32 {
        self.bounce
    }

    /// Proporción de amortiguación: 1 es el límite sin rebote, menos rebota.
    /// Con rebote negativo se frena más de la cuenta sin oscilar.
    pub fn damping_ratio(&self) -> f32 {
        if self.bounce >= 0.0 {
            1.0 - self.bounce
        } else {
            1.0 / (1.0 + self.bounce)
        }
    }

    /// Frecuencia natural: con masa 1, la rigidez es `w0 * w0`.
    /// Una duración corta pide una frecuencia alta para llegar a tiempo.
    pub fn natural_frequency(&self) -> f32 {
        2.0 * std::f32::consts::PI / self.duration
    }
}
