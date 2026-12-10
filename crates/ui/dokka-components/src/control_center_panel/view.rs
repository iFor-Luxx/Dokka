use dokka_model::{ControlCells, ControlItem, HiddenControls};
use dokka_scene::{Dot, LiftShadow, Overlay, Panel, Rect, Shadow, Size};
use dokka_theme::{Theme, control_center as measures, tray_glass as glass};

use super::ControlCenterProps;
use super::brightness::add_brightness;
use super::capsules::add_capsules;
use super::circles::add_circles;
use super::edit::{add_edit_chrome, total_height};
use super::fluid::liquid_fused;
use super::ghost::ghost_dots;
use super::icons::ControlCenterIcons;
use super::layout::{ControlLayout, arrange, arrange_moving};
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
        // Resto primero y la levantada después, con sus "−" junto a sus
        // piezas: la levantada y su "−" quedan las últimas y pintan encima.
        let rest = layout.without(lifted);
        let single = layout.only(lifted);
        add_pieces(&mut pieces, theme, &rest, props, icons, editing);
        if editing {
            add_edit_chrome(&mut pieces, theme, &rest, bounds, layout.height(), editing);
        }
        add_pieces(&mut pieces, theme, &single, props, icons, editing);
        if editing {
            add_edit_chrome(
                &mut pieces,
                theme,
                &single,
                bounds,
                layout.height(),
                editing,
            );
        } else {
            add_edit_chrome(
                &mut pieces,
                theme,
                &layout,
                bounds,
                layout.height(),
                editing,
            );
        }
    } else {
        add_pieces(&mut pieces, theme, &layout, props, icons, editing);
        add_edit_chrome(
            &mut pieces,
            theme,
            &layout,
            bounds,
            layout.height(),
            editing,
        );
    }
    let fused = if editing {
        Vec::new()
    } else {
        liquid_fused(&pieces, &props.liquid)
    };
    Overlay {
        panel: Panel {
            bounds,
            corner_radius: measures::CORNER_RADIUS,
            border_width: 0.0,
            tint: theme.tray.clear,
            border: theme.tray.clear,
        },
        tiles: pieces.tiles,
        liquid: pieces.liquid,
        fused,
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
        owners: pieces.owners,
        thumbnails: Vec::new(),
        controls: None,
        opacity: 1.0,
        scale: 1.0,
        origin: (0.0, 0.0),
    }
}

/// Los tiradores abiertos en lente, para pintarlos encima como cristal, cada
/// uno con cuánto está abierto.
pub fn control_center_lenses(
    theme: &Theme,
    icons: &ControlCenterIcons,
    bounds: Rect,
    props: &ControlCenterProps,
) -> Vec<(Panel, f32)> {
    let layout = arrange_moving(
        bounds,
        props.cells,
        props.hidden,
        props.brightness.is_some(),
        false,
        props.motion,
    );
    let mut lenses = Vec::new();
    for (lift, add) in [
        (props.volume_swell.lift(), add_slider as AddPiece),
        (props.brightness_swell.lift(), add_brightness as AddPiece),
    ] {
        let mut pieces = Pieces::new();
        add(&mut pieces, theme, &layout, props, icons);
        // El tirador es la última de las piezas planas del deslizador.
        if let Some(knob) = pieces.flats.last().filter(|_| lift > 0.0) {
            lenses.push((*knob, lift));
        }
    }
    lenses
}

type AddPiece = fn(&mut Pieces, &Theme, &ControlLayout, &ControlCenterProps, &ControlCenterIcons);

/// Suma las piezas de este reparto: cada zona anota lo suyo con su pieza.
fn add_pieces(
    pieces: &mut Pieces,
    theme: &Theme,
    layout: &ControlLayout,
    props: &ControlCenterProps,
    icons: &ControlCenterIcons,
    editing: bool,
) {
    add_capsules(pieces, theme, layout, props, icons, editing);
    add_music(pieces, theme, layout, props, icons, editing);
    add_circles(pieces, theme, layout, props, icons, editing);
    add_brightness(pieces, theme, layout, props, icons);
    add_slider(pieces, theme, layout, props, icons);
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
