use dokka_scene::{Color, GradualBlur};
use dokka_theme::gradual_blur as measures;

use super::GradualBlurProps;

/// Arma el desenfoque con las medidas del tema.
pub fn gradual_blur(props: GradualBlurProps) -> GradualBlur {
    let tint = props.tint;
    GradualBlur {
        bounds: props.bounds,
        edge: props.edge,
        tint: Color {
            alpha: measures::WASH_ALPHA,
            ..tint
        },
        blur_radius: measures::BLUR_RADIUS,
        layers: measures::LAYERS,
        strength: props.strength,
    }
}
