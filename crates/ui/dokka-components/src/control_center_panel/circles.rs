//! Botones circulares, todos en el mismo cristal con icono oscuro: el blanco
//! solo marca un icono activo (el círculo interior de la cápsula de red),
//! nunca un botón entero. Lo oculto no se dibuja.

use dokka_model::ControlItem;

use dokka_theme::{Theme, control_center as measures};

use super::icons::ControlCenterIcons;
use super::layout::ControlLayout;
use super::paint::{Pieces, lighten, picture, tile, tile_tinted_with_border};

/// Suma los círculos visibles con su icono centrado.
/// Sin editar y con movimiento, cada círculo es una gota "Liquid Glass":
/// se pinta en `flex(reposo)` con su contenido dentro, se aclara desde su
/// tinte de reposo y se marca en `liquid`. En modo editar y en la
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
        let Some(rest) = layout.rect(item) else {
            continue;
        };
        if !editing
            && let Some(motion) = props
                .liquid
                .iter()
                .find(|(found, _)| *found == item)
                .map(|(_, motion)| motion)
        {
            let drawn = motion.flex(rest);
            let glow = motion.glow();
            let index = pieces.push_tile(tile_tinted_with_border(
                drawn,
                rest.height / 2.0,
                lighten(theme.tray.liquid_rest, glow),
                theme.tray.liquid_border,
            ));
            let ratio = if rest.width > f32::EPSILON {
                drawn.width / rest.width
            } else {
                1.0
            };
            let side = measures::CIRCLE_ICON_SIDE * ratio;
            pieces.push_icon(picture(theme, drawing, drawn, side));
            pieces.push_liquid(index);
            continue;
        }
        pieces.push_tile(tile(theme, rest, rest.width / 2.0));
        pieces.push_icon(picture(theme, drawing, rest, measures::CIRCLE_ICON_SIDE));
    }
}
