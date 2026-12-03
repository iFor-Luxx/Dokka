//! Baldosas uniformes del Launchpad, calculadas una vez por app.
//!
//! El shell pide las imágenes en cada redibujado; aquí se guarda la baldosa
//! ya tratada por app y se reutiliza mientras siga el mismo `Bitmap`.
//! La caché sobrevive entre aperturas, guarda hasta `MAX_TILES` y expulsa la
//! menos usada sin tocar lo que se está mostrando en ese fotograma.
//! Solo se podan las apps que ya no están.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use dokka_icons::app_tile;
use dokka_model::{AppId, AppInfo};
use dokka_scene::Bitmap;
use dokka_theme::Theme;

/// Tope generoso: una página muestra unas decenas de apps.
const MAX_TILES: usize = 512;

/// Baldosa ya tratada por app, junto a su imagen original.
#[derive(Debug, Default)]
pub(crate) struct TileCache {
    entries: HashMap<AppId, Entry>,
    /// Reloj propio: cada fotograma suma uno y marca lo mostrado.
    clock: u64,
}

/// Baldosa tratada junto a su imagen original y su último uso.
#[derive(Debug)]
struct Entry {
    source: Arc<Bitmap>,
    tiled: Arc<Bitmap>,
    used: u64,
}

impl TileCache {
    /// Descarta las apps que ya no están, conservando el resto entre aperturas.
    pub(crate) fn prune(&mut self, apps: &[AppInfo]) {
        let wanted: HashSet<&str> = apps.iter().map(|app| app.id.as_str()).collect();
        self.entries.retain(|id, _| wanted.contains(id.as_str()));
    }

    /// Baldosas para las apps pedidas, reutilizando las ya calculadas.
    /// No poda: se poda una vez al abrir; por fotograma solo se reutiliza.
    /// Un icono nuevo obliga a repintar, así que lo mostrado no se expulsa.
    pub(crate) fn tiled(
        &mut self,
        apps: &[AppInfo],
        images: &HashMap<AppId, Arc<Bitmap>>,
        theme: &Theme,
    ) -> HashMap<AppId, Arc<Bitmap>> {
        let mut out = HashMap::with_capacity(apps.len());
        self.clock = self.clock.wrapping_add(1);
        let now = self.clock;
        for app in apps {
            let Some(source) = images.get(&app.id) else {
                continue;
            };
            if let Some(entry) = self.entries.get_mut(&app.id) {
                if Arc::ptr_eq(&entry.source, source) {
                    entry.used = now;
                    out.insert(app.id.clone(), Arc::clone(&entry.tiled));
                    continue;
                }
                let tiled = app_tile(source, theme).map_or_else(|| Arc::clone(source), Arc::new);
                entry.source = Arc::clone(source);
                entry.tiled = Arc::clone(&tiled);
                entry.used = now;
                out.insert(app.id.clone(), tiled);
                continue;
            }
            let tiled = app_tile(source, theme).map_or_else(|| Arc::clone(source), Arc::new);
            self.entries.insert(
                app.id.clone(),
                Entry {
                    source: Arc::clone(source),
                    tiled: Arc::clone(&tiled),
                    used: now,
                },
            );
            out.insert(app.id.clone(), tiled);
        }
        self.evict(&out);
        out
    }

    /// Expulsa las menos usadas hasta volver al tope, sin tocar lo mostrado.
    /// Solo se recorre al superar el tope; por fotograma solo se marca.
    /// Si todo lo viejo se muestra ahora, queda algo por encima del tope
    /// hasta el siguiente fotograma: la página visible es pequeña.
    fn evict(&mut self, shown: &HashMap<AppId, Arc<Bitmap>>) {
        let mut over = self.entries.len().saturating_sub(MAX_TILES);
        while over > 0 {
            let oldest = self
                .entries
                .iter()
                .filter(|(id, _)| !shown.contains_key(*id))
                .min_by_key(|(_, entry)| entry.used)
                .map(|(id, _)| id.clone());
            let Some(oldest) = oldest else {
                return;
            };
            self.entries.remove(&oldest);
            over -= 1;
        }
    }
}
