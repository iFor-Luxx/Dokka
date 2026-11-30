//! Lectura del uso estándar «Battery Strength» (página 06, uso 20).
//!
//! Solo lee; nunca cambia nada del aparato.

use windows::Win32::Devices::HumanInterfaceDevice::{
    HIDP_STATUS_SUCCESS, HIDP_VALUE_CAPS, HidD_FreePreparsedData, HidD_GetPreparsedData,
    HidP_Feature, HidP_GetSpecificValueCaps, HidP_GetUsageValue, HidP_Input, PHIDP_PREPARSED_DATA,
};

use super::handle::Handle;

const PAGE: u16 = 0x06;
const USAGE: u16 = 0x20;

/// Porcentaje 0..100 de «Battery Strength»; `None` si no se pudo leer.
pub(crate) fn read_percent(path: &str, feature_len: u16, input_len: u16) -> Option<u8> {
    let handle = Handle::open_io(path)?;
    let mut preparsed = PHIDP_PREPARSED_DATA::default();
    // SAFETY: `preparsed` solo se usa entre su creación y su liberación.
    let ok = unsafe { HidD_GetPreparsedData(handle.raw(), &mut preparsed) };
    if !ok || preparsed.0 == 0 {
        return None;
    }
    let found = read_with(&handle, preparsed, true, feature_len)
        .or_else(|| read_with(&handle, preparsed, false, input_len));
    // SAFETY: `preparsed` vino de `HidD_GetPreparsedData` y sigue sin liberar.
    unsafe { HidD_FreePreparsedData(preparsed) };
    found
}

/// Lee el uso por feature o por entrada, con su escala a 0..100.
fn read_with(
    handle: &Handle,
    preparsed: PHIDP_PREPARSED_DATA,
    feature: bool,
    len: u16,
) -> Option<u8> {
    let (report_id, link, min, max) = value_caps(preparsed, feature)?;
    let mut report = vec![0u8; usize::from(len)];
    *report.first_mut()? = report_id;
    let ok = if feature {
        handle.get_feature(&mut report)
    } else {
        handle.input_report(&mut report)
    };
    if !ok {
        return None;
    }
    let mut value = 0u32;
    let kind = if feature { HidP_Feature } else { HidP_Input };
    // SAFETY: `report` trae el informe pedido y `preparsed` sigue abierto.
    let status = unsafe {
        HidP_GetUsageValue(
            kind,
            PAGE,
            Some(link),
            USAGE,
            &mut value,
            preparsed,
            &report,
        )
    };
    if status != HIDP_STATUS_SUCCESS {
        return None;
    }
    scale(value, min, max)
}

/// Primera capacidad que declara «Battery Strength» en ese tipo de informe.
fn value_caps(preparsed: PHIDP_PREPARSED_DATA, feature: bool) -> Option<(u8, u16, i32, i32)> {
    let kind = if feature { HidP_Feature } else { HidP_Input };
    let mut room: u16 = 64;
    let mut caps = vec![HIDP_VALUE_CAPS::default(); usize::from(room)];
    // SAFETY: `preparsed` lo entregó el controlador; `caps` tiene `room` huecos.
    let status = unsafe {
        HidP_GetSpecificValueCaps(
            kind,
            Some(PAGE),
            None,
            Some(USAGE),
            caps.as_mut_ptr(),
            &mut room,
            preparsed,
        )
    };
    if status != HIDP_STATUS_SUCCESS || room == 0 {
        return None;
    }
    let cap = caps.first().copied()?;
    Some((
        cap.ReportID,
        cap.LinkCollection,
        cap.LogicalMin,
        cap.LogicalMax,
    ))
}

/// Escala el valor con su mínimo y máximo lógicos a 0..100.
fn scale(value: u32, min: i32, max: i32) -> Option<u8> {
    if max <= min {
        return None;
    }
    let span = i64::from(max) - i64::from(min);
    let got = i64::from(value).clamp(i64::from(min), i64::from(max));
    let percent = (got - i64::from(min)) * 100 / span;
    Some(percent.clamp(0, 100) as u8)
}
