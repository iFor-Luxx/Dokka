//! Ratones con receptor USB (tramas de 17 bytes cuya suma es 0x55).
//!
//! La orden viaja como feature en la colección FF02/0002 y la respuesta
//! se lee en la colección FF01/0000 del mismo aparato.

use std::collections::HashMap;

use dokka_model::BatteryKind;

use crate::hid::{Device, Handle, READ_TIMEOUT_MS};
use crate::reading::{Level, Reading};

const FAMILY: &str = "compx-mouse";
const VID: u16 = 0x25A7;
const PIDS: &[u16] = &[0xFA7E, 0xFAB0, 0xFA07, 0xFA08];
const CMD_PAGE: u16 = 0xFF02;
const CMD_USAGE: u16 = 0x0002;
const RESP_PAGE: u16 = 0xFF01;
const RESP_USAGE: u16 = 0x0000;
const FRAME: usize = 17;
const CHECK: u32 = 0x55;

struct Pair<'a> {
    cmd: &'a Device,
    resp: &'a Device,
}

pub(crate) fn read(devices: &[Device]) -> Vec<Reading> {
    let mut out = Vec::new();
    for pair in pairs(devices) {
        if let Some(reading) = read_one(pair) {
            out.push(reading);
        }
    }
    out
}

/// Junta la colección de órdenes con la de respuestas del mismo aparato.
fn pairs(devices: &[Device]) -> Vec<Pair<'_>> {
    let mut cmds: HashMap<(u16, u16, &str), &Device> = HashMap::new();
    let mut resps: HashMap<(u16, u16, &str), &Device> = HashMap::new();
    for device in devices {
        if device.vid != VID || !PIDS.contains(&device.pid) {
            continue;
        }
        let key = (device.vid, device.pid, device.interface.as_str());
        if device.usage_page == CMD_PAGE
            && device.usage == CMD_USAGE
            && usize::from(device.feature_len) == FRAME
        {
            cmds.insert(key, device);
        } else if device.usage_page == RESP_PAGE
            && device.usage == RESP_USAGE
            && usize::from(device.input_len) == FRAME
        {
            resps.insert(key, device);
        }
    }
    cmds.into_iter()
        .filter_map(|(key, cmd)| resps.get(&key).map(|resp| Pair { cmd, resp }))
        .collect()
}

fn read_one(pair: Pair<'_>) -> Option<Reading> {
    let resp = Handle::open_io(&pair.resp.path)?;
    resp.drain(FRAME);
    let cmd = Handle::open_io(&pair.cmd.path)?;
    // Presencia: sin respuesta o con 0 en el byte 6 no hay mouse.
    if !cmd.set_feature(&frame(0x03)) {
        return None;
    }
    let mut reply = [0u8; FRAME];
    let got = resp.read_input(&mut reply, READ_TIMEOUT_MS)?;
    let present = got >= 7
        && reply.first() == Some(&0x09)
        && reply.get(1) == Some(&0x03)
        && reply.get(6) != Some(&0);
    if !present {
        return None;
    }
    if !cmd.set_feature(&frame(0x04)) {
        return None;
    }
    let mut reply = [0u8; FRAME];
    let got = resp.read_input(&mut reply, READ_TIMEOUT_MS)?;
    Some(Reading {
        id: format!("usb:{FAMILY}:{:04x}:{:04x}", pair.cmd.vid, pair.cmd.pid),
        name: "Mouse inalámbrico".to_string(),
        kind: BatteryKind::Mouse,
        level: battery(&reply, got),
    })
}

/// Nivel de 0 a 10 (x10 = porcentaje); `None` si la trama no vale.
fn battery(reply: &[u8; FRAME], got: usize) -> Option<Level> {
    if got != FRAME || reply[0] != 0x09 || reply[1] != 0x04 || checksum(reply) != CHECK {
        return None;
    }
    let raw = reply[6];
    if raw == 0 || raw > 10 {
        return None;
    }
    let percent = raw * 10;
    Some(Level {
        percent,
        charging: reply[7] != 0 && percent < 100,
    })
}

/// Trama de 17 bytes: `[08, orden, 0..., ajuste]` con suma 0x55.
fn frame(command: u8) -> [u8; FRAME] {
    let mut out = [0u8; FRAME];
    out[0] = 0x08;
    out[1] = command;
    let sum: u32 = out.iter().map(|byte| u32::from(*byte)).sum();
    out[FRAME - 1] = ((CHECK + 256 - sum % 256) % 256) as u8;
    out
}

fn checksum(frame: &[u8; FRAME]) -> u32 {
    frame.iter().map(|byte| u32::from(*byte)).sum::<u32>() % 256
}
