use std::sync::Arc;

use dokka_model::{BatteryPanelStyle, DeviceBattery};
use dokka_scene::{Dot, Icon, IconImage, Overlay, Panel, PieceOwners, Rect, Size};
use dokka_theme::{Theme, battery_panel as measures};

use super::layout::{battery_in, circle_in, list_row, ring_cell, ring_in};
use super::texts::panel_texts;
use super::{BatteryPanelIcons, BatteryPanelProps};

/// Tamaño del panel para estos aparatos y estilo (vacío: solo el título).
pub fn battery_panel_size(style: BatteryPanelStyle, count: usize) -> Size {
    Size {
        width: measures::PANEL_WIDTH,
        height: match style {
            BatteryPanelStyle::Rings => measures::rings_height(count),
            BatteryPanelStyle::List => measures::list_height(count),
        },
    }
}

/// Un solo cristal oscuro Tahoe: título "Batería" y rejilla de anillos o
/// filas con círculo, nombre, porcentaje y batería. Sin aparatos, el título.
pub fn battery_panel(
    theme: &Theme,
    icons: &BatteryPanelIcons,
    bounds: Rect,
    props: &BatteryPanelProps,
) -> Overlay {
    let is_rings = props.style == BatteryPanelStyle::Rings;
    let (dots, panel_icons) = if is_rings {
        rings(theme, icons, bounds, props.devices)
    } else {
        rows(theme, icons, bounds, props.devices)
    };
    Overlay {
        panel: glass_panel(theme, bounds),
        tiles: Vec::new(),
        liquid: Vec::new(),
        fused: Vec::new(),
        panel_shadow: None,
        tile_shadow: None,
        lift_shadow: None,
        pill: None,
        highlight: None,
        flat_panels: Vec::new(),
        dividers: Vec::new(),
        cursors: Vec::new(),
        dots,
        pointer: None,
        texts: panel_texts(theme, bounds, props.devices, is_rings),
        icons: panel_icons,
        thumbnails: Vec::new(),
        controls: None,
        owners: PieceOwners::default(),
        opacity: 1.0,
        scale: 1.0,
        origin: (0.0, 0.0),
    }
}

/// Anillo con el dibujo del aparato dentro, por cada aparato.
fn rings(
    theme: &Theme,
    icons: &BatteryPanelIcons,
    bounds: Rect,
    devices: &[DeviceBattery],
) -> (Vec<Dot>, Vec<Icon>) {
    let dots = Vec::new();
    let mut panel_icons = Vec::with_capacity(devices.len() * 2);
    for (index, device) in devices.iter().enumerate() {
        let cell = ring_cell(bounds, index);
        let ring = ring_in(cell);
        panel_icons.push(Icon {
            x: ring.x,
            y: ring.y,
            side: ring.width,
            image: Some(IconImage::Drawing(
                icons.ring(device.percent, device.charging),
            )),
            placeholder: theme.tray.panel,
            placeholder_radius: 0.0,
        });
        let side = measures::RING_DEVICE_SIDE;
        panel_icons.push(Icon {
            x: ring.x + (ring.width - side) / 2.0,
            y: ring.y + (ring.height - side) / 2.0,
            side,
            image: Some(IconImage::Drawing(Arc::clone(icons.device(device.kind)))),
            placeholder: theme.tray.panel,
            placeholder_radius: 0.0,
        });
    }
    (dots, panel_icons)
}

/// Círculo con dibujo, nombre y porcentaje con batería por fila.
fn rows(
    theme: &Theme,
    icons: &BatteryPanelIcons,
    bounds: Rect,
    devices: &[DeviceBattery],
) -> (Vec<Dot>, Vec<Icon>) {
    let mut dots = Vec::new();
    let mut panel_icons = Vec::with_capacity(devices.len() * 2);
    for (index, device) in devices.iter().enumerate() {
        let row = list_row(bounds, index);
        let circle = circle_in(row);
        let battery = battery_in(row);
        dots.push(Dot {
            x: circle.x,
            y: circle.y,
            diameter: circle.width,
            color: theme.tray.circle,
        });
        panel_icons.push(Icon {
            x: circle.x + (circle.width - measures::LIST_CIRCLE_ICON) / 2.0,
            y: circle.y + (circle.height - measures::LIST_CIRCLE_ICON) / 2.0,
            side: measures::LIST_CIRCLE_ICON,
            image: Some(IconImage::Drawing(Arc::clone(icons.device(device.kind)))),
            placeholder: theme.tray.panel,
            placeholder_radius: 0.0,
        });
        panel_icons.push(Icon {
            x: battery.x,
            y: battery.y,
            side: battery.width,
            image: Some(IconImage::Drawing(
                icons.bar(device.percent, device.charging),
            )),
            placeholder: theme.tray.panel,
            placeholder_radius: 0.0,
        });
    }
    (dots, panel_icons)
}

fn glass_panel(theme: &Theme, bounds: Rect) -> Panel {
    Panel {
        bounds,
        corner_radius: capped(bounds, measures::PANEL_RADIUS),
        border_width: measures::PANEL_BORDER_WIDTH,
        tint: theme.tray.panel,
        border: theme.tray.panel_border,
    }
}

fn capped(tile: Rect, maximum: f32) -> f32 {
    if tile.width <= 0.0 || tile.height <= 0.0 {
        return 0.0;
    }
    maximum
        .min(tile.width / 2.0)
        .min(tile.height / 2.0)
        .max(0.0)
}
