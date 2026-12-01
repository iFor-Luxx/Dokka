//! Arrastre de piezas en modo editar: del panel a otro sitio de la rejilla.
//!
//! La isla une el gesto con la geometría ya hecha del componente
//! (`drop_target`): pulsar sobre una pieza (no sobre su "−") arma la espera;
//! mover más del umbral del tema empieza el vuelo (`control_drag`, que el
//! panel dibuja con hueco y pieza levantada); soltar sobre el panel reordena
//! y avisa `ControlsChanged`; soltar fuera o Esc cancela sin tocar nada.
//! El ciclo análogo desde la galería vive en `control_drag_gallery.rs`.

use dokka_components::control_center_panel::{
    ControlCenterHit, ControlDrag, control_center_hit, drop_target,
};
use dokka_model::ControlItem;

use crate::{Menubar, MenubarAction};

/// Pulsación armada en modo editar antes del umbral: pieza, punto inicial y
/// si viene de la galería. Sin mover no es arrastre (el clic no hace nada).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct PendingControlDrag {
    item: ControlItem,
    start_x: f32,
    start_y: f32,
    from_gallery: bool,
}

impl Menubar {
    /// Pieza del panel bajo el punto, si se pulsó sobre una y no sobre su "−".
    /// Reutiliza el mismo golpe del componente sin editar y traduce la zona a
    /// pieza. Sin ayuda del componente para el fondo de algunas tarjetas
    /// (música en pequeño y fondos de música, Sonido y Pantalla: falta un
    /// `control_piece_at` en `dokka-components`), esas zonas no arman arrastre.
    pub(crate) fn panel_press_item(&self, x: f32, y: f32) -> Option<ControlItem> {
        let bounds = self.tray_bounds()?;
        // El golpe sin editar describe la pieza; al editar solo responden "−".
        let props = self.control_props();
        hit_item(control_center_hit(bounds, x, y, &props, false)?)
    }

    /// Control cuyo "−" cubre el punto al editar, si hay alguno.
    pub(crate) fn control_remove_at(&self, x: f32, y: f32) -> Option<ControlItem> {
        let bounds = self.tray_bounds()?;
        let props = self.control_props();
        match control_center_hit(bounds, x, y, &props, true) {
            Some(ControlCenterHit::Remove(item)) => Some(item),
            _ => None,
        }
    }

    /// Arma la espera del arrastre en modo editar: pieza del panel o control
    /// quitado de la galería. Sobre un "−" o fuera no arma nada (la suelta
    /// sigue su camino normal: ocultar o nada).
    pub(crate) fn arm_control_press(
        &mut self,
        x: f32,
        y: f32,
        bar_width: f32,
        screen_height: f32,
    ) {
        if self.control_drag.is_some() || self.control_pending.is_some() {
            return;
        }
        if self.control_remove_at(x, y).is_some() {
            return;
        }
        if let Some(item) = self.panel_press_item(x, y) {
            self.control_pending = Some(PendingControlDrag {
                item,
                start_x: x,
                start_y: y,
                from_gallery: false,
            });
            return;
        }
        if let Some(item) = self.gallery_press_item(x, y, bar_width, screen_height) {
            self.control_pending = Some(PendingControlDrag {
                item,
                start_x: x,
                start_y: y,
                from_gallery: true,
            });
        }
    }

    /// `true` si hay espera o vuelo: el movimiento ya está consumido y el
    /// resto (botones "−", deslizadores, resaltados) no responde.
    pub(crate) fn is_control_dragging(&self) -> bool {
        self.control_pending.is_some() || self.control_drag.is_some()
    }

    /// Avanza la espera o el vuelo con el cursor: pasado el umbral empieza el
    /// arrastre en ese punto (la espera se conserva hasta la suelta: dice de
    /// dónde viene); en vuelo la pieza sigue al cursor.
    pub(crate) fn advance_control_drag(&mut self, x: f32, y: f32) {
        if let Some(pending) = self.control_pending {
            if self.control_drag.is_none() {
                let moved = (x - pending.start_x).hypot(y - pending.start_y);
                if moved <= dokka_theme::control_center::DRAG_THRESHOLD {
                    return;
                }
                self.control_drag = Some(ControlDrag {
                    item: pending.item,
                    x,
                    y,
                });
            } else if let Some(drag) = self.control_drag.as_mut() {
                drag.x = x;
                drag.y = y;
            }
        }
    }

    /// Suelta del botón con vuelo: sobre el panel coloca y avisa
    /// `ControlsChanged`; fuera cancela sin tocar el acomodo. Sin cambio no
    /// avisa. Limpia el gesto en ambos casos. Lo quitado de la galería entra
    /// en ese sitio (`show_at_end` y luego `move_before`); lo del panel solo
    /// se reordena.
    pub(crate) fn finish_control_drop(
        &mut self,
        x: f32,
        y: f32,
        bar_width: f32,
        screen_height: f32,
    ) -> Option<MenubarAction> {
        let drag = self.control_drag.take()?;
        let pending = self.control_pending.take();
        let bounds = self.tray_bounds()?;
        if !self.tray_contains(x, y) {
            return None;
        }
        let target = drop_target(
            bounds,
            &self.shown.controls,
            self.brightness.is_some(),
            drag.item,
            x,
            y,
        );
        let mut arrangement = self.shown.controls;
        // De la galería entra en ese sitio; del panel solo se reordena. Si la
        // espera se perdió, lo quitado sigue oculto y manda eso.
        let from_gallery = pending
            .map(|armed| armed.from_gallery)
            .unwrap_or(arrangement.is_hidden(drag.item));
        if from_gallery {
            arrangement.show_at_end(drag.item);
        }
        arrangement.move_before(drag.item, target);
        if arrangement == self.shown.controls {
            return None;
        }
        self.shown.controls = arrangement;
        self.resize_control_center();
        self.clamp_gallery_scroll(bar_width, screen_height);
        Some(MenubarAction::ControlsChanged(arrangement))
    }

    /// Cancela la espera o el vuelo sin tocar el acomodo (la pieza vuelve a
    /// su sitio; lo quitado no se añade). El Esc ya pasa por `close_tray`.
    pub(crate) fn cancel_control_drag(&mut self) {
        self.control_pending = None;
        self.control_drag = None;
    }
}

/// Pieza a la que pertenece esta zona del golpe sin editar; la burbuja y los
/// "−" no son piezas.
fn hit_item(hit: ControlCenterHit) -> Option<ControlItem> {
    match hit {
        ControlCenterHit::Network => Some(ControlItem::Network),
        ControlCenterHit::Slider(_) | ControlCenterHit::Mute => Some(ControlItem::Sound),
        ControlCenterHit::Brightness(_) => Some(ControlItem::Brightness),
        ControlCenterHit::Previous | ControlCenterHit::Toggle | ControlCenterHit::Next => {
            Some(ControlItem::Music)
        }
        ControlCenterHit::Preferences => Some(ControlItem::Settings),
        ControlCenterHit::Desktop => Some(ControlItem::Desktop),
        ControlCenterHit::Lock => Some(ControlItem::Lock),
        ControlCenterHit::TaskView => Some(ControlItem::TaskView),
        ControlCenterHit::Project => Some(ControlItem::Project),
        ControlCenterHit::Calculator => Some(ControlItem::Calculator),
        ControlCenterHit::ScreenClip => Some(ControlItem::ScreenClip),
        ControlCenterHit::Clock => Some(ControlItem::Clock),
        ControlCenterHit::TaskManager => Some(ControlItem::TaskManager),
        ControlCenterHit::Edit | ControlCenterHit::Remove(_) => None,
    }
}
