//! Movimiento de las piezas del Centro de control en modo editar.
//!
//! Cada pieza visible tiene su resorte en x y en y: al cambiar un hueco, las
//! vecinas se deslizan todas a la vez sin rebote y conservan su velocidad si
//! el destino cambia a mitad de camino. La pieza agarrada va pegada al cursor
//! (sin resorte) y algo más grande; al soltar aterriza con su resorte desde
//! la velocidad del cursor. La escala la anima otro resorte de 0 a 1.

use dokka_animation::Spring;
use dokka_components::control_center_panel::ControlMotionRects;
use dokka_liquid_glass::LiquidMotion;
use dokka_model::ControlItem;
use dokka_scene::Rect;
use dokka_theme::control_center as measures;

/// Agarre en curso: qué pieza, en qué casillas estaba, dónde se agarró y
/// dónde va el cursor (todo en coordenadas locales del panel).
#[derive(Debug, Clone, Copy)]
pub(crate) struct Grab {
    pub(crate) item: ControlItem,
    pub(crate) original_cells: dokka_model::ControlCells,
    pub(crate) offset: (f32, f32),
    pub(crate) cursor: (f32, f32),
}

/// Resortes por pieza más escala de la agarrada y velocidad del cursor.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ControlMotion {
    pub(crate) x: [Option<Spring>; 13],
    pub(crate) y: [Option<Spring>; 13],
    pub(crate) size: [Option<(f32, f32)>; 13],
    pub(crate) grab: Option<Grab>,
    pub(crate) lift: Spring,
    pub(crate) lifted: Option<ControlItem>,
    pub(crate) cursor_velocity: (f32, f32),
    pub(crate) last_cursor: Option<(f32, f32)>,
    pub(crate) serial: u32,
    /// Gota elástica por pieza (solo los 8 círculos la usan).
    pub(crate) liquid: [LiquidMotion; 13],
    /// Círculo con el botón abajo, esperando la suelta.
    pub(crate) liquid_pressed: Option<ControlItem>,
    /// Círculo con el cursor encima, si lo hay.
    pub(crate) liquid_hovered: Option<ControlItem>,
    /// Entrada recién llegada: pide un fotograma aunque el resorte ya descanse.
    pub(crate) liquid_kick: bool,
    /// Último avance dijo que queda movimiento.
    pub(crate) liquid_moving: bool,
    /// Bandas (arriba, alto) de cada fila mostrada para buscar la casilla
    /// destino sin rehacer `arrange` en cada movimiento.
    pub(crate) reorder_bands: [(f32, f32); 32],
    pub(crate) reorder_band_len: usize,
    /// Filas de casillas ocupadas, en el mismo orden que las bandas.
    pub(crate) reorder_used: [u8; 32],
    pub(crate) reorder_used_len: usize,
    /// Entradas con las que se calcularon las bandas; si cambian, se
    /// recalculan una sola vez en el siguiente movimiento.
    pub(crate) reorder_cells: Option<dokka_model::ControlCells>,
    pub(crate) reorder_hidden: Option<dokka_model::HiddenControls>,
    pub(crate) reorder_brightness: bool,
    /// Casilla destino del último movimiento (pieza, columna, fila): si el
    /// cursor sigue en la misma, no se recalcula nada.
    pub(crate) reorder_cell: Option<(ControlItem, u8, u8)>,
}

impl Default for ControlMotion {
    fn default() -> Self {
        Self {
            x: [None; 13],
            y: [None; 13],
            size: [None; 13],
            grab: None,
            lift: Spring::new(0.0, measures::LIFT_STIFFNESS),
            lifted: None,
            clipped: None,
            cursor_velocity: (0.0, 0.0),
            last_cursor: None,
            serial: 0,
            liquid: [LiquidMotion::default(); 13],
            liquid_pressed: None,
            liquid_hovered: None,
            liquid_kick: false,
            liquid_moving: false,
            reorder_bands: [(0.0, 0.0); 32],
            reorder_band_len: 0,
            reorder_used: [0; 32],
            reorder_used_len: 0,
            reorder_cells: None,
            reorder_hidden: None,
            reorder_brightness: false,
            reorder_cell: None,
        }
    }
}

impl ControlMotion {
    /// Pone cada pieza exactamente en su destino, sin animar, y olvida las
    /// que ya no están (aparecer por primera vez no desliza).
    pub(crate) fn snap(&mut self, targets: ControlMotionRects) {
        for item in ControlItem::FACTORY_ORDER {
            let slot = item as usize;
            match targets.get(item) {
                Some(rect) => {
                    self.x[slot] = Some(Spring::new(rect.x, measures::MOVE_STIFFNESS));
                    self.y[slot] = Some(Spring::new(rect.y, measures::MOVE_STIFFNESS));
                    self.size[slot] = Some((rect.width, rect.height));
                }
                None => {
                    self.x[slot] = None;
                    self.y[slot] = None;
                    self.size[slot] = None;
                }
            }
        }
        self.serial = self.serial.wrapping_add(1);
    }

    /// Mueve los destinos: lo que ya estaba desliza con su velocidad, lo
    /// nuevo aparece en su sitio y lo que falta se borra al instante.
    pub(crate) fn retarget(&mut self, targets: ControlMotionRects) {
        for item in ControlItem::FACTORY_ORDER {
            let slot = item as usize;
            match targets.get(item) {
                Some(rect) => {
                    if let Some(mut spring) = self.x[slot] {
                        spring.set_stiffness(measures::MOVE_STIFFNESS);
                        spring.set_target(rect.x);
                        self.x[slot] = Some(spring);
                    } else {
                        self.x[slot] = Some(Spring::new(rect.x, measures::MOVE_STIFFNESS));
                    }
                    if let Some(mut spring) = self.y[slot] {
                        spring.set_stiffness(measures::MOVE_STIFFNESS);
                        spring.set_target(rect.y);
                        self.y[slot] = Some(spring);
                    } else {
                        self.y[slot] = Some(Spring::new(rect.y, measures::MOVE_STIFFNESS));
                    }
                    self.size[slot] = Some((rect.width, rect.height));
                }
                None => {
                    self.x[slot] = None;
                    self.y[slot] = None;
                    self.size[slot] = None;
                }
            }
        }
        self.serial = self.serial.wrapping_add(1);
    }

    /// Avanza un fotograma: mide la velocidad del cursor, pega la agarrada
    /// al cursor y mueve los resortes. `true` mientras algo se mueve.
    pub(crate) fn advance(&mut self, seconds: f32) -> bool {
        if seconds.is_nan() || seconds <= 0.0 {
            return self.is_moving();
        }
        if let Some(grab) = self.grab {
            if let Some(last) = self.last_cursor {
                let instant = (
                    (grab.cursor.0 - last.0) / seconds,
                    (grab.cursor.1 - last.1) / seconds,
                );
                self.cursor_velocity = (
                    self.cursor_velocity.0 * 0.5 + instant.0 * 0.5,
                    self.cursor_velocity.1 * 0.5 + instant.1 * 0.5,
                );
            }
            self.last_cursor = Some(grab.cursor);
            let slot = grab.item as usize;
            let position = (grab.cursor.0 - grab.offset.0, grab.cursor.1 - grab.offset.1);
            if let Some(mut spring) = self.x[slot] {
                spring.set_value(position.0);
                spring.set_velocity(self.cursor_velocity.0);
                self.x[slot] = Some(spring);
            }
            if let Some(mut spring) = self.y[slot] {
                spring.set_value(position.1);
                spring.set_velocity(self.cursor_velocity.1);
                self.y[slot] = Some(spring);
            }
        }
        for slot in 0..13 {
            // La agarrada va pegada al cursor: su resorte no avanza aquí.
            if self.grab.is_some_and(|grab| grab.item as usize == slot) {
                continue;
            }
            if let Some(mut spring) = self.x[slot] {
                spring.advance(seconds);
                self.x[slot] = Some(spring);
            }
            if let Some(mut spring) = self.y[slot] {
                spring.advance(seconds);
                self.y[slot] = Some(spring);
            }
        }
        self.lift.advance(seconds);
        if self.lift.is_settled() && self.lift.value() == 0.0 {
            self.lifted = None;
        }
        let moving = self.is_moving();
        if moving {
            self.serial = self.serial.wrapping_add(1);
        }
        moving
    }

    /// `true` si queda algo en movimiento (arrastre, desliz o aterrizaje).
    pub(crate) fn is_moving(&self) -> bool {
        if self.grab.is_some() {
            return true;
        }
        if !self.lift.is_settled() {
            return true;
        }
        for slot in 0..13 {
            if let Some(spring) = self.x[slot]
                && !spring.is_settled()
            {
                return true;
            }
            if let Some(spring) = self.y[slot]
                && !spring.is_settled()
            {
                return true;
            }
        }
        false
    }

    /// Posición actual de cada pieza; la levantada va escalada en su centro.
    pub(crate) fn rects(&self) -> ControlMotionRects {
        let mut out = ControlMotionRects::default();
        let lift = 1.0 + (measures::LIFT_SCALE - 1.0) * self.lift.value();
        for item in ControlItem::FACTORY_ORDER {
            let slot = item as usize;
            let (Some(x), Some(y), Some((width, height))) =
                (self.x[slot], self.y[slot], self.size[slot])
            else {
                continue;
            };
            let (mut scaled_w, mut scaled_h) = (width, height);
            if self.lifted == Some(item) {
                scaled_w = width * lift;
                scaled_h = height * lift;
            }
            let center = (x.value() + width / 2.0, y.value() + height / 2.0);
            out.set(
                item,
                Some(Rect {
                    x: center.0 - scaled_w / 2.0,
                    y: center.1 - scaled_h / 2.0,
                    width: scaled_w,
                    height: scaled_h,
                }),
            );
        }
        out
    }

    /// Huella del movimiento: cambia en cada paso para repintar.
    pub(crate) fn serial(&self) -> u32 {
        self.serial
    }

    /// Todo a reposo, sin pieza agarrada ni gotas colgadas.
    pub(crate) fn reset(&mut self) {
        self.x = [None; 13];
        self.y = [None; 13];
        self.size = [None; 13];
        self.grab = None;
        self.lift = Spring::new(0.0, measures::LIFT_STIFFNESS);
        self.lifted = None;
        self.cursor_velocity = (0.0, 0.0);
        self.last_cursor = None;
        self.liquid = [LiquidMotion::default(); 13];
        self.liquid_pressed = None;
        self.liquid_hovered = None;
        self.liquid_kick = false;
        self.liquid_moving = false;
        self.serial = self.serial.wrapping_add(1);
        self.forget_reorder();
    }
}
