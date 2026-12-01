#![allow(unsafe_code)]
//! Descarga y comprobación del instalador.

use std::fs::{self, File};
use std::io::{Read, Write};
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

use dokka_model::{UpdateFailure, UpdateRelease};
use windows::Win32::Storage::FileSystem::FILE_SHARE_READ;
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::UI::Shell::{FOLDERID_LocalAppData, KF_FLAG_DEFAULT, SHGetKnownFolderPath};

use crate::signature::{SIGNATURE_LEN, verify_installer};

/// Nombre del instalador en la carpeta de actualizaciones.
const INSTALLER_FILE: &str = "DokkaSetup.exe";
/// La firma (`.sig`) ha de ser justo 64 bytes; más es un tope de lectura.
const SIGNATURE_MAX_BYTES: usize = 1024;
/// Margen sobre `size_bytes` para diferencias de la red.
const SIZE_SLACK_BYTES: u64 = 16 * 1024 * 1024;
/// Tope cuando la publicación no dice el tamaño.
const UNKNOWN_SIZE_LIMIT_BYTES: u64 = 512 * 1024 * 1024;

/// Instalador ya comprobado, con su archivo bloqueado contra escritura.
///
/// Mientras viva, el archivo solo se puede leer: nadie puede cambiarlo entre
/// la comprobación de la firma y su apertura.
pub(crate) struct VerifiedInstaller {
    path: PathBuf,
    /// Abierto solo para leer (`FILE_SHARE_READ`): impide escrituras ajenas.
    _locked: File,
}

impl VerifiedInstaller {
    /// Ruta del instalador en disco.
    pub(crate) fn path(&self) -> &Path {
        &self.path
    }
}

/// Baja el instalador, comprueba su firma y lo deja bloqueado.
///
/// `Ok(None)` significa que se canceló con `progress`.
pub(crate) fn download_verified(
    release: &UpdateRelease,
    progress: &mut dyn FnMut(u64) -> bool,
) -> Result<Option<VerifiedInstaller>, UpdateFailure> {
    let dir = updates_dir()
        .ok_or_else(|| UpdateFailure::Other("no se encontró la carpeta local de Dokka".into()))?;
    fs::create_dir_all(&dir)
        .map_err(|_| UpdateFailure::Other("no se pudo preparar la carpeta de actualización".into()))?;
    let path = dir.join(INSTALLER_FILE);
    let _ = fs::remove_file(&path);

    let limit = if release.size_bytes == 0 {
        UNKNOWN_SIZE_LIMIT_BYTES
    } else {
        release.size_bytes.saturating_add(SIZE_SLACK_BYTES)
    };
    match download_file(&release.installer_url, &path, limit, progress) {
        DownloadOutcome::Done => {}
        DownloadOutcome::Cancelled => {
            let _ = fs::remove_file(&path);
            return Ok(None);
        }
        DownloadOutcome::Failed(failure) => {
            let _ = fs::remove_file(&path);
            return Err(failure);
        }
    }

    let signature = match crate::http::get_bytes(&release.signature_url, SIGNATURE_MAX_BYTES) {
        Ok(signature) => signature,
        Err(failure) => {
            let _ = fs::remove_file(&path);
            return Err(failure);
        }
    };
    if signature.len() != SIGNATURE_LEN {
        let _ = fs::remove_file(&path);
        return Err(UpdateFailure::Signature);
    }

    // Se abre permitiendo a otros solo leer y se comprueba leyendo por ESE
    // handle, que se conserva hasta soltar el instalador.
    let mut locked = fs::OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ.0)
        .open(&path)
        .map_err(|_| {
            let _ = fs::remove_file(&path);
            UpdateFailure::Other("no se pudo comprobar el instalador".into())
        })?;
    let mut bytes = Vec::new();
    if locked.read_to_end(&mut bytes).is_err() {
        drop(locked);
        let _ = fs::remove_file(&path);
        return Err(UpdateFailure::Other(
            "no se pudo comprobar el instalador".into(),
        ));
    }
    if !verify_installer(&release.version, &bytes, &signature) {
        drop(locked);
        let _ = fs::remove_file(&path);
        return Err(UpdateFailure::Signature);
    }
    Ok(Some(VerifiedInstaller {
        path,
        _locked: locked,
    }))
}

/// Cómo terminó la bajada del instalador.
enum DownloadOutcome {
    Done,
    Cancelled,
    Failed(UpdateFailure),
}

/// Baja `url` a `path` sin pasar `limit` bytes; avisa con `progress`.
fn download_file(
    url: &str,
    path: &Path,
    limit: u64,
    progress: &mut dyn FnMut(u64) -> bool,
) -> DownloadOutcome {
    let mut file = match File::create(path) {
        Ok(file) => file,
        Err(_) => {
            return DownloadOutcome::Failed(UpdateFailure::Other(
                "no se pudo guardar el instalador".into(),
            ));
        }
    };
    let mut received: u64 = 0;
    let mut too_big = false;
    let mut broken = false;
    let finished = crate::http::get(
        url,
        &mut |chunk: &[u8]| {
            received = received.saturating_add(chunk.len() as u64);
            if received > limit {
                too_big = true;
                return false;
            }
            if file.write_all(chunk).is_err() {
                broken = true;
                return false;
            }
            progress(received)
        },
    );
    match finished {
        Err(failure) => DownloadOutcome::Failed(failure),
        Ok(done) => {
            if too_big {
                DownloadOutcome::Failed(UpdateFailure::Other(
                    "la descarga superó el tamaño esperado".into(),
                ))
            } else if broken {
                DownloadOutcome::Failed(UpdateFailure::Other(
                    "no se pudo guardar el instalador".into(),
                ))
            } else if !done {
                DownloadOutcome::Cancelled
            } else if file.sync_all().is_err() {
                DownloadOutcome::Failed(UpdateFailure::Other(
                    "no se pudo guardar el instalador".into(),
                ))
            } else {
                DownloadOutcome::Done
            }
        }
    }
}

/// Carpeta `%LOCALAPPDATA%\Dokka\updates`.
fn updates_dir() -> Option<PathBuf> {
    // SAFETY: Windows reserva la cadena y se libera con `CoTaskMemFree`.
    let path = unsafe { SHGetKnownFolderPath(&FOLDERID_LocalAppData, KF_FLAG_DEFAULT, None).ok()? };
    // SAFETY: `path` es la cadena que reservó Windows.
    let text = unsafe { path.to_string() };
    // SAFETY: `path` sigue válida hasta liberarla aquí.
    unsafe { CoTaskMemFree(Some(path.0.cast())) };
    let text = text.ok()?;
    if text.trim().is_empty() {
        return None;
    }
    Some(PathBuf::from(text).join("Dokka").join("updates"))
}
