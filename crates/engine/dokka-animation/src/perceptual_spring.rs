use crate::{SpringParams, SpringStyle};

const SETTLE_DISTANCE: f32 = 0.001;
const SETTLE_VELOCITY: f32 = 0.01;
/// Cuándo dos amortiguaciones se consideran iguales para elegir la fórmula.
const CRITICAL_EPSILON: f32 = 1e-4;

/// Resorte con duración y rebote: se evalúa con la fórmula exacta en el
/// tiempo acumulado, así el resultado no depende de los fotogramas por
/// segundo. Al cambiar de destino retoma desde el valor y la velocidad
/// actuales, sin saltos.
#[derive(Debug, Clone, Copy)]
pub struct PerceptualSpring {
    from: f32,
    velocity0: f32,
    target: f32,
    elapsed: f32,
    params: SpringParams,
    value: f32,
    velocity: f32,
}

impl PerceptualSpring {
    pub fn new(value: f32, style: SpringStyle) -> Self {
        Self::with_params(value, style.params())
    }

    pub fn with_params(value: f32, params: SpringParams) -> Self {
        let value = if value.is_finite() { value } else { 0.0 };
        Self {
            from: value,
            velocity0: 0.0,
            target: value,
            elapsed: 0.0,
            params,
            value,
            velocity: 0.0,
        }
    }

    pub fn value(&self) -> f32 {
        self.value
    }

    pub fn velocity(&self) -> f32 {
        self.velocity
    }

    pub fn is_settled(&self) -> bool {
        self.value == self.target && self.velocity == 0.0
    }

    /// Cambia el destino conservando la continuidad: el punto de partida
    /// pasa a ser el valor y la velocidad actuales, y el tiempo empieza de
    /// cero para que no haya salto ni de posición ni de velocidad.
    pub fn set_target(&mut self, target: f32) {
        if !target.is_finite() {
            return;
        }
        self.from = self.value;
        self.velocity0 = self.velocity;
        self.elapsed = 0.0;
        self.target = target;
        if self.from == self.target && self.velocity0 == 0.0 {
            self.value = self.target;
            self.velocity = 0.0;
        }
    }

    /// Acumula el tiempo y recalcula con la fórmula exacta, sin integrar por pasos.
    /// En reposo no hace nada para no gastar trabajo en cada fotograma.
    pub fn advance(&mut self, seconds: f32) {
        if self.is_settled() {
            return;
        }
        let step = if seconds.is_finite() {
            seconds.max(0.0)
        } else {
            0.0
        };
        self.elapsed += step;
        let (next_value, next_velocity) = solve(
            self.from,
            self.velocity0,
            self.target,
            self.elapsed,
            self.params,
        );
        if next_value.is_finite() && next_velocity.is_finite() {
            self.value = next_value;
            self.velocity = next_velocity;
        } else {
            self.value = self.target;
            self.velocity = 0.0;
        }
        if (self.value - self.target).abs() < SETTLE_DISTANCE
            && self.velocity.abs() < SETTLE_VELOCITY
        {
            self.value = self.target;
            self.velocity = 0.0;
        }
    }
}

/// Elige la rama (subamortiguada, crítica o sobreamortiguada) según `zeta`.
/// Con `wd` casi cero la división se rompe, por eso cae a la rama crítica.
fn solve(from: f32, velocity0: f32, target: f32, elapsed: f32, params: SpringParams) -> (f32, f32) {
    let distance = from - target;
    let frequency = params.natural_frequency();
    let damping = params.damping_ratio();
    if (damping - 1.0).abs() < CRITICAL_EPSILON {
        solve_critical(distance, velocity0, target, elapsed, frequency)
    } else if damping < 1.0 {
        let damped = frequency * (1.0 - damping * damping).max(0.0).sqrt();
        if damped < CRITICAL_EPSILON {
            solve_critical(distance, velocity0, target, elapsed, frequency)
        } else {
            solve_under(
                distance, velocity0, target, elapsed, frequency, damping, damped,
            )
        }
    } else {
        let shifted = frequency * (damping * damping - 1.0).max(0.0).sqrt();
        if shifted < CRITICAL_EPSILON {
            solve_critical(distance, velocity0, target, elapsed, frequency)
        } else {
            solve_over(
                distance, velocity0, target, elapsed, frequency, damping, shifted,
            )
        }
    }
}

fn solve_under(
    distance: f32,
    velocity0: f32,
    target: f32,
    elapsed: f32,
    frequency: f32,
    damping: f32,
    damped: f32,
) -> (f32, f32) {
    let decay = (-damping * frequency * elapsed).exp();
    let cosine = (damped * elapsed).cos();
    let sine = (damped * elapsed).sin();
    let blend = (velocity0 + damping * frequency * distance) / damped;
    let push = (damping * frequency * velocity0 + frequency * frequency * distance) / damped;
    let value = target + decay * (distance * cosine + blend * sine);
    let velocity = decay * (velocity0 * cosine - push * sine);
    (value, velocity)
}

fn solve_critical(
    distance: f32,
    velocity0: f32,
    target: f32,
    elapsed: f32,
    frequency: f32,
) -> (f32, f32) {
    let decay = (-frequency * elapsed).exp();
    let momentum = velocity0 + frequency * distance;
    let value = target + decay * (distance + momentum * elapsed);
    let velocity = decay * (velocity0 - frequency * momentum * elapsed);
    (value, velocity)
}

fn solve_over(
    distance: f32,
    velocity0: f32,
    target: f32,
    elapsed: f32,
    frequency: f32,
    damping: f32,
    shifted: f32,
) -> (f32, f32) {
    let first = -frequency * damping + shifted;
    let second = -frequency * damping - shifted;
    let span = second - first;
    if span.abs() < CRITICAL_EPSILON {
        return solve_critical(distance, velocity0, target, elapsed, frequency);
    }
    let second_weight = (velocity0 - first * distance) / span;
    let first_weight = distance - second_weight;
    let value =
        target + first_weight * (first * elapsed).exp() + second_weight * (second * elapsed).exp();
    let velocity = first_weight * first * (first * elapsed).exp()
        + second_weight * second * (second * elapsed).exp();
    (value, velocity)
}
