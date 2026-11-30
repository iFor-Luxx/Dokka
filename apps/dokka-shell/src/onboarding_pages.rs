//! Las páginas del recorrido que viajan dentro del ejecutable.

use std::fs;
use std::io;
use std::path::PathBuf;

/// Ruta relativa y contenido; vacía si se compiló sin ellas (`build.rs`).
static PAGES: &[(&str, &[u8])] = include!(concat!(env!("OUT_DIR"), "/onboarding_pages.rs"));

/// Las escribe en la carpeta local de Dokka y devuelve dónde; `None` si este
/// ejecutable no las lleva.
pub(crate) fn extract_pages() -> Option<PathBuf> {
    if PAGES.is_empty() {
        return None;
    }
    let local = std::env::var_os("LOCALAPPDATA")?;
    let folder = PathBuf::from(local).join("Dokka").join("onboarding");
    match write_all(&folder) {
        Ok(()) => Some(folder),
        Err(error) => {
            eprintln!("Dokka no pudo preparar el recorrido: {error}");
            None
        }
    }
}

fn write_all(folder: &std::path::Path) -> io::Result<()> {
    // Fuera lo de una versión anterior: los nombres cambian entre compilaciones.
    match fs::remove_dir_all(folder) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
        _ => {}
    }
    for (name, bytes) in PAGES {
        let path = folder.join(name);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, bytes)?;
    }
    Ok(())
}
