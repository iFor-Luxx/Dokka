//! Gotas del Centro de control: tiradores de Sonido y Pantalla.
//!
//! Como en el volumen: el cristal del tirador va en `scene.lifted` con la
//! sombra del interruptor y su plano en el `overlay` queda a tamaño cero.

use dokka_components::control_center_panel::control_center_lenses;
use dokka_scene::{LiftedPiece, Rect, Shadow};

use crate::Menubar;

impl Menubar {
    /// Gotas abiertas de Sonido y Pantalla con la sombra del interruptor.
    /// Los mismos valores y color de tema que en `view/volume.rs`.
    pub(crate) fn control_lifted(&self) -> Vec<LiftedPiece> {
        let Some(bounds) = self.tray_bounds() else {
            return Vec::new();
        };
        if self.tray_kind() != Some(crate::TrayKind::ControlCenter) {
            return Vec::new();
        }
        let props = self.control_props();
        let base: dokka_scene::Color = self.theme.settings.switch_lift_shadow;
        control_center_lenses(&self.theme, &self.control_icons, bounds, &props)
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
                        offset: (0.0, dokka_theme::settings::SWITCH_LIFT_SHADOW_OFFSET_Y),
                    },
                }
            })
            .collect()
    }

    /// Deja a tamaño cero los tiradores en lente del `overlay`, sin cambiar
    /// el número de planos: su cristal va en `scene.lifted`. Sin centro
    /// abierto no hay nada que esconder.
    pub(crate) fn zero_control_knobs(&self, overlay: &mut dokka_scene::Overlay) {
        let Some(bounds) = self.tray_bounds() else {
            return;
        };
        if self.tray_kind() != Some(crate::TrayKind::ControlCenter) {
            return;
        }
        let props = self.control_props();
        let lenses = control_center_lenses(&self.theme, &self.control_icons, bounds, &props);
        for (lens, lift) in lenses {
            if lift <= 0.0 {
                continue;
            }
            if let Some(panel) = overlay
                .flat_panels
                .iter_mut()
                .find(|panel| panel.bounds == lens.bounds)
            {
                panel.bounds = Rect {
                    x: 0.0,
                    y: 0.0,
                    width: 0.0,
                    height: 0.0,
                };
            }
        }
    }
}
