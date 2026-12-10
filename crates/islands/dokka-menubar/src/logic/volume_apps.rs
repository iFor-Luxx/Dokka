//! Apps del mezclador: guarda la lista y arma sus piezas.
//!
//! La isla guarda los modelos y sus iconos; el componente solo recibe vistas.
//! Sin "Volumen por app" no hay mezclador y no se consulta nada.

use dokka_components::volume_panel::{AppVolume, VolumeMixer};
use dokka_model::AudioApp;
use dokka_scene::Bitmap;
use std::sync::Arc;

use crate::{Menubar, MenubarAction};

/// `Glide` se para a 0,3 de su destino: se anima de 0 a 100, no de 0 a 1.
const FULL: f32 = 100.0;

impl Menubar {
    /// Guarda las apps que suenan con sus iconos; con el panel abierto,
    /// recoloca su alto. Solo se llama con el panel abierto y la preferencia
    /// encendida; en otro caso el mezclador queda en `None`.
    pub fn set_audio_apps(&mut self, apps: Vec<AudioApp>, icons: Vec<Option<Arc<Bitmap>>>) {
        self.audio_apps = apps;
        self.volume_app_icons = icons;
        self.clamp_volume_state();
        if self.tray_kind() == Some(super::TrayKind::Volume) {
            self.resize_volume();
        }
    }

    /// Identificador de la app con este índice, si sigue en la lista.
    pub fn audio_app_id(&self, index: usize) -> Option<String> {
        self.audio_apps.get(index).map(|app| app.id.clone())
    }

    /// Las apps como las pide el componente, con su salida por índice.
    pub(crate) fn app_volumes(&self) -> Vec<AppVolume> {
        self.audio_apps
            .iter()
            .zip(
                self.volume_app_icons
                    .iter()
                    .cloned()
                    .chain(std::iter::repeat(None)),
            )
            .map(|(app, icon)| AppVolume {
                name: app.name.clone(),
                icon,
                level: app.level,
                is_muted: app.is_muted,
                output: app
                    .output
                    .as_ref()
                    .and_then(|id| self.audio_outputs.iter().position(|out| &out.id == id)),
            })
            .collect()
    }

    /// El mezclador para el componente; `None` sin "Volumen por app".
    pub(crate) fn volume_mixer_for<'a>(&self, apps: &'a [AppVolume]) -> Option<VolumeMixer<'a>> {
        if !self.shown.volume_apps {
            return None;
        }
        Some(VolumeMixer {
            apps,
            open: self.volume_mixer_open.value() / FULL,
            held: self.volume_held,
        })
    }

    /// Recoloca el alto del panel abierto con su tamaño real.
    pub(crate) fn resize_volume(&mut self) {
        let apps = self.app_volumes();
        let mixer = self.volume_mixer_for(&apps);
        let size =
            dokka_components::volume_panel::volume_panel_size(&self.audio_outputs, mixer.as_ref());
        self.tray = self.tray.map(|open| super::OpenTray {
            panel: dokka_scene::Rect {
                x: open.panel.x,
                y: open.panel.y,
                width: size.width,
                height: size.height,
            },
            ..open
        });
    }

    /// Limpia lo que ya no existe tras cambiar salidas o apps.
    pub(crate) fn clamp_volume_state(&mut self) {
        if let Some(hovered) = self.volume_hovered {
            let still = match hovered {
                dokka_components::volume_panel::VolumePanelHit::Output(index) => {
                    index < dokka_theme::volume::visible_outputs(self.audio_outputs.len())
                }
                dokka_components::volume_panel::VolumePanelHit::AppMute(index)
                | dokka_components::volume_panel::VolumePanelHit::AppOutputs(index) => {
                    index < self.audio_apps.len()
                }
                dokka_components::volume_panel::VolumePanelHit::AppSlider(index, _) => {
                    index < self.audio_apps.len()
                }
                _ => true,
            };
            if !still {
                self.volume_hovered = None;
            }
        }
        if self
            .volume_held
            .is_some_and(|held| held >= self.audio_apps.len())
        {
            self.volume_held = None;
        }
        if self
            .volume_menu
            .as_ref()
            .is_some_and(|menu| menu.app >= self.audio_apps.len())
        {
            self.volume_menu = None;
        }
    }

    /// Clic en una fila de app: silencio, salida o nada.
    pub(crate) fn volume_app_click(
        &mut self,
        hit: dokka_components::volume_panel::VolumePanelHit,
    ) -> Option<MenubarAction> {
        match hit {
            dokka_components::volume_panel::VolumePanelHit::AppMute(index) => {
                Some(MenubarAction::VolumeToggleAppMute(index))
            }
            dokka_components::volume_panel::VolumePanelHit::AppSlider(index, level) => {
                Some(MenubarAction::VolumeSetAppLevel(index, level))
            }
            _ => None,
        }
    }
}
