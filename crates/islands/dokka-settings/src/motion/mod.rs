//! Movimiento de Preferencias: las lentes de interruptores y deslizadores.
//!
//! Cada control pulsado se hincha en una gota de cristal, cruza y vuelve
//! a ser sólido. Si algo falla, el control sigue como hoy.

mod sliders;
mod switch_apply;
mod switch_geo;
mod switches;

pub(crate) use switch_apply::apply_switch_on;
pub(crate) use switch_geo::switch_is_on;
