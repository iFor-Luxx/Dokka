//! Lente: un tirador que, al tocarlo, se hincha en una gota de cristal
//! transparente, cruza así de un lado a otro y al llegar vuelve a ser sólido.

/// Rigidez del cruce: a más valor, más rápido.
const STIFFNESS: f32 = 22.0;
/// Lo que tarda en hincharse y en volver a ser sólido.
const SWELL_SECONDS: f32 = 0.16;
const SETTLE_SECONDS: f32 = 0.14;
/// A esta distancia del destino ya puede deshincharse.
const ARRIVED: f32 = 0.12;
/// Recorrido a partir del cual una pulsación es un arrastre.
const DRAGGED: f32 = 0.08;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Lens {
    /// Con `true` cambia de golpe y no se hincha.
    pub reduced_motion: bool,
    on: bool,
    position: f32,
    speed: f32,
    lift: f32,
    pressed: bool,
    dragged: bool,
}

impl Lens {
    /// Quieto en un lado.
    pub fn at(on: bool) -> Self {
        Self {
            on,
            position: f32::from(u8::from(on)),
            ..Self::default()
        }
    }

    /// El lado en el que está, o hacia el que va.
    pub fn is_on(&self) -> bool {
        self.on
    }

    /// Dónde va el tirador: 0 apagado, 1 encendido.
    pub fn position(&self) -> f32 {
        self.position
    }

    /// Cuánto es ya lente: 0 sólido, 1 del todo.
    pub fn lift(&self) -> f32 {
        self.lift
    }

    pub fn is_pressed(&self) -> bool {
        self.pressed
    }

    /// Cambia sin pulsar (teclado o la propia app); cruza igual.
    pub fn set(&mut self, on: bool) {
        self.on = on;
    }

    /// Se pulsa: empieza a hincharse sin moverse.
    pub fn press(&mut self) {
        self.pressed = true;
        self.dragged = false;
    }

    /// Con el botón pulsado, sigue al cursor (`position` de 0 a 1).
    pub fn drag(&mut self, position: f32) {
        let position = position.clamp(0.0, 1.0);
        let start = f32::from(u8::from(self.on));
        if self.pressed && (self.dragged || (position - start).abs() > DRAGGED) {
            self.dragged = true;
            self.position = position;
            self.speed = 0.0;
        }
    }

    /// Se suelta: tras arrastrar va al lado más cercano; si fue un clic, al
    /// contrario. Devuelve cómo queda.
    pub fn release(&mut self) -> bool {
        if self.pressed {
            self.on = if self.dragged {
                self.position >= 0.5
            } else {
                !self.on
            };
            self.pressed = false;
            self.dragged = false;
        }
        self.on
    }

    /// Avanza `seconds`; `true` mientras siga cambiando.
    pub fn tick(&mut self, seconds: f32) -> bool {
        let seconds = seconds.clamp(0.0, 0.05);
        let target = f32::from(u8::from(self.on));
        let before = (self.position, self.lift);
        if self.reduced_motion {
            if !self.dragged {
                self.position = target;
            }
            self.lift = 0.0;
            return before != (self.position, self.lift);
        }
        if !self.dragged {
            // Solución exacta de un muelle sin rebote.
            let offset = self.position - target;
            let decay = (-STIFFNESS * seconds).exp();
            let momentum = self.speed + STIFFNESS * offset;
            self.position = target + (offset + momentum * seconds) * decay;
            self.speed = (self.speed - STIFFNESS * momentum * seconds) * decay;
            if (self.position - target).abs() < 0.004 {
                self.position = target;
                self.speed = 0.0;
            }
        }
        if self.pressed || (self.position - target).abs() > ARRIVED {
            self.lift = (self.lift + seconds / SWELL_SECONDS).min(1.0);
        } else {
            self.lift = (self.lift - seconds / SETTLE_SECONDS).max(0.0);
        }
        before != (self.position, self.lift)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rest(lens: &mut Lens) {
        assert!((0..200).any(|_| !lens.tick(1.0 / 60.0)));
    }

    #[test]
    fn a_click_swells_crosses_and_settles() {
        let mut lens = Lens::at(false);
        lens.press();
        lens.tick(0.05);
        assert!(lens.lift() > 0.0 && lens.position() == 0.0);
        assert!(lens.release());
        rest(&mut lens);
        assert_eq!((lens.position(), lens.lift()), (1.0, 0.0));
    }

    #[test]
    fn dragging_ends_on_the_nearest_side() {
        let mut lens = Lens::at(false);
        lens.press();
        lens.drag(0.3);
        assert_eq!(lens.position(), 0.3);
        assert!(!lens.release());
        rest(&mut lens);
        assert_eq!(lens.position(), 0.0);
    }
}
