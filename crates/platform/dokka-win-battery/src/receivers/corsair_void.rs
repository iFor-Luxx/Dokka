//! Auriculares Corsair Void con receptor USB.
//!
//! Se envía `[0xC9, 0x64]` como informe de salida y se lee el informe de
//! entrada `[0x64, PB, LL, CC, SS]`; `LL & 0x7F` es el porcentaje.

use dokka_model::BatteryKind;

use crate::hid::{Device, Handle, READ_TIMEOUT_MS};
use crate::reading::{Level, Reading};

const FAMILY: &str = "corsair-void";
const VID: u16 = 0x1B1C;
/// 0A55 probado; el resto comparte familia sin probar.
const PIDS: &[u16] = &[
    0x0A55, 0x0A14, 0x0A16, 0x0A17, 0x0A1A, 0x0A38, 0x0A4F, 0x0A51, 0x0A52, 0x0A75,
];
const PAGE: u16 = 0xFFC5;
const USAGE: u16 = 0x0001;
const CONNECTED: u8 = 177;

pub(crate) fn read(devices: &[Device]) -> Vec<Reading> {
    devices
        .iter()
        .filter(|device| is_target(device))
        .filter_map(read_one)
        .collect()
}

/// Solo las colecciones que coinciden en todo con lo probado.
fn is_target(device: &Device) -> bool {
    device.vid == VID
        && PIDS.contains(&device.pid)
        && device.usage_page == PAGE
        && device.usage == USAGE
        && device.output_len >= 2
        && device.input_len >= 5
}

fn read_one(device: &Device) -> Option<Reading> {
    let handle = Handle::open_io(&device.path)?;
    let mut request = vec![0u8; usize::from(device.output_len)];
    if let Some(slot) = request.first_mut() {
        *slot = 0xC9;
    }
    if let Some(slot) = request.get_mut(1) {
        *slot = 0x64;
    }
    // Si el envío falla no hubo respuesta: conectado pero sin dato.
    let level = if handle.write_output(&request, READ_TIMEOUT_MS) {
        let mut reply = vec![0u8; usize::from(device.input_len)];
        match handle.read_input(&mut reply, READ_TIMEOUT_MS) {
            Some(_) => Some(parse(&reply)?),
            None => None,
        }
    } else {
        None
    };
    Some(Reading {
        id: format!("usb:{FAMILY}:{:04x}:{:04x}", device.vid, device.pid),
        name: name_of(device),
        kind: BatteryKind::Headset,
        level,
    })
}

/// `None` significa «no hay auricular»: se omite la lectura.
fn parse(reply: &[u8]) -> Option<Level> {
    if reply.first() != Some(&0x64) {
        return None;
    }
    if reply.get(3) != Some(&CONNECTED) {
        return None;
    }
    let status = reply.get(4).copied().unwrap_or(0);
    if status == 0 {
        return None;
    }
    let raw = reply.get(2).copied().unwrap_or(0) & 0x7F;
    Some(Level {
        percent: raw.min(100),
        charging: matches!(status, 4 | 5),
    })
}

fn name_of(device: &Device) -> String {
    let name: String = device
        .product
        .replace("Wireless Gaming Dongle", "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if name.is_empty() {
        "Auriculares inalámbricos".to_string()
    } else {
        name
    }
}
