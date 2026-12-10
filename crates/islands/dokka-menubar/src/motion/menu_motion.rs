//! Copiado de Dokka Component, `demos/dropdown_menu/src/compact.rs`.

/// El resaltado se desliza hacia `top`, la altura de la fila bajo el cursor
/// desde el borde del menú. `true` mientras se mueva.
pub(crate) fn glide_plate(plate: &mut Option<f32>, top: Option<f32>, seconds: f32) -> bool {
    let Some(top) = top else {
        *plate = None;
        return false;
    };
    let from = plate.unwrap_or(top);
    let next = from + (top - from) * (1.0 - (-seconds / 0.025).exp());
    *plate = Some(if (top - next).abs() < 0.2 { top } else { next });
    *plate != Some(from)
}

/// Lleva la flexión a donde toca: crecida mientras se pulsa y quieta al soltar.
/// `true` mientras se mueva.
pub(crate) fn settle_flex(flex: &mut (f32, f32, f32), pushed: bool, seconds: f32) -> bool {
    let ease = 1.0 - (-seconds / 0.04).exp();
    let before = *flex;
    let toward = |from: f32, to: f32| {
        let next = from + (to - from) * ease;
        if (to - next).abs() < 0.001 { to } else { next }
    };
    flex.0 = toward(flex.0, if pushed { 1.025 } else { 1.0 });
    if !pushed {
        flex.1 = toward(flex.1, 0.0);
        flex.2 = toward(flex.2, 0.0);
    }
    *flex != before
}

/// Lo que cede al arrastrar `pixels` desde donde se pulsó.
pub(crate) fn resistance(pixels: f32) -> f32 {
    pixels.signum() * 7.0 * (1.0 - (-pixels.abs() * 0.12 / 7.0).exp())
}
