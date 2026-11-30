//! Dibujos de batería ya construidos con los colores del tema.
//!
//! Los aparatos se construyen una vez (seis variantes); el anillo y las
//! baterías dependen del nivel y se construyen al pintar. Hay dos juegos
//! de batería: filas del panel con la tinta del panel (`theme.tray.text`)
//! y barra superior con la de la barra (`theme.menubar.text`), sobre fondo
//! oscuro. El contorno del panel sale del relleno al 55% (dentro del
//! 45-60% de la maqueta) y el de la barra al 75% para verse nítido en
//! pequeño; el rayo es el del tema.

use std::sync::Arc;

use dokka_model::BatteryKind;
use dokka_scene::{Color, Drawing};
use dokka_theme::Theme;

use dokka_icons::{
    BatteryBarColors, BatteryRingColors, battery_accessory_icon, battery_bar_icon,
    battery_gamepad_icon, battery_headset_icon, battery_keyboard_icon, battery_laptop_icon,
    battery_mouse_icon, battery_ring,
};

/// Aparatos y colores de batería con el tema aplicado.
#[derive(Debug, Clone)]
pub struct BatteryPanelIcons {
    devices: [Arc<Drawing>; 6],
    bar: BatteryBarColors,
    bar_menubar: BatteryBarColors,
    ring: BatteryRingColors,
}

impl BatteryPanelIcons {
    pub fn new(theme: &Theme) -> Self {
        let ink = theme.tray.text;
        let outline = with_alpha(ink, PANEL_OUTLINE_ALPHA);
        let menubar_ink = theme.menubar.text;
        let menubar_outline = with_alpha(menubar_ink, MENUBAR_OUTLINE_ALPHA);
        let bolt = theme.tray.circle_active_icon;
        Self {
            devices: [
                Arc::new(battery_laptop_icon(ink)),
                Arc::new(battery_mouse_icon(ink)),
                Arc::new(battery_keyboard_icon(ink)),
                Arc::new(battery_headset_icon(ink)),
                Arc::new(battery_gamepad_icon(ink)),
                Arc::new(battery_accessory_icon(ink)),
            ],
            bar: BatteryBarColors {
                outline,
                fill: ink,
                ok: theme.tray.battery_ok,
                low: theme.tray.battery_low,
                bolt,
            },
            bar_menubar: BatteryBarColors {
                outline: menubar_outline,
                fill: menubar_ink,
                ok: theme.tray.battery_ok,
                low: theme.tray.battery_low,
                bolt,
            },
            ring: BatteryRingColors {
                track: theme.tray.battery_track,
                ok: theme.tray.battery_ok,
                low: theme.tray.battery_low,
            },
        }
    }

    /// Dibujo de línea del aparato.
    pub fn device(&self, kind: BatteryKind) -> &Arc<Drawing> {
        &self.devices[kind_index(kind)]
    }

    /// Anillo con pista y arco proporcional.
    pub fn ring(&self, percent: u8, charging: bool) -> Arc<Drawing> {
        Arc::new(battery_ring(percent, charging, &self.ring))
    }

    /// Batería de la fila de lista del panel.
    pub fn bar(&self, percent: u8, charging: bool) -> Arc<Drawing> {
        Arc::new(battery_bar_icon(percent, charging, &self.bar))
    }

    /// Batería de la barra superior, con la tinta de la barra.
    pub fn menubar(&self, percent: u8, charging: bool) -> Arc<Drawing> {
        Arc::new(battery_bar_icon(percent, charging, &self.bar_menubar))
    }
}

fn kind_index(kind: BatteryKind) -> usize {
    match kind {
        BatteryKind::Computer => 0,
        BatteryKind::Mouse => 1,
        BatteryKind::Keyboard => 2,
        BatteryKind::Headset => 3,
        BatteryKind::Gamepad => 4,
        BatteryKind::Other => 5,
    }
}

/// Opacidad del contorno respecto al relleno, en tanto por ciento:
/// panel tenue y barra superior más marcada para verse nítida en pequeño.
const PANEL_OUTLINE_ALPHA: u8 = 55;
const MENUBAR_OUTLINE_ALPHA: u8 = 75;

/// Mismo color con otra opacidad en tanto por ciento.
fn with_alpha(color: Color, percent: u8) -> Color {
    Color {
        alpha: ((color.alpha as u16 * percent as u16 / 100) as u8).max(1),
        ..color
    }
}
