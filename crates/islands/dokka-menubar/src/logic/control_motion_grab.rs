//! Agarre de piezas del Centro de control: coger, seguir y soltar.
//!
//! La pieza agarrada va pegada al cursor (sin resorte); al soltar, su
//! resorte arranca con la velocidad que llevaba el cursor.

use dokka_model::{ControlCells, ControlItem};
use dokka_theme::control_center as measures;

use super::TrayKind;
use super::control_motion::{ControlMotion, Grab};
use crate::Menubar;

impl ControlMotion {
    /// Empieza a arrastrar: guarda dónde se agarró y levanta la escala.
    pub(crate) fn grab(
        &mut self,
        item: ControlItem,
        original_cells: ControlCells,
        cursor_local: (f32, f32),
    ) {
        let slot = item as usize;
        let (Some(x), Some(y)) = (self.x[slot], self.y[slot]) else {
            return;
        };
        self.grab = Some(Grab {
            item,
            original_cells,
            offset: (cursor_local.0 - x.value(), cursor_local.1 - y.value()),
            cursor: cursor_local,
        });
        self.lift.set_stiffness(measures::LIFT_STIFFNESS);
        self.lift.set_target(1.0);
        self.lifted = Some(item);
        self.last_cursor = Some(cursor_local);
        self.serial = self.serial.wrapping_add(1);
        // Nuevo arrastre: la casilla destino y las bandas se calculan de
        // nuevo en el primer movimiento.
        self.forget_reorder();
    }

    /// El cursor se movió: la pieza agarrada lo sigue al próximo fotograma.
    pub(crate) fn cursor_moved(&mut self, cursor_local: (f32, f32)) {
        if let Some(grab) = self.grab.as_mut() {
            grab.cursor = cursor_local;
        }
        self.serial = self.serial.wrapping_add(1);
    }

    /// Pieza agarrada y casillas en que estaba, si hay arrastre.
    pub(crate) fn grabbed(&self) -> Option<(ControlItem, ControlCells)> {
        self.grab.map(|grab| (grab.item, grab.original_cells))
    }

    /// Esquina superior izquierda de la pieza agarrada (cursor menos
    /// agarre): con ella se busca la casilla destino en la rejilla.
    pub(crate) fn dragged_left_top(&self) -> Option<(f32, f32)> {
        let grab = self.grab?;
        Some((grab.cursor.0 - grab.offset.0, grab.cursor.1 - grab.offset.1))
    }

    /// Dónde se agarró dentro de la pieza: la esquina se dibuja en
    /// `cursor - offset`, así que el tope del arrastre lo necesita.
    pub(crate) fn grab_offset(&self) -> Option<(f32, f32)> {
        self.grab.map(|grab| grab.offset)
    }

    /// Tamaño actual de la pieza agarrada, con la escala de levantada
    /// incluida (el mismo que se dibuja). `None` si no hay arrastre.
    pub(crate) fn grabbed_size(&self) -> Option<(f32, f32)> {
        let grab = self.grab?;
        let rect = self.rects().get(grab.item)?;
        if !rect.width.is_finite()
            || !rect.height.is_finite()
            || rect.width <= 0.0
            || rect.height <= 0.0
        {
            return None;
        }
        Some((rect.width, rect.height))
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

    /// Olvida la casilla destino y las bandas guardadas: el próximo
    /// movimiento las calcula de nuevo una sola vez.
    pub(crate) fn forget_reorder(&mut self) {
        self.reorder_cells = None;
        self.reorder_hidden = None;
        self.reorder_band_len = 0;
        self.reorder_used_len = 0;
        self.reorder_cell = None;
    }

    /// `true` si las bandas guardadas valen para estas entradas.
    pub(crate) fn reorder_bands_valid_for(
        &self,
        cells: dokka_model::ControlCells,
        hidden: dokka_model::HiddenControls,
        with_brightness: bool,
    ) -> bool {
        self.reorder_cells == Some(cells)
            && self.reorder_hidden == Some(hidden)
            && self.reorder_brightness == with_brightness
    }

    /// Guarda las bandas recién calculadas para los próximos movimientos.
    /// Si hay más filas de las que caben, se invalida para recalcular.
    pub(crate) fn store_reorder_bands(
        &mut self,
        cells: dokka_model::ControlCells,
        hidden: dokka_model::HiddenControls,
        with_brightness: bool,
        bands: &[(f32, f32)],
        used: &[u8],
    ) {
        if bands.len() > self.reorder_bands.len() || used.len() > self.reorder_used.len() {
            self.forget_reorder();
            return;
        }
        self.reorder_bands[..bands.len()].copy_from_slice(bands);
        self.reorder_band_len = bands.len();
        self.reorder_used[..used.len()].copy_from_slice(used);
        self.reorder_used_len = used.len();
        self.reorder_cells = Some(cells);
        self.reorder_hidden = Some(hidden);
        self.reorder_brightness = with_brightness;
    }

    /// Fila de casillas bajo la esquina arrastrada usando las bandas
    /// guardadas, sin rehacer `arrange`. Misma cuenta que el componente.
    pub(crate) fn reorder_row_for(&self, probe_y: f32) -> Option<u8> {
        let bands = &self.reorder_bands[..self.reorder_band_len];
        let used = &self.reorder_used[..self.reorder_used_len];
        if bands.is_empty() {
            return Some(0);
        }
        let mut display_row = None;
        for (index, (top, height)) in bands.iter().copied().enumerate() {
            let low = top - dokka_theme::control_center::GAP / 2.0;
            let high = top + height + dokka_theme::control_center::GAP / 2.0;
            if probe_y >= low && probe_y < high {
                display_row = Some(index);
                break;
            }
        }
        let display = match display_row {
            Some(found) => found,
            None => {
                let (first_top, _) = bands[0];
                if probe_y < first_top - dokka_theme::control_center::GAP / 2.0 {
                    0
                } else {
                    bands.len().saturating_sub(1)
                }
            }
        };
        match used.get(display) {
            Some(kept) => Some(*kept),
            None => match used.last() {
                Some(last) => Some(last.saturating_add(1)),
                None => Some(0),
            },
        }
    }

    /// Suelta la pieza: su resorte arranca con la velocidad del cursor y la
    /// escala vuelve a 1. Devuelve lo que estaba agarrado.
    pub(crate) fn release(&mut self) -> Option<(ControlItem, ControlCells)> {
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
        Some((grab.item, grab.original_cells))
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
        let moving = self.control_motion.advance(seconds);
        let liquid = self.control_motion.liquid_advance(seconds);
        moving || liquid
    }

    /// `true` mientras alguna pieza se desliza, vuela, aterriza o una gota
    /// se mueve (o acaba de llegar una entrada de gota).
    pub fn is_control_moving(&self) -> bool {
        self.control_motion.is_moving() || self.control_motion.liquid_is_moving()
    }
}
