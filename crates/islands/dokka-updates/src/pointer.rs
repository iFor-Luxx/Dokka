//! Puntero de la isla: hover, pulsación y clic por control.
//!
//! La API recibe coordenadas de la ventana exterior (con el aire de la
//! sombra); aquí se quitan antes de mirar los controles.

use dokka_components::window_controls::{TrafficButton, traffic_at};
use dokka_theme::updates as measures;

use super::UpdateAction;
use super::state::{UpdateControl, UpdateWindow};
use super::texts::{primary_label, secondary_label};

fn contains(x: f32, y: f32, rect: (f32, f32, f32, f32)) -> bool {
    x >= rect.0 && x < rect.0 + rect.2 && y >= rect.1 && y < rect.1 + rect.3
}

/// Pasa de la ventana exterior al contenido quitando el aire de la sombra.
fn content_of(x: f32, y: f32) -> (f32, f32) {
    let (ox, oy) = measures::content_origin();
    (x - ox, y - oy)
}

/// Semáforo bajo el punto, con el aire de Preferencias.
fn traffic_hit(x: f32, y: f32) -> Option<UpdateControl> {
    traffic_at(x, y).map(|button| match button {
        TrafficButton::Close => UpdateControl::TrafficClose,
        TrafficButton::Minimize => UpdateControl::TrafficMinimize,
        TrafficButton::Zoom => UpdateControl::TrafficZoom,
    })
}

/// Control bajo el punto en coordenadas de contenido, si hay alguno.
fn control_at(
    status: &dokka_model::UpdateStatus,
    height: f32,
    x: f32,
    y: f32,
) -> Option<UpdateControl> {
    if let Some(traffic) = traffic_hit(x, y) {
        return Some(traffic);
    }
    if primary_label(status).is_some() && contains(x, y, measures::primary_rect(height)) {
        return Some(UpdateControl::Primary);
    }
    if secondary_label(status).is_some() && contains(x, y, measures::secondary_rect(height)) {
        return Some(UpdateControl::Secondary);
    }
    None
}

/// Acción del control pulsado en el estado actual.
fn action_of(status: &dokka_model::UpdateStatus, control: UpdateControl) -> Option<UpdateAction> {
    match control {
        UpdateControl::TrafficClose => Some(UpdateAction::Close),
        UpdateControl::ScrollThumb => None,
        UpdateControl::TrafficMinimize => Some(UpdateAction::Minimize),
        UpdateControl::TrafficZoom => Some(UpdateAction::Zoom),
        UpdateControl::Primary => match status {
            dokka_model::UpdateStatus::Available(_) => Some(UpdateAction::Install),
            dokka_model::UpdateStatus::Downloading { .. } => Some(UpdateAction::Cancel),
            dokka_model::UpdateStatus::UpToDate => Some(UpdateAction::Close),
            dokka_model::UpdateStatus::Failed { .. } => Some(UpdateAction::Retry),
            dokka_model::UpdateStatus::Idle
            | dokka_model::UpdateStatus::Checking
            | dokka_model::UpdateStatus::Installing(_) => None,
        },
        UpdateControl::Secondary => match status {
            dokka_model::UpdateStatus::Available(_) | dokka_model::UpdateStatus::Failed { .. } => {
                Some(UpdateAction::Close)
            }
            dokka_model::UpdateStatus::Idle
            | dokka_model::UpdateStatus::Checking
            | dokka_model::UpdateStatus::UpToDate
            | dokka_model::UpdateStatus::Downloading { .. }
            | dokka_model::UpdateStatus::Installing(_) => None,
        },
    }
}

impl UpdateWindow {
    /// Control bajo el punto (coordenadas de contenido): la barrita va primero.
    fn control_here(&self, x: f32, y: f32) -> Option<UpdateControl> {
        if self.thumb_hit(x, y) {
            return Some(UpdateControl::ScrollThumb);
        }
        control_at(self.status(), self.layout_height(), x, y)
    }

    /// Resalta el control bajo el cursor.
    pub fn pointer_moved(&mut self, x: f32, y: f32) {
        let (cx, cy) = content_of(x, y - self.content_offset_y());
        if self.bar.is_dragging() {
            self.drag_thumb(cy);
            return;
        }
        let over = self.in_card(cx, cy);
        self.bar.set_over_card(over);
        let hit = self.control_here(cx, cy);
        self.set_hovered(hit);
    }

    pub fn pointer_left(&mut self) {
        self.bar.set_over_card(false);
        self.bar.end_drag();
        self.set_hovered(None);
    }

    /// Recuerda el control pulsado para la respuesta al pulsar.
    pub fn press(&mut self, x: f32, y: f32) {
        let (cx, cy) = content_of(x, y - self.content_offset_y());
        let hit = self.control_here(cx, cy);
        if hit == Some(UpdateControl::ScrollThumb) {
            self.begin_thumb_drag(cy);
        }
        self.set_pressed(hit);
    }

    /// Suelta el botón: si coincide con lo pulsado, emite su acción.
    pub fn release(&mut self, x: f32, y: f32) -> Option<UpdateAction> {
        self.bar.end_drag();
        let pressed = self.pressed();
        self.set_pressed(None);
        let (cx, cy) = content_of(x, y - self.content_offset_y());
        let hit = self.control_here(cx, cy);
        if pressed == hit
            && let Some(control) = hit
        {
            return action_of(self.status(), control);
        }
        None
    }

    /// `true` si el punto arrastra la ventana: franja superior sin controles.
    pub fn drag_zone(&self, x: f32, y: f32) -> bool {
        let (cx, cy) = content_of(x, y - self.content_offset_y());
        if self.control_here(cx, cy).is_some() {
            return false;
        }
        (0.0..measures::DRAG_HEIGHT).contains(&cy) && (0.0..measures::WIDTH).contains(&cx)
    }
}
