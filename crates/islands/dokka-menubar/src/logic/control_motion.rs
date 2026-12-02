//! Movimiento en tiempo real de las piezas del Centro de control.
//!
//! Cada fotograma las acerca a su sitio final (el reparto con lo que hay en
//! ese momento): al arrastrar, al quitar, al añadir o al cambiar de tamaño
//! todas se deslizan a la vez en vez de saltar. Sin movimiento pendiente
//! no pide fotogramas.

use std::cell::RefCell;

use dokka_components::control_center_panel::{ControlRects, control_target_rects};
use dokka_components::control_gallery::ControlGalleryProps;
use dokka_scene::{Overlay, Rect};
use dokka_theme::control_center as measures;

use super::TrayKind;
use crate::Menubar;

/// Dónde está dibujada cada pieza ahora y si aún se mueve.
#[derive(Debug, Clone, Default)]
pub(crate) struct ControlMotion {
    shown: ControlRects,
    /// Esquina del panel con la que se calcularon: si cambia, se vuelve a empezar.
    origin: Option<(f32, f32)>,
    moving: bool,
    /// Sube cada vez que algo cambia de sitio: lo ve el pintado para redibujar.
    pub(crate) tick: u32,
    /// Última galería dibujada con lo que mostraba y su sitio.
    gallery: RefCell<Option<(ControlGalleryProps, Rect, Overlay)>>,
}

impl ControlMotion {
    /// La galería guardada, si se dibujó con estos mismos datos.
    pub(crate) fn cached_gallery(
        &self,
        props: &ControlGalleryProps,
        rect: Rect,
    ) -> Option<Overlay> {
        let cache = self.gallery.borrow();
        let (old_props, old_rect, overlay) = cache.as_ref()?;
        (old_props == props && *old_rect == rect).then(|| overlay.clone())
    }

    pub(crate) fn store_gallery(&self, props: ControlGalleryProps, rect: Rect, overlay: Overlay) {
        *self.gallery.borrow_mut() = Some((props, rect, overlay));
    }
}

impl Menubar {
    /// Posiciones dibujadas de las piezas; `None` si aún no hay (se dibuja en su sitio).
    pub(crate) fn control_motion_rects(&self) -> Option<ControlRects> {
        self.control_motion
            .origin
            .map(|_| self.control_motion.shown)
    }

    /// `true` si alguna pieza aún no está en su sitio final (o falta sembrar el
    /// movimiento): pide fotogramas hasta que todas lleguen. Compara con el
    /// reparto de ahora, así un cambio nuevo también despierta el movimiento.
    pub fn is_control_animating(&self) -> bool {
        if self.tray_kind() != Some(TrayKind::ControlCenter) || self.is_control_closing() {
            return false;
        }
        let Some(bounds) = self.tray_bounds() else {
            return false;
        };
        if self.control_motion.origin.is_none() {
            return true;
        }
        let target = control_target_rects(
            bounds,
            &self.shown.controls,
            self.brightness.is_some(),
            self.control_drag.as_ref(),
        );
        self.control_motion
            .shown
            .iter()
            .zip(target)
            .any(|(shown, goal)| match (shown, goal) {
                (Some(now), Some(goal)) => !close_to(*now, goal),
                (None, None) => false,
                _ => true,
            })
    }

    /// Avanza el movimiento; `true` si aún queda. Solo con el centro abierto.
    pub fn advance_control_motion(&mut self, seconds: f32) -> bool {
        if self.tray_kind() != Some(TrayKind::ControlCenter) || self.is_control_closing() {
            self.control_motion = ControlMotion::default();
            return false;
        }
        let Some(bounds) = self.tray_bounds() else {
            return false;
        };
        let target = control_target_rects(
            bounds,
            &self.shown.controls,
            self.brightness.is_some(),
            self.control_drag.as_ref(),
        );
        let origin = Some((bounds.x, bounds.y));
        let motion = &mut self.control_motion;
        if motion.origin != origin {
            motion.origin = origin;
            motion.shown = target;
            motion.moving = false;
            motion.tick = motion.tick.wrapping_add(1);
            return false;
        }
        let blend = 1.0 - (-seconds * measures::MOVE_SPEED).exp();
        let mut moving = false;
        let mut changed = false;
        for (shown, goal) in motion.shown.iter_mut().zip(target) {
            let next = match (*shown, goal) {
                (_, None) => None,
                (None, Some(goal)) => Some(goal),
                (Some(now), Some(goal)) => {
                    if close_to(now, goal) {
                        Some(goal)
                    } else {
                        moving = true;
                        Some(toward(now, goal, blend))
                    }
                }
            };
            if next != *shown {
                changed = true;
                *shown = next;
            }
        }
        motion.moving = moving;
        if changed {
            motion.tick = motion.tick.wrapping_add(1);
        }
        moving
    }
}

/// `true` si ya está a menos de media lógica en todo.
fn close_to(now: Rect, goal: Rect) -> bool {
    (now.x - goal.x).abs() < 0.4
        && (now.y - goal.y).abs() < 0.4
        && (now.width - goal.width).abs() < 0.4
        && (now.height - goal.height).abs() < 0.4
}

/// Acerca el rectángulo a su destino una fracción `blend`.
fn toward(now: Rect, goal: Rect, blend: f32) -> Rect {
    Rect {
        x: now.x + (goal.x - now.x) * blend,
        y: now.y + (goal.y - now.y) * blend,
        width: now.width + (goal.width - now.width) * blend,
        height: now.height + (goal.height - now.height) * blend,
    }
}
