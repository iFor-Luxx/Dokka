use dokka_scene::{Color, Icon, Panel, Rect, Text};

use crate::spring::Spring;

/// Lo más que se aparta de su sitio al arrastrarla.
const MAX_PULL: f32 = 11.0;
/// Cuánto hay que tirar para acercarse a ese máximo.
const PULL_RESISTANCE: f32 = 42.0;
/// Tamaño con el cursor encima y mientras se mantiene pulsada.
const HOVER_SCALE: f32 = 1.04;
const HELD_SCALE: f32 = 1.2;
/// Cuánto se alarga hacia donde se tira, por cada unidad apartada.
const STRETCH: f32 = 0.55;
/// Para `flex`: lado para el que está pensado el crecimiento (las piezas más
/// anchas crecen en proporción menos) y cuánto más se dejan llevar, para que
/// alcancen a sus vecinas.
const FLEX_SIDE: f32 = 34.0;
const FLEX_PULL: f32 = 1.6;
/// Paso máximo del cálculo, para que el resorte no se descontrole.
const STEP_SECONDS: f32 = 1.0 / 240.0;
/// Tinte del cristal en reposo y lo que gana con toda la luz.
const GLASS_ALPHA: f32 = 40.0;
const GLASS_GLOW: f32 = 120.0;
/// Filo de luz del cristal.
const GLASS_EDGE: Color = Color::rgba(255, 255, 255, 220);

/// Estado líquido de una pieza. La app guarda uno por cada pieza.
///
/// Todos los métodos reciben `rest`, la zona de la pieza en reposo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Liquid {
    /// Sin rebote, crecimiento ni arrastre, para quien pide menos movimiento.
    pub reduced_motion: bool,
    x: Spring,
    y: Spring,
    scale: Spring,
    glow: Spring,
    hovered: bool,
    /// Dónde se pulsó, mientras se mantiene.
    grip: Option<(f32, f32)>,
}

impl Default for Liquid {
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

impl Liquid {
    /// El cursor entra o sale de la pieza.
    pub fn hover(&mut self, hovered: bool) {
        self.hovered = hovered;
        self.aim();
    }

    /// Se pulsa en el punto.
    pub fn press(&mut self, x: f32, y: f32) {
        self.grip = Some((x, y));
        self.aim();
    }

    /// El cursor se mueve; solo tira de la pieza si está pulsada.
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
    /// pieza, allí donde está dibujada.
    pub fn release(&mut self, rest: Rect, x: f32, y: f32) -> bool {
        if self.grip.take().is_none() {
            return false;
        }
        let now = self.bounds(rest);
        let clicked = x >= now.x && x < now.x + now.width && y >= now.y && y < now.y + now.height;
        (self.x.target, self.y.target) = (0.0, 0.0);
        self.aim();
        clicked
    }

    /// Se suelta sin que cuente como clic.
    pub fn cancel(&mut self) {
        self.grip = None;
        (self.x.target, self.y.target) = (0.0, 0.0);
        self.aim();
    }

    /// Como `release`, pero el clic solo cuenta dentro de la forma redondeada,
    /// de modo que las esquinas vacías de un círculo no responden.
    pub fn release_rounded(&mut self, rest: Rect, rest_radius: f32, x: f32, y: f32) -> bool {
        if !self.is_held() {
            return false;
        }
        let (now, radius) = (self.bounds(rest), self.corner_radius(rest, rest_radius));
        self.release(rest, x, y) && inside_rounded(now, radius, x, y)
    }

    /// Tamaño actual respecto al reposo.
    pub fn scale(&self) -> f32 {
        self.scale.value
    }

    /// Radio dibujado ahora: el de reposo escalado, sin pasar la mitad del lado
    /// menor (un círculo sigue siendo círculo).
    pub fn corner_radius(&self, rest: Rect, rest_radius: f32) -> f32 {
        let now = self.bounds(rest);
        let most = now.width.min(now.height).max(0.0) / 2.0;
        (rest_radius * self.scale.value).clamp(0.0, most)
    }

    /// `true` si no está en reposo: con el cursor, pulsada o aún moviéndose.
    pub fn is_active(&self) -> bool {
        let resting = Self {
            reduced_motion: self.reduced_motion,
            ..Self::default()
        };
        *self != resting
    }

    /// `true` mientras se mantiene pulsada.
    pub fn is_held(&self) -> bool {
        self.grip.is_some()
    }

    /// Cuánta luz tiene, de 0 (reposo) a 1 (pulsada).
    pub fn glow(&self) -> f32 {
        self.glow.value.clamp(0.0, 1.0)
    }

    /// Avanza el tiempo. `true` mientras haga falta otro fotograma.
    pub fn tick(&mut self, seconds: f32) -> bool {
        if self.reduced_motion {
            for spring in self.springs() {
                spring.settle();
            }
            return false;
        }
        let mut left = seconds.clamp(0.0, 0.1);
        while left > 0.0 {
            let step = left.min(STEP_SECONDS);
            for spring in self.springs() {
                spring.step(step);
            }
            left -= step;
        }
        // El tamaño y la luz van de 0 a 1: se miden en unidades de pantalla.
        let moving = self.x.is_moving(1.0)
            || self.y.is_moving(1.0)
            || self.scale.is_moving(44.0)
            || self.glow.is_moving(44.0);
        if !moving {
            for spring in self.springs() {
                spring.settle();
            }
        }
        moving
    }

    /// Zona que ocupa ahora la pieza.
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

    /// Como `bounds`, para piezas juntas en una rejilla: crecen menos cuanto más
    /// anchas y se dejan arrastrar más, hasta tocar a la de al lado (`fuse`).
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

    /// Mueve y deforma el panel de la pieza.
    pub fn apply(&self, rest: Rect, panel: &mut Panel) {
        let bounds = self.bounds(rest);
        panel.bounds = bounds;
        panel.corner_radius =
            (panel.corner_radius * self.scale.value).min(bounds.width.min(bounds.height) / 2.0);
    }

    /// Lleva un icono de dentro de la pieza, que crece con ella.
    pub fn apply_icon(&self, rest: Rect, icon: &mut Icon) {
        let half = icon.side / 2.0;
        let (x, y) = self.follow(rest, icon.x + half, icon.y + half);
        icon.side *= self.scale.value;
        icon.x = x - icon.side / 2.0;
        icon.y = y - icon.side / 2.0;
    }

    /// Lleva un texto de dentro de la pieza; su tamaño de letra no cambia.
    pub fn apply_text(&self, rest: Rect, text: &mut Text) {
        (text.x, text.center_y) = self.follow(rest, text.x, text.center_y);
    }

    /// Da al panel aspecto de cristal: tinte blanco que se aclara con la luz y
    /// filo en el borde. El desenfoque de lo de detrás lo pone quien dibuja.
    pub fn glass(&self, panel: &mut Panel) {
        let alpha = GLASS_ALPHA + GLASS_GLOW * self.glow();
        panel.tint = Color::rgba(255, 255, 255, alpha as u8);
        panel.border = GLASS_EDGE;
        panel.border_width = panel.border_width.max(1.0);
    }

    /// Dónde cae ahora un punto que en reposo estaba en (`x`, `y`).
    fn follow(&self, rest: Rect, x: f32, y: f32) -> (f32, f32) {
        let now = self.bounds(rest);
        let scale = self.scale.value;
        (
            now.x + now.width / 2.0 + (x - rest.x - rest.width / 2.0) * scale,
            now.y + now.height / 2.0 + (y - rest.y - rest.height / 2.0) * scale,
        )
    }

    fn springs(&mut self) -> [&mut Spring; 4] {
        [&mut self.x, &mut self.y, &mut self.scale, &mut self.glow]
    }

    fn aim(&mut self) {
        let (scale, glow) = if self.grip.is_some() {
            (HELD_SCALE, 1.0)
        } else if self.hovered {
            (HOVER_SCALE, 0.45)
        } else {
            (1.0, 0.0)
        };
        self.scale.target = if self.reduced_motion { 1.0 } else { scale };
        self.glow.target = glow;
    }
}

/// `true` si el punto cae en el rectángulo redondeado.
fn inside_rounded(area: Rect, radius: f32, x: f32, y: f32) -> bool {
    let half = (area.width / 2.0, area.height / 2.0);
    let dx = (x - area.x - half.0).abs() - (half.0 - radius);
    let dy = (y - area.y - half.1).abs() - (half.1 - radius);
    dx.max(0.0).hypot(dy.max(0.0)) <= radius
}

#[cfg(test)]
mod tests {
    use super::*;

    const REST: Rect = Rect {
        x: 0.0,
        y: 0.0,
        width: 44.0,
        height: 44.0,
    };

    fn run(liquid: &mut Liquid, seconds: f32) {
        let mut left = seconds;
        while left > 0.0 {
            liquid.tick(1.0 / 60.0);
            left -= 1.0 / 60.0;
        }
    }

    #[test]
    fn drag_only_pulls_a_little() {
        let mut liquid = Liquid::default();
        liquid.press(22.0, 22.0);
        liquid.drag(900.0, 22.0);
        run(&mut liquid, 3.0);
        let bounds = liquid.bounds(REST);
        let center = bounds.x + bounds.width / 2.0;
        assert!(center > 22.0 && center <= 22.0 + MAX_PULL + 0.1);
        assert!(bounds.width > bounds.height);
    }

    #[test]
    fn release_bounces_back_to_rest() {
        let mut liquid = Liquid::default();
        liquid.press(22.0, 22.0);
        liquid.drag(60.0, 22.0);
        run(&mut liquid, 1.0);
        liquid.release(REST, 400.0, 22.0);
        let mut crossed = false;
        for _ in 0..600 {
            liquid.tick(1.0 / 60.0);
            let bounds = liquid.bounds(REST);
            crossed |= bounds.x + bounds.width / 2.0 < 21.9;
        }
        assert!(crossed, "debe pasarse de largo antes de parar");
        assert_eq!(liquid.bounds(REST), REST);
        assert!(!liquid.tick(1.0 / 60.0));
    }

    #[test]
    fn wide_pieces_flex_less_than_round_ones() {
        let mut liquid = Liquid::default();
        liquid.press(0.0, 0.0);
        run(&mut liquid, 2.0);
        let grown = |side: f32| {
            let rest = Rect {
                width: side,
                height: 66.0,
                ..REST
            };
            liquid.flex(rest).width / side
        };
        assert!(grown(66.0) > grown(144.0) && grown(144.0) > 1.0);
    }

    #[test]
    fn the_corner_of_a_circle_is_not_a_click() {
        let mut liquid = Liquid::default();
        assert!(!liquid.is_active());
        liquid.press(22.0, 22.0);
        assert!(liquid.is_active());
        assert!(!liquid.release_rounded(REST, 22.0, 1.0, 1.0));
        liquid.press(22.0, 22.0);
        assert!(liquid.release_rounded(REST, 22.0, 22.0, 22.0));
    }

    #[test]
    fn releasing_far_away_is_not_a_click() {
        let mut liquid = Liquid::default();
        liquid.press(22.0, 22.0);
        assert!(liquid.release(REST, 22.0, 22.0));
        liquid.press(22.0, 22.0);
        assert!(!liquid.release(REST, 200.0, 22.0));
    }
}
