//! Si toca mostrar el recorrido inicial: solo en un equipo sin Dokka previo.

use std::fs;
use std::path::PathBuf;

use dokka_contracts::ContractError;

/// Marca en `%APPDATA%\Dokka` de que el recorrido ya se mostró.
#[derive(Debug)]
pub struct OnboardingMarker {
    folder: PathBuf,
}

impl OnboardingMarker {
    /// Usa la carpeta de datos del usuario.
    pub fn in_user_folder() -> Result<Self, ContractError> {
        let folder = std::env::var_os("APPDATA").ok_or(ContractError::NotFound)?;
        Ok(Self {
            folder: PathBuf::from(folder).join("Dokka"),
        })
    }

    /// `true` la primera vez. Con preferencias guardadas ya había un Dokka en
    /// marcha: no se le muestra para no cambiar lo que eligió.
    pub fn is_first_run(&self) -> bool {
        !self.folder.join("onboarding.txt").exists()
            && !self.folder.join("preferences.txt").exists()
    }

    /// Recuerda que ya se mostró.
    pub fn mark_shown(&self) -> Result<(), ContractError> {
        fs::create_dir_all(&self.folder)
            .and_then(|()| fs::write(self.folder.join("onboarding.txt"), "shown\n"))
            .map_err(|error| ContractError::Failed(error.to_string()))
    }
}
