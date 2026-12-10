//! Textos sueltos del panel.

use dokka_model::EnergyMode;
use dokka_scene::{Color, Text, TextAlign};
use dokka_theme::battery_panel as measures;

pub(crate) fn text(x: f32, center_y: f32, content: impl Into<String>, color: Color) -> Text {
    Text {
        x,
        center_y,
        content: content.into(),
        size: measures::TEXT_SIZE,
        is_bold: false,
        color,
        align: TextAlign::Left,
    }
}

pub(crate) fn mode_label(mode: EnergyMode) -> &'static str {
    match mode {
        EnergyMode::Automatic => measures::MODE_AUTOMATIC,
        EnergyMode::LowPower => measures::MODE_LOW,
        EnergyMode::HighPower => measures::MODE_HIGH,
    }
}

/// "1 h 10 min para cargarse".
pub(crate) fn charge_label(minutes: u16) -> String {
    match (minutes / 60, minutes % 60) {
        (0, rest) => format!("{rest} min para cargarse"),
        (hours, 0) => format!("{hours} h para cargarse"),
        (hours, rest) => format!("{hours} h {rest} min para cargarse"),
    }
}

/// Nombre recortado con "…".
pub(crate) fn short(name: &str, maximum: usize) -> String {
    if name.chars().count() <= maximum {
        return name.to_owned();
    }
    let kept: String = name.chars().take(maximum.saturating_sub(1)).collect();
    format!("{}…", kept.trim_end())
}
