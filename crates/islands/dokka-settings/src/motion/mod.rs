//! Movimiento de Preferencias: solo las lentes de los interruptores.
//!
//! Cada interruptor pulsado se hincha en una gota de cristal, cruza y vuelve
//! a ser sólido. Si algo falla, el interruptor sigue como hoy.

mod switch_apply;
mod switch_geo;
mod switches;

pub(crate) use switch_apply::apply_switch_on;
pub(crate) use switch_geo::switch_is_on;
