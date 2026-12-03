//! Animación del desenfoque del Launchpad con el compositor.
//!
//! Reproduce el zoom de `dokka-launchpad` (`motion/zoom.rs`) sin escribir por
//! fotograma: el radio sigue `ZOOM_BLUR_MAX * ease_out_cubic(progreso)` con el
//! progreso lineal de la apertura (`ZOOM_OPEN_SECONDS`) o del cierre
//! (`ZOOM_CLOSE_SECONDS`). Se muestrea la curva en fotogramas clave porque el
//! progreso lineal dentro de la cúbica no es una Bézier del pincel.
//! Si el lanzamiento falla, quien llama vuelve al `InsertScalar` clásico.
//!
//! Valores duplicados aquí para no añadir dependencias: la plataforma no usa
//! `dokka-theme` ni `dokka-animation` (como el rebote duplicado en
//! `menubar_entrance.rs`). Si cambian en el tema, deben cambiar aquí:
//! - `crates/ui/dokka-theme/src/measures/launchpad.rs`
//! - `crates/engine/dokka-animation/src/ease.rs`
//! - `crates/islands/dokka-launchpad/src/motion/zoom.rs`

use windows::Foundation::TimeSpan;
use windows::UI::Composition::{CompositionEffectBrush, Compositor};
use windows::core::{HSTRING, Result};

use crate::blur_effect::BLUR_ANIMATABLE;

/// Desenfoque máximo al empezar a abrir y al terminar de cerrar.
pub(crate) const ZOOM_BLUR_MAX: f32 = 20.0;
/// Segundos de la apertura (de lejos a nítido).
const ZOOM_OPEN_SECONDS: f32 = 0.28;
/// Segundos del cierre (de nítido a lejos).
const ZOOM_CLOSE_SECONDS: f32 = 0.22;
/// Muestras de la curva (24 tramos lineales la clavan sin coste).
const SAMPLE_COUNT: u32 = 24;
/// Duración mínima para animar: por debajo se fija el valor directamente.
const MIN_SECONDS: f32 = 0.001;

/// Frenada suave del zoom, igual que `dokka_animation::ease_out_cubic`.
fn ease_out_cubic(time: f32) -> f32 {
    let rest = (1.0 - time).clamp(0.0, 1.0);
    1.0 - rest * rest * rest
}

/// Lanza el desenfoque desde `from` hasta su destino (0 al abrir, máximo al
/// cerrar) con la duración restante del zoom. `opening` es `true` al abrir.
pub(crate) fn start_blur_animation(
    compositor: &Compositor,
    brush: &CompositionEffectBrush,
    from: f32,
    opening: bool,
) -> Result<()> {
    let clamped = from.clamp(0.0, ZOOM_BLUR_MAX);
    let reached = (clamped / ZOOM_BLUR_MAX).clamp(0.0, 1.0);
    let progress = 1.0 - (1.0 - reached).cbrt();
    let remaining = if opening {
        progress * ZOOM_OPEN_SECONDS
    } else {
        (1.0 - progress) * ZOOM_CLOSE_SECONDS
    };
    if remaining < MIN_SECONDS {
        return Err(windows::core::Error::from_thread());
    }
    let animation = compositor.CreateScalarKeyFrameAnimation()?;
    for step in 0..=SAMPLE_COUNT {
        let ratio = step as f32 / SAMPLE_COUNT as f32;
        let current = if opening {
            progress * (1.0 - ratio)
        } else {
            progress + (1.0 - progress) * ratio
        };
        animation.InsertKeyFrame(ratio, ZOOM_BLUR_MAX * ease_out_cubic(current))?;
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
