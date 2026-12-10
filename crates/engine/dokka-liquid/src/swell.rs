//! Un tirador que se abre en lente mientras se mantiene pulsado.

use dokka_scene::{Color, Panel, Rect};

/// Lo que tarda en abrirse y en cerrarse.
const OPEN_SECONDS: f32 = 0.18;
const CLOSE_SECONDS: f32 = 0.14;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Swell {
    /// Con `true` no se hincha.
    pub reduced_motion: bool,
    pressed: bool,
    lift: f32,
}

impl Swell {
    pub fn press(&mut self) {
        self.pressed = true;
    }

    pub fn release(&mut self) {
        self.pressed = false;
    }

    pub fn is_pressed(&self) -> bool {
        self.pressed
    }

    /// Cuánto es ya lente: 0 sólido, 1 del todo.
    pub fn lift(&self) -> f32 {
        self.lift
    }

    /// Avanza `seconds`; `true` mientras siga cambiando.
    pub fn tick(&mut self, seconds: f32) -> bool {
        let before = self.lift;
        let seconds = seconds.clamp(0.0, 0.05);
        self.lift = if self.reduced_motion {
            0.0
        } else if self.pressed {
            (self.lift + seconds / OPEN_SECONDS).min(1.0)
        } else {
            (self.lift - seconds / CLOSE_SECONDS).max(0.0)
        };
        before != self.lift
    }
}

/// El tirador `rest` convertido en lente según `lift`: crece hacia `grown`
/// (ancho y alto) sin moverse de sitio, se aclara y gana un filo de luz.
pub fn lens_panel(rest: Rect, grown: (f32, f32), lift: f32, solid: Color, edge: Color) -> Panel {
    let lift = lift.clamp(0.0, 1.0);
    let width = rest.width + (grown.0 - rest.width) * lift;
    let height = rest.height + (grown.1 - rest.height) * lift;
    // Se aclara enseguida: la lente ya es transparente a medio abrir.
    let clearing = (lift * 1.6).min(1.0);
    let alpha = f32::from(solid.alpha) + (24.0 - f32::from(solid.alpha)) * clearing;
    Panel {
        bounds: Rect {
            x: rest.x + (rest.width - width) / 2.0,
            y: rest.y + (rest.height - height) / 2.0,
            width,
            height,
        },
        corner_radius: height / 2.0,
        border_width: if lift > 0.0 { 1.2 } else { 0.0 },
        tint: Color {
            alpha: alpha as u8,
            ..solid
        },
        border: Color {
            alpha: (230.0 * lift) as u8,
            ..edge
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_while_pressed_and_closes_on_release() {
        let mut swell = Swell::default();
        swell.press();
        assert!((0..60).any(|_| !swell.tick(1.0 / 60.0)));
        assert_eq!(swell.lift(), 1.0);
        swell.release();
        assert!((0..60).any(|_| !swell.tick(1.0 / 60.0)));
        assert_eq!(swell.lift(), 0.0);
    }
}
