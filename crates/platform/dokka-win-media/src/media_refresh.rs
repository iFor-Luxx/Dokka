//! Relectura de lo que suena y aviso solo cuando algo cambia.
//!
//! La usa tanto el hilo por eventos como el sondeo de reserva: lee sesiones,
//! sesión actual y carátula, y envía cada cosa solo si cambió (o si hay una
//! confirmación pendiente tras una orden). La carátula se reintenta unas
//! veces porque muchas apps la publican un poco después del cambio.

use std::sync::Arc;
use std::sync::mpsc::Sender;

use dokka_scene::Bitmap;
use windows::Media::Control::GlobalSystemMediaTransportControlsSessionManager as Manager;

use crate::MediaSession;
use crate::artwork::read_artwork;
use crate::read_sessions::{read_current_source, read_sessions};

/// Veces que se relee la carátula tras cambiar de canción (unos 4 segundos).
pub(crate) const ARTWORK_TRIES: u8 = 6;

/// Último estado enviado, para avisar solo cuando algo cambia.
pub(crate) struct RefreshState {
    previous: Vec<MediaSession>,
    previous_current: Option<String>,
    previous_song: Option<(String, String, String)>,
    pub(crate) artwork_tries: u8,
    artwork_pixels: Option<Arc<Bitmap>>,
    pub(crate) confirm_pending: bool,
}

impl RefreshState {
    pub(crate) fn new() -> Self {
        Self {
            previous: Vec::new(),
            previous_current: None,
            previous_song: None,
            artwork_tries: 0,
            artwork_pixels: None,
            confirm_pending: false,
        }
    }

    /// Relee sesiones, sesión actual y carátula, y avisa si algo cambió.
    /// `false` significa que el lector ya no existe y hay que terminar.
    pub(crate) fn refresh(
        &mut self,
        manager: &Manager,
        updates: &Sender<Vec<MediaSession>>,
        current_updates: &Sender<Option<String>>,
        artwork_updates: &Sender<Option<Arc<Bitmap>>>,
    ) -> bool {
        let current = read_sessions(manager);
        let current_source = read_current_source(manager);
        let song = current_source.as_ref().and_then(|source| {
            current
                .iter()
                .find(|media| &media.source == source)
                .map(|media| (source.clone(), media.title.clone(), media.artist.clone()))
        });
        let song_changed = song != self.previous_song;
        if song_changed {
            self.previous_song = song.clone();
            self.artwork_tries = ARTWORK_TRIES;
        }
        if self.artwork_tries > 0 {
            self.artwork_tries -= 1;
            let artwork = song
                .as_ref()
                .and_then(|(source, _, _)| read_artwork(manager, source));
            // Solo se avisa si cambia la imagen, para no repintar de más.
            let same = match (&artwork, &self.artwork_pixels) {
                (Some(new), Some(old)) => new.pixels == old.pixels,
                (None, None) => true,
                _ => false,
            };
            if song_changed || !same {
                self.artwork_pixels.clone_from(&artwork);
                if artwork_updates.send(artwork).is_err() {
                    return false;
                }
            }
        }
        if self.confirm_pending
            || current != self.previous
            || current_source != self.previous_current
        {
            self.previous.clone_from(&current);
            self.previous_current.clone_from(&current_source);
            self.confirm_pending = false;
            if updates.send(current).is_err() {
                return false;
            }
            if current_updates.send(current_source).is_err() {
                return false;
            }
        }
        true
    }
}
