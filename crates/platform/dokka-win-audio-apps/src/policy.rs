//! Habla con `AudioPolicyConfig`: activa la factoría y llama a la 25/26.
//!
//! La vtabla vive en `vtable.rs`. Si la activación y el `QueryInterface`
//! falla, se devuelve error sin llamar a nada. Cada llamada fija o lee los
//! dos roles (consola y multimedia) de cada proceso, como EarTrumpet.

use std::ffi::c_void;

use dokka_contracts::ContractError;
use windows::core::GUID;

use super::vtable::{
    CLASS_NAME, FLOW_RENDER, IID_21H2, IID_DOWNLEVEL, IID_INSPECTABLE, PREFIX, PolicyVtable,
    ROLE_CONSOLE, ROLE_MULTIMEDIA, RoGetActivationFactory, SUFFIX_CAPTURE, SUFFIX_RENDER,
    WindowsCreateString, WindowsDeleteString, WindowsGetStringRawBuffer,
};

/// Factoría pedida por su IID anunciado; al caer libera su referencia.
pub(crate) struct PolicyFactory {
    ptr: *mut c_void,
    vtable: *const PolicyVtable,
}

impl PolicyFactory {
    /// Activa la clase y pide su interfaz por los dos IID confirmados.
    ///
    /// Si la activación, el `QueryInterface` o la validación del IID falla,
    /// devuelve error sin haber llamado a ninguna ranura de audio.
    pub(crate) fn activate() -> Result<Self, ContractError> {
        let unavailable = || {
            ContractError::Failed(
                "este Windows no permite fijar la salida por app desde Dokka".to_owned(),
            )
        };
        let class: Vec<u16> = CLASS_NAME.encode_utf16().collect();
        let class_len = class.len().min(u32::MAX as usize) as u32;
        let mut class_handle: *mut c_void = std::ptr::null_mut();
        // SAFETY: `class` aporta `class_len` u16 válidos y la salida es escribible.
        let status = unsafe { WindowsCreateString(class.as_ptr(), class_len, &mut class_handle) };
        if status.0 != 0 || class_handle.is_null() {
            return Err(unavailable());
        }
        let mut inspectable: *mut c_void = std::ptr::null_mut();
        // SAFETY: el HSTRING de la clase es válido; IID y salida son escribibles.
        let status =
            unsafe { RoGetActivationFactory(class_handle, &IID_INSPECTABLE, &mut inspectable) };
        // SAFETY: el HSTRING se creó arriba y ya no se necesita.
        let _ = unsafe { WindowsDeleteString(class_handle) };
        if status.0 != 0 || inspectable.is_null() {
            return Err(unavailable());
        }
        // SAFETY: todo objeto COM guarda su vtabla como primer puntero; solo se lee.
        let inspector = unsafe { *(inspectable as *const *const PolicyVtable) };
        // Se piden directamente las dos interfaces confirmadas por las fuentes
        // (Windows 11 y anterior): `QueryInterface` solo acepta la que existe.
        let mut policy: *mut c_void = std::ptr::null_mut();
        let mut status = windows::core::HRESULT(-1);
        for iid in [IID_21H2, IID_DOWNLEVEL] {
            // SAFETY: el inspector sigue vivo; IID y salida son válidos.
            status = unsafe { ((*inspector).query_interface)(inspectable, &iid, &mut policy) };
            if status.0 == 0 && !policy.is_null() {
                break;
            }
        }
        // SAFETY: se suelta la referencia del inspector tomada al activar.
        unsafe {
            ((*inspector).release)(inspectable);
        }
        if status.0 != 0 || policy.is_null() {
            return Err(unavailable());
        }
        // SAFETY: el objeto recién pedido guarda su vtabla como primer puntero; solo se lee.
        let vtable = unsafe { *(policy as *const *const PolicyVtable) };
        Ok(Self {
            ptr: policy,
            vtable,
        })
    }

    /// Salida persistida de los procesos dados (`None` = predeterminada):
    /// la del primero con valor (multimedia y luego consola).
    pub(crate) fn output_for_pids(&self, pids: &[u32]) -> Option<String> {
        let mut unique: Vec<u32> = pids.to_vec();
        unique.sort_unstable();
        unique.dedup();
        for pid in unique {
            for role in [ROLE_MULTIMEDIA, ROLE_CONSOLE] {
                if let Some(id) = self.persisted_output(pid, role) {
                    return Some(id);
                }
            }
        }
        None
    }

    /// Fija la salida de los procesos dados (consola y multimedia);
    /// `None` o vacío vuelve a la predeterminada (HSTRING nulo, como
    /// EarTrumpet). Devuelve cuántas ranuras se aplicaron.
    pub(crate) fn set_for_pids(&self, pids: &[u32], output: Option<&str>) -> u32 {
        let mut unique: Vec<u32> = pids.to_vec();
        unique.sort_unstable();
        unique.dedup();
        let mut device: *mut c_void = std::ptr::null_mut();
        if let Some(id) = output.filter(|id| !id.trim().is_empty()) {
            let packed = pack_device_id(id);
            let wide: Vec<u16> = packed.encode_utf16().collect();
            let wide_len = wide.len().min(u32::MAX as usize) as u32;
            let mut handle: *mut c_void = std::ptr::null_mut();
            // SAFETY: `wide` aporta `wide_len` u16 válidos y la salida es escribible.
            let status = unsafe { WindowsCreateString(wide.as_ptr(), wide_len, &mut handle) };
            if status.0 != 0 || handle.is_null() {
                return 0;
            }
            device = handle;
        }
        let mut applied = 0u32;
        for pid in unique {
            for role in [ROLE_CONSOLE, ROLE_MULTIMEDIA] {
                if self.set_persisted(pid, role, device) {
                    applied += 1;
                }
            }
        }
        if !device.is_null() {
            // SAFETY: el HSTRING se creó arriba y ya se usó en cada `Set...`.
            let _ = unsafe { WindowsDeleteString(device) };
        }
        applied
    }

    /// Lee la salida persistida de un proceso y un rol; `None` si usa la
    /// predeterminada o no se puede leer.
    fn persisted_output(&self, pid: u32, role: i32) -> Option<String> {
        let mut handle: *mut c_void = std::ptr::null_mut();
        // SAFETY: la factoría sigue viva; el HSTRING de salida es escribible.
        let status = unsafe {
            ((*self.vtable).get_persisted_default_audio_endpoint)(
                self.ptr,
                pid,
                FLOW_RENDER,
                role,
                &mut handle,
            )
        };
        if status.0 != 0 || handle.is_null() {
            return None;
        }
        let text = read_hstring(handle);
        // SAFETY: el HSTRING lo creó `Get...` y ya se copió su texto.
        let _ = unsafe { WindowsDeleteString(handle) };
        let unpacked = unpack_device_id(&text);
        if unpacked.is_empty() {
            None
        } else {
            Some(unpacked)
        }
    }

    /// Fija (`device` nulo = predeterminada) la salida de un proceso y un rol.
    fn set_persisted(&self, pid: u32, role: i32, device: *mut c_void) -> bool {
        // SAFETY: la factoría sigue viva; `device` es un HSTRING válido o nulo.
        unsafe {
            ((*self.vtable).set_persisted_default_audio_endpoint)(
                self.ptr,
                pid,
                FLOW_RENDER,
                role,
                device,
            )
            .0 == 0
        }
    }
}

impl Drop for PolicyFactory {
    fn drop(&mut self) {
        if self.ptr.is_null() {
            return;
        }
        // SAFETY: la factoría sigue viva; se suelta la referencia de `activate`.
        unsafe {
            ((*self.vtable).release)(self.ptr);
        }
    }
}

/// Id persistido: prefijo + id de render + sufijo (igual en ambas fuentes).
fn pack_device_id(output: &str) -> String {
    format!("{PREFIX}{output}{SUFFIX_RENDER}")
}

/// Inversa de `pack_device_id` (igual en ambas fuentes).
fn unpack_device_id(device: &str) -> String {
    let mut id = device;
    if let Some(rest) = id.strip_prefix(PREFIX) {
        id = rest;
    }
    if let Some(rest) = id.strip_suffix(SUFFIX_RENDER) {
        id = rest;
    }
    if let Some(rest) = id.strip_suffix(SUFFIX_CAPTURE) {
        id = rest;
    }
    id.to_owned()
}

/// Copia el texto de un HSTRING válido.
fn read_hstring(handle: *mut c_void) -> String {
    let mut length = 0u32;
    // SAFETY: el HSTRING es válido; el buffer vive hasta `WindowsDeleteString`.
    let buffer = unsafe { WindowsGetStringRawBuffer(handle, &mut length) };
    if buffer.is_null() || length == 0 {
        return String::new();
    }
    // SAFETY: el buffer aporta `length` u16 válidos.
    let units = unsafe { std::slice::from_raw_parts(buffer, length as usize) };
    String::from_utf16_lossy(units)
}
