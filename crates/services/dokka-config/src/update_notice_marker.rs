//! Si ya se avisó de una versión nueva: una sola tarjeta por versión.
//!
//! Guarda en `%APPDATA%\Dokka` la última versión avisada. Con una versión
//! distinta vuelve a avisar; con la misma, no. No toca el recorrido inicial:
//! ni lee ni escribe `onboarding.txt` ni `preferences.txt`, así que el
//! onboarding sigue decidiendo por su cuenta si era un Dokka nuevo.

use std::fs;
use std::path::PathBuf;

use dokka_contracts::ContractError;
use dokka_model::Version;

/// Recuerda de qué versión nueva ya se avisó en la barra.
#[derive(Debug)]
pub struct UpdateNoticeMarker {
    folder: PathBuf,
}

impl UpdateNoticeMarker {
    /// Usa la carpeta de datos del usuario.
    pub fn in_user_folder() -> Result<Self, ContractError> {
        let folder = std::env::var_os("APPDATA").ok_or(ContractError::NotFound)?;
        Ok(Self {
            folder: PathBuf::from(folder).join("Dokka"),
        })
    }

    /// Fichero con la última versión avisada.
    fn path(&self) -> PathBuf {
        self.folder.join("update_notice.txt")
    }

    /// `true` si ya se avisó de esta versión exacta.
    pub fn was_notified(&self, version: Version) -> bool {
        match fs::read_to_string(self.path()) {
            Ok(text) => text.trim() == version.to_string(),
            Err(_) => false,
        }
    }

    /// Recuerda que ya se avisó de esta versión.
    pub fn remember(&self, version: Version) -> Result<(), ContractError> {
        fs::create_dir_all(&self.folder)
            .and_then(|()| fs::write(self.path(), format!("{version}\n")))
            .map_err(|error| ContractError::Failed(error.to_string()))
    }
}
