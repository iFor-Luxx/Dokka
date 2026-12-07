use dokka_model::{ControlCells, ControlItem, HiddenControls};
use dokka_scene::{Dot, LiftShadow, Overlay, Panel, Rect, Shadow, Size};
use dokka_theme::{Theme, control_center as measures, tray_glass as glass};

use super::ControlCenterProps;
use super::brightness::add_brightness;
use super::capsules::add_capsules;
use super::circles::add_circles;
use super::edit::{add_edit_chrome, total_height};
use super::ghost::ghost_dots;
use super::icons::ControlCenterIcons;
use super::layout::{arrange, arrange_moving};
use super::music::add_music;
use super::paint::Pieces;
use super::slider::add_slider;

/// Tamaño del panel: rejilla con sus casillas, más la burbuja de editar
/// bajo ella (solo sin editar); con todo oculto solo queda el aire
/// exterior más la burbuja. Al editar hay una fila vacía de más al final.
pub fn control_center_size(
    cells: ControlCells,
    hidden: HiddenControls,
    brightness: Option<f32>,
    editing: bool,
) -> Size {
    let dummy = Rect {
        x: 0.0,
        y: 0.0,
        width: measures::WIDTH,
        height: 0.0,
    };
    let grid = arrange(dummy, cells, hidden, brightness.is_some(), editing).height();
    Size {
        width: measures::WIDTH,
        height: total_height(grid, editing),
    }
}

/// Rejilla Tahoe de cuatro columnas con sus casillas sobre fondo invisible:
/// cada zona añade lo suyo si su control se ve. Sin editar se suma la
/// burbuja centrada bajo la rejilla; al editar, cada pieza visible lleva
/// su botón "−" y la burbuja desaparece.
pub fn control_center_panel(
    theme: &Theme,
    icons: &ControlCenterIcons,
    bounds: Rect,
    props: &ControlCenterProps,
    editing: bool,
) -> Overlay {
    let layout = arrange_moving(
        bounds,
        props.cells,
        props.hidden,
        props.brightness.is_some(),
        editing,
        props.motion,
    );
    let mut pieces = Pieces::new();
    if let Some((lifted, _)) = props.lifted {
        let rest = layout.without(lifted);
        add_capsules(&mut pieces, theme, &rest, props, icons);
        add_music(&mut pieces, theme, &rest, props, icons);
        add_circles(&mut pieces, theme, &rest, props, icons);
        add_brightness(&mut pieces, theme, &rest, props, icons);
        add_slider(&mut pieces, theme, &rest, props, icons);
        let single = layout.only(lifted);
        add_capsules(&mut pieces, theme, &single, props, icons);
        add_music(&mut pieces, theme, &single, props, icons);
        add_circles(&mut pieces, theme, &single, props, icons);
        add_brightness(&mut pieces, theme, &single, props, icons);
        add_slider(&mut pieces, theme, &single, props, icons);
    } else {
        add_capsules(&mut pieces, theme, &layout, props, icons);
        add_music(&mut pieces, theme, &layout, props, icons);
        add_circles(&mut pieces, theme, &layout, props, icons);
        add_brightness(&mut pieces, theme, &layout, props, icons);
        add_slider(&mut pieces, theme, &layout, props, icons);
    }
    match props.lifted {
        Some((lifted, _)) if editing => {
            add_edit_chrome(
                &mut pieces,
                theme,
                &layout.without(lifted),
                bounds,
                layout.height(),
                editing,
                layout.rect(lifted),
            );
            add_edit_chrome(
                &mut pieces,
                theme,
                &layout.only(lifted),
                bounds,
                layout.height(),
                editing,
                None,
            );
        }
        _ => {
            add_edit_chrome(
                &mut pieces,
                theme,
                &layout,
                bounds,
                layout.height(),
                editing,
                None,
            );
        }
    }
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
        lift_shadow: lift_shadow(theme, &layout, props.lifted),
        pill: None,
        highlight: None,
        flat_panels: pieces.flats,
        dividers: Vec::new(),
        cursors: Vec::new(),
        dots: ghost_outline(theme, &layout, props.ghost),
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

/// Sombra mayor de la pieza levantada, que crece con su levantamiento.
fn lift_shadow(
    theme: &Theme,
    layout: &super::layout::ControlLayout,
    lifted: Option<(ControlItem, f32)>,
) -> Option<LiftShadow> {
    let (item, amount) = lifted?;
    let rect = layout.rect(item)?;
    Some(LiftShadow {
        bounds: rect,
        shadow: Shadow {
            color: theme.tray.shadow,
            blur: lerp(measures::SHADOW_BLUR, measures::LIFT_SHADOW_BLUR, amount),
            offset: (
                0.0,
                lerp(
                    measures::SHADOW_OFFSET_Y,
                    measures::LIFT_SHADOW_OFFSET_Y,
                    amount,
                ),
            ),
        },
    })
}

/// Contorno punteado del hueco destino de la pieza agarrada.
/// Reutiliza el trazado ya calculado para dibujar: pedir otro `arrange`
/// aquí repetía el reparto entero en cada fotograma del arrastre.
fn ghost_outline(
    theme: &Theme,
    layout: &super::layout::ControlLayout,
    ghost: Option<ControlItem>,
) -> Vec<Dot> {
    let Some(item) = ghost else {
        return Vec::new();
    };
    let Some(slot) = layout.rect(item) else {
        return Vec::new();
    };
    ghost_dots(theme, slot, ghost_radius(item, slot))
}

/// Mismo radio de esquina que usa esa pieza al dibujarse.
fn ghost_radius(item: ControlItem, slot: Rect) -> f32 {
    match item {
        ControlItem::Network | ControlItem::Settings => slot.height / 2.0,
        ControlItem::Music | ControlItem::Brightness | ControlItem::Sound => glass::TILE_RADIUS,
        _ => slot.width / 2.0,
    }
}

/// Mezcla lineal entre dos valores según cuánto está levantada la pieza.
fn lerp(from: f32, to: f32, amount: f32) -> f32 {
    from + (to - from) * amount
}
