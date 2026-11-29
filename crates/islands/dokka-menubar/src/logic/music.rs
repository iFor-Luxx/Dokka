//! Panel de música: canción actual, apertura, dibujo y botones.

use std::sync::Arc;

use dokka_components::music_panel::{
    MusicPanelHit, MusicTrack, music_panel_hit, music_panel_panel, music_panel_size,
};
use dokka_model::NowPlayingInfo;
use dokka_scene::{Bitmap, Overlay};

use super::tray::tray_place;
use crate::{Menubar, MenubarAction};

impl Menubar {
    /// Lo que suena ahora; sin nada, el panel muestra su vacío.
    /// El shell la rellena cada `Tick` desde `MediaMonitor`, con la
    /// carátula que leyó su hilo. Sin canción no se guarda carátula.
    pub fn set_now_playing(
        &mut self,
        current: Option<NowPlayingInfo>,
        artwork: Option<Arc<Bitmap>>,
    ) {
        let had_track = self.track.is_some();
        self.track = current
            .filter(|info| !info.title.trim().is_empty())
            .map(|info| MusicTrack {
                title: info.title,
                artist: info.artist,
                is_playing: info.is_playing,
            });
        self.now_playing = self.track.as_ref().map_or(
            NowPlayingInfo {
                title: String::new(),
                artist: String::new(),
                is_playing: false,
            },
            |track| NowPlayingInfo {
                title: track.title.clone(),
                artist: track.artist.clone(),
                is_playing: track.is_playing,
            },
        );
        self.artwork = self.track.as_ref().and(artwork);
        // El icono solo se ve con canción: al aparecer o desaparecer, la
        // fila se recoloca y el panel abierto quedaría colgando del icono
        // viejo. Se cierra, como al cambiar el orden en `set_shown`; el
        // buscador va centrado, sin ancla en la fila, y se queda abierto.
        // Ni cada `Tick` ni un cambio de canción cierran nada.
        if had_track != self.track.is_some()
            && !matches!(self.tray_kind(), None | Some(super::TrayKind::Search))
        {
            self.close_tray();
        }
    }

    /// Carátula actual, para reutilizarla en otros paneles.
    pub fn artwork(&self) -> Option<Arc<Bitmap>> {
        self.artwork.clone()
    }

    /// Mide con su tamaño real y lo coloca bajo su icono.
    pub fn open_music(&mut self, bar_width: f32) {
        let Some(anchor) = self.tray_anchor(super::TrayKind::Music, bar_width) else {
            return;
        };
        let size = music_panel_size(self.track.as_ref());
        self.show_tray(super::TrayKind::Music, tray_place(anchor, size, bar_width));
    }

    pub(crate) fn music_overlay(&self) -> Overlay {
        let bounds = self.tray_bounds().unwrap_or(dokka_scene::Rect {
            x: 0.0,
            y: dokka_theme::menubar::HEIGHT,
            width: music_panel_size(self.track.as_ref()).width,
            height: music_panel_size(self.track.as_ref()).height,
        });
        music_panel_panel(
            &self.theme,
            &self.music_icons,
            bounds,
            self.track.as_ref(),
            self.artwork.as_ref(),
        )
    }

    pub(crate) fn music_click(&mut self, x: f32, y: f32) -> Option<MenubarAction> {
        let bounds = self.tray_bounds()?;
        match music_panel_hit(bounds, x, y, self.track.as_ref()) {
            Some(MusicPanelHit::Previous) => Some(MenubarAction::MusicPrevious),
            Some(MusicPanelHit::Toggle) => Some(MenubarAction::MusicToggle),
            Some(MusicPanelHit::Next) => Some(MenubarAction::MusicNext),
            None => None,
        }
    }
}
