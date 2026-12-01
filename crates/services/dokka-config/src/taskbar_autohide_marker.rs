//! Si Dokka activó el ocultar automáticamente de la barra y debe quitarlo.
//!
//! Existe `%APPDATA%\Dokka\taskbar_autohide.txt` solo mientras el ocultar
//! automático lo puso Dokka: al mostrar la barra se quita el ajuste y se
//! borra. Si el usuario ya lo tenía, no se marca nada.

use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

use dokka_contracts::ContractError;

/// Marca en `%APPDATA%\Dokka` de que el ocultar automático es de Dokka.
#[derive(Debug)]
pub struct TaskbarAutohideMarker {
    folder: PathBuf,
}

impl TaskbarAutohideMarker {
    /// Usa la carpeta de datos del usuario.
    pub fn in_user_folder() -> Result<Self, ContractError> {
        let folder = std::env::var_os("APPDATA").ok_or(ContractError::NotFound)?;
        Ok(Self {
            folder: PathBuf::from(folder).join("Dokka"),
        })
    }

    /// Fichero que dice que Dokka activó el ocultar automático.
    fn path(&self) -> PathBuf {
        self.folder.join("taskbar_autohide.txt")
    }

    /// `true` si Dokka lo activó y aún debe quitarlo.
    pub fn is_marked(&self) -> bool {
        self.path().exists()
    }

    /// Recuerda que Dokka lo activó; se escribe antes de activarlo.
    pub fn mark(&self) -> Result<(), ContractError> {
        fs::create_dir_all(&self.folder)
            .and_then(|()| fs::write(self.path(), "set\n"))
            .map_err(|error| ContractError::Failed(error.to_string()))
    }

    /// Olvida la marca tras quitar el ajuste. Sin archivo no falla.
    pub fn unmark(&self) -> Result<(), ContractError> {
        match fs::remove_file(self.path()) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
            Err(error) => Err(ContractError::Failed(error.to_string())),
        }
    }
}
