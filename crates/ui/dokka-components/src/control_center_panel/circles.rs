//! Botones circulares, todos en el mismo cristal con icono oscuro: el blanco
//! solo marca un icono activo (el círculo interior de la cápsula de red),
//! nunca un botón entero. Lo oculto no se dibuja.

use dokka_model::ControlItem;
use dokka_scene::Color;
use dokka_theme::{Theme, control_center as measures};

use super::icons::ControlCenterIcons;
use super::layout::ControlLayout;
use super::paint::{Pieces, picture, tile, tile_tinted_with_border};

/// Suma los círculos visibles con su icono centrado a 22.
/// Sin editar y con movimiento, cada círculo es una gota "Liquid Glass":
/// crece, se ilumina y se marca en `liquid`. En modo editar y en la
/// galería (vistas previas) siempre es cristal normal.
pub(crate) fn add_circles(
    pieces: &mut Pieces,
    theme: &Theme,
    layout: &ControlLayout,
    props: &super::ControlCenterProps,
    icons: &ControlCenterIcons,
    editing: bool,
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
        if !editing
            && let Some(motion) = props
                .liquid
                .iter()
                .find(|(found, _)| *found == item)
                .map(|(_, motion)| motion)
        {
            let drawn = motion.bounds(slot);
            let radius = motion.corner_radius(slot, slot.width / 2.0);
            let tint = liquid_tint(theme, motion.glow());
            let index = pieces.push_tile(tile_tinted_with_border(
                drawn,
                radius,
                tint,
                theme.tray.liquid_border,
            ));
            let side = measures::CIRCLE_ICON_SIDE * motion.scale();
            pieces.push_icon(picture(theme, drawing, drawn, side));
            pieces.push_liquid(index);
            continue;
        }
        pieces.push_tile(tile(theme, slot, slot.width / 2.0));
        pieces.push_icon(picture(theme, drawing, slot, measures::CIRCLE_ICON_SIDE));
    }
}

/// Tinte actual de la gota: alfa 40 + 120 * luz, entre ambos tokens.
fn liquid_tint(theme: &Theme, glow: f32) -> Color {
    let rest = theme.tray.liquid_rest.alpha as f32;
    let lit = theme.tray.liquid_lit.alpha as f32;
    let alpha = (rest + (lit - rest) * glow.clamp(0.0, 1.0))
        .round()
        .clamp(0.0, 255.0) as u8;
    Color {
        alpha,
        ..theme.tray.liquid_rest
    }
}
