//! Animación del desenfoque del Launchpad con el compositor.
//!
//! Reproduce el zoom de `dokka-launchpad` (`motion/zoom.rs`) sin escribir por
//! fotograma: el radio sigue `blur_max * ease_out_cubic(progreso)` con el
//! progreso lineal de la apertura (`open_seconds`) o del cierre
//! (`close_seconds`). Se muestrea la curva en fotogramas clave porque el
//! progreso lineal dentro de la cúbica no es una Bézier del pincel.
//! Los valores son medidas del tema (`dokka_theme::launchpad`) y los entrega
//! el shell con `SceneRenderer::set_launchpad_blur_params`; sin parámetros no
//! hay animación (camino clásico).
//! Si el tramo que queda es mínimo, se fija el destino sin animar: no es un
//! fallo y no gasta el aviso único.

use dokka_animation::ease_out_cubic;
use windows::Foundation::TimeSpan;
use windows::UI::Composition::{CompositionEffectBrush, Compositor};
use windows::core::{HSTRING, Result};

use crate::blur_effect::BLUR_ANIMATABLE;

/// Medidas del zoom del Launchpad para animar su desenfoque: las entrega el
/// shell desde `dokka_theme::launchpad`; la plataforma no escribe medidas.
#[derive(Debug, Clone, Copy)]
pub struct LaunchpadBlurParams {
    /// Desenfoque máximo al empezar a abrir y al terminar de cerrar.
    pub blur_max: f32,
    /// Segundos de la apertura (de lejos a nítido).
    pub open_seconds: f32,
    /// Segundos del cierre (de nítido a lejos).
    pub close_seconds: f32,
}

/// Muestras de la curva (24 tramos lineales la clavan sin coste).
const SAMPLE_COUNT: u32 = 24;
/// Duración mínima para animar: por debajo se fija el valor directamente.
const MIN_SECONDS: f32 = 0.001;

/// Lanza el desenfoque desde `from` hasta su destino (0 al abrir, máximo al
/// cerrar) con la duración restante del zoom. `opening` es `true` al abrir.
/// Si apenas queda tramo, fija el destino sin animar y no es un fallo.
pub(crate) fn start_blur_animation(
    compositor: &Compositor,
    brush: &CompositionEffectBrush,
    from: f32,
    opening: bool,
    params: &LaunchpadBlurParams,
) -> Result<()> {
    let max = params.blur_max.max(0.0);
    let clamped = from.clamp(0.0, max);
    let reached = if max > 0.0 {
        (clamped / max).clamp(0.0, 1.0)
    } else {
        1.0
    };
    let progress = 1.0 - (1.0 - reached).cbrt();
    let (remaining, target) = if opening {
        (progress * params.open_seconds, 0.0)
    } else {
        ((1.0 - progress) * params.close_seconds, max)
    };
    if remaining < MIN_SECONDS {
        return brush
            .Properties()?
            .InsertScalar(&HSTRING::from(BLUR_ANIMATABLE), target);
    }
    let animation = compositor.CreateScalarKeyFrameAnimation()?;
    for step in 0..=SAMPLE_COUNT {
        let ratio = step as f32 / SAMPLE_COUNT as f32;
        let current = if opening {
            progress * (1.0 - ratio)
        } else {
            progress + (1.0 - progress) * ratio
        };
        animation.InsertKeyFrame(ratio, max * ease_out_cubic(current))?;
    }
    animation.SetDuration(span(remaining))?;
    brush.StartAnimation(&HSTRING::from(BLUR_ANIMATABLE), &animation)
}

/// Segundos a la unidad del compositor (intervalos de 100 ns).
fn span(seconds: f32) -> TimeSpan {
    TimeSpan {
        Duration: (seconds.max(0.0) * 10_000_000.0) as i64,
    }
}
