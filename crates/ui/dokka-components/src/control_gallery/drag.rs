//! Origen de un arrastre desde la galería: el control quitado bajo el punto.
//!
//! Reutiliza la geometría de `gallery_hit` (`place_sections` con su
//! desplazamiento y recorte); solo cambia el filtro: el golpe devuelve
//! cualquier pieza y la isla deja las atenuadas sin acción, pero un arrastre
//! solo puede empezar en un control quitado del centro (los que ya están no
//! tienen a dónde ir). Lo quitado se lee hoy de `hidden`; con `arrangement`
//! será `is_hidden`.

use dokka_model::ControlItem;
use dokka_scene::Rect;

use super::layout::place_sections;
use super::props::ControlGalleryProps;

/// Control quitado bajo el punto, si lo hay: misma geometría que
/// `gallery_hit` pero solo los no atenuados (los que ya están en el centro
/// no empiezan arrastre).
pub fn gallery_control_at(
    gallery: Rect,
    props: &ControlGalleryProps,
    x: f32,
    y: f32,
) -> Option<ControlItem> {
    let sections = place_sections(
        gallery,
        props.selected,
        &props.query,
        &props.center.arrangement,
        props.center.brightness.is_some(),
        props.grid_scroll,
    );
    for section in &sections {
        for placed in &section.items {
            if contains(placed.tile, x, y) && props.center.arrangement.is_hidden(placed.item) {
                return Some(placed.item);
            }
        }
    }
    None
}

fn contains(area: Rect, x: f32, y: f32) -> bool {
    x >= area.x && x < area.x + area.width && y >= area.y && y < area.y + area.height
}
