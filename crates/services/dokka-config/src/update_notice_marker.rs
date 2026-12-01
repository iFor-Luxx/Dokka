//! Si ya se avisó de una versión nueva: una tarjeta que vuelve a las 24 h.
//!
//! Guarda en `%APPDATA%\Dokka` la última versión avisada con la hora en que
//! se mostró. Con otra versión vuelve a avisar; con la misma, pasadas 24 h.
//! Un archivo ilegible o con el formato viejo cuenta como pendiente.
//! No toca el recorrido inicial: ni lee ni escribe `onboarding.txt` ni
//! `preferences.txt`, así que el onboarding sigue decidiendo por su cuenta
//! si era un Dokka nuevo.

use std::fs;
use std::path::PathBuf;

use dokka_contracts::ContractError;
use dokka_model::Version;

/// Horas de espera tras "Más tarde" antes de volver a avisar.
pub const SNOOZE_SECS: u64 = 24 * 60 * 60;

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

    /// Fichero con la última versión avisada y la hora en que se mostró.
    fn path(&self) -> PathBuf {
        self.folder.join("update_notice.txt")
    }

    /// `true` si toca avisar de esta versión: otra versión, nunca avisada
    /// o pasadas 24 h desde que se mostró. El reloj lo da el shell.
    pub fn is_due(&self, version: Version, now_unix_secs: u64) -> bool {
        let text = match fs::read_to_string(self.path()) {
            Ok(text) => text,
            Err(_) => return true,
        };
        let mut parts = text.split_whitespace();
        let Some(saved) = parts.next() else {
            return true;
        };
        let Some(saved_version) = Version::parse(saved) else {
            return true;
        };
        if saved_version != version {
            return true;
        }
        let Some(stamp) = parts.next() else {
            // Formato viejo: solo la versión, sin hora.
            return true;
        };
        let Ok(shown) = stamp.parse::<u64>() else {
            return true;
        };
        now_unix_secs.saturating_sub(shown) >= SNOOZE_SECS
    }

    /// Recuerda que se mostró esta versión en esta hora.
    pub fn remember(&self, version: Version, now_unix_secs: u64) -> Result<(), ContractError> {
        fs::create_dir_all(&self.folder)
            .and_then(|()| fs::write(self.path(), format!("{version} {now_unix_secs}\n")))
            .map_err(|error| ContractError::Failed(error.to_string()))
    }
}
