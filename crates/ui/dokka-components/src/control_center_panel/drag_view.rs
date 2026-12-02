//! Escena del arrastre: fondo sin la pieza, hueco en el destino y pieza
//! levantada encima, con sombra marcada.
//!
//! Con `drag` la rejilla de fondo se calcula sin la pieza (`rest`) y el
//! hueco con ella ya movida a su destino (`moved`); el hueco y la pieza en
//! vuelo los dibujan `drop_hole` y `lifted`.

use dokka_model::ControlArrangement;
use dokka_scene::{Overlay, Panel, Rect, Shadow};
use dokka_theme::{Theme, control_center as measures};

use super::ControlCenterProps;
use super::brightness::add_brightness;
use super::capsules::add_capsules;
use super::circles::add_circles;
use super::drag::{ControlDrag, drop_target, moved_order, order_without};
use super::drop_hole::add_drop_hole;
use super::edit::add_edit_chrome;
use super::icons::ControlCenterIcons;
use super::layout::{ControlLayout, arrange_ordered};
use super::lifted::add_lifted_piece;
use super::motion::with_motion;
use super::music::add_music;
use super::paint::Pieces;
use super::slider::add_slider;
use super::toggles::add_toggles;

/// Rejillas del arrastre: `rest` sin la pieza (fondo y botones "−") y `moved`
/// con ella en su destino (de ahí sale el hueco).
pub(crate) struct DragPlan {
    pub rest: ControlLayout,
    pub moved: ControlLayout,
}

/// Rejillas para este cursor.
pub(crate) fn plan_drag(
    bounds: Rect,
    arrangement: &ControlArrangement,
    with_brightness: bool,
    drag: &ControlDrag,
) -> DragPlan {
    let target = drop_target(
        bounds,
        arrangement,
        with_brightness,
        drag.item,
        drag.x,
        drag.y,
    );
    let rest = arrange_ordered(
        bounds,
        &order_without(arrangement, drag.item),
        arrangement,
        with_brightness,
    );
    let moved = arrange_ordered(
        bounds,
        &moved_order(arrangement, drag.item, target),
        arrangement,
        with_brightness,
    );
    DragPlan { rest, moved }
}

/// Panel con el arrastre en curso: fondo sin la pieza, hueco en el destino y
/// pieza levantada encima, con sombra marcada en todas las piezas.
pub(crate) fn control_center_drag(
    theme: &Theme,
    icons: &ControlCenterIcons,
    bounds: Rect,
    props: &ControlCenterProps,
    arrangement: &ControlArrangement,
    drag: &ControlDrag,
    editing: bool,
) -> Overlay {
    let with_brightness = props.brightness.is_some();
    let mut plan = plan_drag(bounds, arrangement, with_brightness, drag);
    // El hueco y los demás se dibujan donde los lleva el movimiento.
    let hole_at = props.motion.and_then(|shown| shown[drag.item as usize]);
    // Las demás se dibujan reacomodadas alrededor del hueco (sin la pieza en vuelo).
    plan.rest = with_motion(plan.moved.without(drag.item), props);
    let mut pieces = Pieces::new();
    add_capsules(&mut pieces, theme, &plan.rest, props, icons);
    add_music(&mut pieces, theme, &plan.rest, props, icons);
    add_circles(&mut pieces, theme, &plan.rest, props, icons);
    add_toggles(&mut pieces, theme, &plan.rest, props, icons);
    add_brightness(&mut pieces, theme, &plan.rest, props, icons);
    add_slider(&mut pieces, theme, &plan.rest, props, icons);
    add_edit_chrome(
        &mut pieces,
        theme,
        &plan.rest,
        bounds,
        plan.moved.height(),
        editing,
    );
    if let Some(hole) = hole_at.or_else(|| plan.moved.rect(drag.item)) {
        add_drop_hole(&mut pieces, theme, drag.item, hole);
    }
    add_lifted_piece(&mut pieces, theme, bounds, icons, props, arrangement, drag);
    Overlay {
        panel: Panel {
            bounds,
            corner_radius: measures::CORNER_RADIUS,
            border_width: 0.0,
            tint: theme.tray.clear,
            border: theme.tray.clear,
        },
        tiles: pieces.tiles,
        panel_shadow: None,
        tile_shadow: Some(Shadow {
            color: theme.tray.shadow,
            blur: measures::SHADOW_BLUR,
            offset: (0.0, measures::SHADOW_OFFSET_Y),
        }),
        pill: None,
        highlight: None,
        flat_panels: pieces.flats,
        dividers: Vec::new(),
        cursors: Vec::new(),
        dots: pieces.dots,
        pointer: None,
        texts: pieces.texts,
        icons: pieces.icons,
        thumbnails: Vec::new(),
        controls: None,
        opacity: 1.0,
        scale: 1.0,
        origin: (0.0, 0.0),
    }
}
