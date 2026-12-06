use dokka_scene::{Color, GradualBlur};
use dokka_theme::gradual_blur as measures;

use super::GradualBlurProps;

/// Arma el desenfoque con las medidas del tema.
pub fn gradual_blur(props: GradualBlurProps) -> GradualBlur {
    let tint = props.tint;
    // `None` o NaN piden el valor del tema; el resto se recorta al máximo.
    let blur_radius = match props.radius {
        Some(radius) if !radius.is_nan() => radius.clamp(0.0, measures::MAX_BLUR_RADIUS),
        _ => measures::BLUR_RADIUS,
    };
    GradualBlur {
        bounds: props.bounds,
        edge: props.edge,
        tint: Color {
            alpha: measures::WASH_ALPHA,
            ..tint
        },
        blur_radius,
        layers: measures::LAYERS,
        strength: props.strength,
    }
}
