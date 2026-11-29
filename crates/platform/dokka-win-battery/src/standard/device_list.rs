//! Acceso a SetupAPI: la lista de aparatos y sus propiedades.

use windows::Win32::Devices::DeviceAndDriverInstallation::{
    DIGCF_ALLCLASSES, DIGCF_PRESENT, HDEVINFO, SETUP_DI_REGISTRY_PROPERTY, SP_DEVINFO_DATA,
    SetupDiDestroyDeviceInfoList, SetupDiEnumDeviceInfo, SetupDiGetClassDevsW,
    SetupDiGetDeviceInstanceIdW, SetupDiGetDevicePropertyW, SetupDiGetDeviceRegistryPropertyW,
};
use windows::Win32::Devices::Properties::DEVPROPTYPE;
use windows::Win32::Foundation::DEVPROPKEY;
use windows::core::PCWSTR;

/// Lista de aparatos que se cierra sola al salir.
pub(super) struct DeviceList(HDEVINFO);

impl DeviceList {
    /// Todos los aparatos presentes.
    pub(super) fn open() -> Option<Self> {
        // SAFETY: sin clase ni enumerador pide todos los presentes; se cierra abajo.
        let list = unsafe {
            SetupDiGetClassDevsW(None, PCWSTR::null(), None, DIGCF_PRESENT | DIGCF_ALLCLASSES)
        };
        match list {
            Ok(list) if !list.is_invalid() => Some(Self(list)),
            _ => None,
        }
    }

    pub(super) fn handle(&self) -> HDEVINFO {
        self.0
    }
}

impl Drop for DeviceList {
    fn drop(&mut self) {
        // SAFETY: la lista se abrió arriba y aún no se destruyó.
        unsafe {
            let _ = SetupDiDestroyDeviceInfoList(self.0);
        }
    }
}

/// Datos del aparato en la posición `index`; `None` al terminar o fallar.
pub(super) fn device_at(list: HDEVINFO, index: u32) -> Option<SP_DEVINFO_DATA> {
    let mut data = SP_DEVINFO_DATA {
        cbSize: size_of::<SP_DEVINFO_DATA>() as u32,
        ..Default::default()
    };
    // SAFETY: `data` declara su tamaño y la API solo lo escribe.
    let ok = unsafe { SetupDiEnumDeviceInfo(list, index, &mut data) }.is_ok();
    ok.then_some(data)
}

/// Tope para una propiedad: sobra para cadenas y evita reservas raras.
const MAX_PROPERTY_BYTES: u32 = 4096;

/// Identificador estable para el `id` cuando no hay `ContainerId`.
pub(super) fn instance_id(list: HDEVINFO, data: &SP_DEVINFO_DATA) -> Option<String> {
    let mut needed = 0_u32;
    // SAFETY: sin búfer solo pide el tamaño en caracteres.
    let _ = unsafe { SetupDiGetDeviceInstanceIdW(list, data, None, Some(&mut needed)) };
    if needed == 0 || needed > 512 {
        return None;
    }
    let mut buffer = vec![0_u16; needed as usize];
    // SAFETY: `data` viene de enumerar y el búfer reserva `needed` unidades.
    let ok = unsafe { SetupDiGetDeviceInstanceIdW(list, data, Some(buffer.as_mut_slice()), None) }
        .is_ok();
    if !ok {
        return None;
    }
    clean_wide(&buffer)
}

/// Texto de una propiedad del registro (`SPDRP_*`); `None` si no hay.
pub(super) fn registry_string(
    list: HDEVINFO,
    data: &SP_DEVINFO_DATA,
    property: SETUP_DI_REGISTRY_PROPERTY,
) -> Option<String> {
    let mut needed = 0_u32;
    // SAFETY: sin búfer solo pide el tamaño en bytes.
    let _ = unsafe {
        SetupDiGetDeviceRegistryPropertyW(list, data, property, None, None, Some(&mut needed))
    };
    if needed == 0 || needed > MAX_PROPERTY_BYTES || !needed.is_multiple_of(2) {
        return None;
    }
    let mut buffer = vec![0_u8; needed as usize];
    // SAFETY: `data` viene de enumerar y el búfer reserva `needed` bytes.
    let ok = unsafe {
        SetupDiGetDeviceRegistryPropertyW(
            list,
            data,
            property,
            None,
            Some(buffer.as_mut_slice()),
            None,
        )
    }
    .is_ok();
    if !ok {
        return None;
    }
    let wide: Vec<u16> = buffer
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
        .collect();
    clean_wide(&wide)
}

/// Bytes crudos de una propiedad; `None` si no existe o es rara.
pub(super) fn property_bytes(
    list: HDEVINFO,
    data: &SP_DEVINFO_DATA,
    key: &DEVPROPKEY,
) -> Option<Vec<u8>> {
    let mut needed = 0_u32;
    let mut kind = DEVPROPTYPE::default();
    // SAFETY: sin búfer solo pide el tamaño necesario.
    let _ = unsafe {
        SetupDiGetDevicePropertyW(list, data, key, &mut kind, None, Some(&mut needed), 0)
    };
    if needed == 0 || needed > MAX_PROPERTY_BYTES {
        return None;
    }
    let mut buffer = vec![0_u8; needed as usize];
    // SAFETY: `data` viene de enumerar y el búfer reserva `needed` bytes.
    let ok = unsafe {
        SetupDiGetDevicePropertyW(
            list,
            data,
            key,
            &mut kind,
            Some(buffer.as_mut_slice()),
            None,
            0,
        )
    }
    .is_ok();
    ok.then_some(buffer)
}

/// Texto UTF-16 hasta el primer cero; `None` si queda vacío.
fn clean_wide(wide: &[u16]) -> Option<String> {
    let end = wide
        .iter()
        .position(|unit| *unit == 0)
        .unwrap_or(wide.len());
    let text = String::from_utf16_lossy(&wide[..end]);
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_owned())
}
