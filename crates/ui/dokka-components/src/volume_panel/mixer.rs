//! "Opciones avanzadas": su fila y una por app. Cada app repite las columnas
//! de la barra de arriba: su icono donde el altavoz, su barra debajo de la
//! general y, a la derecha, el botón de su menú de salidas: un `dropdown_menu`
//! compacto que se dibuja aparte. Todo se despliega hacia abajo, recortado a lo que ya
//! haya salido.

use std::sync::Arc;

use crate::dropdown_menu::{DropdownRow, DropdownStyle, IconBuilder, dropdown_menu_size};
use crate::slider::{
    SliderColors, SliderProps, Swell, slider_hit, slider_liquid, slider_panels,
    slider_track_bounds, slider_value_at,
};
use dokka_icons::{language_check_icon, volume_high_icon};
use dokka_model::AudioOutput;
use dokka_scene::{Icon, IconImage, Panel, Rect, Text, TextAlign};
use dokka_theme::{Theme, tray_glass as glass, volume as measures};

use super::layout::{
    advanced_row, level01, short, slider_area, slider_left_icon, slider_right_icon, slider_touch,
    visible_count,
};
use super::{AppVolume, VolumeMixer, VolumePanelHit, VolumePanelIcons};

/// Alto de la línea del nombre.
const NAME_HEIGHT: f32 = 18.0;
/// Alto de la fila de una app: aire, nombre y la línea de la barra.
const APP_ROW: f32 = 4.0 + NAME_HEIGHT + measures::SLIDER_ROW_HEIGHT;
const APP_ICON: f32 = 18.0;
/// Lo que se puede pulsar alrededor del icono.
const TARGET: f32 = 26.0;
/// Lado del botón redondo del menú de salidas.
const BUTTON: f32 = 28.0;
/// Texto de la fila que abre el mezclador.
const ADVANCED_LABEL: &str = "Opciones avanzadas";
/// La opción que sigue a la salida general.
const DEFAULT_LABEL: &str = "Predeterminada";
/// Lo que cabe de un nombre en el menú compacto.
const MENU_CHARACTERS: usize = 20;

/// Dónde cae cada pieza de una app.
#[derive(Debug, Clone, Copy)]
pub(crate) struct AppRow {
    pub row: Rect,
    /// La línea del nombre.
    pub name: Rect,
    pub icon: Rect,
    pub slider: Rect,
    pub button: Rect,
}

/// Lo que ocupan las apps ahora mismo.
pub(crate) fn shown_height(mixer: &VolumeMixer) -> f32 {
    APP_ROW * mixer.apps.len() as f32 * level01(mixer.open)
}

/// La zona donde asoman las apps: recorta a ella al pintarlas.
pub(crate) fn apps_area(bounds: Rect, mixer: &VolumeMixer, outputs: &[AudioOutput]) -> Rect {
    let row = advanced_row(bounds, outputs);
    Rect {
        x: bounds.x,
        y: row.y + row.height,
        width: bounds.width,
        height: shown_height(mixer),
    }
}

/// Las filas de todas las apps, de arriba abajo.
pub(crate) fn app_rows(bounds: Rect, mixer: &VolumeMixer, outputs: &[AudioOutput]) -> Vec<AppRow> {
    let area = apps_area(bounds, mixer, outputs);
    let main = slider_touch(bounds);
    (0..mixer.apps.len())
        .map(|index| {
            let row = Rect {
                x: bounds.x + glass::ROW_MARGIN,
                y: area.y + APP_ROW * index as f32,
                width: bounds.width - glass::ROW_MARGIN * 2.0,
                height: APP_ROW,
            };
            let name = Rect {
                y: row.y + 4.0,
                height: NAME_HEIGHT,
                ..main
            };
            // La línea de la barra, con las columnas de la general.
            let line = Rect {
                y: name.y + name.height,
                ..main
            };
            AppRow {
                row,
                name,
                icon: around(slider_left_icon(line), TARGET),
                slider: slider_area(line),
                button: around(slider_right_icon(line), BUTTON),
            }
        })
        .collect()
}

/// Un cuadrado de lado `side` con el mismo centro que `rect`.
fn around(rect: Rect, side: f32) -> Rect {
    Rect {
        x: rect.x + (rect.width - side) / 2.0,
        y: rect.y + (rect.height - side) / 2.0,
        width: side,
        height: side,
    }
}

pub(crate) fn mixer_hit(
    bounds: Rect,
    x: f32,
    y: f32,
    mixer: &VolumeMixer,
    outputs: &[AudioOutput],
) -> Option<VolumePanelHit> {
    if contains(advanced_row(bounds, outputs), x, y) {
        return Some(VolumePanelHit::Advanced);
    }
    // Lo que aún no ha asomado no se puede pulsar.
    if !contains(apps_area(bounds, mixer, outputs), x, y) {
        return None;
    }
    let (index, app) = app_rows(bounds, mixer, outputs)
        .into_iter()
        .enumerate()
        .find(|(_, app)| contains(app.row, x, y))?;
    if contains(app.icon, x, y) {
        return Some(VolumePanelHit::AppMute(index));
    }
    if contains(app.button, x, y) {
        return Some(VolumePanelHit::AppOutputs(index));
    }
    slider_hit(app.slider, x, y).map(|level| VolumePanelHit::AppSlider(index, level))
}

/// Dónde va el botón del menú de salidas de la app `index`. Dibuja ahí el de
/// `dropdown_menu` en estilo `Compact`.
pub fn volume_output_button(
    bounds: Rect,
    index: usize,
    outputs: &[AudioOutput],
    mixer: &VolumeMixer,
) -> Option<Rect> {
    app_rows(bounds, mixer, outputs)
        .get(index)
        .map(|app| app.button)
}

/// Dónde queda el menú que nace de `button`: crece hacia la derecha y hacia
/// abajo, fuera del panel para no taparlo, sin salirse de `screen`.
pub fn volume_output_menu_bounds(button: Rect, rows: &[DropdownRow], screen: Rect) -> Rect {
    let size = dropdown_menu_size(DropdownStyle::Compact, rows);
    Rect {
        x: button
            .x
            .min(screen.x + screen.width - size.width)
            .max(screen.x),
        y: button
            .y
            .min(screen.y + screen.height - size.height)
            .max(screen.y),
        width: size.width,
        height: size.height,
    }
}

/// Las filas del menú de salidas de una app: cada una con su icono (`icons`, en
/// el orden de las salidas; sin él, un altavoz) y la elegida con ✓. Píntalas con
/// `dropdown_menu` en estilo `Compact`.
pub fn volume_output_rows(
    outputs: &[AudioOutput],
    icons: &[IconBuilder],
    chosen: Option<usize>,
) -> Vec<DropdownRow> {
    let row = |name: &str, icon: IconBuilder, is_chosen: bool| {
        DropdownRow::item(name).icon(if is_chosen { language_check_icon } else { icon })
    };
    let mut rows = vec![
        row(DEFAULT_LABEL, volume_high_icon, chosen.is_none()),
        DropdownRow::Separator,
    ];
    rows.extend(
        outputs
            .iter()
            .take(visible_count(outputs))
            .enumerate()
            .map(|(index, output)| {
                let icon = icons.get(index).copied().unwrap_or(volume_high_icon);
                row(&clipped(&output.name), icon, chosen == Some(index))
            }),
    );
    rows
}

/// La salida de la fila `row` de ese menú: `Some(None)` es la predeterminada y
/// `None`, que la fila no es una opción.
pub fn volume_output_choice(row: usize) -> Option<Option<usize>> {
    match row {
        0 => Some(None),
        1 => None,
        _ => Some(Some(row - 2)),
    }
}

fn clipped(name: &str) -> String {
    if name.chars().count() <= MENU_CHARACTERS {
        return name.to_owned();
    }
    let kept: String = name.chars().take(MENU_CHARACTERS - 1).collect();
    format!("{}…", kept.trim_end())
}

/// Nivel que corresponde a `x` al arrastrar la barra de la app `index`.
pub(crate) fn app_value(
    bounds: Rect,
    x: f32,
    index: usize,
    mixer: &VolumeMixer,
    outputs: &[AudioOutput],
) -> f32 {
    app_rows(bounds, mixer, outputs)
        .get(index)
        .map_or(0.0, |app| {
            slider_value_at(slider_track_bounds(app.slider), x)
        })
}

/// Las barras de las apps; la que se mantiene pulsada abre su lente.
pub(crate) fn app_sliders(
    theme: &Theme,
    bounds: Rect,
    mixer: &VolumeMixer,
    outputs: &[AudioOutput],
    swell: &Swell,
) -> Vec<[Panel; 4]> {
    let colors = SliderColors::card(theme);
    app_rows(bounds, mixer, outputs)
        .into_iter()
        .zip(mixer.apps)
        .enumerate()
        .map(|(index, (row, app))| {
            let track = slider_track_bounds(row.slider);
            let props = SliderProps {
                value: app.level,
                neutral: None,
                active: !app.is_muted,
            };
            if mixer.held == Some(index) {
                slider_liquid(track, &props, &colors, swell)
            } else {
                slider_panels(track, &props, &colors)
            }
        })
        .collect()
}

/// "Opciones avanzadas" y el nombre de cada app.
pub(crate) fn mixer_texts(
    theme: &Theme,
    bounds: Rect,
    mixer: &VolumeMixer,
    outputs: &[AudioOutput],
) -> (Text, Vec<Text>) {
    let row = advanced_row(bounds, outputs);
    let title = text(
        theme,
        row.x + glass::ROW_INSET,
        row.y + row.height / 2.0,
        ADVANCED_LABEL.to_owned(),
        measures::TITLE_SIZE,
    );
    let mut texts = Vec::new();
    for (app, volume) in app_rows(bounds, mixer, outputs).iter().zip(mixer.apps) {
        let name_y = app.name.y + app.name.height / 2.0;
        texts.push(Text {
            is_bold: true,
            ..text(
                theme,
                app.name.x,
                name_y,
                short(&volume.name),
                measures::SUBTITLE_SIZE,
            )
        });
        // A la derecha del nombre, por dónde suena si no es la de siempre.
        if let Some(output) = volume.output.and_then(|i| outputs.get(i)) {
            texts.push(Text {
                align: TextAlign::Right,
                color: theme.tray.secondary,
                ..text(
                    theme,
                    app.name.x + app.name.width,
                    name_y,
                    short(&output.name),
                    measures::SUBTITLE_SIZE,
                )
            });
        }
    }
    (title, texts)
}

/// La flecha del apartado y el icono de cada app.
pub(crate) fn mixer_icons(
    theme: &Theme,
    icons: &VolumePanelIcons,
    bounds: Rect,
    mixer: &VolumeMixer,
    outputs: &[AudioOutput],
) -> (Icon, Vec<Icon>) {
    let row = advanced_row(bounds, outputs);
    let side = measures::SETTINGS_CHEVRON_SIDE;
    let advanced = drawing(
        theme,
        Arc::clone(icons.arrow(mixer.open > 0.5)),
        row.x + row.width - glass::ROW_INSET - side,
        row.y + (row.height - side) / 2.0,
        side,
    );
    let list = app_rows(bounds, mixer, outputs)
        .iter()
        .zip(mixer.apps)
        .map(|(app, volume)| app_icon(theme, icons, around(app.icon, APP_ICON), volume))
        .collect();
    (advanced, list)
}

/// El icono de la app, o un altavoz tachado mientras está silenciada.
fn app_icon(theme: &Theme, icons: &VolumePanelIcons, frame: Rect, volume: &AppVolume) -> Icon {
    let image = if volume.is_muted {
        Some(IconImage::Drawing(Arc::clone(
            icons.speaker(volume.level, true),
        )))
    } else {
        volume.icon.clone().map(IconImage::Pixels)
    };
    Icon {
        x: frame.x,
        y: frame.y,
        side: frame.width,
        image,
        placeholder: theme.tray.track,
        placeholder_radius: 6.0,
    }
}

fn drawing(theme: &Theme, image: Arc<dokka_scene::Drawing>, x: f32, y: f32, side: f32) -> Icon {
    Icon {
        x,
        y,
        side,
        image: Some(IconImage::Drawing(image)),
        placeholder: theme.tray.text,
        placeholder_radius: 0.0,
    }
}

fn text(theme: &Theme, x: f32, center_y: f32, content: String, size: f32) -> Text {
    Text {
        x,
        center_y,
        content,
        size,
        is_bold: false,
        color: theme.tray.text,
        align: TextAlign::Left,
    }
}

pub(crate) fn contains(rect: Rect, x: f32, y: f32) -> bool {
    (rect.x..rect.x + rect.width).contains(&x) && (rect.y..rect.y + rect.height).contains(&y)
}
