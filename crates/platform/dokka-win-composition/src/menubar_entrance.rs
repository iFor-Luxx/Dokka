//! Entrada de la barra superior: baja desde fuera del borde con keyframes
//! de Composition sobre el `Offset` del visual raíz.
//!
//! El raíz ya lleva la escala de DPI, así que el recorrido se pasa en
//! píxeles (alto lógico por la escala). La animación la lanza Composition;
//! Dokka no repinta por fotograma y los repintados normales no la cortan
//! (tocan las capas hijas, no el `Offset` del raíz). Si falla, la barra
//! aparece directamente en su sitio. La curva imita el rebote muy leve de
//! `dokka_animation::ease_out_back` (duplicada aquí para no añadir
//! dependencias: la plataforma no usa `ui` y el easing vive en `engine`).

use windows::UI::Composition::{Compositor, ContainerVisual};
use windows::core::{HSTRING, Result};
use windows_numerics::Vector3;

/// Suavidad del rebote, igual que en `dokka_animation::ease_out_back`.
const SOFTNESS: f32 = 1.2;
/// Muestras de la curva para los keyframes (progreso de la parte animada).
const SAMPLES: [f32; 6] = [0.0, 0.25, 0.5, 0.7, 0.85, 1.0];

/// Rebote muy leve al llegar: se pasa un poco y vuelve, sin vibrar.
fn ease_out_back(time: f32) -> f32 {
    let clamped = time.clamp(0.0, 1.0);
    let distance = clamped - 1.0;
    1.0 + (SOFTNESS + 1.0) * distance * distance * distance + SOFTNESS * distance * distance
}

/// Baja el raíz desde fuera del borde hasta su sitio, con espera inicial.
/// `travel_px` es el recorrido en píxeles (siempre hacia abajo).
pub(crate) fn start(
    compositor: &Compositor,
    root: &ContainerVisual,
    travel_px: f32,
    delay_seconds: f32,
    duration_seconds: f32,
) -> Result<()> {
    let total = (delay_seconds + duration_seconds).max(0.0);
    if total <= 0.0 || travel_px <= 0.0 {
        return Ok(());
    }
    let delay_fraction = (delay_seconds.max(0.0) / total).clamp(0.0, 1.0);
    let moving = (1.0 - delay_fraction).max(f32::EPSILON);
    let animation = compositor.CreateVector3KeyFrameAnimation()?;
    animation.InsertKeyFrame(
        0.0,
        Vector3 {
            X: 0.0,
            Y: -travel_px,
            Z: 0.0,
        },
    )?;
    // La espera mantiene la barra fuera; luego sigue la curva de entrada.
    animation.InsertKeyFrame(
        delay_fraction,
        Vector3 {
            X: 0.0,
            Y: -travel_px,
            Z: 0.0,
        },
    )?;
    for sample in SAMPLES.iter().skip(1) {
        animation.InsertKeyFrame(
            (delay_fraction + sample * moving).min(1.0),
            Vector3 {
                X: 0.0,
                Y: -travel_px * (1.0 - ease_out_back(*sample)),
                Z: 0.0,
            },
        )?;
    }
    animation.SetDuration(span(total))?;
    root.StartAnimation(&HSTRING::from("Offset"), &animation)
}

/// Segundos a la unidad de Composition (intervalos de 100 ns).
fn span(seconds: f32) -> windows::Foundation::TimeSpan {
    windows::Foundation::TimeSpan {
        Duration: (seconds * 10_000_000.0) as i64,
    }
}
