//! Opciones elegidas antes, para respetarlas al actualizar.
//!
//! La actualización reinstala encima sin preguntar: el acceso directo del
//! escritorio se conserva si hoy existe y el arranque con Windows si hoy
//! existe su entrada. Si algo no se puede leer, se entiende que no estaba.

use dokka_contracts::InstallOptions;

use crate::locations::desktop_link;
use crate::registry_run::read_run_value;

/// Lo elegido antes: escritorio si existe su acceso directo y arranque si
/// existe su entrada. Nunca falla: lo ilegible cuenta como ausente.
pub fn previous_install_options() -> InstallOptions {
    InstallOptions {
        start_with_windows: start_with_windows_enabled(),
        desktop_shortcut: desktop_shortcut_exists(),
    }
}

/// `true` si hoy existe el acceso directo del escritorio.
fn desktop_shortcut_exists() -> bool {
    desktop_link().map(|link| link.is_file()).unwrap_or(false)
}

/// `true` si hoy existe la entrada de arranque de Dokka.
fn start_with_windows_enabled() -> bool {
    read_run_value().is_some()
}
