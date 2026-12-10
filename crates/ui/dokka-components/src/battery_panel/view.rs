use std::sync::Arc;

use dokka_scene::{
    Color, Divider, Dot, Drawing, Icon, IconImage, Overlay, Panel, PieceOwners, Rect, Size, Text,
    TextAlign,
};
use dokka_theme::{Theme, battery_panel as measures, tray_glass};

use super::layout::{Layout, computer, layout};
use super::rows::{device_row, ring_cell};
use super::texts::{charge_label, mode_label, short, text};
use super::{BatteryHit, BatteryPanelIcons, BatteryPanelProps};

/// Tamaño del panel para estos datos.
pub fn battery_panel_size(props: &BatteryPanelProps) -> Size {
    let bounds = Rect {
        x: 0.0,
        y: 0.0,
        width: measures::PANEL_WIDTH,
        height: 0.0,
    };
    Size {
        width: measures::PANEL_WIDTH,
        height: layout(bounds, props).height,
    }
}

/// Lo que se va apilando sobre el cristal.
pub(super) struct Pieces<'a> {
    pub(super) theme: &'a Theme,
    pub(super) icons_of: &'a BatteryPanelIcons,
    pub(super) dots: Vec<Dot>,
    pub(super) icons: Vec<Icon>,
    pub(super) texts: Vec<Text>,
}

impl Pieces<'_> {
    pub(super) fn drawing(&mut self, center: (f32, f32), side: f32, image: Arc<Drawing>) {
        self.image(center, side, Some(IconImage::Drawing(image)));
    }

    pub(super) fn image(&mut self, center: (f32, f32), side: f32, image: Option<IconImage>) {
        self.icons.push(Icon {
            x: center.0 - side / 2.0,
            y: center.1 - side / 2.0,
            side,
            image,
            placeholder: self.theme.tray.clear,
            placeholder_radius: 0.0,
        });
    }

    pub(super) fn circle(&mut self, left: f32, middle: f32, color: Color) {
        self.dots.push(Dot {
            x: left,
            y: middle - measures::CIRCLE / 2.0,
            diameter: measures::CIRCLE,
            color,
        });
    }
}

/// El panel entero sobre un solo cristal.
pub fn battery_panel(
    theme: &Theme,
    icons: &BatteryPanelIcons,
    bounds: Rect,
    props: &BatteryPanelProps,
) -> Overlay {
    let places = layout(bounds, props);
    let mut out = Pieces {
        theme,
        icons_of: icons,
        dots: Vec::new(),
        icons: Vec::new(),
        texts: Vec::new(),
    };
    header(&mut out, bounds, props, &places);
    let left = bounds.x + measures::SIDE;
    for &(center, title, bold) in &places.headings {
        out.texts.push(Text {
            is_bold: bold,
            ..text(left, center, title, theme.tray.secondary)
        });
    }
    rows(&mut out, bounds, props, &places);
    for &(index, area) in &places.devices {
        if let Some(device) = props.devices.get(index) {
            device_row(&mut out, area, device);
        }
    }
    for &(index, cell) in &places.rings {
        if let Some(device) = props.devices.get(index) {
            ring_cell(&mut out, cell, device);
        }
    }
    let dividers = places
        .lines
        .iter()
        .map(|&y| Divider {
            bounds: Rect {
                x: left,
                y,
                width: bounds.width - measures::SIDE * 2.0,
                height: tray_glass::SEPARATOR_HEIGHT,
            },
            color: theme.tray.separator,
        })
        .collect();
    let highlight = props.highlighted.and_then(|wanted| {
        places
            .rows
            .iter()
            .find(|(hit, _)| *hit == wanted)
            .map(|&(_, area)| Panel {
                bounds: area,
                corner_radius: measures::PANEL_RADIUS - measures::HIGHLIGHT_MARGIN,
                border_width: 0.0,
                tint: theme.tray.hover,
                border: theme.tray.hover,
            })
    });
    Overlay {
        panel: Panel {
            bounds,
            corner_radius: measures::PANEL_RADIUS.min(bounds.height / 2.0),
            border_width: measures::PANEL_BORDER_WIDTH,
            tint: theme.tray.panel,
            border: theme.tray.panel_border,
        },
        tiles: Vec::new(),
        panel_shadow: None,
        tile_shadow: None,
        lift_shadow: None,
        pill: None,
        highlight,
        flat_panels: Vec::new(),
        dividers,
        cursors: Vec::new(),
        dots: out.dots,
        pointer: None,
        texts: out.texts,
        icons: out.icons,
        thumbnails: Vec::new(),
        controls: None,
        owners: PieceOwners::default(),
        opacity: 1.0,
        scale: 1.0,
        origin: (0.0, 0.0),
        liquid: Vec::new(),
        fused: Vec::new(),
    }
}

/// "Batería", el porcentaje y de dónde se alimenta.
fn header(out: &mut Pieces, bounds: Rect, props: &BatteryPanelProps, places: &Layout) {
    let (strong, soft) = (out.theme.tray.text, out.theme.tray.secondary);
    let left = bounds.x + measures::SIDE;
    let title_y = bounds.y + measures::TITLE_CENTER;
    out.texts.push(Text {
        is_bold: true,
        ..text(left, title_y, measures::TITLE, strong)
    });
    let Some(device) = computer(props.devices) else {
        return;
    };
    let right = bounds.x + bounds.width - measures::SIDE;
    out.texts.push(Text {
        align: TextAlign::Right,
        ..text(
            right,
            title_y,
            format!("{}%", device.percent.min(100)),
            soft,
        )
    });
    let source = if props.plugged {
        measures::SOURCE_ADAPTER
    } else {
        measures::SOURCE_BATTERY
    };
    let source_y = bounds.y + measures::SOURCE_CENTER;
    out.texts.push(text(left, source_y, source, soft));
    if let (Some(y), Some(minutes)) = (places.charge_line, props.minutes_to_full) {
        out.texts.push(text(left, y, charge_label(minutes), soft));
    }
}

/// Modos, apps y ajustes: las filas que se pulsan.
fn rows(out: &mut Pieces, bounds: Rect, props: &BatteryPanelProps, places: &Layout) {
    let strong = out.theme.tray.text;
    let left = bounds.x + measures::SIDE;
    let name_x = left + measures::CIRCLE + measures::CIRCLE_GAP;
    for &(hit, area) in &places.rows {
        let middle = area.y + area.height / 2.0;
        let center = (left + measures::CIRCLE / 2.0, middle);
        match hit {
            BatteryHit::Mode(mode) => {
                let chosen = mode == props.mode;
                let color = if chosen {
                    out.theme.tray.battery_mode_chosen
                } else {
                    out.theme.tray.circle
                };
                out.circle(left, middle, color);
                let image = out.icons_of.mode(mode, chosen);
                out.drawing(center, measures::CIRCLE_ICON, image);
                out.texts
                    .push(text(name_x, middle, mode_label(mode), strong));
            }
            BatteryHit::App(index) => {
                let Some(app) = props.apps.get(index) else {
                    continue;
                };
                let image = app.icon.clone().map(IconImage::Pixels);
                out.image(center, measures::CIRCLE - 4.0, image);
                let name = short(&app.name, measures::MAX_NAME_CHARACTERS);
                out.texts.push(text(name_x, middle, name, strong));
            }
            BatteryHit::Settings => {
                out.texts
                    .push(text(left, middle, measures::SETTINGS, strong));
            }
        }
    }
}
