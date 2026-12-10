//! Nombre visible y ruta del ejecutable de cada proceso con sonido.
//!
//! La ruta sale de `QueryFullProcessImageNameW`; el nombre es el
//! `FileDescription` del ejecutable y, si no hay, el archivo sin `.exe`.
//! Todos los handles se cierran.

use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Storage::FileSystem::{
    GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW,
};
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::core::{PCWSTR, PWSTR};

/// Ruta completa del ejecutable de `pid`; vacía si no se puede leer.
pub(crate) fn executable_of(pid: u32) -> String {
    // SAFETY: acceso mínimo de lectura; si no se abre no hay nada que cerrar.
    let handle = match unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) } {
        Ok(handle) => handle,
        Err(_) => return String::new(),
    };
    let _guard = HandleGuard(handle);
    let mut name = [0u16; 1024];
    let mut length = name.len() as u32;
    // SAFETY: el buffer y el tamaño son válidos; solo se usa lo escrito.
    let written = match unsafe {
        QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(name.as_mut_ptr()),
            &mut length,
        )
    } {
        Ok(()) => length as usize,
        Err(_) => return String::new(),
    };
    String::from_utf16_lossy(&name[..written.min(name.len())])
}

/// Nombre visible del ejecutable.
pub(crate) fn display_name_of(executable: &str) -> String {
    if let Some(description) = file_description(executable) {
        return description;
    }
    std::path::Path::new(executable)
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .filter(|stem| !stem.is_empty())
        .unwrap_or_else(|| executable.to_owned())
}

/// `FileDescription` del ejecutable; `None` si no hay versión que leer.
fn file_description(executable: &str) -> Option<String> {
    let path: Vec<u16> = executable
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    // SAFETY: la ruta está terminada en cero; cero pide el tamaño real.
    let size = unsafe { GetFileVersionInfoSizeW(PCWSTR::from_raw(path.as_ptr()), None) };
    if size == 0 {
        return None;
    }
    let mut data = vec![0u8; size as usize];
    // SAFETY: el buffer tiene `size` bytes y vive en esta llamada.
    unsafe {
        GetFileVersionInfoW(
            PCWSTR::from_raw(path.as_ptr()),
            None,
            size,
            data.as_mut_ptr() as *mut core::ffi::c_void,
        )
        .ok()?;
    }
    let block = data.as_ptr() as *const core::ffi::c_void;
    // Primero la traducción real del archivo; inglés neutro como red.
    if let Some((language, codepage)) = translation(block)
        && let Some(description) = string_value(block, language, codepage)
    {
        return Some(description);
    }
    string_value(block, 0x0409, 0x04B0)
}

/// Idioma y código del bloque de texto (`\VarFileInfo\Translation`).
fn translation(block: *const core::ffi::c_void) -> Option<(u16, u16)> {
    let sub: Vec<u16> = "\\VarFileInfo\\Translation\0".encode_utf16().collect();
    let mut value: *mut core::ffi::c_void = std::ptr::null_mut();
    let mut length = 0u32;
    // SAFETY: el bloque viene de `GetFileVersionInfoW`; el subbloque está
    // terminado en cero y los dos punteros son escribibles.
    if unsafe {
        VerQueryValueW(
            block,
            PCWSTR::from_raw(sub.as_ptr()),
            &mut value,
            &mut length,
        )
    } == false
    {
        return None;
    }
    if value.is_null() || length < 4 {
        return None;
    }
    // SAFETY: el bloque sigue vivo y hay al menos 4 bytes que leer.
    let code = unsafe { *(value as *const u32) };
    Some(((code & 0xFFFF) as u16, (code >> 16) as u16))
}

/// Texto de `\StringFileInfo\<idioma><código>\FileDescription`.
fn string_value(block: *const core::ffi::c_void, language: u16, codepage: u16) -> Option<String> {
    let sub: Vec<u16> =
        format!("\\StringFileInfo\\{language:04X}{codepage:04X}\\FileDescription\0")
            .encode_utf16()
            .collect();
    let mut value: *mut core::ffi::c_void = std::ptr::null_mut();
    let mut length = 0u32;
    // SAFETY: como en `translation`: bloque vivo y punteros escribibles.
    if unsafe {
        VerQueryValueW(
            block,
            PCWSTR::from_raw(sub.as_ptr()),
            &mut value,
            &mut length,
        )
    } == false
    {
        return None;
    }
    if value.is_null() || length == 0 {
        return None;
    }
    // SAFETY: el bloque sigue vivo con `length` caracteres anchos.
    let text = unsafe { std::slice::from_raw_parts(value as *const u16, length as usize) };
    let end = text
        .iter()
        .position(|&unit| unit == 0)
        .unwrap_or(text.len());
    let description = String::from_utf16_lossy(&text[..end]).trim().to_owned();
    if description.is_empty() {
        return None;
    }
    Some(description)
}

/// Cierra el handle del proceso al salir.
struct HandleGuard(HANDLE);

impl Drop for HandleGuard {
    fn drop(&mut self) {
        // SAFETY: handle propio abierto con `OpenProcess` y aún no cerrado.
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}
