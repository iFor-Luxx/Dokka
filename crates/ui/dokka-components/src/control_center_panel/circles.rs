//! Botones circulares, todos en el mismo cristal con icono oscuro: el blanco
//! solo marca un icono activo (el círculo interior de la cápsula de red),
//! nunca un botón entero. El reloj en 2x1 lleva su círculo a la izquierda y
//! la etiqueta "Reloj" al lado; en 1x1 es como hoy. Lo oculto no se dibuja.

use dokka_model::ControlItem;
use dokka_theme::{Theme, control_center as measures};

use super::icons::ControlCenterIcons;
use super::layout::ControlLayout;
use super::paint::{Pieces, flat, picture, tile, title_sized};
use super::sizes::{clock_circle, clock_shows_label, clock_text_x};

/// Suma los círculos visibles; el reloj ancho lleva etiqueta a su lado.
pub(crate) fn add_circles(
    pieces: &mut Pieces,
    theme: &Theme,
    layout: &ControlLayout,
    _props: &super::ControlCenterProps,
    icons: &ControlCenterIcons,
) {
    let circles = [
        (ControlItem::Desktop, &icons.desktop),
        (ControlItem::Lock, &icons.lock),
        (ControlItem::TaskView, &icons.task_view),
        (ControlItem::Project, &icons.project),
        (ControlItem::Calculator, &icons.calculator),
        (ControlItem::ScreenClip, &icons.screen_clip),
        (ControlItem::Clock, &icons.clock),
        (ControlItem::TaskManager, &icons.task_manager),
    ];
    for (item, drawing) in circles {
        let Some(slot) = layout.rect(item) else {
            continue;
        };
        if item == ControlItem::Clock && clock_shows_label(slot) {
            add_wide_clock(pieces, theme, slot, drawing);
            continue;
        }
        pieces.tiles.push(tile(theme, slot, slot.width / 2.0));
        pieces
            .icons
            .push(picture(theme, drawing, slot, measures::CIRCLE_ICON_SIDE));
    }
}

/// Reloj de 2x1: estadio con círculo interior a la izquierda, icono dentro
/// y etiqueta "Reloj" centrada vertical a su lado.
fn add_wide_clock(
    pieces: &mut Pieces,
    theme: &Theme,
    slot: dokka_scene::Rect,
    drawing: &std::sync::Arc<dokka_scene::Drawing>,
) {
    let circle = clock_circle(slot);
    pieces.tiles.push(tile(theme, slot, slot.height / 2.0));
    pieces.flats.push(flat(
        circle,
        measures::CAPSULE_CIRCLE_SIDE / 2.0,
        theme.tray.circle,
    ));
    pieces.icons.push(picture(
        theme,
        drawing,
        circle,
        measures::CIRCLE_ICON_SIDE,
    ));
    pieces.texts.push(title_sized(
        theme,
        clock_text_x(slot),
        slot.y + slot.height / 2.0,
        String::from("Reloj"),
        measures::CAPSULE_TITLE_SIZE,
    ));
}
