//! Interruptor estilo Tahoe: pista redondeada con tirador alargado.
//!
//! No sabe qué ajusta: recibe si está encendido y dibuja su pista y su
//! tirador en cápsula con los colores del tema. Sin texto ni iconos.
//!
//! Con [`Lens`] es Liquid Glass: al tocarlo el tirador se hincha en una lente
//! transparente y cruza así mientras la pista cambia de color.

mod props;
mod view;

pub use dokka_liquid::Lens;
pub use props::SwitchProps;
pub use view::{switch_animate, switch_knob_bounds, switch_liquid, switch_panels, switch_touch};
