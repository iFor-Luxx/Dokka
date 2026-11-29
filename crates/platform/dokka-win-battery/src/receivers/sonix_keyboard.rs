//! Teclado inalámbrico con receptor USB (tramas de 33 bytes).
//!
//! Exige VID, PID, página de uso y longitudes exactas porque otros
//! aparatos comparten el mismo identificador.

use dokka_model::BatteryKind;

use crate::hid::{Device, Handle, READ_TIMEOUT_MS};
use crate::reading::{Level, Reading};

const FAMILY: &str = "sonix-keyboard";
const VID: u16 = 0x05AC;
const PID: u16 = 0x024F;
const PAGE: u16 = 0xFF60;
const USAGE: u16 = 0x0061;
const LEN: usize = 33;

pub(crate) fn read(devices: &[Device]) -> Vec<Reading> {
    devices
        .iter()
        .filter(|device| is_target(device))
        .filter_map(read_one)
        .collect()
}

fn is_target(device: &Device) -> bool {
    device.vid == VID
        && device.pid == PID
        && device.usage_page == PAGE
        && device.usage == USAGE
        && usize::from(device.input_len) == LEN
        && usize::from(device.output_len) == LEN
}

fn read_one(device: &Device) -> Option<Reading> {
    let handle = Handle::open_io(&device.path)?;
    let mut request = [0u8; LEN];
    request[1] = 0x20;
    request[2] = 0x01;
    let sum: u32 = request[1..32].iter().map(|byte| u32::from(*byte)).sum();
    request[32] = (sum % 256) as u8;
    // Si el envío o la lectura fallan, sigue conectado pero sin dato.
    let level = if handle.write_output(&request, READ_TIMEOUT_MS) {
        let mut reply = [0u8; LEN];
        match handle.read_input(&mut reply, READ_TIMEOUT_MS) {
            Some(_) => parse(&reply),
            None => None,
        }
    } else {
        None
    };
    Some(Reading {
        id: format!("usb:{FAMILY}:{VID:04x}:{PID:04x}"),
        name: "Teclado inalámbrico".to_string(),
        kind: BatteryKind::Keyboard,
        level,
    })
}

/// Tras el report id: `20 01 00 LL`; `LL` 1..100 es el porcentaje.
fn parse(reply: &[u8; LEN]) -> Option<Level> {
    if reply[1] != 0x20 || reply[2] != 0x01 || reply[3] != 0x00 {
        return None;
    }
    let percent = reply[4];
    if percent == 0 || percent > 100 {
        return None;
    }
    Some(Level {
        percent,
        charging: false,
    })
}
