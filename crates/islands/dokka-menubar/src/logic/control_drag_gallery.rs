//! Arrastre desde la galería del modo editar hasta el panel.
//!
//! La isla une el gesto con la geometría ya hecha del componente
//! (`gallery_control_at`, la misma que dibuja): pulsar sobre un control
//! quitado arma la espera; el umbral, el vuelo y la suelta los lleva
//! `control_drag.rs`. Al soltar sobre el panel entra en ese sitio y avisa
//! `ControlsChanged`; fuera no se añade.

use dokka_components::control_gallery::gallery_control_at;
use dokka_model::ControlItem;

use crate::Menubar;

impl Menubar {
    /// Control quitado bajo el punto en la galería abierta, si lo hay. Lo que
    /// ya está en el centro sale atenuado y no arma arrastre.
    pub(crate) fn gallery_press_item(
        &self,
        x: f32,
        y: f32,
        bar_width: f32,
        screen_height: f32,
    ) -> Option<ControlItem> {
        let gallery = self.gallery_rect(bar_width, screen_height)?;
        let props = self.gallery_props();
        gallery_control_at(gallery, &props, x, y)
    }
}
