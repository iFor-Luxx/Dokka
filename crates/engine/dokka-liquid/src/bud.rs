//! Brote: de la punta de una cápsula salen gotas, unidas entre sí por cuellos
//! que se van estrechando hasta romperse. Al cerrar, el camino inverso.

use dokka_scene::Rect;

/// Espera antes de brotar: si en ese rato se escribe algo, no llega a salir.
const IDLE_SECONDS: f32 = 2.0;
/// Lo que dura la apertura y lo que dura recogerse.
const OPEN_SECONDS: f32 = 0.57;
const CLOSE_SECONDS: f32 = 0.24;

/// El reloj del brote.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bud {
    /// Con `true` cambia de golpe.
    pub reduced_motion: bool,
    /// Segundos que espera antes de abrirse.
    pub delay: f32,
    open: bool,
    /// Segundos desde la última orden de abrir o cerrar.
    clock: f32,
    /// Hasta dónde había llegado la apertura al pedir cerrar.
    opened: f32,
}

impl Default for Bud {
    fn default() -> Self {
        Self {
            reduced_motion: false,
            delay: IDLE_SECONDS,
            open: false,
            clock: CLOSE_SECONDS,
            opened: 0.0,
        }
    }
}

impl Bud {
    /// Ya abierto del todo.
    pub fn opened() -> Self {
        Self {
            open: true,
            clock: IDLE_SECONDS + OPEN_SECONDS,
            ..Self::default()
        }
    }

    pub fn set_open(&mut self, open: bool) {
        if open != self.open {
            self.opened = self.opening();
            self.open = open;
            self.clock = 0.0;
        }
    }

    /// Abre sin esperar, para quien lo pide con el teclado.
    pub fn open_now(&mut self) {
        self.set_open(true);
        self.clock = self.clock.max(self.delay);
    }

    /// Cuánto del sitio de las gotas le quita ahora a la cápsula, de 0 a 1.
    pub fn taken(&self) -> f32 {
        let opening = self.opening();
        let reached = if opening >= OPEN_SECONDS {
            1.0
        } else {
            1.0 - (-opening / 0.08).exp()
        };
        match self.closing() {
            None => reached,
            Some(closing) if closing >= CLOSE_SECONDS => 0.0,
            Some(closing) => reached * (-closing / 0.05).exp(),
        }
    }

    /// Avanza `seconds`; `true` mientras espere o se mueva.
    pub fn tick(&mut self, seconds: f32) -> bool {
        let end = if self.open {
            self.delay + OPEN_SECONDS
        } else {
            CLOSE_SECONDS
        };
        let moving = self.clock < end;
        if moving {
            self.clock = (self.clock + seconds.clamp(0.0, 0.05)).min(end);
        }
        moving
    }

    /// Segundos de apertura recorridos.
    fn opening(&self) -> f32 {
        if !self.open {
            return self.opened;
        }
        let since = (self.clock - self.delay).clamp(0.0, OPEN_SECONDS);
        if self.reduced_motion && self.clock >= self.delay {
            OPEN_SECONDS
        } else {
            since
        }
    }

    /// Segundos de cierre recorridos, si se está cerrando.
    fn closing(&self) -> Option<f32> {
        match (self.open, self.reduced_motion) {
            (true, _) => None,
            (false, true) => Some(CLOSE_SECONDS),
            (false, false) => Some(self.clock),
        }
    }
}

/// Una gota ya colocada.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Droplet {
    /// Círculo que ocupa; vacío mientras no ha salido.
    pub bounds: Rect,
    /// Cuánto se ve ya lo de dentro, de 0 a 1.
    pub shown: f32,
}

/// El cuello entre dos formas redondas a la misma altura. Su contorno va de
/// `left` a `right` con una curva por arriba y su espejo por abajo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Neck {
    /// `x` y media altura donde toca la forma de la izquierda.
    pub left: (f32, f32),
    /// Lo mismo en la de la derecha.
    pub right: (f32, f32),
    pub center_y: f32,
    /// Media altura del punto de control de las curvas; menor cuanto más fino.
    pub pinch: f32,
}

/// Cómo está todo en un momento del brote.
#[derive(Debug, Clone, PartialEq)]
pub struct Budding {
    /// La cápsula, que se acorta para dejar sitio.
    pub capsule: Rect,
    pub droplets: Vec<Droplet>,
    pub necks: Vec<Neck>,
}

fn phase(time: f32, start: f32, length: f32) -> f32 {
    ((time - start) / length).clamp(0.0, 1.0)
}

fn smooth(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// Brote de `count` gotas desde la derecha de `bounds`, la cápsula entera en
/// reposo. Cada gota mide lo que su alto y queda a `gap` de la anterior.
pub fn budding(bounds: Rect, count: usize, gap: f32, bud: &Bud) -> Budding {
    // Cuándo crece cada gota, cuándo aparece lo de dentro y cuándo se rompe cada cuello.
    const GROWS: [f32; 4] = [0.13, 0.18, 0.21, 0.23];
    const SHOWS: [f32; 4] = [0.29, 0.34, 0.36, 0.38];
    const BREAKS: [f32; 4] = [0.30, 0.42, 0.45, 0.47];
    let turn = |table: &[f32; 4], index: usize| table[index.min(table.len() - 1)];

    let side = bounds.height;
    let step = side + gap;
    let room = step * count as f32;
    let capsule = Rect {
        width: bounds.width - room * bud.taken(),
        ..bounds
    };
    let center_y = bounds.y + side / 2.0;
    let opening = bud.opening();
    let closing = bud.closing();
    // Al cerrar, las gotas encogen y vuelven un instante después que los dibujos.
    let back = closing.map_or(0.0, |c| smooth(phase(c, 0.035, 0.13)));
    let first = bounds.x + bounds.width - room + gap + side / 2.0;
    let spread = smooth(phase(opening, 0.2, 0.36)) * (1.0 - back);
    let droplets: Vec<Droplet> = (0..count)
        .map(|index| {
            let size = side * smooth(phase(opening, turn(&GROWS, index), 0.13)) * (1.0 - back);
            // Salen juntas, a media distancia unas de otras, y luego se separan.
            let center = first + index as f32 * step * (0.5 + 0.5 * spread);
            let shown = phase(opening, turn(&SHOWS, index), 0.15)
                * closing.map_or(1.0, |c| 1.0 - phase(c, 0.0, 0.045));
            Droplet {
                bounds: Rect {
                    x: center - size / 2.0,
                    y: center_y - size / 2.0,
                    width: size,
                    height: size,
                },
                shown,
            }
        })
        .collect();

    // Cada cuello une una forma redonda (centro, radio) con la siguiente; la
    // primera es la punta de la cápsula.
    let mut circles = vec![(capsule.x + capsule.width - side / 2.0, side / 2.0)];
    circles.extend(
        droplets
            .iter()
            .map(|d| (d.bounds.x + d.bounds.width / 2.0, d.bounds.width / 2.0)),
    );
    let necks = circles
        .windows(2)
        .enumerate()
        .filter_map(|(index, pair)| {
            let [a, b] = pair else { return None };
            let strength = match closing {
                None => phase(turn(&BREAKS, index) - opening, 0.0, 0.1),
                Some(c) => phase(c, 0.02, 0.05),
            };
            neck(*a, *b, center_y, strength, side)
        })
        .collect();
    Budding {
        capsule,
        droplets,
        necks,
    }
}

fn neck(a: (f32, f32), b: (f32, f32), center_y: f32, strength: f32, reach: f32) -> Option<Neck> {
    /// Coseno y seno del ángulo donde el cuello toca cada círculo (55°).
    const TOUCH: (f32, f32) = (0.574, 0.819);
    let radius = a.1.min(b.1);
    let apart = (b.0 - a.0) - a.1 - b.1;
    if strength <= 0.0 || radius < 3.0 || apart > reach || b.0 <= a.0 {
        return None;
    }
    let left = (a.0 + a.1 * TOUCH.0, a.1 * TOUCH.1);
    let right = (b.0 - b.1 * TOUCH.0, b.1 * TOUCH.1);
    // Una gota que aún no asoma no necesita cuello.
    if right.0 <= left.0 {
        return None;
    }
    Some(Neck {
        left,
        right,
        center_y,
        pinch: radius * (1.3 * strength - TOUCH.1),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const BAR: Rect = Rect {
        x: 0.0,
        y: 0.0,
        width: 560.0,
        height: 52.0,
    };

    fn run(bud: &mut Bud, seconds: f32) {
        for _ in 0..(seconds * 100.0).round() as u32 {
            bud.tick(0.01);
        }
    }

    #[test]
    fn waits_before_coming_out() {
        let mut bud = Bud::default();
        bud.set_open(true);
        run(&mut bud, 1.9);
        assert_eq!(budding(BAR, 4, 10.0, &bud).capsule.width, BAR.width);
        run(&mut bud, 0.4);
        assert!(budding(BAR, 4, 10.0, &bud).capsule.width < BAR.width);
        assert!(!budding(BAR, 4, 10.0, &bud).necks.is_empty());
    }

    #[test]
    fn ends_with_the_droplets_apart_and_no_necks() {
        let open = budding(BAR, 4, 10.0, &Bud::opened());
        assert!(open.necks.is_empty());
        let mut end = open.capsule.width;
        for droplet in open.droplets {
            assert!(droplet.bounds.x >= end + 9.0);
            assert!(droplet.shown > 0.99);
            end = droplet.bounds.x + droplet.bounds.width;
        }
        assert!((end - BAR.width).abs() < 0.1);
    }

    #[test]
    fn closing_gives_the_bar_back() {
        let mut bud = Bud::opened();
        bud.set_open(false);
        run(&mut bud, 0.3);
        let closed = budding(BAR, 4, 10.0, &bud);
        assert_eq!(closed.capsule.width, BAR.width);
        assert!(closed.droplets.iter().all(|d| d.bounds.width == 0.0));
    }
}
