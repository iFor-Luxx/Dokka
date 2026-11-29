//! Accesorios Bluetooth con nivel de batería publicado por Windows.
//!
//! Windows expone el nivel de algunos accesorios como propiedad del aparato
//! (un byte de 0 a 100). Se enumeran los aparatos presentes con SetupAPI y se
//! agrupa por `ContainerId` para no contar dos veces el mismo accesorio.

use std::collections::HashSet;

use dokka_model::BatteryKind;
use windows::Win32::Devices::DeviceAndDriverInstallation::{
    HDEVINFO, SP_DEVINFO_DATA, SPDRP_CLASS, SPDRP_DEVICEDESC, SPDRP_FRIENDLYNAME,
};
use windows::Win32::Foundation::DEVPROPKEY;
use windows::core::GUID;

use super::device_list::{DeviceList, device_at, instance_id, property_bytes, registry_string};
use crate::reading::{Level, Reading};

/// Nivel de batería del aparato: un byte de 0 a 100.
const BATTERY_LEVEL_KEY: DEVPROPKEY = DEVPROPKEY {
    fmtid: GUID::from_u128(0x104e_a319_6ee2_4701_bd47_8ddb_f425_bbe5),
    pid: 2,
};
/// El aparato declara si sigue conectado.
const IS_CONNECTED_KEY: DEVPROPKEY = DEVPROPKEY {
    fmtid: GUID::from_u128(0x83da_6326_97a6_4088_9453_a192_3f57_3b29),
    pid: 15,
};
/// Agrupa las funciones del mismo accesorio físico.
const CONTAINER_ID_KEY: DEVPROPKEY = DEVPROPKEY {
    fmtid: GUID::from_u128(0x8c7e_d8ab_c5ed_4b70_8832_cfc0_2b28_7584),
    pid: 2,
};

/// Aparatos presentes con batería conocida. Sin lista, vacío con aviso.
pub(crate) fn read() -> Vec<Reading> {
    let Some(list) = DeviceList::open() else {
        eprintln!("Dokka no pudo enumerar los aparatos Bluetooth");
        return Vec::new();
    };
    let mut readings = Vec::new();
    let mut seen = HashSet::new();
    let mut index = 0_u32;
    while let Some(data) = device_at(list.handle(), index) {
        if let Some(reading) = device_reading(list.handle(), &data, &mut seen) {
            readings.push(reading);
        }
        let Some(next) = index.checked_add(1) else {
            break;
        };
        index = next;
    }
    readings
}

/// Un aparato con batería; se omite si no está conectado o ya se contó.
fn device_reading(
    list: HDEVINFO,
    data: &SP_DEVINFO_DATA,
    seen: &mut HashSet<String>,
) -> Option<Reading> {
    let percent = battery_percent(list, data)?;
    if is_disconnected(list, data) {
        return None;
    }
    let container = container_id(list, data);
    let instance = instance_id(list, data);
    let key = container.or(instance.clone())?;
    if !seen.insert(key.clone()) {
        return None;
    }
    let name = registry_string(list, data, SPDRP_FRIENDLYNAME)
        .or_else(|| registry_string(list, data, SPDRP_DEVICEDESC))
        .or(instance)
        .unwrap_or(key.clone());
    let class = registry_string(list, data, SPDRP_CLASS).unwrap_or_default();
    Some(Reading {
        id: format!("bt:{key}"),
        kind: guess_kind(&format!("{name} {class}")),
        name,
        level: Some(Level {
            percent,
            charging: false,
        }),
    })
}

/// Nivel de 0 a 100 si el aparato publica un solo byte válido.
fn battery_percent(list: HDEVINFO, data: &SP_DEVINFO_DATA) -> Option<u8> {
    let bytes = property_bytes(list, data, &BATTERY_LEVEL_KEY)?;
    let &[percent] = bytes.as_slice() else {
        return None;
    };
    (percent <= 100).then_some(percent)
}

/// `true` solo si el aparato declara que ya no está conectado.
fn is_disconnected(list: HDEVINFO, data: &SP_DEVINFO_DATA) -> bool {
    property_bytes(list, data, &IS_CONNECTED_KEY)
        .as_ref()
        .and_then(|bytes| bytes.first())
        .is_some_and(|flag| *flag == 0)
}

/// `ContainerId` como texto para agrupar el mismo accesorio.
fn container_id(list: HDEVINFO, data: &SP_DEVINFO_DATA) -> Option<String> {
    let bytes = property_bytes(list, data, &CONTAINER_ID_KEY)?;
    let bytes: [u8; 16] = bytes.try_into().ok()?;
    Some(format!(
        "{:?}",
        GUID::from_values(
            u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
            u16::from_le_bytes([bytes[4], bytes[5]]),
            u16::from_le_bytes([bytes[6], bytes[7]]),
            [
                bytes[8], bytes[9], bytes[10], bytes[11], bytes[12], bytes[13], bytes[14],
                bytes[15],
            ],
        )
    ))
}

/// Clase de aparato por su nombre y clase, con prudencia: si no, `Other`.
fn guess_kind(label: &str) -> BatteryKind {
    let label = label.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|word| label.contains(word));
    if has(&["mouse", "ratón", "raton"]) {
        BatteryKind::Mouse
    } else if has(&["keyboard", "teclado"]) {
        BatteryKind::Keyboard
    } else if has(&[
        "headset",
        "headphone",
        "auricular",
        "airpods",
        "earbuds",
        "earphone",
    ]) {
        BatteryKind::Headset
    } else if has(&["gamepad", "controller", "joystick", "mando", "xbox"])
        || has(&["playstation", "dualshock", "dualsense", "joy-con", "joycon"])
    {
        BatteryKind::Gamepad
    } else {
        BatteryKind::Other
    }
}
