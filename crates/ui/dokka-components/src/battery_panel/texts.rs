//! Textos del panel de batería: título, porcentajes y líneas pequeñas.
//!
//! La línea pequeña es el tipo ("Audífonos", …), "Cargando" si carga o
//! "Hace N min" / "Dato de hace N min" si el dato es viejo. Cargando manda.

use dokka_model::{BatteryKind, DeviceBattery};
use dokka_scene::{Rect, Text, TextAlign};
use dokka_theme::{Theme, battery_panel as measures, tray_glass as glass};

use super::layout::{battery_in, circle_in, list_row, ring_cell, ring_in, title_row};

/// Título más dos líneas por anillo o cuatro por fila de lista.
pub(crate) fn panel_texts(
    theme: &Theme,
    bounds: Rect,
    devices: &[DeviceBattery],
    is_rings: bool,
) -> Vec<Text> {
    let mut out = Vec::with_capacity(1 + devices.len() * 4);
    let title = title_row(bounds);
    out.push(Text {
        x: title.x + glass::ROW_MARGIN + glass::ROW_INSET,
        center_y: title.y + title.height / 2.0,
        content: measures::TITLE.to_owned(),
        size: measures::TITLE_SIZE,
        is_bold: true,
        color: theme.tray.text,
        align: TextAlign::Left,
    });
    for (index, device) in devices.iter().enumerate() {
        if is_rings {
            ring_texts(theme, &mut out, bounds, index, device);
        } else {
            list_texts(theme, &mut out, bounds, index, device);
        }
    }
    out
}

fn ring_texts(
    theme: &Theme,
    out: &mut Vec<Text>,
    bounds: Rect,
    index: usize,
    device: &DeviceBattery,
) {
    let cell = ring_cell(bounds, index);
    let ring = ring_in(cell);
    let percent_y = ring.y + ring.height + measures::RING_PERCENT_GAP;
    out.push(Text {
        x: cell.x + cell.width / 2.0,
        center_y: percent_y + measures::RING_PERCENT_HEIGHT / 2.0,
        content: format!("{}%", device.percent.min(100)),
        size: measures::PERCENT_SIZE,
        is_bold: true,
        color: theme.tray.text,
        align: TextAlign::Center,
    });
    let detail_y = percent_y + measures::RING_PERCENT_HEIGHT + measures::RING_DETAIL_GAP;
    out.push(Text {
        x: cell.x + cell.width / 2.0,
        center_y: detail_y + measures::RING_DETAIL_HEIGHT / 2.0,
        content: ring_detail(device),
        size: measures::DETAIL_SIZE,
        is_bold: false,
        color: theme.tray.secondary,
        align: TextAlign::Center,
    });
}

fn list_texts(
    theme: &Theme,
    out: &mut Vec<Text>,
    bounds: Rect,
    index: usize,
    device: &DeviceBattery,
) {
    let row = list_row(bounds, index);
    let circle = circle_in(row);
    let battery = battery_in(row);
    let left = circle.x + circle.width + measures::LIST_TEXT_GAP;
    out.push(Text {
        x: left,
        center_y: row.y + row.height / 2.0 - 11.0,
        content: short_name(&device.name),
        size: measures::TITLE_SIZE,
        is_bold: false,
        color: theme.tray.text,
        align: TextAlign::Left,
    });
    out.push(Text {
        x: left,
        center_y: row.y + row.height / 2.0 + 11.0,
        content: list_detail(device),
        size: measures::DETAIL_SIZE,
        is_bold: false,
        color: theme.tray.secondary,
        align: TextAlign::Left,
    });
    out.push(Text {
        x: battery.x - measures::LIST_TEXT_GAP - measures::LIST_PERCENT_WIDTH / 2.0,
        center_y: row.y + row.height / 2.0,
        content: format!("{}%", device.percent.min(100)),
        size: measures::TITLE_SIZE,
        is_bold: false,
        color: theme.tray.text,
        align: TextAlign::Center,
    });
}

/// Tipo, "Cargando" o "Hace N min".
fn ring_detail(device: &DeviceBattery) -> String {
    if device.charging {
        return measures::CHARGING_LABEL.to_owned();
    }
    if let Some(minutes) = device.stale_minutes {
        return format!("Hace {minutes} min");
    }
    kind_label(device.kind).to_owned()
}

/// Tipo, "Cargando" o "Dato de hace N min".
fn list_detail(device: &DeviceBattery) -> String {
    if device.charging {
        return measures::CHARGING_LABEL.to_owned();
    }
    if let Some(minutes) = device.stale_minutes {
        return format!("Dato de hace {minutes} min");
    }
    kind_label(device.kind).to_owned()
}

pub(crate) fn kind_label(kind: BatteryKind) -> &'static str {
    match kind {
        BatteryKind::Computer => measures::KIND_COMPUTER,
        BatteryKind::Mouse => measures::KIND_MOUSE,
        BatteryKind::Keyboard => measures::KIND_KEYBOARD,
        BatteryKind::Headset => measures::KIND_HEADSET,
        BatteryKind::Gamepad => measures::KIND_GAMEPAD,
        BatteryKind::Other => measures::KIND_OTHER,
    }
}

fn short_name(name: &str) -> String {
    let trimmed = name.trim();
    if trimmed.chars().count() <= measures::MAX_NAME_CHARACTERS {
        return if trimmed.is_empty() {
            kind_fallback()
        } else {
            trimmed.to_owned()
        };
    }
    let kept: String = trimmed
        .chars()
        .take(measures::MAX_NAME_CHARACTERS - 1)
        .collect();
    format!("{}…", kept.trim_end())
}

fn kind_fallback() -> String {
    measures::KIND_OTHER.to_owned()
}
