//! Posiciones del panel, calculadas igual para el dibujo, los toques y el
//! tamaño.

use dokka_model::{BatteryKind, BatteryPanelStyle, DeviceBattery, EnergyMode};
use dokka_scene::Rect;
use dokka_theme::battery_panel as measures;

use super::{BatteryHit, BatteryPanelProps};

/// Todo lo que ocupa sitio, en coordenadas del dibujo.
#[derive(Debug, Default)]
pub(crate) struct Layout {
    /// Línea del tiempo de carga, si la hay.
    pub charge_line: Option<f32>,
    /// Alturas de las rayas.
    pub lines: Vec<f32>,
    /// Textos de apartado: centro, contenido y si va en negrita.
    pub headings: Vec<(f32, &'static str, bool)>,
    /// Filas pulsables.
    pub rows: Vec<(BatteryHit, Rect)>,
    /// Filas de aparatos (no se pulsan) con su posición en `devices`.
    pub devices: Vec<(usize, Rect)>,
    /// Celdas de los anillos con su posición en `devices`.
    pub rings: Vec<(usize, Rect)>,
    /// Alto total del panel.
    pub height: f32,
}

/// El equipo, si está entre los aparatos.
pub(crate) fn computer(devices: &[DeviceBattery]) -> Option<&DeviceBattery> {
    devices
        .iter()
        .find(|device| device.kind == BatteryKind::Computer)
}

fn row(bounds: Rect, y: f32, height: f32) -> Rect {
    Rect {
        x: bounds.x + measures::HIGHLIGHT_MARGIN,
        y,
        width: bounds.width - measures::HIGHLIGHT_MARGIN * 2.0,
        height,
    }
}

pub(crate) fn layout(bounds: Rect, props: &BatteryPanelProps) -> Layout {
    let mut out = Layout::default();
    let mut last = bounds.y + measures::TITLE_CENTER;
    if computer(props.devices).is_some() {
        last = bounds.y + measures::SOURCE_CENTER;
        if props.plugged && props.minutes_to_full.is_some() {
            last += measures::HEADER_LINE;
            out.charge_line = Some(last);
        }
    }
    let mut line = last + measures::HEADER_END;
    out.lines.push(line);
    line = match props.style {
        BatteryPanelStyle::List => list(&mut out, bounds, line, props),
        BatteryPanelStyle::Rings => rings(&mut out, bounds, line, props.devices.len()),
    };
    // La última fila queda a la misma distancia del borde de abajo que de los
    // lados, para que su esquina sea concéntrica con la del panel.
    let top = line + measures::SECTION_END;
    out.rows.push((
        BatteryHit::Settings,
        row(bounds, top, measures::SETTINGS_HEIGHT),
    ));
    out.height = top + measures::SETTINGS_HEIGHT + measures::HIGHLIGHT_MARGIN - bounds.y;
    out
}

/// Modos, aparatos y apps; devuelve la última raya.
fn list(out: &mut Layout, bounds: Rect, mut line: f32, props: &BatteryPanelProps) -> f32 {
    let has_computer = computer(props.devices).is_some();
    // Sin equipo no hay modos que cambiar: solo aparatos y ajustes.
    if has_computer && props.mode.is_some() {
        let mut top = heading(out, line, measures::MODE_TITLE);
        for mode in EnergyMode::ALL {
            let area = row(bounds, top, measures::ROW_HEIGHT);
            out.rows.push((BatteryHit::Mode(mode), area));
            top += measures::ROW_HEIGHT;
        }
        line = end(out, top);
    }
    let others: Vec<usize> = props
        .devices
        .iter()
        .enumerate()
        .filter(|(_, device)| device.kind != BatteryKind::Computer)
        .map(|(index, _)| index)
        .collect();
    if !others.is_empty() {
        let mut top = heading(out, line, measures::DEVICES_TITLE);
        for index in others {
            out.devices
                .push((index, row(bounds, top, measures::ROW_HEIGHT)));
            top += measures::ROW_HEIGHT;
        }
        line = end(out, top);
    }
    // Sin equipo tampoco hay modos ni apps que mostrar.
    if !has_computer {
        return line;
    }
    if props.apps.is_empty() {
        let center = line + measures::AFTER_LINE;
        out.headings.push((center, measures::NO_APPS, false));
        let next = center + measures::AFTER_LINE;
        out.lines.push(next);
        return next;
    }
    let mut top = heading(out, line, measures::APPS_TITLE);
    for index in 0..props.apps.len() {
        let area = row(bounds, top, measures::ROW_HEIGHT);
        out.rows.push((BatteryHit::App(index), area));
        top += measures::ROW_HEIGHT;
    }
    end(out, top)
}

/// Título de apartado bajo una raya; devuelve dónde empiezan sus filas.
fn heading(out: &mut Layout, line: f32, title: &'static str) -> f32 {
    let center = line + measures::AFTER_LINE;
    out.headings.push((center, title, true));
    center + measures::AFTER_TITLE
}

/// Raya tras la última fila de un apartado.
fn end(out: &mut Layout, bottom: f32) -> f32 {
    let line = bottom + measures::SECTION_END;
    out.lines.push(line);
    line
}

/// Rejilla de anillos; devuelve la raya que la cierra.
fn rings(out: &mut Layout, bounds: Rect, line: f32, count: usize) -> f32 {
    if count == 0 {
        return line;
    }
    let width = (bounds.width - measures::HIGHLIGHT_MARGIN * 2.0) / measures::RING_COLUMNS as f32;
    let top = line + measures::RING_PADDING;
    for index in 0..count {
        let column = (index % measures::RING_COLUMNS) as f32;
        let level = (index / measures::RING_COLUMNS) as f32;
        let cell = Rect {
            x: bounds.x + measures::HIGHLIGHT_MARGIN + column * width,
            y: top + level * measures::RING_CELL_HEIGHT,
            width,
            height: measures::RING_CELL_HEIGHT,
        };
        out.rings.push((index, cell));
    }
    let levels = count.div_ceil(measures::RING_COLUMNS) as f32;
    end(out, top + levels * measures::RING_CELL_HEIGHT)
}
