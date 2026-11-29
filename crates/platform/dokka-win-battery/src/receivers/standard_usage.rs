//! Batería estándar HID («Battery Strength», página 06 uso 20).
//!
//! Sirve para cualquier marca; solo lee informes de feature o de
//! entrada. Lo que es Bluetooth lo cubre `standard/`.

use dokka_model::BatteryKind;

use crate::hid::{self, Device};
use crate::reading::{Level, Reading};

const FAMILY: &str = "standard-usage";

pub(crate) fn read(devices: &[Device]) -> Vec<Reading> {
    let mut out = Vec::new();
    for device in devices {
        if is_bluetooth(&device.path) {
            continue;
        }
        if let Some(reading) = read_one(device) {
            out.push(reading);
        }
    }
    out
}

/// Las rutas Bluetooth llevan su GUID de servicio; son de `standard/`.
fn is_bluetooth(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    lower.contains("{00001124-") || lower.contains("{00001812-")
}

fn read_one(device: &Device) -> Option<Reading> {
    let percent = hid::read_percent(&device.path, device.feature_len, device.input_len)?;
    Some(Reading {
        id: format!("usb:{FAMILY}:{:04x}:{:04x}", device.vid, device.pid),
        name: product_name(device),
        kind: kind_of(device.usage_page, device.usage),
        level: Some(Level {
            percent,
            charging: false,
        }),
    })
}

fn product_name(device: &Device) -> String {
    if device.product.is_empty() {
        "Dispositivo HID".to_string()
    } else {
        device.product.clone()
    }
}

/// Clase de aparato según la colección; lo demás es `Other`.
fn kind_of(page: u16, usage: u16) -> BatteryKind {
    match (page, usage) {
        (0x01, 0x02) => BatteryKind::Mouse,
        (0x01, 0x06) => BatteryKind::Keyboard,
        (0x01, 0x04) | (0x01, 0x05) => BatteryKind::Gamepad,
        (0x0B, 0x05) => BatteryKind::Headset,
        _ => BatteryKind::Other,
    }
}
