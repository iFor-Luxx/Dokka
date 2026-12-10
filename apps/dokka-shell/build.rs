//! Mete en el ejecutable las páginas del recorrido ya compiladas.
//!
//! Con `DOKKA_ONBOARDING` (lo pone `tools/build_installer.ps1`) incrusta esa
//! carpeta; sin ella la lista queda vacía y se usan las páginas del repositorio.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

/// Nunca se reparten: letra sin licencia y foto de muestra del navegador.
const NEVER_SHIPPED: [&str; 2] = ["local-fonts", "escritorio.jpg"];

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-env-changed=DOKKA_ONBOARDING");
    let mut list = String::from("&[\n");
    if let Some(folder) = std::env::var_os("DOKKA_ONBOARDING") {
        let folder = PathBuf::from(folder);
        if !folder.join("index.html").is_file() {
            return Err("DOKKA_ONBOARDING no tiene las páginas compiladas".into());
        }
        add_folder(&folder, &folder, &mut list)?;
    }
    list.push(']');
    let out = PathBuf::from(std::env::var_os("OUT_DIR").ok_or("falta OUT_DIR")?);
    fs::write(out.join("onboarding_pages.rs"), list)?;
    // Icono del exe (gatito): solo si ya existe el .ico generado desde el svg.
    println!("cargo:rerun-if-changed=../../assets/icon/dokka.ico");
    if Path::new("../../assets/icon/dokka.ico").is_file() {
        let mut resource = winres::WindowsResource::new();
        resource.set_icon("../../assets/icon/dokka.ico");
        if let Err(error) = resource.compile() {
            println!("cargo:warning=no se pudo incrustar el icono: {error}");
        }
    } else {
        println!("cargo:warning=falta ../../assets/icon/dokka.ico: el exe sale sin icono");
    }
    Ok(())
}

fn add_folder(root: &Path, folder: &Path, list: &mut String) -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-changed={}", folder.display());
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        let skipped = path
            .file_name()
            .is_some_and(|name| NEVER_SHIPPED.iter().any(|never| name == *never));
        if skipped {
            continue;
        }
        if path.is_dir() {
            add_folder(root, &path, list)?;
            continue;
        }
        println!("cargo:rerun-if-changed={}", path.display());
        let name = path
            .strip_prefix(root)?
            .to_string_lossy()
            .replace('\\', "/");
        let source = path.canonicalize()?.to_string_lossy().into_owned();
        list.push_str(&format!(
            "({name:?}, include_bytes!({source:?}) as &[u8]),\n"
        ));
    }
    Ok(())
}
