//! Filas del panel: modos, apps, aparatos y anillos.

use std::sync::Arc;

use dokka_model::DeviceBattery;
use dokka_scene::{IconImage, Rect, Text, TextAlign};
use dokka_theme::battery_panel as measures;

use super::layout::Layout;
use super::texts::{mode_label, short, text};
use super::view::Pieces;
use super::{BatteryHit, BatteryPanelIcons, BatteryPanelProps};

/// Modos, apps y ajustes: las filas que se pulsan.
pub(crate) fn rows(out: &mut Pieces, bounds: Rect, props: &BatteryPanelProps, places: &Layout) {
    let strong = out.theme.tray.text;
    let left = bounds.x + measures::SIDE;
    let name_x = left + measures::CIRCLE + measures::CIRCLE_GAP;
    for &(hit, area) in &places.rows {
        let middle = area.y + area.height / 2.0;
        let center = (left + measures::CIRCLE / 2.0, middle);
        match hit {
            BatteryHit::Mode(mode) => {
                let chosen = Some(mode) == props.mode;
                let idle = out.theme.tray.circle;
                out.circle(left, middle, out.icons_of.mode_circle(chosen, idle));
                let image = out.icons_of.mode(mode, chosen);
                out.drawing(center, measures::CIRCLE_ICON, image);
                out.texts
                    .push(text(name_x, middle, mode_label(mode), strong));
            }
            BatteryHit::App(index) => {
                let Some(app) = props.apps.get(index) else {
                    continue;
                };
                let image = props
                    .app_icons
                    .get(index)
                    .cloned()
                    .flatten()
                    .map(IconImage::Pixels);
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

/// Aparato en lista: dibujo, nombre y batería con el número dentro.
pub(crate) fn device_row(out: &mut Pieces, area: Rect, device: &DeviceBattery) {
    let inset = measures::SIDE - measures::HIGHLIGHT_MARGIN;
    let (left, right) = (area.x + inset, area.x + area.width - inset);
    let middle = area.y + area.height / 2.0;
    out.circle(left, middle, out.theme.tray.circle);
    let image = Arc::clone(out.icons_of.device(device.kind));
    out.drawing(
        (left + measures::CIRCLE / 2.0, middle),
        measures::CIRCLE_ICON,
        image,
    );
    out.texts.push(text(
        left + measures::CIRCLE + measures::CIRCLE_GAP,
        middle,
        short(&device.name, measures::MAX_NAME_CHARACTERS),
        out.theme.tray.text,
    ));
    let side = measures::PILL_SIDE;
    let center = right - side / 2.0;
    let image = out.icons_of.pill(device.percent, device.charging);
    out.drawing((center, middle), side, image);
    out.texts.push(Text {
        size: measures::PILL_SIZE,
        is_bold: true,
        align: TextAlign::Center,
        // Centrado en el cuerpo, sin contar el borne.
        ..text(
            center - side * BatteryPanelIcons::PILL_NUMBER_SHIFT,
            middle,
            device.percent.min(100).to_string(),
            out.icons_of.pill_ink(device.percent, device.charging),
        )
    });
    if let Some(minutes) = device.stale_minutes {
        out.texts.push(Text {
            size: measures::DETAIL_SIZE,
            align: TextAlign::Right,
            ..text(
                right - side - 6.0,
                middle,
                format!("hace {minutes} min"),
                out.theme.tray.secondary,
            )
        });
    }
}

/// Anillo con el dibujo del aparato, su porcentaje y su nombre.
pub(crate) fn ring_cell(out: &mut Pieces, cell: Rect, device: &DeviceBattery) {
    let center = (
        cell.x + cell.width / 2.0,
        cell.y + measures::RING_SIDE / 2.0,
    );
    let ring = out.icons_of.ring(device.percent, device.charging);
    out.drawing(center, measures::RING_SIDE, ring);
    let image = Arc::clone(out.icons_of.device(device.kind));
    out.drawing(center, measures::RING_DEVICE_SIDE, image);
    out.texts.push(Text {
        is_bold: true,
        align: TextAlign::Center,
        ..text(
            center.0,
            cell.y + measures::RING_PERCENT_CENTER,
            format!("{}%", device.percent.min(100)),
            out.theme.tray.text,
        )
    });
    out.texts.push(Text {
        size: measures::DETAIL_SIZE,
        align: TextAlign::Center,
        ..text(
            center.0,
            cell.y + measures::RING_NAME_CENTER,
            short(&device.name, measures::MAX_RING_CHARACTERS),
            out.theme.tray.secondary,
        )
    });
}
