//! Agarre de piezas del Centro de control: coger, seguir y soltar.
//!
//! La pieza agarrada va pegada al cursor (sin resorte); al soltar, su
//! resorte arranca con la velocidad que llevaba el cursor.

use dokka_model::{ControlItem, ControlOrder};
use dokka_theme::control_center as measures;

use super::TrayKind;
use super::control_motion::{ControlMotion, Grab};
use crate::Menubar;

impl ControlMotion {
    /// Empieza a arrastrar: guarda dónde se agarró y levanta la escala.
    pub(crate) fn grab(
        &mut self,
        item: ControlItem,
        original_order: ControlOrder,
        cursor_local: (f32, f32),
    ) {
        let slot = item as usize;
        let (Some(x), Some(y)) = (self.x[slot], self.y[slot]) else {
            return;
        };
        self.grab = Some(Grab {
            item,
            original_order,
            offset: (cursor_local.0 - x.value(), cursor_local.1 - y.value()),
            cursor: cursor_local,
        });
        self.lift.set_stiffness(measures::LIFT_STIFFNESS);
        self.lift.set_target(1.0);
        self.lifted = Some(item);
        self.last_cursor = Some(cursor_local);
        self.serial = self.serial.wrapping_add(1);
    }

    /// El cursor se movió: la pieza agarrada lo sigue al próximo fotograma.
    pub(crate) fn cursor_moved(&mut self, cursor_local: (f32, f32)) {
        if let Some(grab) = self.grab.as_mut() {
            grab.cursor = cursor_local;
        }
        self.serial = self.serial.wrapping_add(1);
    }

    /// Pieza agarrada y orden en que estaba, si hay arrastre.
    pub(crate) fn grabbed(&self) -> Option<(ControlItem, ControlOrder)> {
        self.grab.map(|grab| (grab.item, grab.original_order))
    }

    /// Centro de la pieza agarrada (cursor menos agarre más su mitad).
    pub(crate) fn dragged_center(&self) -> Option<(f32, f32)> {
        let grab = self.grab?;
        let (width, height) = self.size[grab.item as usize]?;
        Some((
            grab.cursor.0 - grab.offset.0 + width / 2.0,
            grab.cursor.1 - grab.offset.1 + height / 2.0,
        ))
    }

    /// Pieza levantada y cuánto (de 0 a 1); sigue valiendo al aterrizar.
    pub(crate) fn lifted_amount(&self) -> Option<(ControlItem, f32)> {
        let item = self.lifted?;
        Some((item, self.lift.value().clamp(0.0, 1.0)))
    }

    /// Pieza agarrada que deja su hueco punteado, si hay arrastre.
    pub(crate) fn ghost(&self) -> Option<ControlItem> {
        self.grab.map(|grab| grab.item)
    }

    /// Suelta la pieza: su resorte arranca con la velocidad del cursor y la
    /// escala vuelve a 1. Devuelve lo que estaba agarrado.
    pub(crate) fn release(&mut self) -> Option<(ControlItem, ControlOrder)> {
        let grab = self.grab.take()?;
        let slot = grab.item as usize;
        let position = (grab.cursor.0 - grab.offset.0, grab.cursor.1 - grab.offset.1);
        if let Some(mut spring) = self.x[slot] {
            spring.set_value(position.0);
            spring.set_velocity(self.cursor_velocity.0);
            spring.set_stiffness(measures::DROP_STIFFNESS);
            self.x[slot] = Some(spring);
        }
        if let Some(mut spring) = self.y[slot] {
            spring.set_value(position.1);
            spring.set_velocity(self.cursor_velocity.1);
            spring.set_stiffness(measures::DROP_STIFFNESS);
            self.y[slot] = Some(spring);
        }
        self.lift.set_stiffness(measures::LIFT_STIFFNESS);
        self.lift.set_target(0.0);
        Some((grab.item, grab.original_order))
    }
}

impl Menubar {
    /// Avanza el movimiento del centro un fotograma. Sin el centro abierto
    /// no hay nada que mover: reposo y sin pedir más fotogramas.
    pub fn advance_control_motion(&mut self, seconds: f32) -> bool {
        if self.tray_kind() != Some(TrayKind::ControlCenter) {
            self.control_motion.reset();
            return false;
        }
        self.control_motion.advance(seconds)
    }

    /// `true` mientras alguna pieza se desliza, vuela o aterriza.
    pub fn is_control_moving(&self) -> bool {
        self.control_motion.is_moving()
    }
}
