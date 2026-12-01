//! Publicaciones de GitHub.
//!
//! Lee el catálogo de versiones con `Windows.Data.Json`, sin nada nuevo.
#![allow(unsafe_code)]

use dokka_model::{UpdateFailure, UpdateRelease, Version};
use windows::Data::Json::{JsonArray, JsonObject, JsonValueType};
use windows::Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize};
use windows::core::HSTRING;

use crate::http::get_bytes;

/// De dónde salen las novedades.
const RELEASES_URL: &str = "https://api.github.com/repos/iFor-Luxx/Dokka/releases?per_page=20";
/// La lista de publicaciones es pequeña; más que esto no se acepta.
const RELEASES_MAX_BYTES: usize = 512 * 1024;
/// Nombres exactos de los archivos de cada publicación válida.
const INSTALLER_NAME: &str = "DokkaSetup.exe";
const SIGNATURE_NAME: &str = "DokkaSetup.exe.sig";

/// Publicaciones instalables, de la más reciente a la más antigua.
///
/// Ignora borradores y las que no traigan etiqueta válida o los dos archivos.
pub(crate) fn fetch_releases() -> Result<Vec<UpdateRelease>, UpdateFailure> {
    // SAFETY: prepara Windows Runtime para este hilo; si ya lo estaba, se ignora.
    let _ = unsafe { RoInitialize(RO_INIT_MULTITHREADED) };
    let bytes = get_bytes(RELEASES_URL, RELEASES_MAX_BYTES)?;
    let text = String::from_utf8(bytes).map_err(|_| UpdateFailure::Network)?;
    parse_releases(&text)
}

/// Lee la lista de publicaciones del JSON de GitHub.
fn parse_releases(text: &str) -> Result<Vec<UpdateRelease>, UpdateFailure> {
    let input = HSTRING::from(text);
    let mut parsed: Option<JsonArray> = None;
    // `TryParse` no lanza: dice si pudo leer.
    let ok = JsonArray::TryParse(&input, &mut parsed).map_err(|_| UpdateFailure::Network)?;
    let releases = parsed.filter(|_| ok).ok_or(UpdateFailure::Network)?;
    let count = releases.Size().map_err(|_| UpdateFailure::Network)?;
    let mut out = Vec::new();
    for index in 0..count {
        if let Some(release) = read_release(&releases, index) {
            out.push(release);
        }
    }
    Ok(out)
}

/// Una publicación del catálogo, o `None` si no se puede instalar.
fn read_release(releases: &JsonArray, index: u32) -> Option<UpdateRelease> {
    let item = releases.GetAt(index).ok()?;
    if item.ValueType().ok()? != JsonValueType::Object {
        return None;
    }
    let release = item.GetObject().ok()?;
    if named_bool(&release, "draft") {
        return None;
    }
    let tag = named_string(&release, "tag_name")?;
    let version = Version::parse(tag.as_str())?;
    let body = release
        .GetNamedValue(&HSTRING::from("body"))
        .ok()
        .filter(|value| value.ValueType().ok() == Some(JsonValueType::String))
        .and_then(|value| value.GetString().ok())
        .map(|text| text.to_string())
        .unwrap_or_default();
    let assets = release.GetNamedArray(&HSTRING::from("assets")).ok()?;
    let (installer_url, signature_url, size_bytes) = find_files(&assets)?;
    Some(UpdateRelease {
        version,
        is_test: named_bool(&release, "prerelease"),
        body,
        notes: Vec::new(),
        installer_url,
        signature_url,
        size_bytes,
    })
}

/// Instalador y firma de una publicación, con el tamaño del instalador.
///
/// Pide los dos archivos: sin uno de ellos la publicación no vale.
fn find_files(assets: &JsonArray) -> Option<(String, String, u64)> {
    let mut installer_url = None;
    let mut signature_url = None;
    let mut size_bytes = 0;
    for index in 0..assets.Size().ok()? {
        let item = assets.GetAt(index).ok()?;
        if item.ValueType().ok()? != JsonValueType::Object {
            continue;
        }
        let item = item.GetObject().ok()?;
        let Ok(name) = item.GetNamedString(&HSTRING::from("name")) else {
            continue;
        };
        let name = name.to_string();
        if name != INSTALLER_NAME && name != SIGNATURE_NAME {
            continue;
        }
        let Ok(url) = item.GetNamedString(&HSTRING::from("browser_download_url")) else {
            continue;
        };
        let url = url.to_string();
        if !url.starts_with("https://") {
            continue;
        }
        if name == INSTALLER_NAME {
            let Ok(size) = item.GetNamedNumber(&HSTRING::from("size")) else {
                continue;
            };
            installer_url = Some(url);
            size_bytes = size.max(0.0) as u64;
        } else {
            signature_url = Some(url);
        }
    }
    Some((installer_url?, signature_url?, size_bytes))
}

/// Texto de un campo, o `None` si falta o no es texto.
fn named_string(object: &JsonObject, name: &str) -> Option<String> {
    object
        .GetNamedString(&HSTRING::from(name))
        .ok()
        .map(|text| text.to_string())
}

/// Valor de un campo, o `false` si falta o no es un sí/no.
fn named_bool(object: &JsonObject, name: &str) -> bool {
    object
        .GetNamedBoolean(&HSTRING::from(name))
        .unwrap_or(false)
}

