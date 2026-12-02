//! Movimientos calculados a partir del tiempo transcurrido.

mod bounce;
mod ease;
mod perceptual_spring;
mod reveal;
mod spring;
mod spring_params;
mod spring_style;

pub use bounce::Bounce;
pub use ease::{ease_out_back, ease_out_cubic};
pub use perceptual_spring::PerceptualSpring;
pub use reveal::Reveal;
pub use spring::Spring;
pub use spring_params::SpringParams;
pub use spring_style::SpringStyle;
