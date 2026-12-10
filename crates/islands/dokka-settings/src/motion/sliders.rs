//! Lentes de los deslizadores: se abren en gota mientras se mantienen.
//!
//! Guarda un `Swell` por deslizador del Dock (tamaño y cantidad de la
//! ampliación). Botón abajo sobre un deslizador hace `press`; al soltar hace
//! `release`. Al dibujar, cambia sus cuatro planos por los de `slider_liquid`
//! y recoge la gota. Si algo falla, se ignora y el deslizador sigue como hoy.

use dokka_components::slider::{SliderColors, SliderProps, slider_liquid};
use dokka_scene::{Color, LiftedPiece, Panel, Rect, Shadow};
use dokka_theme::{Theme, settings as measures};

use crate::Settings;
use crate::logic::{
    SECTION_DOCK, SliderTarget, card_heights, card_tops, content_slider_track, icon_scale_neutral,
    icon_scale_to, magnification_neutral, magnification_to,
};

/// `Swell` del deslizador: 0 tamaño, 1 cantidad de ampliación.
fn slider_index(target: SliderTarget) -> usize {
    match target {
        SliderTarget::DockScale => 0,
        SliderTarget::DockStrength => 1,
    }
}

impl Settings {
    /// Pulsa el deslizador: empieza a abrirse en gota.
    pub(crate) fn press_slider(&mut self, target: SliderTarget) {
        self.values_mut().slider_swells[slider_index(target)].press();
    }

    /// Suelta el deslizador: vuelve a ser sólido.
    pub(crate) fn release_slider(&mut self, target: SliderTarget) {
        self.values_mut().slider_swells[slider_index(target)].release();
    }

    /// Suelta los dos deslizadores (al perder el foco de la ventana).
    pub(crate) fn release_sliders(&mut self) {
        for swell in &mut self.values_mut().slider_swells {
            swell.release();
        }
    }

    /// Avanza las gotas; `true` mientras algo cambie.
    pub fn tick_sliders(&mut self, seconds: f32) -> bool {
        let mut moving = false;
        for swell in &mut self.values_mut().slider_swells {
            moving |= swell.tick(seconds);
        }
        moving
    }

    /// `true` mientras alguna gota deba avanzar por fotogramas. Recién
    /// pulsado, la lente aún mide cero: cuenta ya que le falta crecer, o la
    /// animación nunca arrancaría.
    pub fn sliders_animating(&self) -> bool {
        self.values()
            .slider_swells
            .iter()
            .any(|swell| swell.lift() != f32::from(u8::from(swell.is_pressed())))
    }

    /// Cambia los cuatro planos de cada deslizador por los de `slider_liquid`
    /// y recoge las gotas. El tirador en lente sale de `flats` (queda a tamaño
    /// cero, sin cambiar su número) y vuelve como `LiftedPiece` con su sombra.
    /// Falla sola.
    pub(crate) fn animate_sliders(&self, theme: &Theme, flats: &mut [Panel]) -> Vec<LiftedPiece> {
        let mut lifted = Vec::new();
        for index in 0..2 {
            let Some(track) = slider_track_for(self, index) else {
                continue;
            };
            let swell = self.values().slider_swells[index];
            let liquid = slider_liquid(
                track,
                &slider_props_for(self, index),
                &SliderColors::card(theme),
                &swell,
            );
            let Some(at) = find_bar(flats, track) else {
                continue;
            };
            if flats.len() < at + 4 {
                continue;
            }
            flats[at..at + 4].copy_from_slice(&liquid);
            let lift = swell.lift().clamp(0.0, 1.0);
            if lift <= 0.0 {
                continue;
            }
            flats[at + 3].bounds = Rect {
                x: 0.0,
                y: 0.0,
                width: 0.0,
                height: 0.0,
            };
            let base: Color = theme.settings.switch_lift_shadow;
            lifted.push(LiftedPiece {
                panel: liquid[3],
                shadow: Shadow {
                    color: Color {
                        alpha: (f32::from(base.alpha) * lift) as u8,
                        ..base
                    },
                    blur: measures::SWITCH_LIFT_SHADOW_BLUR,
                    offset: (0.0, measures::SWITCH_LIFT_SHADOW_OFFSET_Y),
                },
            });
        }
        lifted
    }
}

/// Pista del deslizador en coordenadas de contenido.
fn slider_track_for(settings: &Settings, index: usize) -> Option<Rect> {
    let tops = card_tops(SECTION_DOCK);
    let top = tops.into_iter().next()?;
    let heights = card_heights(SECTION_DOCK, 0);
    Some(content_slider_track(
        top,
        &heights,
        slider_row(index),
        settings.content_width(),
    ))
}

/// Fila del deslizador en su tarjeta: 0 tamaño, 2 cantidad.
fn slider_row(index: usize) -> usize {
    if index == 0 { 0 } else { 2 }
}

/// Valor y estilo del deslizador, como en el dibujo.
fn slider_props_for(settings: &Settings, index: usize) -> SliderProps {
    let values = settings.values();
    if index == 0 {
        let value = match values.drag {
            Some(SliderTarget::DockScale) => values.drag_value,
            _ => icon_scale_to(values.preferences.dock.icon_scale),
        };
        SliderProps {
            value,
            neutral: Some(icon_scale_neutral()),
            active: true,
        }
    } else {
        let value = match values.drag {
            Some(SliderTarget::DockStrength) => values.drag_value,
            _ => magnification_to(values.preferences.dock.magnification_strength),
        };
        SliderProps {
            value,
            neutral: Some(magnification_neutral()),
            active: values.preferences.dock.magnification,
        }
    }
}

/// Dónde empieza la barra en `flats`, por su posición y tamaño.
fn find_bar(flats: &[Panel], track: Rect) -> Option<usize> {
    flats.iter().position(|panel| {
        let bounds = panel.bounds;
        (bounds.x - track.x).abs() < 0.5
            && (bounds.y - track.y).abs() < 0.5
            && (bounds.width - track.width).abs() < 0.5
            && (bounds.height - track.height).abs() < 0.5
    })
}
