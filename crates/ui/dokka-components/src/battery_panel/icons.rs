//! Dibujos de batería ya construidos con los colores del tema.
//!
//! Los aparatos se construyen una vez (seis variantes); el anillo, la
//! batería con número y los modos se construyen al pintar. La batería de la
//! barra superior usa la tinta de la barra (`theme.menubar.text`).

use std::sync::Arc;

use dokka_model::{BatteryKind, EnergyMode};
use dokka_scene::{Color, Drawing, Shape};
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
    bar_menubar: BatteryBarColors,
    ring: BatteryRingColors,
    ink: Color,
    /// Azul del modo elegido: el azul de selección del tema.
    chosen: Color,
    /// Blanco del icono del modo elegido y del número sobre oscuro.
    number_light: Color,
    /// Tinta oscura del número sobre el relleno claro.
    number_dark: Color,
}

impl BatteryPanelIcons {
    /// Cuánto se corre el número a la izquierda para quedar en el cuerpo.
    pub(crate) const PILL_NUMBER_SHIFT: f32 = 0.05;

    pub fn new(theme: &Theme) -> Self {
        let ink = theme.tray.text;
        let menubar_ink = theme.menubar.text;
        Self {
            devices: [
                Arc::new(battery_laptop_icon(ink)),
                Arc::new(battery_mouse_icon(ink)),
                Arc::new(battery_keyboard_icon(ink)),
                Arc::new(battery_headset_icon(ink)),
                Arc::new(battery_gamepad_icon(ink)),
                Arc::new(battery_accessory_icon(ink)),
            ],
            bar_menubar: BatteryBarColors {
                outline: with_alpha(menubar_ink, MENUBAR_OUTLINE_ALPHA),
                fill: menubar_ink,
                ok: theme.tray.battery_ok,
                low: theme.tray.battery_low,
                bolt: theme.tray.circle_active_icon,
            },
            ring: BatteryRingColors {
                track: theme.tray.battery_track,
                ok: theme.tray.battery_ok,
                low: theme.tray.battery_low,
            },
            ink,
            chosen: theme.tray.circle_active,
            number_light: theme.tray.battery_number_light,
            number_dark: theme.tray.battery_number_dark,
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

    /// Batería con el número dentro: relleno según el nivel.
    pub(crate) fn pill(&self, percent: u8, charging: bool) -> Arc<Drawing> {
        let fill = if charging {
            self.ring.ok
        } else if percent <= 20 {
            self.ring.low
        } else {
            self.ink
        };
        let level = f32::from(percent.min(100)) / 100.0;
        let capsule = |width, color| Shape::RoundedRect {
            x: 2.0,
            y: 27.0,
            width,
            height: 46.0,
            radius: 15.0,
            color,
        };
        Arc::new(Drawing {
            shapes: vec![
                capsule(86.0, with_alpha(self.ink, 35)),
                capsule((86.0 * level).max(30.0), fill),
                Shape::RoundedRect {
                    x: 91.0,
                    y: 42.0,
                    width: 6.0,
                    height: 16.0,
                    radius: 3.0,
                    color: with_alpha(self.ink, 45),
                },
            ],
        })
    }

    /// Color del número dentro de la batería: oscuro solo sobre el relleno
    /// claro; sobre rojo o verde, siempre claro.
    pub(crate) fn pill_ink(&self, percent: u8, charging: bool) -> Color {
        if self.ink.red > 128 && !charging && percent > 20 {
            self.number_dark
        } else {
            self.number_light
        }
    }

    /// Batería pequeña de cada modo: llena, casi vacía o con flechas.
    pub(crate) fn mode(&self, mode: EnergyMode, chosen: bool) -> Arc<Drawing> {
        let ink = if chosen { self.number_light } else { self.ink };
        let line = |from, to| Shape::Line {
            from,
            to,
            width: 6.0,
            color: ink,
        };
        let mut shapes = vec![
            line((14.0, 28.0), (78.0, 28.0)),
            line((14.0, 72.0), (78.0, 72.0)),
            line((6.0, 36.0), (6.0, 64.0)),
            line((86.0, 36.0), (86.0, 64.0)),
            line((6.0, 36.0), (14.0, 28.0)),
            line((78.0, 28.0), (86.0, 36.0)),
            line((6.0, 64.0), (14.0, 72.0)),
            line((78.0, 72.0), (86.0, 64.0)),
            line((96.0, 44.0), (96.0, 56.0)),
        ];
        let block = |width| Shape::RoundedRect {
            x: 15.0,
            y: 37.0,
            width,
            height: 26.0,
            radius: 4.0,
            color: ink,
        };
        match mode {
            EnergyMode::Automatic => shapes.push(block(62.0)),
            EnergyMode::LowPower => shapes.push(block(18.0)),
            EnergyMode::HighPower => {
                for x in [18.0, 39.0, 60.0] {
                    shapes.push(Shape::Triangle {
                        points: [(x, 37.0), (x + 17.0, 50.0), (x, 63.0)],
                        color: ink,
                    });
                }
            }
        }
        Arc::new(Drawing { shapes })
    }

    /// Color del círculo del modo: azul si está elegido, suave si no.
    pub(crate) fn mode_circle(&self, chosen: bool, idle: Color) -> Color {
        if chosen { self.chosen } else { idle }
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

/// Opacidad del contorno de la barra, para verse nítido en pequeño.
const MENUBAR_OUTLINE_ALPHA: u8 = 75;

/// Mismo color con otra opacidad en tanto por ciento.
fn with_alpha(color: Color, percent: u8) -> Color {
    Color {
        alpha: ((color.alpha as u16 * percent as u16 / 100) as u8).max(1),
        ..color
    }
}
