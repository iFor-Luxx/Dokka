//! Estado de actualización en "Actualización de Dokka".
//!
//! Vive aparte para que `state.rs` no crezca: el shell fija en qué punto
//! está la actualización (`set_update_status`) y la isla muestra la tarjeta
//! de estado ("Dokka X" con su situación) y repinta al cambiar.

use dokka_model::UpdateStatus;

use super::painted::PaintedControl;
use super::state::Settings;

impl Settings {
    /// En qué punto está la actualización que muestra el apartado.
    pub fn update_status(&self) -> &UpdateStatus {
        &self.update_status
    }

    /// Fija en qué punto está la actualización (la pasa el shell).
    pub fn set_update_status(&mut self, status: UpdateStatus) {
        self.update_status = status;
    }

    /// Resalta la píldora "Ver" si el cursor cae en ella con versión nueva.
    pub(crate) fn refresh_update_hover(&mut self, width: f32, scroll: f32, x: f32, y: f32) {
        use super::general::GeneralPage as Page;
        if self.general() != Page::Update {
            return;
        }
        if super::logic::update_view_at(self.general(), &self.update_status, width, scroll, x, y)
            .is_some()
        {
            self.values_mut().control = Some(PaintedControl::UpdateView);
        }
    }
}
