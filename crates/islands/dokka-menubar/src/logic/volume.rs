//! Panel de volumen nuevo: barra en gota, silencio y mezclador.
//!
//! Copia en comportamiento la demo de la librería: pulsar fija el nivel ya,
//! arrastrar lo sigue, soltar suelta los tiradores; el silencio cruza en
//! lente; "Opciones avanzadas" despliega las apps con su volumen, su
//! silencio y su menú de salidas.

use dokka_components::volume_panel::{
    AppVolume, VolumePanelHit, VolumePanelProps, volume_app_value, volume_panel, volume_panel_hit,
    volume_panel_size, volume_slider_value,
};
use dokka_model::AudioOutput;
use dokka_scene::Overlay;
use dokka_theme::menubar as bar_measures;
use dokka_theme::volume as measures;

use super::tray::tray_place;
use crate::{Menubar, MenubarAction};

impl Menubar {
    /// Nivel y silencio que muestra el panel (el shell los lee cada `Tick`).
    /// Sincroniza la lente salvo que se esté pulsando.
    pub fn set_volume(&mut self, level: f32, is_muted: bool) {
        self.volume.level = level;
        self.volume.is_muted = is_muted;
        if !self.volume_mute.is_pressed() {
            self.volume_mute.set(is_muted);
        }
    }

    /// Salidas activas para la sección "Salida"; recoloca el alto si el
    /// panel está abierto. Guarda como máximo seis, con la predeterminada
    /// siempre visible.
    pub fn set_audio_outputs(&mut self, outputs: Vec<AudioOutput>) {
        let default = outputs.iter().find(|output| output.is_default).cloned();
        let mut kept = outputs;
        if kept.len() > measures::MAX_OUTPUTS {
            kept.truncate(measures::MAX_OUTPUTS);
        }
        if !kept.iter().any(|output| output.is_default)
            && let Some(default) = default
            && let Some(last) = kept.last_mut()
        {
            *last = default;
        }
        self.audio_outputs = kept;
        self.clamp_volume_state();
        if self.tray_kind() == Some(super::TrayKind::Volume) {
            self.resize_volume();
            // La salida elegida de cada app es por índice: si la lista
            // cambia, sus vistas se recalculan solas al dibujar.
        }
    }

    /// Identificador de la salida con este índice, si sigue en la lista.
    pub fn audio_output_id(&self, index: usize) -> Option<String> {
        self.audio_outputs
            .get(index)
            .map(|output| output.id.clone())
    }

    /// Mide con su tamaño real (según salidas y mezclador) y lo coloca bajo
    /// su icono.
    pub fn open_volume(&mut self, bar_width: f32) {
        let Some(anchor) = self.tray_anchor(super::TrayKind::Volume, bar_width) else {
            return;
        };
        let apps = self.app_volumes();
        let mixer = self.volume_mixer_for(&apps);
        let size = volume_panel_size(&self.audio_outputs, mixer.as_ref());
        self.show_tray(super::TrayKind::Volume, tray_place(anchor, size, bar_width));
        self.volume_hovered = None;
        self.volume_held = None;
        self.volume_menu = None;
    }

    /// Lo que pide el componente, con el mezclador si toca.
    pub(crate) fn volume_props_with<'a>(&self, apps: &'a [AppVolume]) -> VolumePanelProps<'a> {
        VolumePanelProps {
            level: self.volume.level,
            is_muted: self.volume.is_muted,
            hovered: self.volume_hovered,
            swell: self.volume_swell,
            mute_switch: self.volume_mute,
            mixer: self.volume_mixer_for(apps),
        }
    }

    pub(crate) fn volume_overlay(&self) -> Overlay {
        let apps = self.app_volumes();
        let mixer = self.volume_mixer_for(&apps);
        let props = self.volume_props_with(&apps);
        let bounds = self.tray_bounds().unwrap_or(dokka_scene::Rect {
            x: 0.0,
            y: bar_measures::HEIGHT,
            width: volume_panel_size(&self.audio_outputs, mixer.as_ref()).width,
            height: volume_panel_size(&self.audio_outputs, mixer.as_ref()).height,
        });
        let mut overlay = volume_panel(
            &self.theme,
            &self.volume_icons,
            bounds,
            &props,
            &self.audio_outputs,
        );
        zero_overlay_knob(&mut overlay, &props);
        overlay
    }

    /// Botón abajo: el deslizador fija el nivel ya y abre su gota; el
    /// silencio empieza a hincharse; la salida de una app abre su menú.
    /// Con el menú abierto, dentro lo deja pulsado y fuera lo cierra.
    pub(crate) fn volume_press(&mut self, x: f32, y: f32) -> Option<MenubarAction> {
        if self.volume_menu_open() {
            let screen = dokka_scene::Rect {
                x: 0.0,
                y: 0.0,
                width: 10_000.0,
                height: 10_000.0,
            };
            if self
                .volume_menu_bounds(screen)
                .is_some_and(|bounds| contains_point(bounds, x, y))
            {
                self.volume_menu_hover(x, y, screen.width);
                if let Some(menu) = self.volume_menu.as_mut() {
                    menu.pushed_from = Some((x, y));
                }
                return None;
            }
            let bounds = self.tray_bounds()?;
            let apps = self.app_volumes();
            let mixer = self.volume_mixer_for(&apps);
            let hit = volume_panel_hit(bounds, x, y, &self.audio_outputs, mixer.as_ref())?;
            if let VolumePanelHit::AppOutputs(index) = hit {
                self.open_volume_menu(index, (x, y));
            } else if let Some(menu) = self.volume_menu.as_mut() {
                menu.drop.set(false);
            }
            return None;
        }
        let bounds = self.tray_bounds()?;
        let apps = self.app_volumes();
        let mixer = self.volume_mixer_for(&apps);
        let hit = volume_panel_hit(bounds, x, y, &self.audio_outputs, mixer.as_ref())?;
        match hit {
            VolumePanelHit::Slider(level) => {
                self.dragging_slider = true;
                self.volume_swell.press();
                self.volume_hovered = Some(VolumePanelHit::Slider(level));
                Some(MenubarAction::VolumeSetLevel(level))
            }
            VolumePanelHit::Mute => {
                self.volume_mute.press();
                None
            }
            VolumePanelHit::AppSlider(index, level) => {
                self.volume_held = Some(index);
                self.volume_swell.press();
                self.volume_hovered = Some(VolumePanelHit::AppSlider(index, level));
                Some(MenubarAction::VolumeSetAppLevel(index, level))
            }
            VolumePanelHit::AppOutputs(index) => {
                self.open_volume_menu(index, (x, y));
                None
            }
            _ => None,
        }
    }

    /// Arrastrando: el nivel sigue al cursor en vivo, y la app deja su silencio.
    pub(crate) fn volume_drag(&mut self, x: f32) -> Option<MenubarAction> {
        let bounds = self.tray_bounds()?;
        if let Some(index) = self.volume_held {
            let apps = self.app_volumes();
            let mixer = self.volume_mixer_for(&apps)?;
            let level = volume_app_value(bounds, x, index, &self.audio_outputs, &mixer);
            self.volume_hovered = Some(VolumePanelHit::AppSlider(index, level));
            return Some(MenubarAction::VolumeSetAppLevel(index, level));
        }
        if !self.dragging_slider {
            return None;
        }
        let level = volume_slider_value(bounds, x);
        self.volume_hovered = Some(VolumePanelHit::Slider(level));
        Some(MenubarAction::VolumeSetLevel(level))
    }

    /// Suelta el botón: elige salida, silencio, ajustes o despliegue. Soltar
    /// tras arrastrar no es un clic y no elige nada más.
    pub(crate) fn volume_click(
        &mut self,
        x: f32,
        y: f32,
        bar_width: f32,
        screen_height: f32,
    ) -> Option<MenubarAction> {
        // El menú se queda con el clic mientras está abierto.
        if self.volume_menu_open() {
            return self.volume_menu_click(x, y, bar_width, screen_height);
        }
        // Soltar tras arrastrar no es un clic: el cursor pudo quedar sobre
        // el altavoz y silenciaría sin querer. Suelta los tiradores igual.
        let was_drag =
            std::mem::take(&mut self.dragging_slider) || self.volume_held.take().is_some();
        self.volume_swell.release();
        if was_drag {
            return None;
        }
        // El silencio se suelta aquí: si fue clic, cruza; si se soltó fuera,
        // vuelve sin acción.
        if self.volume_mute.is_pressed() {
            let bounds = self.tray_bounds()?;
            let apps = self.app_volumes();
            let mixer = self.volume_mixer_for(&apps);
            let on_mute = matches!(
                volume_panel_hit(bounds, x, y, &self.audio_outputs, mixer.as_ref()),
                Some(VolumePanelHit::Mute)
            );
            self.volume_mute.release();
            if on_mute {
                return Some(MenubarAction::VolumeToggleMute);
            }
            return None;
        }
        let bounds = self.tray_bounds()?;
        let apps = self.app_volumes();
        let mixer = self.volume_mixer_for(&apps);
        match volume_panel_hit(bounds, x, y, &self.audio_outputs, mixer.as_ref()) {
            Some(VolumePanelHit::Slider(level)) => Some(MenubarAction::VolumeSetLevel(level)),
            Some(VolumePanelHit::Output(index)) => Some(MenubarAction::ChooseOutput(index)),
            Some(VolumePanelHit::Mute) => Some(MenubarAction::VolumeToggleMute),
            Some(VolumePanelHit::Settings) => Some(MenubarAction::OpenSoundSettings),
            Some(VolumePanelHit::Advanced) => {
                self.volume_mixer_target = !self.volume_mixer_target;
                let target = if self.volume_mixer_target { 100.0 } else { 0.0 };
                self.volume_mixer_open.set_target(target);
                if !self.volume_mixer_target {
                    self.volume_menu = None;
                }
                self.resize_volume();
                None
            }
            Some(hit @ (VolumePanelHit::AppMute(_) | VolumePanelHit::AppSlider(_, _))) => {
                self.volume_app_click(hit)
            }
            Some(VolumePanelHit::AppOutputs(_)) => None,
            None => None,
        }
    }

    pub(crate) fn volume_hover(&mut self, x: f32, y: f32, bar_width: f32) {
        if self.volume_menu_open() {
            self.volume_menu_hover(x, y, bar_width);
            return;
        }
        let hit = self.tray_bounds().and_then(|bounds| {
            let apps = self.app_volumes();
            let mixer = self.volume_mixer_for(&apps);
            volume_panel_hit(bounds, x, y, &self.audio_outputs, mixer.as_ref())
        });
        // El valor bajo el cursor cambia al mover: para no repintar por
        // cada píxel, la huella solo recuerda si hay barra o no.
        self.volume_hovered = hit.map(|hit| match hit {
            VolumePanelHit::Slider(_) => VolumePanelHit::Slider(0.0),
            VolumePanelHit::AppSlider(index, _) => VolumePanelHit::AppSlider(index, 0.0),
            rest => rest,
        });
    }
}

/// Deja a tamaño cero el tirador en lente del `overlay`, sin cambiar el
/// número de planos: su cristal va en `scene.lifted`.
fn zero_overlay_knob(overlay: &mut Overlay, props: &VolumePanelProps) {
    use dokka_scene::Rect;
    let zero = Rect {
        x: 0.0,
        y: 0.0,
        width: 0.0,
        height: 0.0,
    };
    // Planos: 4 del deslizador + 2 del interruptor.
    if overlay.flat_panels.len() < 6 {
        return;
    }
    let held_app = props.mixer.is_some_and(|mixer| mixer.held.is_some());
    if props.swell.lift() > 0.0 && !held_app {
        overlay.flat_panels[3].bounds = zero;
    }
    if props.mute_switch.lift() > 0.0 {
        overlay.flat_panels[5].bounds = zero;
    }
}

fn contains_point(area: dokka_scene::Rect, x: f32, y: f32) -> bool {
    x >= area.x && x <= area.x + area.width && y >= area.y && y <= area.y + area.height
}
