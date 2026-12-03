use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use dokka_scene::Bitmap;
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};

use crate::load_icon::load_icon;

/// Tope generoso: lo visible se toca en cada fotograma y así no sale.
const MAX_ICONS: usize = 512;

/// Iconos ya consultados, para pedir cada uno a Windows una sola vez.
/// Guarda hasta `MAX_ICONS` y expulsa el menos usado.
#[derive(Debug)]
pub struct IconCache {
    icons: HashMap<PathBuf, Entry>,
    /// Reloj propio: cada consulta suma uno y marca la entrada.
    clock: u64,
}

/// Icono guardado junto a su último uso.
#[derive(Debug)]
struct Entry {
    image: Option<Arc<Bitmap>>,
    used: u64,
}

impl IconCache {
    /// Debe usarse siempre desde el hilo que lo crea.
    pub fn new() -> Self {
        // SAFETY: inicializa COM en este hilo para toda la vida del proceso.
        // Si ya estaba inicializado, la llamada no tiene efecto.
        let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        Self {
            icons: HashMap::new(),
            clock: 0,
        }
    }

    pub fn icon_for(&mut self, executable: &Path) -> Option<Arc<Bitmap>> {
        self.clock = self.clock.wrapping_add(1);
        let now = self.clock;
        if let Some(entry) = self.icons.get_mut(executable) {
            entry.used = now;
            return entry.image.clone();
        }
        let image = load_icon(executable).ok().map(Arc::new);
        self.icons.insert(
            executable.to_path_buf(),
            Entry {
                image: image.clone(),
                used: now,
            },
        );
        self.evict();
        image
    }

    /// Expulsa los menos usados hasta volver al tope. Solo se recorre al
    /// superar el tope; la consulta habitual solo marca el contador.
    fn evict(&mut self) {
        let mut over = self.icons.len().saturating_sub(MAX_ICONS);
        while over > 0 {
            let oldest = self
                .icons
                .iter()
                .min_by_key(|(_, entry)| entry.used)
                .map(|(key, _)| key.clone());
            let Some(oldest) = oldest else {
                return;
            };
            self.icons.remove(&oldest);
            over -= 1;
        }
    }
}

impl Default for IconCache {
    fn default() -> Self {
        Self::new()
    }
}
