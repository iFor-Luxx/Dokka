//! Parte de actualizaciones en `preferences.txt`: búsqueda y versiones.
//!
//! Claves `updates.*`; lo desconocido o mal escrito se ignora y queda de
//! fábrica (buscar solo, sin versiones de prueba).

use dokka_model::Preferences;

use super::preferences_file::{format_bool, parse_bool};

/// Aplica una clave de actualizaciones; `true` si era de actualizaciones
/// (aunque el valor falle).
pub(crate) fn apply_updates(preferences: &mut Preferences, key: &str, value: &str) -> bool {
    match key {
        "updates.automatic" => {
            if let Some(parsed) = parse_bool(value) {
                preferences.updates.automatic = parsed;
            }
            true
        }
        "updates.test_versions" => {
            if let Some(parsed) = parse_bool(value) {
                preferences.updates.test_versions = parsed;
            }
            true
        }
        _ => false,
    }
}

/// Líneas de actualizaciones en orden estable para escribir el archivo.
pub(crate) fn render_updates(preferences: &Preferences) -> Vec<(&'static str, String)> {
    vec![
        (
            "updates.automatic",
            format_bool(preferences.updates.automatic),
        ),
        (
            "updates.test_versions",
            format_bool(preferences.updates.test_versions),
        ),
    ]
}
