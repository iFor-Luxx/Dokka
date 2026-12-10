use dokka_model::AudioOutput;
use dokka_scene::{Color, Divider, Icon, Overlay, Panel, PieceOwners, Rect, Size, Text};
use dokka_theme::{Theme, volume as measures};

use super::layout::{
    advanced_row, mixer_block, mute_row, mute_switch, output_row, separators, settings_row,
    slider_area, slider_touch, title_row, visible_count,
};
use super::mixer::{app_sliders, apps_area, mixer_icons, mixer_texts};
use super::rows::{Rows, row_icons, row_texts};
use super::{VolumeMixer, VolumePanelHit, VolumePanelIcons, VolumePanelProps};
use crate::slider::{SliderColors, SliderProps, Swell, slider_liquid, slider_track_bounds};
use crate::switch::switch_liquid;

/// Tamaño del panel para estas salidas y, si lo hay, su mezclador.
pub fn volume_panel_size(outputs: &[AudioOutput], mixer: Option<&VolumeMixer>) -> Size {
    Size {
        width: measures::PANEL_WIDTH,
        height: measures::panel_height(outputs.len()) + mixer_block(mixer),
    }
}

/// Un solo cristal Tahoe: título con porcentaje, barra fina con
/// tirador entre dos altavoces, sección de salidas si hay, línea,
/// "Opciones avanzadas" si hay mezclador, silenciar con su interruptor, línea
/// y ajustes. Lo de las apps va aparte, en [`volume_mixer`], para recortarlo.
pub fn volume_panel(
    theme: &Theme,
    icons: &VolumePanelIcons,
    bounds: Rect,
    props: &VolumePanelProps,
    outputs: &[AudioOutput],
) -> Overlay {
    let title = title_row(bounds);
    let touch = slider_touch(bounds);
    let slider = volume_slider(theme, bounds, props);
    let mixer = props.mixer.as_ref();
    let mute = mute_row(bounds, outputs, mixer);
    let settings = settings_row(bounds, outputs, mixer);
    let rows = Rows {
        bounds,
        title,
        touch,
        mute,
        settings,
    };
    let mut overlay = Overlay {
        panel: glass(theme, bounds),
        tiles: Vec::new(),
        panel_shadow: None,
        tile_shadow: None,
        lift_shadow: None,
        pill: None,
        highlight: Some(highlight_panel(
            theme, bounds, outputs, mute, settings, props,
        )),
        flat_panels: slider
            .into_iter()
            .chain(volume_switch(theme, bounds, outputs, props))
            .collect(),
        dividers: separators(bounds, outputs, mixer)
            .into_iter()
            .map(|bounds| Divider {
                bounds,
                color: theme.tray.separator,
            })
            .collect(),
        cursors: Vec::new(),
        dots: Vec::new(),
        pointer: None,
        texts: row_texts(theme, rows, outputs, props),
        icons: row_icons(theme, icons, rows, outputs, props),
        thumbnails: Vec::new(),
        controls: None,
        owners: PieceOwners::default(),
        opacity: 1.0,
        scale: 1.0,
        origin: (0.0, 0.0),
        liquid: Vec::new(),
        fused: Vec::new(),
    };
    if let Some(mixer) = mixer {
        let (title, _) = mixer_texts(theme, bounds, mixer, outputs);
        let (arrow, _) = mixer_icons(theme, icons, bounds, mixer, outputs);
        overlay.texts.push(title);
        overlay.icons.push(arrow);
    }
    overlay
}

/// Las apps del mezclador. Píntalas recortadas a `area`, que crece al abrir.
#[derive(Debug, Clone)]
pub struct VolumeMixerParts {
    /// Lo que ya ha asomado.
    pub area: Rect,
    /// Las cuatro piezas del deslizador de cada app.
    pub sliders: Vec<[Panel; 4]>,
    /// Nombres de las apps y, si no es la general, por dónde suenan.
    pub texts: Vec<Text>,
    /// Iconos de las apps.
    pub icons: Vec<Icon>,
}

/// Las piezas de las apps, o nada si el panel no lleva mezclador.
pub fn volume_mixer(
    theme: &Theme,
    icons: &VolumePanelIcons,
    bounds: Rect,
    props: &VolumePanelProps,
    outputs: &[AudioOutput],
) -> Option<VolumeMixerParts> {
    let mixer = props.mixer.as_ref()?;
    Some(VolumeMixerParts {
        area: apps_area(bounds, mixer, outputs),
        sliders: app_sliders(theme, bounds, mixer, outputs, &props.swell),
        texts: mixer_texts(theme, bounds, mixer, outputs).1,
        icons: mixer_icons(theme, icons, bounds, mixer, outputs).1,
    })
}

/// Las piezas del componente `slider` en su sitio.
fn volume_slider(theme: &Theme, bounds: Rect, props: &VolumePanelProps) -> [Panel; 4] {
    let track = slider_track_bounds(slider_area(slider_touch(bounds)));
    let slider = SliderProps {
        value: props.level,
        neutral: None,
        active: !props.is_muted,
    };
    let held_app = props.mixer.is_some_and(|mixer| mixer.held.is_some());
    let swell = if held_app {
        Swell::default()
    } else {
        props.swell
    };
    slider_liquid(track, &slider, &SliderColors::card(theme), &swell)
}

/// La pista y el tirador del componente `switch` en la fila de silencio.
fn volume_switch(
    theme: &Theme,
    bounds: Rect,
    outputs: &[AudioOutput],
    props: &VolumePanelProps,
) -> [Panel; 2] {
    let touch = mute_switch(mute_row(bounds, outputs, props.mixer.as_ref()));
    switch_liquid(theme, touch, &props.mute_switch)
}

/// Los tiradores abiertos en lente (deslizador e interruptor), para pintarlos
/// encima como cristal, cada uno con cuánto está abierto.
pub fn volume_panel_lenses(
    theme: &Theme,
    bounds: Rect,
    props: &VolumePanelProps,
    outputs: &[AudioOutput],
) -> Vec<(Panel, f32)> {
    let [.., slider] = volume_slider(theme, bounds, props);
    let [_, switch] = volume_switch(theme, bounds, outputs, props);
    let held = props.mixer.and_then(|mixer| {
        let sliders = app_sliders(theme, bounds, &mixer, outputs, &props.swell);
        mixer
            .held
            .and_then(|index| sliders.get(index).map(|[.., knob]| *knob))
    });
    // Con una app en la mano, la lente es la de su tirador.
    [
        (held.unwrap_or(slider), props.swell.lift()),
        (switch, props.mute_switch.lift()),
    ]
    .into_iter()
    .filter(|(_, lift)| *lift > 0.0)
    .collect()
}

/// Cristal único oscuro con borde fino y filo claro.
fn glass(theme: &Theme, bounds: Rect) -> Panel {
    Panel {
        bounds,
        corner_radius: capped(bounds, measures::PANEL_RADIUS),
        border_width: measures::PANEL_BORDER_WIDTH,
        // Liquid Glass: la mitad del tinte, para que se vea lo de detrás.
        tint: Color {
            alpha: theme.tray.panel.alpha / 2,
            ..theme.tray.panel
        },
        border: theme.tray.panel_border,
    }
}

/// Radio recortado para no superar la mitad del lado menor.
fn capped(tile: Rect, maximum: f32) -> f32 {
    if tile.width <= 0.0 || tile.height <= 0.0 {
        return 0.0;
    }
    maximum
        .min(tile.width / 2.0)
        .min(tile.height / 2.0)
        .max(0.0)
}

/// Resaltado suave de una salida, silenciar o ajustes. Existe siempre, de
/// tamaño cero si no hay nada, para no reconstruir capas.
fn highlight_panel(
    theme: &Theme,
    bounds: Rect,
    outputs: &[AudioOutput],
    mute: Rect,
    settings: Rect,
    props: &VolumePanelProps,
) -> Panel {
    let hidden = Panel {
        bounds: Rect {
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 0.0,
        },
        corner_radius: 0.0,
        border_width: 0.0,
        tint: theme.tray.hover,
        border: theme.tray.hover,
    };
    let row = match props.hovered {
        Some(VolumePanelHit::Advanced) => advanced_row(bounds, outputs),
        Some(VolumePanelHit::Output(index)) => {
            if index < visible_count(outputs) {
                output_row(bounds, index)
            } else {
                return hidden;
            }
        }
        Some(VolumePanelHit::Mute) => mute,
        Some(VolumePanelHit::Settings) => settings,
        _ => return hidden,
    };
    Panel {
        bounds: row,
        corner_radius: capped(row, measures::HIGHLIGHT_RADIUS),
        border_width: 0.0,
        tint: theme.tray.hover,
        border: theme.tray.hover,
    }
}
