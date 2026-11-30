//! Carpeta local de Dokka para los datos de WebView2.
use std::path::PathBuf;

use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::UI::Shell::{FOLDERID_LocalAppData, KF_FLAG_DEFAULT, SHGetKnownFolderPath};

/// Datos de WebView2 en la carpeta local de Dokka, nunca junto al ejecutable.
pub(crate) fn user_data_dir() -> Option<PathBuf> {
    // SAFETY: Windows reserva la cadena y se libera con `CoTaskMemFree`.
    let path = unsafe { SHGetKnownFolderPath(&FOLDERID_LocalAppData, KF_FLAG_DEFAULT, None).ok()? };
    // SAFETY: `path` es la cadena que reservó Windows.
    let text = unsafe { path.to_string() }.ok()?;
    // SAFETY: `path` sigue válida hasta liberarla aquí.
    unsafe { CoTaskMemFree(Some(path.0.cast())) };
    if text.trim().is_empty() {
        return None;
    }
    Some(PathBuf::from(text).join("Dokka").join("webview"))
}
