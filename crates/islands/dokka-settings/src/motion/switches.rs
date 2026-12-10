//! Lentes de los interruptores: se hinchan en gota, cruzan y se asientan.
//!
//! Guarda una lente por interruptor activo de todas las páginas. Botón abajo
//! sobre un interruptor hace `press`; al soltar, como `release_switches` del
//! gemelo (también arrastra el tirador con el movimiento). Al dibujar, aplica
//! `switch_animate` a los planos ya dibujados. Si algo falla, se ignora y el
//! interruptor sigue como hoy.

use dokka_components::switch::{Lens, switch_animate, switch_knob_bounds};
use dokka_scene::{Color, LiftedPiece, Panel, Rect, Shadow};
use dokka_theme::{Theme, settings as measures};

use super::switch_geo::{switch_control_at, switch_is_on, switch_touch_for};
use crate::{PaintedControl, Settings, SettingsAction};

impl Settings {
    /// Guarda la lente del interruptor pulsado.
    pub(crate) fn press_switch(&mut self, control: PaintedControl) {
        let Some(on) = switch_is_on(self, control) else {
            return;
        };
        self.switches.retain(|(known, _)| *known != control);
        let mut lens = Lens::at(on);
        lens.press();
        self.switches.push((control, lens));
    }

    /// Botón abajo sobre un interruptor: lo pulsa. `true` si lo agarró.
    pub(crate) fn press_switch_at(&mut self, x: f32, y: f32) -> bool {
        let Some(control) = switch_control_at(self, x, y) else {
            return false;
        };
        self.press_switch(control);
        true
    }

    /// Con el botón abajo, el tirador sigue al cursor.
    pub(crate) fn drag_switches(&mut self, x: f32) {
        let total = self.switches.len();
        for index in 0..total {
            let Some(control) = self.switches.get(index).map(|(control, _)| *control) else {
                continue;
            };
            if self
                .switches
                .get(index)
                .is_none_or(|(_, lens)| !lens.is_pressed())
            {
                continue;
            }
            let Some(touch) = switch_touch_for(self, control) else {
                continue;
            };
            let off = switch_knob_bounds(touch, false);
            let travel = switch_knob_bounds(touch, true).x - off.x;
            if travel <= 0.0 {
                continue;
            }
            let position = (x - off.x - off.width / 2.0) / travel;
            if let Some((_, lens)) = self.switches.get_mut(index) {
                lens.drag(position);
            }
        }
    }

    /// Suelta: devuelve lo pulsado con su valor final.
    pub(crate) fn take_released_switches(&mut self) -> Vec<(PaintedControl, bool)> {
        let mut changed = Vec::new();
        for (control, lens) in self.switches.iter_mut() {
            if lens.is_pressed() {
                changed.push((*control, lens.release()));
            }
        }
        changed
    }

    /// Suelta las lentes con su acción final, una sola vez. `None` si no había.
    pub(crate) fn finish_switch_release(&mut self, x: f32, y: f32) -> Option<SettingsAction> {
        // Solo si hay uno pulsado: una lente que aún cruza no debe tragarse
        // el siguiente clic.
        if !self.switches.iter().any(|(_, lens)| lens.is_pressed()) {
            return None;
        }
        use super::{apply_switch_on, switch_is_on};
        let released = self.take_released_switches();
        let mut action = SettingsAction::Stay;
        for (control, on) in released {
            if switch_is_on(self, control) == Some(on) {
                continue;
            }
            let applied = apply_switch_on(self, control, on);
            if action == SettingsAction::Stay {
                action = applied;
            }
        }
        self.values_mut().control = crate::pointer::control_at(
            self.selected(),
            self.general(),
            self.content_width(),
            self.scroll_offset(),
            self.list_counts(),
            x,
            y,
        );
        Some(action)
    }

    /// Avanza las lentes; `true` mientras algo cambie.
    pub fn tick_switches(&mut self, seconds: f32) -> bool {
        let mut moving = false;
        self.switches.retain_mut(|(_, lens)| {
            let moved = lens.tick(seconds);
            moving |= moved;
            moved || lens.is_pressed()
        });
        moving
    }

    /// `true` si alguna lente aún debe avanzar por fotogramas.
    pub fn switches_animating(&self) -> bool {
        self.switches.iter().any(|(_, lens)| {
            if lens.is_pressed() {
                lens.lift() < 1.0
            } else {
                let target = f32::from(u8::from(lens.is_on()));
                (lens.position() - target).abs() > 0.004 || lens.lift() > 0.0
            }
        })
    }

    /// `true` si alguna lente (interruptor o deslizador) aún debe avanzar.
    pub fn lenses_animating(&self) -> bool {
        self.switches_animating() || self.sliders_animating()
    }

    /// Aplica `switch_animate` a los planos ya dibujados y recoge las gotas.
    /// El tirador en lente sale de `flats` (queda a tamaño cero, sin cambiar
    /// su número) y vuelve como `LiftedPiece` con su sombra. Falla sola.
    pub(crate) fn animate_switches(&self, theme: &Theme, flats: &mut [Panel]) -> Vec<LiftedPiece> {
        let mut lifted = Vec::new();
        for (control, lens) in &self.switches {
            let Some(touch) = switch_touch_for(self, *control) else {
                continue;
            };
            let Some(knob) = switch_animate(theme, flats, touch, lens) else {
                continue;
            };
            let lift = lens.lift().clamp(0.0, 1.0);
            if lift <= 0.0 {
                continue;
            }
            if let Some(slot) = flats.iter_mut().find(|panel| panel.bounds == knob.bounds) {
                slot.bounds = Rect {
                    x: 0.0,
                    y: 0.0,
                    width: 0.0,
                    height: 0.0,
                };
            }
            let base: Color = theme.settings.switch_lift_shadow;
            lifted.push(LiftedPiece {
                panel: knob,
                shadow: Shadow {
                    color: Color {
                        alpha: (f32::from(base.alpha) * lift) as u8,
                        ..base
                    },
                    blur: measures::SWITCH_LIFT_SHADOW_BLUR,
                    offset: (0.0, measures::SWITCH_LIFT_SHADOW_OFFSET_Y),
                },
            });
        }
        lifted
    }
}
