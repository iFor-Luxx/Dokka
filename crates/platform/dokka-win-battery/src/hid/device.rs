//! Colecciones HID presentes: ruta, fabricante y tamaños de informe.
//!
//! Solo enumera; las preguntas de lectura viven en `receivers/`.

use windows::Win32::Devices::DeviceAndDriverInstallation::{
    DIGCF_DEVICEINTERFACE, DIGCF_PRESENT, HDEVINFO, SP_DEVICE_INTERFACE_DATA,
    SP_DEVICE_INTERFACE_DETAIL_DATA_W, SetupDiDestroyDeviceInfoList, SetupDiEnumDeviceInterfaces,
    SetupDiGetClassDevsW, SetupDiGetDeviceInterfaceDetailW,
};
use windows::Win32::Devices::HumanInterfaceDevice::{
    HIDD_ATTRIBUTES, HIDP_CAPS, HIDP_STATUS_SUCCESS, HidD_FreePreparsedData, HidD_GetAttributes,
    HidD_GetHidGuid, HidD_GetPreparsedData, HidD_GetProductString, HidP_GetCaps,
    PHIDP_PREPARSED_DATA,
};
use windows::core::{GUID, PCWSTR};

use super::handle::Handle;

/// Una colección HID presente, con lo necesario para filtrar y abrir.
pub(crate) struct Device {
    pub(crate) path: String,
    pub(crate) vid: u16,
    pub(crate) pid: u16,
    /// Etiqueta `MI_xx` de la ruta; agrupa colecciones del mismo aparato.
    pub(crate) interface: String,
    pub(crate) usage_page: u16,
    pub(crate) usage: u16,
    pub(crate) input_len: u16,
    pub(crate) output_len: u16,
    pub(crate) feature_len: u16,
    pub(crate) product: String,
}

/// Todas las interfaces HID presentes, una por colección.
pub(crate) fn enumerate() -> Vec<Device> {
    let mut out = Vec::new();
    // SAFETY: `guid` solo se lee para pedir la lista de interfaces HID.
    let guid = unsafe { HidD_GetHidGuid() };
    // SAFETY: la lista la cierra este hilo al final.
    let set = unsafe {
        SetupDiGetClassDevsW(
            Some(&guid),
            PCWSTR::null(),
            None,
            DIGCF_PRESENT | DIGCF_DEVICEINTERFACE,
        )
    };
    let set = match set {
        Ok(set) if !set.is_invalid() => set,
        _ => return out,
    };
    let mut index = 0u32;
    let mut interfaces = 0u32;
    let mut with_path = 0u32;
    loop {
        if push_next(set, &guid, index, &mut out, &mut interfaces, &mut with_path) {
            break;
        }
        index = index.wrapping_add(1);
    }
    // SAFETY: la lista la creó este hilo y ya no se usa.
    let _ = unsafe { SetupDiDestroyDeviceInfoList(set) };
    if interfaces > 0 && with_path == 0 {
        eprintln!(
            "dokka-win-battery: hay {interfaces} interfaces HID pero no se leyó ninguna ruta"
        );
    }
    out
}

/// Lee la interfaz `index`; `true` cuando ya no hay más.
fn push_next(
    set: HDEVINFO,
    guid: &GUID,
    index: u32,
    out: &mut Vec<Device>,
    interfaces: &mut u32,
    with_path: &mut u32,
) -> bool {
    let mut data = SP_DEVICE_INTERFACE_DATA {
        cbSize: size_of::<SP_DEVICE_INTERFACE_DATA>() as u32,
        ..Default::default()
    };
    // SAFETY: `data` es válido y el sistema solo lee su tamaño.
    let next = unsafe { SetupDiEnumDeviceInterfaces(set, None, guid, index, &mut data) };
    if next.is_err() {
        return true;
    }
    *interfaces = interfaces.saturating_add(1);
    let Some(path) = detail(set, &data) else {
        return false;
    };
    *with_path = with_path.saturating_add(1);
    if let Some(device) = describe(&path) {
        out.push(device);
    }
    false
}

/// Ruta de la interfaz; `None` si no se pudo leer.
fn detail(set: HDEVINFO, data: &SP_DEVICE_INTERFACE_DATA) -> Option<String> {
    let mut needed = 0u32;
    // SAFETY: sin buffer, solo se pide el tamaño; el fallo esperado se ignora.
    let _ =
        unsafe { SetupDiGetDeviceInterfaceDetailW(set, data, None, 0, Some(&mut needed), None) };
    if needed == 0 || needed > 64 * 1024 {
        return None;
    }
    let offset = std::mem::offset_of!(SP_DEVICE_INTERFACE_DETAIL_DATA_W, DevicePath);
    let mut raw = vec![0u32; needed.div_ceil(4) as usize];
    let detail = raw.as_mut_ptr().cast::<SP_DEVICE_INTERFACE_DETAIL_DATA_W>();
    // Windows en 64 bits exige en `cbSize` el tamaño de la parte fija (8),
    // no el desplazamiento de la ruta (4); si no, falla con error 1784.
    // SAFETY: `raw` tiene `needed` bytes alineados a 4; solo se escribe
    // `cbSize` con el tamaño fijo que exige Windows.
    unsafe {
        std::ptr::addr_of_mut!((*detail).cbSize)
            .write(size_of::<SP_DEVICE_INTERFACE_DETAIL_DATA_W>() as u32)
    };
    // SAFETY: el buffer mide `needed` bytes como pide la llamada anterior.
    let got =
        unsafe { SetupDiGetDeviceInterfaceDetailW(set, data, Some(detail), needed, None, None) };
    if got.is_err() {
        return None;
    }
    // SAFETY: Windows escribió `needed` bytes; la ruta es UTF-16 con NUL
    // desde `offset` (par, luego alineada a 2).
    unsafe {
        let base = raw.as_ptr().cast::<u8>().add(offset);
        let count = (needed as usize).saturating_sub(offset) / 2;
        let wide = std::slice::from_raw_parts(base.cast::<u16>(), count);
        let end = wide.iter().position(|slot| *slot == 0).unwrap_or(count);
        Some(String::from_utf16_lossy(&wide[..end]))
    }
}

fn describe(path: &str) -> Option<Device> {
    let handle = Handle::open_query(path)?;
    let (vid, pid) = attributes_of(&handle)?;
    let caps = caps_of(&handle)?;
    Some(Device {
        path: path.to_string(),
        vid,
        pid,
        interface: interface_of(path),
        usage_page: caps.UsagePage,
        usage: caps.Usage,
        input_len: caps.InputReportByteLength,
        output_len: caps.OutputReportByteLength,
        feature_len: caps.FeatureReportByteLength,
        product: product_of(&handle),
    })
}

fn attributes_of(handle: &Handle) -> Option<(u16, u16)> {
    let mut info = HIDD_ATTRIBUTES {
        Size: size_of::<HIDD_ATTRIBUTES>() as u32,
        VendorID: 0,
        ProductID: 0,
        VersionNumber: 0,
    };
    // SAFETY: `info` es válido y lo rellena el controlador.
    let ok = unsafe { HidD_GetAttributes(handle.raw(), &mut info) };
    if !ok {
        return None;
    }
    Some((info.VendorID, info.ProductID))
}

fn caps_of(handle: &Handle) -> Option<HIDP_CAPS> {
    let mut preparsed = PHIDP_PREPARSED_DATA::default();
    // SAFETY: `preparsed` solo se usa entre su creación y su liberación.
    let ok = unsafe { HidD_GetPreparsedData(handle.raw(), &mut preparsed) };
    if !ok || preparsed.0 == 0 {
        return None;
    }
    let mut caps = HIDP_CAPS::default();
    // SAFETY: `preparsed` lo acaba de entregar el controlador y sigue abierto.
    let status = unsafe { HidP_GetCaps(preparsed, &mut caps) };
    // SAFETY: `preparsed` vino de `HidD_GetPreparsedData` y sigue sin liberar.
    unsafe { HidD_FreePreparsedData(preparsed) };
    if status != HIDP_STATUS_SUCCESS {
        return None;
    }
    Some(caps)
}

fn product_of(handle: &Handle) -> String {
    let mut buf = [0u16; 128];
    let bytes = (buf.len() * 2) as u32;
    // SAFETY: `buf` es válido y lo rellena el controlador como UTF-16.
    let ok = unsafe { HidD_GetProductString(handle.raw(), buf.as_mut_ptr().cast(), bytes) };
    if !ok {
        return String::new();
    }
    let end = buf.iter().position(|slot| *slot == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

/// Etiqueta `MI_xx` de la ruta en minúsculas, o cadena vacía.
fn interface_of(path: &str) -> String {
    let lower = path.to_ascii_lowercase();
    let mut rest = lower.as_str();
    while let Some(at) = rest.find("mi_") {
        let after = rest.get(at + 3..).unwrap_or("");
        let digits: String = after
            .chars()
            .take_while(|c| c.is_ascii_hexdigit())
            .collect();
        if digits.len() >= 2 {
            return digits[..2].to_string();
        }
        rest = after;
    }
    String::new()
}
