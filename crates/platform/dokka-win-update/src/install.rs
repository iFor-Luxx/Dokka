#![allow(unsafe_code)]
//! Arranque del instalador ya comprobado.

use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;

use dokka_model::UpdateFailure;
use windows::Win32::Foundation::{ERROR_CANCELLED, GetLastError, HWND};
use windows::Win32::UI::Shell::{SEE_MASK_DEFAULT, SHELLEXECUTEINFOW, ShellExecuteExW};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::PCWSTR;

use crate::download::VerifiedInstaller;

/// Argumento que abre el instalador en modo actualización.
const UPDATE_ARGUMENT: &str = "--update";

/// Abre el instalador en modo actualización.
///
/// El instalador pide administrador en su manifiesto, así que Windows muestra
/// su pregunta; si el usuario la rechaza, es `PermissionDenied`.
pub(crate) fn launch_update(installer: &VerifiedInstaller) -> Result<(), UpdateFailure> {
    let file = wide_null(installer.path().as_os_str());
    let parameters = wide_null(OsStr::new(UPDATE_ARGUMENT));
    let mut info = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_DEFAULT,
        hwnd: HWND(std::ptr::null_mut()),
        lpVerb: PCWSTR::null(),
        lpFile: PCWSTR::from_raw(file.as_ptr()),
        lpParameters: PCWSTR::from_raw(parameters.as_ptr()),
        lpDirectory: PCWSTR::null(),
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };
    // SAFETY: los vectores viven hasta después de la llamada y solo se apuntan.
    if unsafe { ShellExecuteExW(&mut info) }.is_ok() {
        return Ok(());
    }
    // SAFETY: se lee el error justo después de la llamada fallida.
    if unsafe { GetLastError() }.0 == ERROR_CANCELLED.0 {
        return Err(UpdateFailure::PermissionDenied);
    }
    Err(UpdateFailure::Other(
        "no se pudo abrir el instalador".into(),
    ))
}

/// Texto en UTF-16 terminado en cero, como pide Windows.
fn wide_null(text: &OsStr) -> Vec<u16> {
    let mut wide: Vec<u16> = text.encode_wide().collect();
    wide.push(0);
    wide
}
