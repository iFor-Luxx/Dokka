//! Transición del radio de desenfoque del Launchpad.
//!
//! Guarda si el radio lo anima el compositor, en qué dirección va y el último
//! valor pedido, para lanzar la animación una vez por transición y relanzarla
//! al girar. No crea ni dibuja nada: solo decide la dirección y arranca o
//! detiene la animación sobre el pincel que le pasa `BlurStage`.

use windows::UI::Composition::{CompositionEffectBrush, Compositor};
use windows::core::{HSTRING, Result};

use crate::blur_animation::{LaunchpadBlurParams, start_blur_animation};
use crate::blur_effect::BLUR_ANIMATABLE;

/// Para decidir la dirección: por encima se considera giro, no ruido.
const DIRECTION_EPS: f32 = 0.001;

/// Estado y lógica de la transición del radio de desenfoque.
pub(crate) struct BlurTransition {
    animating: bool,
    anim_opening: bool,
    last_blur: f32,
    last_active: bool,
}

impl BlurTransition {
    pub(crate) fn new() -> Self {
        Self {
            animating: false,
            anim_opening: true,
            last_blur: 0.0,
            last_active: false,
        }
    }

    /// Detiene el radio animado sin tocar el valor base.
    pub(crate) fn stop(&mut self, brush: Option<&CompositionEffectBrush>) {
        if !self.animating {
            return;
        }
        if let Some(brush) = brush {
            let _ = brush.StopAnimation(&HSTRING::from(BLUR_ANIMATABLE));
        }
        self.animating = false;
    }

    /// Recuerda el reposo: último valor visto y copia oculta.
    pub(crate) fn note_rest(&mut self, blur: f32) {
        self.last_blur = blur;
        self.last_active = false;
    }

    /// Recuerda el camino clásico: sin animación pero con copia activa.
    pub(crate) fn note_fallback(&mut self, blur: f32) {
        self.animating = false;
        self.last_blur = blur;
        self.last_active = true;
    }

    /// Lanza el radio una vez por transición y no lo toca mientras corre. Al
    /// arrancar desde reposo, lejos (cerca del máximo) es apertura y cerca es
    /// cierre; en transición, el giro se ve en la tendencia pedida. Si
    /// lanzarla falla, avisa una vez y fija el valor pedido ese fotograma.
    pub(crate) fn kick(
        &mut self,
        compositor: &Compositor,
        brush: &CompositionEffectBrush,
        blur: f32,
        params: Option<&LaunchpadBlurParams>,
        warn: &mut impl FnMut(&str),
    ) -> Result<()> {
        let Some(params) = params else {
            return Ok(());
        };
        let opening = if !self.last_active {
            blur >= params.blur_max * 0.5
        } else if (blur - self.last_blur).abs() <= DIRECTION_EPS {
            self.anim_opening
        } else {
            blur < self.last_blur
        };
        self.last_blur = blur;
        self.last_active = true;
        if self.animating && opening == self.anim_opening {
            return Ok(());
        }
        match start_blur_animation(compositor, brush, blur, opening, params) {
            Ok(()) => {
                self.animating = true;
                self.anim_opening = opening;
                Ok(())
            }
            Err(err) => {
                warn(&format!("al animar el desenfoque: {err}"));
                self.animating = false;
                self.anim_opening = opening;
                brush
                    .Properties()?
                    .InsertScalar(&HSTRING::from(BLUR_ANIMATABLE), blur)?;
                Ok(())
            }
        }
    }
}
