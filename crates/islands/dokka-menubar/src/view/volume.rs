//! Escena del volumen nuevo: gotas, recorte y menú.
//!
//! Las gotas de `volume_panel_lenses` van a `scene.lifted` con la sombra del
//! interruptor; su plano en el `overlay` queda a tamaño cero. El mezclador de
//! `volume_mixer` va a `scene.clipped` recortado a su área. El menú de
//! salidas va a `scene.submenu` como `dropdown_menu` compacto.

use std::sync::Arc;

use dokka_components::volume_panel::{volume_mixer, volume_panel_lenses};
use dokka_scene::{ClippedPieces, Icon, IconImage, LiftedPiece, Overlay, Rect, Shadow};

use crate::Menubar;

impl Menubar {
    /// Gotas abiertas (tirador y/o interruptor) con la sombra del interruptor.
    /// Los mismos valores y color de tema que en Preferencias.
    pub(crate) fn volume_lifted(&self) -> Vec<LiftedPiece> {
        let Some(bounds) = self.tray_bounds() else {
            return Vec::new();
        };
        if self.tray_kind() != Some(crate::TrayKind::Volume) {
            return Vec::new();
        }
        let apps = self.app_volumes();
        let props = self.volume_props_with(&apps);
        let base: dokka_scene::Color = self.theme.settings.switch_lift_shadow;
        volume_panel_lenses(&self.theme, bounds, &props, &self.audio_outputs)
            .into_iter()
            .map(|(panel, lift)| {
                let lift = lift.clamp(0.0, 1.0);
                LiftedPiece {
                    panel,
                    shadow: Shadow {
                        color: dokka_scene::Color {
                            alpha: (f32::from(base.alpha) * lift) as u8,
                            ..base
                        },
                        blur: dokka_theme::settings::SWITCH_LIFT_SHADOW_BLUR,
                        offset: (
                            0.0,
                            dokka_theme::settings::SWITCH_LIFT_SHADOW_OFFSET_Y,
                        ),
                    },
                }
            })
            .collect()
    }

    /// El mezclador recortado a lo que ya asomó. Los botones de salida van
    /// como iconos (puntos sobre su círculo); el de la app con menú abierto
    /// no se pinta porque lo tapa su menú.
    pub(crate) fn volume_clipped(&self) -> Option<ClippedPieces> {
        let bounds = self.tray_bounds()?;
        if self.tray_kind() != Some(crate::TrayKind::Volume) {
            return None;
        }
        let apps = self.app_volumes();
        let props = self.volume_props_with(&apps);
        let parts = volume_mixer(&self.theme, &self.volume_icons, bounds, &props, &self.audio_outputs)?;
        if parts.area.height <= 0.0 {
            return None;
        }
        let mut flats: Vec<dokka_scene::Panel> = parts.sliders.iter().flatten().copied().collect();
        // Con una app en la mano, su tirador va en `lifted`: se deja a cero.
        if let Some(held) = props.mixer.and_then(|mixer| mixer.held) {
            if props.swell.lift() > 0.0 {
                if let Some(panel) = flats.get_mut(held * 4 + 3) {
                    panel.bounds = Rect {
                        x: 0.0,
                        y: 0.0,
                        width: 0.0,
                        height: 0.0,
                    };
                }
            }
        }
        let mut icons = parts.icons;
        let taken = self.volume_menu.as_ref().map(|menu| menu.app);
        icons.extend(self.output_buttons(&apps, taken));
        Some(ClippedPieces {
            area: parts.area,
            flats,
            texts: parts.texts,
            icons,
        })
    }

    /// Botones redondos del menú de salidas, salvo el de la app con menú.
    fn output_buttons(
        &self,
        apps: &[dokka_components::volume_panel::AppVolume],
        taken: Option<usize>,
    ) -> Vec<Icon> {
        let Some(bounds) = self.tray_bounds() else {
            return Vec::new();
        };
        let Some(mixer) = self.volume_mixer_for(apps) else {
            return Vec::new();
        };
        let mut buttons = Vec::new();
        for (index, _) in apps.iter().enumerate() {
            if taken == Some(index) {
                continue;
            }
            let Some(button) = dokka_components::volume_panel::volume_output_button(
                bounds,
                index,
                &self.audio_outputs,
                &mixer,
            ) else {
                continue;
            };
            let hovered = self.volume_hovered
                == Some(dokka_components::volume_panel::VolumePanelHit::AppOutputs(index));
            buttons.push(output_button_icon(&self.theme, button, hovered));
        }
        buttons
    }

    /// El menú de salidas como `submenu` sobre el panel.
    pub(crate) fn volume_menu_overlay(&self, bar_width: f32, screen_height: f32) -> Option<Overlay> {
        if self.tray_kind() != Some(crate::TrayKind::Volume) {
            return None;
        }
        self.volume_submenu(Rect {
            x: 0.0,
            y: 0.0,
            width: bar_width,
            height: screen_height,
        })
    }
}

/// Botón redondo con tres puntos, como el compacto de la librería.
fn output_button_icon(
    theme: &dokka_theme::Theme,
    button: Rect,
    hovered: bool,
) -> Icon {
    use dokka_scene::{Color, Drawing, Shape};
    let dot = |x: f32, color: Color| Shape::Circle { x, y: 50.0, radius: 8.0, color };
    let image = Drawing {
        shapes: vec![
            dot(26.0, theme.tray.text),
            dot(50.0, theme.tray.text),
            dot(74.0, theme.tray.text),
        ],
    };
    Icon {
        x: button.x,
        y: button.y,
        side: button.width.min(button.height).max(1.0),
        image: Some(IconImage::Drawing(Arc::new(image))),
        placeholder: if hovered {
            theme.tray.hover
        } else {
            theme.tray.track
        },
        placeholder_radius: button.height / 2.0,
    }
}
