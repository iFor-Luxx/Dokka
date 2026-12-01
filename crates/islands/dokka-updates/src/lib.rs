//! Ventana de actualización de Dokka: novedades, progreso, al día y error.
//!
//! La ventana exterior añade el aire de la sombra por cada lado: la API
//! (`pointer_moved`, `press`, `release`, `drag_zone`) recibe coordenadas de
//! esa ventana exterior y les quita el margen antes de mirar los controles.
//! El contenido mide 560 × 480 lógicas con esquinas de 26, todo blanco (ver
//! `dokka_theme::updates`).

mod action;
mod pointer;
mod scrollbar;
mod state;
mod texts;
mod view;
mod wrap_notes;

pub use action::UpdateAction;
pub use state::{PaintedF32, PaintedUpdate, UpdateControl, UpdateWindow};
pub use view::update_scene;

impl UpdateWindow {
    /// Escena de la ventana para el estado actual.
    pub fn scene(&self) -> dokka_scene::Scene {
        update_scene(self.theme(), self)
    }
}
